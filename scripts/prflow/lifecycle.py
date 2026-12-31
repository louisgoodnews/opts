"""The lifecycle steps: open, advance, merge, reject and status.

Every step checks its preconditions first and refuses with the full list of problems, so one run
shows everything that must change. A refused step writes nothing to GitHub. A gate that ran is
recorded whether it passed or not. In dry-run mode nothing is written to GitHub or to the record.
"""
from __future__ import annotations

import pathlib
from dataclasses import dataclass

from . import gate, git, policy, store
from .gh import GitHub


class Refused(RuntimeError):
    """A step was refused. `problems` lists every reason, in the order they were found."""

    def __init__(self, problems: list[str]):
        super().__init__("; ".join(problems))
        self.problems = problems


def _require(problems: list[str]) -> None:
    if problems:
        raise Refused(problems)


@dataclass
class Context:
    cwd: pathlib.Path  # any path inside the repository
    branch: str
    github: GitHub
    lock_file: pathlib.Path
    log_dir: pathlib.Path
    dry_run: bool = False

    @property
    def common(self) -> pathlib.Path:
        return git.common_dir(self.cwd)

    def worktree(self) -> pathlib.Path:
        """Where the branch is checked out: the gate must run in that worktree."""
        found = git.worktree_of(self.cwd, self.branch)
        if found is None and git.current_branch(self.cwd) == self.branch:
            found = git.repo_top(self.cwd)
        if found is None:
            raise Refused([f"branch {self.branch!r} is not checked out in any worktree"])
        return found

    def save(self, record: dict) -> None:
        if not self.dry_run:
            store.save(self.common, record)


def _record(ctx: Context, head: str) -> dict:
    existing = store.load(ctx.common, ctx.branch)
    if existing is not None:
        return existing
    return store.new_record(ctx.branch, policy.BASE, head)


def _base_problems(ctx: Context, head: str) -> list[str]:
    tip = git.resolve(ctx.cwd, f"origin/{policy.BASE}")
    return policy.base_ancestry_problems(git.is_ancestor(ctx.cwd, tip, head))


def open_pr(ctx: Context, title: str, body: str) -> dict:
    """Open a draft pull request for a branch that is pushed and up to date with the base."""
    head = git.head_sha(ctx.cwd)
    commits = git.commit_messages(ctx.cwd, f"origin/{policy.BASE}", head)
    problems = (
        policy.branch_problems(ctx.branch)
        + policy.base_problems(policy.BASE)
        + policy.tree_problems(git.is_clean(ctx.cwd))
        + policy.push_problems(head, git.remote_head(ctx.cwd, ctx.branch))
        + _base_problems(ctx, head)
        + policy.commit_problems(commits)
        + [f"pull request body has {label}" for label in policy.attribution_problems(body)]
    )
    if not title.strip():
        problems.append("the pull request needs a title")
    _require(problems)  # local rules first: a refused open never asks GitHub anything
    existing = ctx.github.find_open_pr(ctx.branch)
    if existing is not None:
        _require([f"an open pull request already exists: #{existing['number']}"])

    pr = ctx.github.create_draft(title, ctx.branch, policy.BASE, body)
    record = _record(ctx, head)
    record.update(
        number=pr.get("number"), url=pr.get("html_url"), state="draft", head_sha=head
    )
    store.add_event(record, "open", number=record["number"], url=record["url"])
    ctx.save(record)
    return record


def run_gate_recorded(ctx: Context, record: dict, head: str, mode: str) -> dict:
    """Run a gate on the branch's worktree and append the result to the record."""
    result = gate.run_gate(ctx.worktree(), head, mode, ctx.lock_file, ctx.log_dir)
    record["gates"].append(result)
    store.add_event(record, f"gate-{mode}", sha=head, passed=result["passed"])
    return result


def advance(ctx: Context) -> dict:
    """Run the commit gate on the head and, if it passes, take the pull request out of draft."""
    record = _record(ctx, git.head_sha(ctx.cwd))
    if record.get("number") is None:
        raise Refused([f"no pull request for {ctx.branch!r}: run open first"])
    head = git.head_sha(ctx.cwd)
    pr = ctx.github.get_pr(record["number"])
    _require(
        policy.pr_problems(pr, head, must_be_ready=False)
        + policy.tree_problems(git.is_clean(ctx.worktree()))
        + _base_problems(ctx, head)
    )
    result = run_gate_recorded(ctx, record, head, "commit")
    if not result["passed"]:
        ctx.save(record)
        raise Refused([f"the commit gate failed on {head[:12]}: {result['summary']}"])
    if pr.get("draft"):
        ctx.github.mark_ready(record["number"])
    record["state"] = "ready"
    store.add_event(record, "advance", number=record["number"])
    ctx.save(record)
    return record


def merge(ctx: Context, confirm: str | None, allow_skips: list[str]) -> dict:
    """Merge a ready pull request, but only the exact commit named by `confirm`, after a merge gate
    that passed on that commit."""
    head = git.head_sha(ctx.cwd)
    record = _record(ctx, head)
    if record.get("number") is None:
        raise Refused([f"no pull request for {ctx.branch!r}: run open first"])
    if record["state"] in ("merged", "rejected"):
        raise Refused([f"the record is {record['state']}; nothing to merge"])
    pr = ctx.github.get_pr(record["number"])
    _require(
        policy.pr_problems(pr, head, must_be_ready=True)
        + policy.confirm_problems(confirm, head)
        + policy.tree_problems(git.is_clean(ctx.worktree()))
        + _base_problems(ctx, head)
    )
    previous = store.latest_gate(record, "merge", head)
    if previous is None or not previous["passed"]:
        result = run_gate_recorded(ctx, record, head, "merge")
        ctx.save(record)
        if not result["passed"]:
            raise Refused([f"the merge gate failed on {head[:12]}: {result['summary']}"])
    _require(policy.merge_problems(record, head, allow_skips))

    # The gate ran for a while: check the head and the pull request again before merging.
    _require(
        policy.pr_problems(ctx.github.get_pr(record["number"]), head, must_be_ready=True)
        + ([] if git.head_sha(ctx.cwd) == head else ["the branch head moved during the gate"])
    )
    response = ctx.github.merge(record["number"], head)
    record["state"] = "merged"
    store.add_event(record, "merge", number=record["number"], sha=head,
                    merge_commit=response.get("sha"))
    ctx.save(record)
    return record


def reject(ctx: Context, reason: str) -> dict:
    """Close the pull request and record why. A reason is required: a rejection without one
    teaches nobody anything."""
    _require([] if reason.strip() else ["a rejection needs a reason (--reason)"])
    record = _record(ctx, git.head_sha(ctx.cwd))
    number = record.get("number")
    if number is not None:
        pr = ctx.github.get_pr(number)
        if pr.get("state") == "open":
            ctx.github.comment(number, f"Closed without merging.\n\n{reason.strip()}")
            ctx.github.close(number)
    record["state"] = "rejected"
    record["rejected_reason"] = reason.strip()
    store.add_event(record, "reject", number=number, reason=reason.strip())
    ctx.save(record)
    return record


def status(ctx: Context) -> dict:
    """The record and, when there is a pull request, its live state from GitHub."""
    record = store.load(ctx.common, ctx.branch) or {"branch": ctx.branch, "state": "none"}
    if record.get("number") is not None:
        pr = ctx.github.get_pr(record["number"])
        record = dict(record, live={"state": pr.get("state"), "draft": pr.get("draft"),
                                    "head": (pr.get("head") or {}).get("sha")})
    return record


def list_records(common: pathlib.Path) -> list[dict]:
    folder = common / "prflow"
    if not folder.is_dir():
        return []
    records = []
    for path in sorted(folder.glob("*.json")):
        records.append(store.load(common, path.stem.replace("__", "/")) or {})
    return [r for r in records if r]
