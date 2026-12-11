# Plan: Inline calculator edge cases and copy errors

> **Issue:** #8

**Goal:** Prove the calculator meets F3 on every edge case and report a failed copy on stderr.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** c66b0691cbad400f0aac9d4a1db6b34cb40fffee
**Status:** reviewed
**Total Tasks:** 2

## Read first
- `src/calc.rs`: `evaluate()` and a hand-written tokenizer and parser; two tests exist.
- `src/exec.rs`: `execute_item` copies a `Calc` result with `copy_to_clipboard` (`wl-copy -n`) and ignores every error.
- `src/search.rs`: `rank_items` puts the calculator row first when `calc::evaluate` returns a value.
- `docs/PRD.md`: feature F3 (F3.1 to F3.3), edge cases EC-003 and the clipboard integration.

## Context
- `evaluate` supports `+ - * / % ^`, parentheses and decimals. A bare number such as `2048` returns `None` unless the input starts with `=`.
- Division by zero and any non-finite value must return `None`. No test covers this yet.
- The only tests today are `evaluates_basic_arithmetic_and_precedence` and `rejects_non_math_and_single_numbers`.
- PRD integration rule: if the copy fails, close the window anyway and report on stderr. Today the error is dropped.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Add tests first, change `evaluate` only where a test fails | The code may already be right | Rewrite the parser |
| Return `io::Result<()>` from the copy and print one stderr line on `Err` | Meets the PRD failure mode with the least code | A GUI error dialog |
| Keep `wl-copy` as the clipboard tool | Already in use and available on Wayland | The GTK clipboard API (needs the window focus) |

## Out of scope
- Unit and currency conversion.
- Functions such as `sqrt` or constants such as `pi`.
- A calculator history.

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only in code, comments, tests and commits. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test` → `test result: ok`

## Tasks

### Task 1: Every F3 edge case is covered by a test

**Acceptance:**
- Given `2+2*10` When evaluated Then the result is `22`
- Given `10/0` or `0/0` When evaluated Then the result is `None` and nothing panics
- Given `2+`, `*3`, `(1+2` or `1+2)` When evaluated Then the result is `None`
- Given `(1+2)*3` When evaluated Then the result is `9`
- Given `-5+2` When evaluated Then the result is `-3`
- Given `2^10` and `7%3` When evaluated Then the results are `1024` and `1`
- Given `1/3` When evaluated Then the result is a finite decimal string without trailing noise
- Given `=2048` When evaluated Then the result is `2048`

**Touches:** `src/calc.rs`
**Done when:** `cargo test calc` prints `test result: ok`
**Refactor:** none

### Task 2: A failed copy is reported on stderr

**Acceptance:**
- Given `wl-copy` is missing or exits non-zero When the user presses Enter on a calculator row Then the window still hides and stderr holds one line starting with `noir-launcher: could not copy`
- Given `wl-copy` works When the user presses Enter on `2+2*10` Then `wl-paste` prints `22`

**Touches:** `src/exec.rs`
**Done when:** `cargo test exec` prints `test result: ok` for a test of the pure function `copy_error_message(&io::Error) -> String`, and the manual check `wl-paste` prints `22` after Enter on `2+2*10`
**Refactor:** make `copy_to_clipboard` return `io::Result<()>`, and keep the printing in `execute_item`

## Refinements

- [ ] Add a `## Verification` section recording the Red/Green test output when implementing plans.

## Review

**Date:** 2026-12-11
**Range:** c66b0691cbad400f0aac9d4a1db6b34cb40fffee..1c59a21
**Reviewer:** Antigravity independent review
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `cargo test calc` (6 passed), `cargo test exec` (1 passed), `check_test_tamper.py` (OK no test weakened)

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | Low | `docs/plans/2026-12-11-inline-calculator.md`: missing `## Verification` section with Red output for Task 2 | refinement |
