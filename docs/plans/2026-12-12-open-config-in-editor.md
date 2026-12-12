# Plan: Open launcher config in default editor

> **Issue:** #22

**Goal:** Add a built-in Settings entry (`settings` / `config`) to the launcher that creates `~/.config/noir-launcher/config.json` with defaults if missing and opens it in the user's default editor.
**Origin:** /dev implement
**Status:** reviewed
**Out of scope:** Graphical settings UI, CLI `--config` flag, automatic live reload without daemon restart.
**Total Tasks:** 2

## Refinements

- [ ] Report a failed spawn in `open_config_in_editor` (`src/exec.rs`): when `setsid` fails the launcher hides with no message; print `noir-launcher: could not open <path>: <error>` to stderr
- [ ] Skip the terminal wrapper for GUI editors: `$VISUAL` such as `code --wait` or `kate` currently opens inside the configured terminal; consider running `$VISUAL` directly and keeping the terminal only for `$EDITOR`
- [ ] `ensure_config_file` treats a dangling symlink as existing (`create_new` returns `AlreadyExists`), so the editor opens a missing target; check `symlink_metadata` and report it
- [ ] Add the Settings entry to `## [Unreleased]` in `CHANGELOG.md`

### Task 1: Ensure default config file and resolve editor command

**Done when:** `cargo test config::` and `cargo test exec::` pass with unit tests covering `ensure_config_file` (creates missing file with valid JSON, preserves existing file) and `resolve_editor_command` (`VISUAL` > `EDITOR` in configured terminal > `xdg-open`).

### Task 2: Wire Settings entry into search, icons, exec, UI and README

**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release` pass, and typing `settings` or `config` matches the built-in Settings item.

## Review

**Date:** 2026-12-12
**Range:** ff88207..a7924cc (base inferred from the commit that created the plan)
**Reviewer:** Claude Code, session noir-launcher (did not implement this plan)
**Gates:** PASS
- cargo fmt --check: PASS
- cargo clippy -- -D warnings: PASS
- cargo test: PASS (115 ok; `config::` 19 ok, `exec::` 6 ok)
- cargo build --release: PASS
- check_test_tamper: PASS (no test weakened)
- Not run: opening the editor in a live Wayland session (needs a display)

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | Low | `src/exec.rs` `open_config_in_editor`: a failed `setsid` spawn hides the launcher with no message | refinement |
| 2 | Low | `src/exec.rs` `resolve_editor_command`: GUI `$VISUAL` runs inside the terminal wrapper | refinement |
| 3 | Low | `src/config.rs` `ensure_config_file`: dangling symlink counts as existing | refinement |
| 4 | Low | `CHANGELOG.md` has no Unreleased entry for Settings | refinement |

Goal check: the Settings entry exists, matches `settings` and `config` (test), creates a parseable default file that equals `Config::default()` and keeps an existing file (test), and resolves `VISUAL`, then `EDITOR`, then `xdg-open` (test). The editor path uses `$1`, so the config path is never interpolated into the shell string.
