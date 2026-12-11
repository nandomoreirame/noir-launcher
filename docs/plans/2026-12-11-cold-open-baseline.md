# Plan: Cold open baseline and shortcut-to-visible measurement

> **Issue:** #4

**Goal:** Make the measurement repeatable, measure the resident window, decide on the cairo renderer and record the result.
**Origin:** /dev plan (2026-12-11)
**Base:** e3f8150
**Kind:** feature
**Status:** reviewed
**Total Tasks:** 2

## Read first
- `docs/MVP-SCOPE.md`: milestone M1 and the H1 row already hold the first measurement.
- `docs/PRD.md`: hypothesis H3, non-functional performance targets.
- `src/ui.rs`: bench mode (`NOIR_LAUNCHER_BENCH=1`, `NOIR_LAUNCHER_LOG=1`).
- `docs/plans/2026-12-11-daemon-mode.md`: run that plan first.

## Context
- Measured on 2026-12-11 (release, `hyperfine` 1.20.0, 20 runs, 3 warmup): cold process 261 ms median, window ready 135 to 205 ms.
- `GSK_RENDERER=cairo` gave a 142 ms mean against about 255 ms with the default renderer. Visual output with cairo is not yet checked.
- `hyperfine` is installed in `~/.cargo/bin`. Version 2.0 needs a newer rustc, so use 1.20.0.
- The target is under 50 ms from shortcut to visible, with a 150 ms kill threshold.
- Vicinae `open` returns in 3.8 ms, but that is only the IPC call, not time to visible.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Report the shortcut-to-visible time of the resident window as the main number | The product runs as a daemon | Keep cold process time as the main number |
| Apply the cairo renderer only if the window looks identical | A faster but different look breaks Terminal Noir | Switch renderer without checking |

## Out of scope
- Replacing GTK with raw Wayland.
- Backdrop timing (plan `backdrop-blur`).

## Constraints
- Commit each task with /git commit. Do not push.
- English only. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`sh scripts/bench-cold-open.sh` → `bench-cold-open: median` followed by a number in ms

## Tasks

### Task 1: One script measures cold and resident open

**Acceptance:**
- Given a release build When `scripts/bench-cold-open.sh` runs Then it prints the cold-process median and, against a running daemon, the toggle median, each over 20 runs
- Given `GSK_RENDERER=cairo` is exported When the script runs Then it prints the cairo numbers too

**Touches:** `scripts/bench-cold-open.sh (new)`
**Done when:** `sh scripts/bench-cold-open.sh` prints `bench-cold-open: median`
**Refactor:** none

Note: the script needs `hyperfine` and a Wayland session. It exits with a clear message when either is missing. It stops the daemon it started.

### Task 2: Record results and decide on the renderer

**Acceptance:**
- Given the numbers from Task 1 Then `docs/MVP-SCOPE.md` M1 holds the cold, cairo and resident medians with the date
- Given the cairo window next to the default one Then the maintainer confirms they look identical, or the decision is "keep default"
- Given the resident median Then H3 in `docs/PRD.md` is marked confirmed or refuted

**Touches:** `docs/MVP-SCOPE.md`, `docs/PRD.md`, `src/main.rs`
**Done when:** `grep -c "H3" docs/MVP-SCOPE.md` prints at least `1` and the H3 row states a result
**Refactor:** none

Note: if cairo is accepted, set `GSK_RENDERER` in `main()` before GTK starts only when the variable is not already set. Do not apply it before the maintainer confirms the look.

## Review

**Date:** 2026-12-11
**Range:** e3f8150..3f316d7
**Reviewer:** Gemini CLI (fresh session)
**Gates:** PASS
- `sh scripts/bench-cold-open.sh`: PASS (cold 193.8 ms, binary first frame 66.5 ms, D-Bus shortcut first frame 27.4 ms; a first run timed out on `first-presented` before passing on re-run)
- `grep -c "H3" docs/MVP-SCOPE.md`: 1 (H3 confirmed at 32.1 ms)
- `check_test_tamper.py --base 94ef53d`: `OK no test weakened`

| # | Severity | Finding | Status |
|---|---|---|---|
| — | — | No findings | — |
