"""Read-only git queries for the PR lifecycle. The tool never commits, pushes or resets."""
from __future__ import annotations

import pathlib
import re
import subprocess


class GitError(RuntimeError):
    """A git command failed, or a repository fact the lifecycle needs is missing."""


def _git(args: list[str], cwd: pathlib.Path) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=str(cwd), capture_output=True, text=True)


def run(args: list[str], cwd: pathlib.Path) -> str:
    """Run git and return its stripped stdout; raise GitError on a non-zero exit."""
    result = _git(args, cwd)
    if result.returncode != 0:
        raise GitError(f"git {' '.join(args)} failed: {result.stderr.strip()}")
    return result.stdout.strip()


def succeeds(args: list[str], cwd: pathlib.Path) -> bool:
    """True when git exits 0; used for ancestry checks."""
    return _git(args, cwd).returncode == 0


def repo_top(cwd: pathlib.Path) -> pathlib.Path:
    return pathlib.Path(run(["rev-parse", "--show-toplevel"], cwd))


def common_dir(cwd: pathlib.Path) -> pathlib.Path:
    """The git directory shared by every worktree of the repository."""
    return pathlib.Path(run(["rev-parse", "--path-format=absolute", "--git-common-dir"], cwd))


def current_branch(cwd: pathlib.Path) -> str:
    return run(["branch", "--show-current"], cwd)


def head_sha(cwd: pathlib.Path) -> str:
    return run(["rev-parse", "HEAD"], cwd)


def resolve(cwd: pathlib.Path, ref: str) -> str:
    return run(["rev-parse", "--verify", f"{ref}^{{commit}}"], cwd)


def is_clean(cwd: pathlib.Path) -> bool:
    """No tracked changes. Untracked files do not count: the gate checks the committed tree."""
    return run(["status", "--porcelain", "--untracked-files=no"], cwd) == ""


def is_ancestor(cwd: pathlib.Path, ancestor: str, descendant: str) -> bool:
    return succeeds(["merge-base", "--is-ancestor", ancestor, descendant], cwd)


def worktree_of(cwd: pathlib.Path, branch: str) -> pathlib.Path | None:
    """The worktree that has `branch` checked out, or None."""
    out = run(["worktree", "list", "--porcelain"], cwd)
    path = None
    for line in out.splitlines():
        if line.startswith("worktree "):
            path = pathlib.Path(line[len("worktree "):])
        elif line == f"branch refs/heads/{branch}" and path is not None:
            return path
    return None


def remote_head(cwd: pathlib.Path, branch: str, remote: str = "origin") -> str | None:
    """The commit that `remote` has for `branch`, from ls-remote (needs the network)."""
    out = run(["ls-remote", "--heads", remote, f"refs/heads/{branch}"], cwd)
    return out.split()[0] if out else None


_SLUG = re.compile(r"[:/\\]([^/:\\]+)[/\\]([^/:\\]+?)(?:\.git)?[/\\]?$")


def slug_from_url(url: str) -> tuple[str, str] | None:
    """(owner, repo) from a remote URL: https, ssh, or a local path with either separator (a
    Windows path such as C:\\repos\\owner\\repo.git uses backslashes)."""
    match = _SLUG.search(url.strip())
    return (match.group(1), match.group(2)) if match else None


def remote_slug(cwd: pathlib.Path, remote: str = "origin") -> tuple[str, str]:
    url = run(["remote", "get-url", remote], cwd)
    slug = slug_from_url(url)
    if slug is None:
        raise GitError(f"cannot read owner and repo from remote {remote!r}: {url}")
    return slug


def commit_messages(cwd: pathlib.Path, base: str, head: str) -> list[str]:
    """Full messages of the commits in base..head, newest first."""
    out = run(["log", "--format=%B%x00", f"{base}..{head}"], cwd)
    return [part.strip() for part in out.split("\x00") if part.strip()]
