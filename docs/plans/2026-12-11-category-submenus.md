# Plan: Category submenus show exactly what F5 promises

> **Issue:** #11

**Goal:** Make the top-level browse list show the five categories only, and make each submenu list all of its items.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** a4a3fb1d63b0aabf448f44af0d5ed8a02198eced
**Status:** reviewed
**Total Tasks:** 2

## Read first
- `src/ui.rs`: `build_catalog`, the `refresh_list` closure, the `Submenu` branch in `activate_selected`, `MAX_VISIBLE_RESULTS` (8), and the key handler for Escape, Backspace, Down and Tab.
- `src/search.rs`: `rank_items`, `filter_by_category`, and the two existing tests.
- `docs/PRD.md`: feature F5 (F5.1 to F5.3), user story US-005.

## Context
- The catalog starts with five `Submenu` entries (`Apps`, `Scripts`, `Install`, `Webapps`, `System`), then scripts, then apps.
- With an empty input, `Down`, `Tab` or `Ctrl+j` calls `refresh_list("", true)`. `rank_items` then returns the first 8 catalog items: the five categories plus three scripts or apps. F5.1 asks for the five categories only.
- Inside a submenu, `rank_items` still caps the list at 8 items. A category such as `Apps` holds many more, and the list scrolls, so the cap hides items from browsing. F5.2 asks for all of its items.
- `filter_by_category` has no test. Apps match `Apps`; a script matches its `# @launcher.category`; the comparison ignores case.
- Escape inside a submenu returns to the top level and Backspace on an empty input does the same. Both already exist.
- Script categories outside the five are not reachable as submenus. The PRD lists user-defined categories as out of scope.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| A pure function `top_level_entries(catalog)` returns the `Submenu` entries only | Testable and used by the empty-input browse | Slicing the first 5 items |
| In a submenu with an empty query, show every item and let the list scroll | The user is browsing | Raise `MAX_VISIBLE_RESULTS` for everything |
| Keep the cap of 8 for typed queries | Short result lists stay fast | Removing the cap |

## Out of scope
- User-defined categories.
- Sorting or grouping inside a submenu.
- Icons (plan `design-refinement`).

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only in code, comments, tests and commits. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test` → `test result: ok`

## Tasks

### Task 1: Browsing with an empty input lists the five categories

**Acceptance:**
- Given an empty input and no active submenu When the user presses Down Then the list shows exactly `Apps`, `Scripts`, `Install`, `Webapps` and `System`
- Given those five rows When the user selects `Install` and presses Enter Then the badge shows `Install` and the input is empty
- Given a submenu is active When the user presses Escape Then the top level returns and the badge hides
- Given a submenu is active and the input is empty When the user presses Backspace Then the top level returns

**Touches:** `src/search.rs`, `src/ui.rs`
**Done when:** `cargo test top_level_entries` prints `test result: ok`
**Refactor:** none

### Task 2: A submenu lists all of its items

**Acceptance:**
- Given the catalog holds 12 apps When the user enters `Apps` with an empty input Then all 12 appear and the list scrolls
- Given a script with `# @launcher.category Install` When the user enters `Install` Then it appears, and it does not appear in `Webapps`
- Given the category name in a different case, such as `install` Then the script still matches
- Given a submenu is active When the user types a query Then at most 8 ranked results from that category show
- Given an app When the user enters `Scripts` Then the app does not appear

**Touches:** `src/search.rs`, `src/ui.rs`
**Done when:** `cargo test filter_by_category` prints `test result: ok`
**Refactor:** remove the magic number 8 from the `rank_items` call site by naming the empty-query-in-submenu case

## Verification

- Formatting, Clippy, and all 30 tests passed.
- On headless Umbriel at 1280x720, Down showed the five categories. Enter opened Install with an empty query. Escape and empty Backspace left the submenu.
- Install, Webapps, and Scripts showed only their fixture items. In Apps, the query returned eight entries. After clearing it, Down scrolled to the twelfth entry and Enter launched it.
- Hyperfine measured cold-process medians of 295.3 ms before and 301.1 ms after, with 20 runs per release binary in one headless Umbriel session.

## Review

**Date:** 2026-12-11
**Range:** a4a3fb1d63b0aabf448f44af0d5ed8a02198eced..5b5d7a4
**Reviewer:** Antigravity independent review
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `cargo test top_level_entries` (1 passed), `cargo test filter_by_category` (1 passed), `check_test_tamper.py` (OK)

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | None | - |
