# Plan: Dotfiles scripts with validated paths and a first catalog

> **Issue:** #9

**Goal:** List only scripts that stay inside the configured directories, make the directories configurable and annotate at least 10 daily scripts.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 12eef5aaa88b9a2edb5d34688c25871370ae0aaa
**Status:** reviewed
**Total Tasks:** 4

## Read first
- `src/scripts.rs`: `parse_script_metadata`, `load_scripts`, `scan_dir`; two tests exist.
- `src/exec.rs`: scripts run as `setsid -f sh -c '<quoted path>'`, inside `$TERMINAL` (default `ghostty`) when `terminal` is true.
- `docs/PRD.md`: feature F4 (F4.1 to F4.4), invariant INV1, edge cases EC-004 and EC-005, open questions Q3 and Q4.
- `~/.dotfiles/bin/utils` and `~/.dotfiles/bin/sys`: the scripts to annotate.

## Context
- `load_scripts` scans three hard-coded directories: `~/.dotfiles/bin/sys`, `~/.dotfiles/bin/utils` and `~/.dotfiles/configs/launcher/scripts`, two levels deep.
- `~/.dotfiles` is a symlink to `~/hub/projects/dotfiles`. Canonicalize the roots as well as each entry, or every script is rejected.
- `scan_dir` follows symlinks through `path.is_dir()` and `fs::read_to_string`. A symlink that points outside the roots is listed and can run. That breaks INV1 and EC-005.
- Today zero files under `~/.dotfiles/bin` and `~/.dotfiles/configs/launcher` carry a `# @launcher.title` header, so the launcher lists no script.
- Header format: `# @launcher.title`, `description`, `category`, `keywords` (JSON-style list), `terminal`. The category defaults to `Scripts`. A script without a title is not listed.
- Q3 is answered by the code: the terminal is `$TERMINAL`, then `ghostty`. Q4 is answered by Task 1.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Directories come from a pure function `script_dirs(home, override)`; the env var `NOIR_LAUNCHER_SCRIPT_DIRS` (colon-separated) replaces the defaults | Testable, and enough configuration for one user | A config file |
| Validate with `fs::canonicalize` on both the root and the entry, and check `starts_with` | Handles symlinked roots and escaping symlinks | String prefix checks |
| Validate again right before running a script | The file may change after indexing | Trust the index |
| Annotation edits land in the dotfiles repo and stay uncommitted there | It is another repository | Commit them from this plan |

## Out of scope
- Passing arguments from the input.
- Script categories beyond `Apps`, `Scripts`, `Install`, `Webapps` and `System`.
- A GUI to edit headers.

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit in this repository only. Do not push. Do not commit in the dotfiles repository.
- English only in code, comments, tests and commits. Test fixtures use temp directories under `std::env::temp_dir()`, never a home path.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && grep -rl '@launcher.title' ~/.dotfiles/bin ~/.dotfiles/configs/launcher | wc -l` → `test result: ok` and a number of 10 or more

## Tasks

### Task 1: Script directories are configurable

**Acceptance:**
- Given `NOIR_LAUNCHER_SCRIPT_DIRS` is unset When `script_dirs` runs Then it returns the three default directories under `$HOME/.dotfiles`
- Given `NOIR_LAUNCHER_SCRIPT_DIRS=/a:/b` When `script_dirs` runs Then it returns `/a` and `/b` only
- Given an empty segment such as `/a::/b` Then the empty segment is ignored

**Touches:** `src/scripts.rs`
**Done when:** `cargo test script_dirs` prints `test result: ok`
**Refactor:** none

### Task 2: Scripts outside the configured directories are rejected

**Acceptance:**
- Given a script inside a configured directory When indexed Then it is listed
- Given a symlink inside a configured directory that points to a file outside every configured directory When indexed Then it is not listed
- Given a configured directory that is itself a symlink to another directory When indexed Then its scripts are listed
- Given an indexed script whose canonical path now lies outside the roots When the user presses Enter Then nothing runs and stderr holds one line starting with `noir-launcher: refused`

**Touches:** `src/scripts.rs`, `src/exec.rs`
**Done when:** `cargo test scripts` prints `test result: ok`
**Refactor:** extract `is_inside(roots, path)` and use it in both the scan and the run check

### Task 3: Malformed headers never break the index

**Acceptance:**
- Given an unknown `# @launcher.foo` field Then it is ignored and the script is still listed
- Given `# @launcher.keywords` with and without brackets Then both parse to the same list
- Given `# @launcher.terminal false`, `False` or a missing field Then `terminal` is false
- Given a header block after 40 lines Then it is ignored
- Given a file that is not valid UTF-8 Then the scan skips it without panicking

**Touches:** `src/scripts.rs`
**Done when:** `cargo test scripts` prints `test result: ok`
**Refactor:** none

### Task 4: At least 10 daily scripts carry headers

**Acceptance:**
- Given the scripts under `~/.dotfiles/bin/utils` and `~/.dotfiles/bin/sys` When the maintainer runs them by hand Then at least 10 of them have `# @launcher.title` and `# @launcher.description`
- Given each annotated script Then its category is one of `Install`, `Webapps`, `System` or `Scripts`, and `terminal` is `true` only for scripts that need a terminal
- Given the daemon is running When the maintainer types a title Then the script is listed and Enter runs it

**Touches:** `~/.dotfiles/bin/utils/*` and `~/.dotfiles/bin/sys/*` (dotfiles repository, edit only the header comment block)
**Done when:** `grep -rl '@launcher.title' ~/.dotfiles/bin ~/.dotfiles/configs/launcher | wc -l` prints 10 or more
**Refactor:** none

Note: pick scripts the maintainer launches by hand. Skip helpers that a key binding or a service calls (for example `espanso-hotplug` and the `niri-*` helpers). List the chosen scripts in the final report. Do not change any line outside the header comments.

## Implementation status

- Tasks 1 through 3 are complete. All 27 tests, formatting, and Clippy checks pass.
- In an isolated Wayland session, Enter ran the annotated Noctalia plugin linker with temporary data. The catalog omitted an escaping symlink and refused an indexed symlink retargeted outside the roots.
- Hyperfine recorded a cold-process median of 110.8 ms before and 98.4 ms after. Each binary ran 20 times against the same catalog on headless Wayland with Cairo.
- Task 4 remains open. Six eligible scripts have headers in the dotfiles worktree. The remaining candidates require arguments, elevated privileges, or serve a key binding or service.

## Review

**Date:** 2026-12-11
**Range:** 12eef5aaa88b9a2edb5d34688c25871370ae0aaa..47ec81f
**Reviewer:** Antigravity independent review
**Gates:** FAIL (Task 4), `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test script_dirs` (2 passed), `cargo test scripts` (13 passed), `check_test_tamper.py` (OK); `grep -rl '@launcher.title' ~/.dotfiles/bin ~/.dotfiles/configs/launcher | wc -l` returned `6` (expected `>= 10`)

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | High | Task 4 incomplete: only 6 of 10 required scripts in `~/.dotfiles/bin` carry `# @launcher.title` (`~/.dotfiles/configs/launcher` does not exist) | wontfix: accepted by maintainer |
