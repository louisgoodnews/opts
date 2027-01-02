# Local CI

The local CI runs the checks of GitHub CI on your own machine. It is not run per merge: the
batch run of the [build queue](../../docs/queue/README.md) is the gate (CLAUDE.md, section 4). It runs on Linux, macOS and Windows and needs Python 3.11 or newer.

| System | Start it with |
| :--- | :--- |
| Linux, macOS | `scripts/local-ci.sh` |
| Windows (PowerShell) | `.\scripts\local-ci.ps1` |
| any | `python scripts/local_ci.py` |

All three take the same options:

```bash
scripts/local-ci.sh                    # the gate: groups `fast` and `build`
scripts/local-ci.sh --fast             # compiles nothing, about 20 seconds
scripts/local-ci.sh --os all           # the gate, and the checks for Linux, macOS and Windows
scripts/local-ci.sh --all              # everything: also the `os` and `extra` groups
scripts/local-ci.sh --only clippy,test # single modules
scripts/local-ci.sh --changed          # only what the diff against origin/master touches (merge tier)
scripts/local-ci.sh --changed --tier commit   # the commit tier: no tests run (OPTS-235)
scripts/local-ci.sh --list             # all modules, their group and the CI step they mirror
scripts/local-ci.sh --help             # all options
```

The runner takes the build lock (`scripts/prflow/lock.py`, `OPTS_BUILD_LOCK` or the git common
directory's `prflow/build.lock`) for each module that builds: groups `build` and `os`, and modules
with `# builds: yes`. Two runs therefore cannot build at once, whoever starts them. A caller that
already holds the lock sets `OPTS_BUILD_LOCK_HELD=1`; the runner then does not wait for it.

## Change-based selection (`--changed`, OPTS-232)

`--changed` compares HEAD with `origin/master` (else `master`, or `--base REF`) and runs only what the
diff touches. The rules are in [selection.py](selection.py) and tested with fixtures in
`scripts/test_local_ci.py`:

- **Always:** `10-hygiene`, `45-deny`, `80-advisories`, `88-secrets`.
- **A crate file** selects that crate and every crate that depends on it. The cargo modules then run
  `cargo ... -p <crate>` for them (`CI_PACKAGES`); `15-format` and `25-structure` run as before.
- **Docs, scripts, assets, workflows** select their own checks: `20-docs`, `75-mdbook` (under `docs/`),
  `30-script-tests`, `35-shell`, `28-assets`, `82-workflows`, and `25-structure` for the `*-known.txt` files.
  A change under `scripts/planning/` also selects `20-docs`, which runs `planning.py check`.
- **A manifest, lockfile, `build.rs` or `.cargo/` change**, a path outside every crate, or a shared crate
  (40 or more dependents, decision 0090) widens the cargo modules to the whole workspace. A manifest or lockfile change
  also adds `65-other-os` (CLAUDE.md section 4), and so does a changed Rust file with a `cfg` that names
  `windows`, `unix`, `target_os` or `target_family`, also inside `any`, `all` or `not` (decision 0092).
- **Tier `merge`** (default) runs every selected module. **Tier `commit`** runs the modules 10 to 50
  without 55, and 70, plus `80`, `88` and `60-test` with `CI_TEST_NO_RUN=1`: the test binaries of the
  selected packages are compiled but not run. A commit tier result never decides a merge.
- **Hook evidence (OPTS-234):** in the merge tier of a clean tree, modules `15-format`, `50-clippy` and
  `70-rustdoc` are not run again when `target/precommit-evidence/evidence.log` holds a passing line for
  the same tree (`git rev-parse HEAD^{tree}`). Any other tree runs them.

`--serial` runs the modules one after another. By default the modules that do not build run in a second
strand beside the build chain, which takes the build lock once for its whole run (OPTS-231); each module
keeps its own log, and the console prefixes its lines with the module name.

## Checking for other operating systems

`--os` takes `windows`, `macos`, `linux`, `all`, or the name of any Rust target, for example
`--os windows,x86_64-unknown-freebsd`. It runs Clippy on the whole workspace, tests included, for
each of them. Only this check: `--only other-os --os windows`. Each target must be installed once:

```bash
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin x86_64-unknown-linux-gnu
```

`macos` means Apple Silicon (`aarch64-apple-darwin`). Intel Macs are checked with
`--os x86_64-apple-darwin`, which needs `rustup target add x86_64-apple-darwin`. A system named
with `--os` must be checked: when `cargo` or `rustup` is missing, the module fails and does not skip.

This finds code that does not compile there and Clippy warnings in code that only exists there,
such as `cfg(windows)` parts. It needs no Windows or Apple SDK, because nothing is linked:
[crosstools.py](crosstools.py) stands in for the C tools of the other system.

**It does not run anything there.** The tests, the linking and the C code of dependencies are only
checked by running the local CI on that system.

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

A module that runs unittest files can also skip single tests (`OK (skipped=6)`). The summary then has one
extra line per such module, for example `30-script-tests: 8 test(s) skipped inside the module (test_blender_detect 6,
test_linux_only 2)`: the skipped tests are named, not counted as a skipped module. They change neither the exit code nor `--strict`.

## Modules

| Module | Group | Checks | GitHub CI |
| :--- | :--- | :--- | :--- |
| `10-hygiene` | fast | conflict markers, whitespace errors of the branch | no |
| `15-format` | fast | `rustfmt --check` over the workspace source files, in groups | yes |
| `20-docs` | fast | links, roadmap copies and audit, planning files and their views, crate graph | all but the planning files |
| `25-structure` | fast | file and function limits, OMSI boundary, size report | yes |
| `28-assets` | fast | glTF fixtures: counts and bounds; Khronos validator (needs Node.js 18 or newer and the npm package `gltf-validator`) | no |
| `30-script-tests` | fast | all `scripts/test_*.py` | one of them |
| `35-shell` | fast | syntax of the shell scripts | no |
| `40-lockfile` | fast | `Cargo.lock` matches the manifests | no |
| `45-deny` | fast | licences, bans and sources (needs `cargo-deny`) | yes |
| `50-clippy` | build | Clippy, warnings are errors | yes |
| `55-check` | build | all targets with default features | yes |
| `60-test` | build | the full test suite with `--no-fail-fast` | yes |
| `65-other-os` | os | the workspace for other systems (`--os`) | in part |
| `70-rustdoc` | build | rustdoc, warnings are errors | yes |
| `75-mdbook` | build | both books (needs `mdbook`) | yes |
| `80-advisories` | extra | known vulnerabilities (needs `cargo-deny` and network) | no |
| `82-workflows` | extra | workflow files (needs `actionlint`) | no |
| `84-shellcheck` | extra | shell lint (needs `shellcheck`) | no |
| `86-unused-deps` | extra | unused dependencies (needs `cargo-machete` 0.9.2: 0.10 does not compile with Rust 1.97.1) | no |
| `88-secrets` | extra | secrets in the history (needs `gitleaks`; false alarms are listed in `.gitleaksignore`) | no |
| `90-hardware-targets` | extra | the hardware probe for six other targets | yes |

The modules that GitHub CI does not have follow what other Rust projects run in theirs
(2026-12-23): Bevy, tokio, mdBook and ripgrep check formatting, lints, tests, rustdoc and
`--locked` builds, and among them `cargo deny` or `cargo audit`, typos, unused dependencies and
minimal feature sets.

**Not covered:** running the tests on another system than this one, CodeQL, and publishing the book.

## Add a module

Create `scripts/ci/checks/NN-name.py`; the number sets the order. The runner finds it by itself.

```python
#!/usr/bin/env python3
# desc: One line for --list and the log
# group: fast
# mirrors: ci.yml: job / step (or: local only)
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("some-tool", "how to install it")  # skips the module when the tool is missing
ci.step("what it checks", "some-tool --check")

ci.done()
```

Use `fast` for checks without compiling, `build` for compiling, `os` for other systems, and `extra`
for checks that need network or must not decide a merge. Add the module to the table above. Do not
call a shell: modules must work on Windows. A module also runs alone:
`python scripts/ci/checks/NN-name.py`.
