# Plan: Open launcher config in default editor

> **Issue:** #22

**Goal:** Add a built-in Settings entry (`settings` / `config`) to the launcher that creates `~/.config/noir-launcher/config.json` with defaults if missing and opens it in the user's default editor.
**Origin:** /dev implement
**Status:** in progress
**Out of scope:** Graphical settings UI, CLI `--config` flag, automatic live reload without daemon restart.
**Total Tasks:** 2

### Task 1: Ensure default config file and resolve editor command

**Done when:** `cargo test config::` and `cargo test exec::` pass with unit tests covering `ensure_config_file` (creates missing file with valid JSON, preserves existing file) and `resolve_editor_command` (`VISUAL` > `EDITOR` in configured terminal > `xdg-open`).

### Task 2: Wire Settings entry into search, icons, exec, UI and README

**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release` pass, and typing `settings` or `config` matches the built-in Settings item.
