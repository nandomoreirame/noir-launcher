# Plan: Usage-frequency ranking

> **Issue:** #14

**Goal:** Break ties between equal matches using how often each app or script was launched.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 84cf284c097b5eed67bd5638e3d9e235fa3881d1
**Status:** reviewed
**Total Tasks:** 3

## Read first
- `src/search.rs`: `rank_items(query, items, limit)` sorts by score, then by title; `SearchItem` and `EntryKind`.
- `src/ui.rs`: `activate_selected` calls `execute_item`, then hides the window; the catalog is built once and rebuilt after the window hides.
- `src/exec.rs`: `execute_item` returns whether the window should close.
- `docs/PRD.md`: feature F7 (F7.1 and F7.2), data model `Usage counts`.

## Context
- F7 is P2 and sits in the backlog until after the 14-day trial. This plan can run earlier; it must not slow the cold open.
- `SearchItem` has no id field. A key can be derived from the kind: `app:<exec>` for an app and `script:<path>` for a script. A calculator row and a submenu row have no key and are never counted.
- The PRD data model: a local file under the XDG state directory, read at startup and written on launch. Default path: `$XDG_STATE_HOME/noir-launcher/usage.tsv`, falling back to `$HOME/.local/state/noir-launcher/usage.tsv`.
- The file holds launched commands and script paths, which are personal. It stays local and out of git. Test fixtures use made-up keys.
- Ties matter only between items with the same fuzzy score. Ranking by score stays first.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Tab-separated file `key<TAB>count`, one line per key | Trivial to read, edit and diff | JSON, SQLite |
| Write the whole file on each launch, through a temp file and a rename | The file stays small and a crash never leaves it half-written | Append-only log |
| A write error prints one stderr line and never blocks the launch | Ranking is a convenience | Failing the launch |
| Pass `&UsageStore` into `rank_items` | Pure and testable | A global |
| No time decay | The PRD lists it as out of scope | Exponential decay |

## Out of scope
- Time decay and sync between machines.
- Boosting results with an empty query.
- Showing the count in the UI.

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only. No absolute home paths in tracked files; fixtures use temp directories.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test` → `test result: ok`

## Tasks

### Task 1: A usage store counts launches and round-trips through text

**Acceptance:**
- Given an empty store When `record("app:ghostty")` runs twice Then `count("app:ghostty")` is `2`
- Given a store with two keys When serialized and parsed Then both counts survive
- Given a line without a tab, a non-numeric count or an empty key When parsed Then that line is skipped and the others load
- Given a `Calc` or `Submenu` item Then `usage_key` returns `None`

**Touches:** `src/usage.rs (new)`, `src/main.rs`
**Done when:** `cargo test usage` prints `test result: ok`
**Refactor:** none

### Task 2: Counts persist between runs

**Acceptance:**
- Given `XDG_STATE_HOME=/s` When `state_file` runs Then it returns `/s/noir-launcher/usage.tsv`
- Given `XDG_STATE_HOME` unset and `HOME=/h` Then it returns `/h/.local/state/noir-launcher/usage.tsv`
- Given the user launches an app or script Then its count rises by one and the file is rewritten through a temp file and a rename
- Given the directory is not writable Then one stderr line starting with `noir-launcher: could not save usage` appears and the app still starts
- Given the file is missing at startup Then the store starts empty

**Touches:** `src/usage.rs`, `src/ui.rs`
**Done when:** `cargo test usage` prints `test result: ok`
**Refactor:** none

### Task 3: Ties rank by launch count

**Acceptance:**
- Given two apps with the same fuzzy score for a query When one has a higher count Then it ranks first
- Given two items with different scores When the lower-scored item has a higher count Then the higher score still ranks first
- Given equal scores and equal counts Then the order falls back to the title, as today
- Given the cold-open benchmark Then the result is within the noise of the recorded baseline

**Touches:** `src/search.rs`, `src/ui.rs`
**Done when:** `cargo test rank` prints `test result: ok`, and `sh scripts/bench-cold-open.sh` prints its median lines
**Refactor:** remove the second tuple field comparison duplicated between the score tie-break and the title tie-break

## Verification

- All 40 tests passed. Formatting and Clippy passed.
- An isolated Umbriel session confirmed that app and script counts survive restart. A saved count broke an equal-score tie after restart. A blocked state path emitted one warning and the app still started.
- With 200 synthetic counts, the cold-open script measured 173.0 ms before and 170.4 ms after. The resident D-Bus first frame measured 25.2 ms before and 25.7 ms after.
- A paired Hyperfine run measured cold-process medians of 184.6 ms before and 177.2 ms after. Each release binary ran 20 times in the same session. The spread was about 21 ms.

## Review

**Date:** 2026-12-11
**Range:** 84cf284c097b5eed67bd5638e3d9e235fa3881d1..f5c4cce
**Reviewer:** Antigravity independent review
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `cargo test usage` (11 passed), `cargo test rank` (2 passed), `check_test_tamper.py` (OK)

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | None | - |
