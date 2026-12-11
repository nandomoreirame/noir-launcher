# Plan: Centered input closes on focus loss

> **Issue:** #2

**Goal:** Close the launcher when the window loses focus, and confirm the rest of F1 behaves as the PRD says.
**Origin:** /dev plan (2026-12-11)
**Base:** 1c71bd8
**Kind:** feature
**Status:** reviewed
**Total Tasks:** 2

## Read first
- `src/ui.rs`: window setup (layer-shell, keyboard mode, margins) and the key handler.
- `docs/PRD.md`: feature F1, requirements F1.1 to F1.5.
- `docs/plans/2026-12-11-daemon-mode.md`: close now means hide; run that plan first.

## Context
- The POC already centers the input at the top with a 280 px margin, focuses it, shows no list while empty, closes on Escape and moves the selection with Up, Down, Tab and Ctrl+j, k, n, p.
- Missing from F1: closing when the window loses focus (F1.4).
- The window uses `KeyboardMode::Exclusive`. Focus loss may not fire with exclusive mode on niri. Task 1 verifies this and picks a fallback.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Listen to the window `is-active` notification | Standard GTK signal, no extra code path | Poll the compositor |
| If it never fires with exclusive keyboard mode, switch to `KeyboardMode::OnDemand` and test again | Exclusive mode may block the signal | Add a click-outside backdrop (that is F8) |

## Out of scope
- Backdrop surface and click-outside close (plan `backdrop-blur`).
- Mouse interaction beyond GTK defaults.

## Constraints
- Commit each task with /git commit. Do not push.
- English only. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test` → `test result: ok`

## Tasks

### Task 1: The window hides when it loses focus

**Acceptance:**
- Given the window is shown When another window takes focus Then the window hides and, with `NOIR_LAUNCHER_LOG=1`, prints `hidden`
- Given the window is shown When the user types Then the window stays open

**Touches:** `src/ui.rs`
**Done when:** after `niri msg action focus-window` (or the Umbriel equivalent) on another window, stderr of a daemon started with `NOIR_LAUNCHER_LOG=1` contains `hidden`
**Refactor:** none

Note: no unit test, because the behavior is GTK glue. If `is-active` never fires, apply the decision-table fallback and record the result in a code comment.

### Task 2: Check F1.1, F1.2, F1.3 and F1.5 against the build

**Acceptance:**
- Given the window shows Then the input is focused and empty and no result list is visible
- Given the user presses Escape Then the window hides
- Given results are visible When the user presses Down or Up Then the selection moves

**Touches:** `docs/PRD.md`
**Done when:** the F1 acceptance checkboxes in `docs/PRD.md` are ticked after a manual run, and `grep -c "\[x\]" docs/PRD.md` prints a number larger than before
**Refactor:** none

Note: tick only the boxes you verified. If one fails, write the failure under "Open Questions" in the PRD and stop.

## Review

**Date:** 2026-12-11
**Range:** 1c71bd8..a546b7d
**Reviewer:** Gemini CLI (fresh session)
**Gates:** PASS
- `cargo fmt --check && cargo clippy -- -D warnings && cargo test`: 14 passed, 0 failed
- `grep -c "\[x\]" docs/PRD.md`: 6
- `check_test_tamper.py --base 94ef53d`: `OK no test weakened`

| # | Severity | Finding | Status |
|---|---|---|---|
| — | — | No findings | — |
