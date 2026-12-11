# Plan: Desktop app search covers XDG dirs, generic names and keywords

> **Issue:** #3

**Goal:** Index apps from every XDG data directory and match them by name, generic name and keywords.
**Origin:** /dev plan (2026-12-11)
**Base:** a546b7d
**Kind:** feature
**Status:** reviewed
**Total Tasks:** 2

## Read first
- `src/desktop.rs`: `parse_desktop_entry`, `clean_exec`, `load_desktop_apps`, `collect_desktop_dir` and two tests.
- `src/ui.rs`: `build_catalog()` builds a `SearchItem` for each app with `keywords: vec![]`.
- `src/search.rs`: `fuzzy_score`, `rank_items`, `SearchItem`.
- `docs/PRD.md`: feature F2, requirements F2.1 to F2.4.

## Context
- The POC reads `NoDisplay` and `Hidden` and strips field codes. Both are tested.
- Gap 1 (F2.1): directories are hard-coded and `XDG_DATA_DIRS` is ignored. Flatpak and Nix exports may be missed.
- Gap 2 (F2.2): `GenericName` and `Keywords` are not parsed, and the catalog passes empty keywords, so searching "browser" does not find a browser whose name does not contain it.
- Entries must still be de-duplicated by file name, with the first directory winning.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Put directory resolution in a pure function `application_dirs(home, data_home, data_dirs)` | Testable without touching the environment | Read env vars inside the loader |
| Put `GenericName` into the search keywords | One matching path in `search.rs` | A second score for generic names |

## Out of scope
- Desktop actions (`Actions=`).
- Localized names (`Name[pt_BR]`).

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only, including test fixtures. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test` → `test result: ok`

## Tasks

### Task 1: Apps from every XDG data directory are indexed

**Acceptance:**
- Given `XDG_DATA_DIRS=/a:/b` and `XDG_DATA_HOME` unset When `application_dirs` runs Then it returns `$HOME/.local/share/applications`, `/a/applications` and `/b/applications` in that order
- Given `XDG_DATA_DIRS` is unset Then it falls back to `/usr/local/share:/usr/share`
- Given the same file name exists in two directories Then only the first is listed

**Touches:** `src/desktop.rs`
**Done when:** `cargo test application_dirs` prints `test result: ok`
**Refactor:** none

### Task 2: Generic name and keywords are searchable

**Acceptance:**
- Given a `.desktop` file with `GenericName=Web Browser` and `Keywords=internet;www;` When parsed Then both appear in the app data
- Given the query `internet` When ranking Then that app is returned
- Given an entry without those keys Then parsing still works

**Touches:** `src/desktop.rs`, `src/ui.rs`
**Done when:** `cargo test` prints `test result: ok` and includes the new parse test
**Refactor:** remove the empty `keywords: vec![]` literal in `build_catalog`

## Review

**Date:** 2026-12-11
**Range:** a546b7d..e3f8150
**Reviewer:** Gemini CLI (fresh session)
**Gates:** PASS
- `cargo fmt --check && cargo clippy -- -D warnings && cargo test`: 14 passed, 0 failed
- `cargo test application_dirs`: 3 passed, 0 failed
- `check_test_tamper.py --base 94ef53d`: `OK no test weakened`

| # | Severity | Finding | Status |
|---|---|---|---|
| — | — | No findings | — |
