# Plan: Resident daemon mode

> **Issue:** #1

**Goal:** Keep one noir-launcher process alive and toggle its window each time the shortcut runs the binary.
**Origin:** /dev plan (2026-12-11)
**Base:** 94ef53d
**Kind:** feature
**Status:** reviewed
**Total Tasks:** 3

## Read first
- `src/ui.rs`: `run()` builds the window inside `connect_activate`; `window.close()` is called on Escape and after launching an item.
- `src/main.rs`: entry point; `start_time` feeds the bench print.
- `docs/PRD.md`: feature F6 (F6.1, F6.2), invariant INV4.
- `docs/MVP-SCOPE.md`: M1 result and the daemon decision.
- `AGENTS.md`: project rules (English only, fmt, clippy, tests).

## Context
- Cold open of the release build is 261 ms median (`hyperfine`, 20 runs). About 65 ms is GTK init, 4 ms is the catalog, 60 ms is the layer-shell present. H1 is refuted.
- The maintainer accepts one always-running process. Vicinae opens in 3.8 ms only because it is resident.
- The shortcut `Mod+D` in `~/.dotfiles/configs/umbriel/base.toml` runs `target/release/noir-launcher` on each press. With a resident daemon, each press starts a second process that must forward the activation and exit.
- `Application` uses id `dev.nandomoreira.noir-launcher` with default flags, so GTK already makes the first process primary and forwards later runs to it by D-Bus.
- `NOIR_LAUNCHER_BENCH=1` currently prints `ready in N ms` and then calls `window.close()` so `hyperfine` can loop. Once close means hide, bench mode must call `app.quit()` instead.
- Risk: a second process may pay GTK init before it forwards. Task 1 measures this.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Use `gio::Application` single-instance activation | No custom IPC to build or secure | Own socket or D-Bus service |
| Hide the window instead of destroying it | Skips GTK init and window build on later opens | Rebuild the window on each activation |
| Re-index apps and scripts in an idle callback after hiding | New installs appear without slowing the open | Index once at startup only |
| Log events with `NOIR_LAUNCHER_LOG=1` (`shown`, `hidden`) | Lets a script check behavior without screenshots | Parse compositor state |

## Out of scope
- Backdrop and blur (F8).
- Focus-loss closing (plan `centered-input`).
- Autostart of the daemon at login.
- A `--quit` flag; stop the daemon with `kill` for now.

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only in code, comments, docs and commits. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.
- Do not change the Terminal Noir colors or `src/style.css`.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && sh scripts/daemon-smoke.sh` → `test result: ok` and `daemon-smoke: PASS`

## Tasks

### Task 1: A second invocation toggles the resident window

**Acceptance:**
- Given no instance is running When the binary starts Then the window is shown and the process stays alive
- Given the window is shown When the binary runs again Then the window is hidden and the second process exits
- Given the window is hidden When the binary runs again Then the window is shown with an empty input
- Given the second invocation Then its wall time is measured and recorded in `docs/MVP-SCOPE.md` under M1

**Touches:** `src/ui.rs`, `src/visibility.rs (new)`, `src/main.rs`, `scripts/daemon-smoke.sh (new)`, `docs/MVP-SCOPE.md`
**Done when:** `cargo test visibility` prints `test result: ok` and `sh scripts/daemon-smoke.sh` prints `daemon-smoke: PASS`
**Refactor:** none

Steps:
1. Write a failing test for `Visibility::toggled()` (`Shown` becomes `Hidden`, `Hidden` becomes `Shown`) in `src/visibility.rs`. Then implement it.
2. In `connect_activate`, build the window once. On later activations, call `toggled()` and show or hide it. Reset the input and results on show.
3. With `NOIR_LAUNCHER_LOG=1`, print `shown` or `hidden` to stderr on each change.
4. Write `scripts/daemon-smoke.sh`: start the binary in the background with the log variable and capture stderr; run it twice more; expect `shown`, `hidden`, `shown`; kill the daemon; print `daemon-smoke: PASS` or `FAIL`.
5. Time the second invocation with `hyperfine --runs 20` against a running daemon. If the median is above 50 ms, replace the shortcut command with `gdbus call --session --dest dev.nandomoreira.noir-launcher --object-path /dev/nandomoreira/noir_launcher --method org.freedesktop.Application.Activate '{}'` and time that. Record both numbers and the chosen command in `docs/MVP-SCOPE.md`.

### Task 2: Closing the window keeps the process alive

**Acceptance:**
- Given the window is shown When the user presses Escape Then the window hides and the process keeps running
- Given the user launched an item When the item starts Then the window hides, the input is empty and no submenu is active
- Given `NOIR_LAUNCHER_BENCH=1` When the window is ready Then the app quits so `hyperfine` can loop

**Touches:** `src/ui.rs`
**Done when:** `sh scripts/daemon-smoke.sh` prints `daemon-smoke: PASS` and `NOIR_LAUNCHER_BENCH=1 ./target/release/noir-launcher` exits with code 0
**Refactor:** collapse the repeated "hide and reset" code into one function

Steps:
1. Replace each `window.close()` with a `hide_and_reset` function: clear the input, clear the result list, leave any submenu, hide the window.
2. Handle `close_request` by hiding instead of destroying.
3. Make bench mode call `app.quit()`.
4. Extend the smoke script: after Escape-equivalent hide, the daemon PID is still alive.

### Task 3: The index refreshes after the window hides

**Acceptance:**
- Given the window just hid When an idle moment arrives Then the catalog is rebuilt
- Given a new `.desktop` file appears while the daemon runs When the window is shown next Then the new app is searchable

**Touches:** `src/ui.rs`
**Done when:** `cargo test` prints `test result: ok` and the manual check in the note passes
**Refactor:** none

Note: the manual check is to create a test `.desktop` file in `~/.local/share/applications`, toggle twice, and find it by name. Remove the file afterward. Log `reindexed N entries` in log mode so the check can be read from stderr.

## Review

**Date:** 2026-12-11
**Range:** 94ef53d..1c71bd8
**Reviewer:** Gemini CLI (fresh session)
**Gates:** PASS
- `cargo fmt --check && cargo clippy -- -D warnings && cargo test`: 14 passed, 0 failed
- `sh scripts/daemon-smoke.sh`: `daemon-smoke: PASS`
- `NOIR_LAUNCHER_BENCH=1 ./target/release/noir-launcher`: exit 0 (`noir-launcher ready in 143ms`)
- `check_test_tamper.py --base 94ef53d`: `OK no test weakened`

| # | Severity | Finding | Status |
|---|---|---|---|
| — | — | No findings | — |
