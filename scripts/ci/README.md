# Local CI

`scripts/local-ci.sh` runs the checks of GitHub CI on your own machine. It is the merge gate
(CLAUDE.md, section 4).

```bash
scripts/local-ci.sh                    # the gate: groups `fast` and `build`
scripts/local-ci.sh --fast             # compiles nothing, about 20 seconds
scripts/local-ci.sh --all              # also the `extra` group
scripts/local-ci.sh --only clippy,test # single modules
scripts/local-ci.sh --list             # all modules, their group and the CI step they mirror
scripts/local-ci.sh --help             # all options
```

On a machine with the build lock, start it as `seq-run.sh bash scripts/local-ci.sh`. The modules
call plain `cargo`, so the lock is taken once, for the whole run.

## Result and logs

Each run writes to `target/local-ci/<time>-<pid>/`: one log per module and `summary.txt`.
`target/local-ci/latest` holds the path of the last run. Every command is logged with its folder,
exit code and duration.

| Result | Meaning |
| :--- | :--- |
| `pass` | every step of the module passed |
| `FAIL` | at least one step failed; the other steps and modules still ran |
| `SKIP` | a tool is missing, so **nothing was checked**; the log says how to install it |

A skip does not fail the run. `--strict` makes it fail.

## Modules

| Module | Group | Checks | GitHub CI |
| :--- | :--- | :--- | :--- |
| `10-hygiene` | fast | conflict markers, whitespace errors of the branch | no |
| `15-format` | fast | `cargo fmt` | yes |
| `20-docs` | fast | links, roadmap copies and audit, crate graph | yes |
| `25-structure` | fast | file and function limits, OMSI boundary, size report | yes |
| `30-script-tests` | fast | all `scripts/test_*.py` | one of them |
| `35-shell` | fast | syntax of the shell scripts | no |
| `40-lockfile` | fast | `Cargo.lock` matches the manifests | no |
| `45-deny` | fast | licences, bans and sources (needs `cargo-deny`) | yes |
| `50-clippy` | build | Clippy, warnings are errors | yes |
| `55-check` | build | all targets with default features | yes |
| `60-test` | build | the full test suite with `--no-fail-fast` | yes |
| `70-rustdoc` | build | rustdoc, warnings are errors | yes |
| `75-mdbook` | build | both books (needs `mdbook`) | yes |
| `80-advisories` | extra | known vulnerabilities (needs `cargo-deny` and network) | no |
| `82-workflows` | extra | workflow files (needs `actionlint`) | no |
| `84-shellcheck` | extra | shell lint (needs `shellcheck`) | no |
| `86-unused-deps` | extra | unused dependencies (needs `cargo-machete`) | no |
| `88-secrets` | extra | secrets in the history (needs `gitleaks`) | no |
| `90-hardware-targets` | extra | the hardware probe for six other targets | yes |

The modules that GitHub CI does not have follow what other Rust projects run in theirs
(2026-12-23): Bevy, tokio, mdBook and ripgrep check formatting, lints, tests, rustdoc and
`--locked` builds, and among them `cargo deny` or `cargo audit`, typos, unused dependencies and
minimal feature sets.

**Not covered:** the Windows and macOS jobs, CodeQL, and publishing the book. These need another
operating system or GitHub itself.

## Add a module

Create `scripts/ci/checks/NN-name.sh`; the number sets the order. The runner finds it by itself.

```bash
#!/usr/bin/env bash
# desc: One line for --list and the log
# group: fast
# mirrors: ci.yml: job / step (or: local only)
set -uo pipefail
# shellcheck source=scripts/ci/lib.sh
source "$(dirname "${BASH_SOURCE[0]}")/../lib.sh"

ci_need some-tool "how to install it"   # skips the module when the tool is missing
ci_step "what it checks" some-tool --check

ci_done
```

Use `fast` for checks without compiling, `build` for compiling, and `extra` for checks that need
network or must not decide a merge. Add the module to the table above. A module also runs alone:
`bash scripts/ci/checks/NN-name.sh`.
