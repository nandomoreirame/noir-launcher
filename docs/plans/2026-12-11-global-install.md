# Plan: Global install and default launcher keybinds

> **Issue:** #17

**Goal:** Install noir-launcher in `~/.local/bin`, start it hidden at login, and bind Super+D and Ctrl+Space to it in place of Vicinae.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 01499cdf1d49a508676ec508423de0bae56f2a50
**Status:** reviewed
**Total Tasks:** 6

## Read first
- `scripts/toggle.sh`: asks the running process to toggle over D-Bus with `gdbus`, and starts `target/release/noir-launcher` when none runs. It resolves the binary relative to the repository.
- `src/main.rs` and `src/ui.rs` (`run`, `connect_activate`): every activation toggles the window, and the first activation shows it. There is no flag to start hidden.
- `scripts/daemon-smoke.sh` and `scripts/test-session.conf`: the smoke test starts a daemon on a private D-Bus session and reads `NOIR_LAUNCHER_LOG=1` output.
- `~/.dotfiles/configs/umbriel/base.toml`: the `Ctrl+Space` and `Mod+D` binds near the Noctalia section, and the `autostart` list near the top.
- `~/.dotfiles/configs/umbriel/private.toml`: its `autostart` array replaces the base one, so it is the list in effect.
- `~/.claude/skills/dev/references/guards/cli.md`: rules for flags, `--help`, exit codes and shell scripts.

## Context
- The binary is built at `target/release/noir-launcher`. Nothing is installed globally. `~/.local/bin` is the first entry of `PATH` and holds no `noir-launcher` yet.
- Today `Mod+D` runs `sh $HOME/hub/projects/devtools/noir-launcher/scripts/toggle.sh` (a dev binding) and `Ctrl+Space` runs `vicinae toggle`.
- Vicinae also serves binds that noir-launcher does not cover: clipboard history (`Mod+Alt+V`, `Ctrl+Mod+V`), emoji search (`Mod+Ctrl+E`) and file search (`Mod+Ctrl+F`). Vicinae stays installed and running for them.
- `Mod+Space` and `Mod+Shift+Space` belong to the Daybar plugin. Do not touch them.
- The resident process must exist before the first key press for that press to be instant. Starting it at login needs a mode that does not show the window. The `toggle.sh` fallback shows the window, so it cannot serve as the autostart command.
- Resident presentation was recorded in `docs/MVP-SCOPE.md`: about 25 ms for the first frame over D-Bus, and 8.8 ms for the `gdbus` call against 46.6 ms for the binary. Keep `gdbus` for the key press.
- The dotfiles repository has its own uncommitted changes. Edit its files, show the diff, and do not commit there.
- Config in `~/.dotfiles` is a symlink to `~/hub/projects/dotfiles`.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Install under `$PREFIX/bin`, default `PREFIX=$HOME/.local` | No root, and already on `PATH` | `/usr/local/bin` (needs `pkexec`), `cargo install` |
| Install two files: `noir-launcher` and `noir-launcher-toggle` (a copy of `toggle.sh`) | The key press stays on the 8.8 ms `gdbus` path | One binary that handles toggling (46.6 ms) |
| Add a `--background` flag that starts the resident process hidden | Needed for autostart; a remote `--background` run exits without toggling | An environment variable (autostart may not accept `env` prefixes) |
| Add `--help` and `--version` at the same time | The flag parser is new, and the CLI guard asks for both | No help text |
| Replace only `Mod+D` and `Ctrl+Space` | What the maintainer asked for; Vicinae keeps its other binds | Removing Vicinae |
| Keep the `Ctrl+Space` Vicinae line as a commented rollback | One-line revert | Deleting the line |

## Out of scope
- Packaging for AUR or Flatpak.
- System-wide install for other users.
- Replacing Vicinae clipboard, emoji or file search.
- Changing the Daybar binds.

## Constraints
- TDD on core logic: failing test first, then code, then refactor. Record the failing output in the task result.
- Commit each task with /git commit in this repository only. Do not push. Do not commit in the dotfiles repository.
- English only in code, comments, docs and commits. No absolute home paths in tracked files of this repository.
- Shell scripts and the new flags follow the CLI guard: `set -eu`, `--help`, exit code 2 for bad usage, no destructive default.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each Rust commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && sh scripts/install-test.sh && sh scripts/daemon-smoke.sh` → `test result: ok`, `install-test: PASS` and `daemon-smoke: PASS`

## Tasks

### Task 1: The binary parses `--background`, `--help` and `--version`

**Red:** `cargo test cli` fails because `parse_args` does not exist.
**Acceptance:**
- Given no arguments Then `parse_args` returns the normal mode
- Given `--background` Then it returns the background mode
- Given `--help` or `-h` Then it returns help, and `noir-launcher --help` prints the usage and exits 0
- Given `--version` Then it prints `noir-launcher 0.1.0` (the crate version) and exits 0
- Given an unknown flag Then the program prints one usage line to stderr and exits 2

**Touches:** `src/cli.rs (new)`, `src/main.rs`
**Done when:** `cargo test cli` prints `test result: ok`
**Refactor:** none

### Task 2: `--background` starts the resident process hidden

**Red:** extend `scripts/daemon-smoke.sh` with a background case that fails before the code exists.
**Acceptance:**
- Given no instance runs When `noir-launcher --background` starts Then the process stays alive and the window never shows (no `shown` line in log mode)
- Given the resident process was started hidden When `noir-launcher-toggle` or the `gdbus` call runs Then the window shows
- Given an instance already runs When a second `noir-launcher --background` starts Then it exits 0 at once and does not toggle the window

**Touches:** `src/ui.rs`, `src/main.rs`, `scripts/daemon-smoke.sh`
**Done when:** `sh scripts/daemon-smoke.sh` prints `daemon-smoke: PASS`
**Refactor:** none

### Task 3: An installer puts both files in `$PREFIX/bin`

**Red:** `sh scripts/install-test.sh` fails because `scripts/install.sh` does not exist.
**Acceptance:**
- Given `sh scripts/install.sh --prefix "$tmp" --skip-build` When it runs Then `$tmp/bin/noir-launcher` and `$tmp/bin/noir-launcher-toggle` exist and are executable
- Given the installer runs twice Then the second run succeeds and changes nothing
- Given `--uninstall` Then both files are removed, and a second `--uninstall` succeeds
- Given no `--prefix` Then the prefix is `$HOME/.local`
- Given `--help` Then the usage prints and the exit code is 0; given an unknown flag the exit code is 2
- Given the installed `noir-launcher-toggle` and no running daemon When it runs Then it starts the `noir-launcher` that sits next to it (checked with a stub binary in the test)

**Touches:** `scripts/install.sh (new)`, `scripts/install-test.sh (new)`, `scripts/toggle.sh`
**Done when:** `sh scripts/install-test.sh` prints `install-test: PASS`
**Refactor:** none

Note: `toggle.sh` looks for the binary in this order: next to the script, then `target/release/noir-launcher` in the repository, then `PATH`. A normal run of the installer without `--skip-build` runs `cargo build --release --locked` first.

### Task 4: Install it and document the install

**Acceptance:**
- Given `sh scripts/install.sh` When it runs Then `command -v noir-launcher noir-launcher-toggle` prints both paths under `~/.local/bin`
- Given `noir-launcher-toggle` run twice Then the window shows and hides, and `pgrep -c -x noir-launcher` prints `1`
- Given `README.md` Then its Install section lists the installer, `--uninstall`, the autostart command and the shortcut line with `noir-launcher-toggle`
- Given `docs/PRD.md` Then the out-of-scope line about autostart in F6 now says autostart uses `--background`

**Touches:** `README.md`, `docs/PRD.md`
**Done when:** `command -v noir-launcher-toggle` prints a path and `grep -c 'noir-launcher-toggle' README.md` prints `1` or more
**Refactor:** none

### Task 5: Super+D and Ctrl+Space open noir-launcher, and the daemon starts at login

**Acceptance:**
- Given `~/.dotfiles/configs/umbriel/base.toml` Then `"Mod+D"` and `"Ctrl+Space"` run `$HOME/.local/bin/noir-launcher-toggle`, and the comment above them says noir-launcher is the launcher and Vicinae keeps clipboard, emoji and file search
- Given the old Vicinae line Then it stays as a comment (`# "Ctrl+Space" = { action = "spawn vicinae toggle", ... }`) for rollback
- Given `private.toml` Then its `autostart` array holds `$HOME/.local/bin/noir-launcher --background`, and so does the base array
- Given the Vicinae binds for clipboard, emoji and file search Then they are unchanged and still work
- Given the config reload Then the new binds are active (find the reload command in the Umbriel docs: `https://docs.noctalia.dev/umbriel/`)

**Touches:** `~/.dotfiles/configs/umbriel/base.toml`, `~/.dotfiles/configs/umbriel/private.toml` (dotfiles repository)
**Done when:** `grep -n 'noir-launcher-toggle\|noir-launcher --background' ~/.dotfiles/configs/umbriel/base.toml ~/.dotfiles/configs/umbriel/private.toml` prints at least four lines
**Refactor:** none

### Task 6: End-to-end check against the real session

**Acceptance:**
- Given the autostart command run by hand (`~/.local/bin/noir-launcher --background`) Then a resident process exists and no window shows
- Given a Super+D press by the maintainer Then the launcher shows instantly, and a second press hides it
- Given a Ctrl+Space press Then the same happens, and Vicinae does not open
- Given `Mod+Alt+V` Then Vicinae clipboard history still opens
- Given `sh scripts/bench-cold-open.sh` Then the resident numbers stay within the baseline noted in `docs/MVP-SCOPE.md`

**Touches:** `docs/MVP-SCOPE.md`
**Done when:** the final report lists each check with `ok` or the failure, and the bench note exists in `docs/MVP-SCOPE.md`
**Refactor:** none

Note: the key presses need the maintainer. Ask for them at the end and list what to press. Report any step the agent could not run.

## Verification

- `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` passed (49 tests). `sh scripts/install-test.sh` printed `install-test: PASS` and `sh scripts/daemon-smoke.sh` printed `daemon-smoke: PASS`. `check_test_tamper.py` printed `OK no test weakened`.
- Red evidence: `cargo test cli` failed to compile before `parse_args`, `Mode` and `UsageError` existed. `sh scripts/daemon-smoke.sh` failed with `Unknown option --background` and `FAIL (background daemon exited)` before the flag existed. `sh scripts/install-test.sh` failed with `scripts/install.sh: No such file or directory` before the installer existed.
- Design change during Task 2: a manual `register` call left a GLib warning, so `--background` now travels through the `command-line` signal (`HANDLES_COMMAND_LINE`). A hold taken at `startup` keeps the hidden primary alive. The smoke log has no warning.
- Installed with `sh scripts/install.sh`: `noir-launcher` and `noir-launcher-toggle` sit in `~/.local/bin`. Four toggles left one process. A `--background` start showed no window in a screenshot, a second `--background` run exited 0 without a toggle, and an Activate call showed and hid the window (log: `shown`, `hidden`, `shown`).
- Umbriel config: `Mod+D` and `Ctrl+Space` run `$HOME/.local/bin/noir-launcher-toggle`; the old Vicinae line stays as a comment; both `autostart` arrays end with `$HOME/.local/bin/noir-launcher --background`. Both TOML files parse, and `umbriel msg config-reload` returned 0. The Vicinae binds for clipboard, emoji and file search are unchanged, and `vicinae ping` answers.
- Benchmark: see the global install note in `docs/MVP-SCOPE.md`. The D-Bus shortcut first frame is 2.1 ms above the baseline.
- Not run by the agent: real key presses (`Super+D`, `Ctrl+Space`, `Mod+Alt+V`) and a fresh login to confirm the autostart. One early screenshot taken right after a `--background` start showed the box; three later captures did not, and the smoke test never logs `shown` for that start, so it was not reproduced.
- The edits in `~/.dotfiles/configs/umbriel/` are uncommitted in the dotfiles repository, as the plan requires.

## Review

**Date:** 2026-12-11
**Range:** 01499cdf1d49a508676ec508423de0bae56f2a50..9cf0f22
**Reviewer:** Antigravity independent review
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `cargo test cli` (5 passed), `sh scripts/install-test.sh` (PASS), `sh scripts/daemon-smoke.sh` (PASS), `check_test_tamper.py` (OK)

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | None (real key presses `Super+D`, `Ctrl+Space`, `Mod+Alt+V` and login autostart are maintainer to confirm) | - |
