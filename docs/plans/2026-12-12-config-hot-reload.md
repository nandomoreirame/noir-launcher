# Plan: Reload config.json and theme without restarting the daemon

> **Issue:** #23

**Goal:** Saving `config.json` applies the theme, window width, top margin, `max_results` and script directories in the running daemon, with no restart.
**Origin:** /dev implement
**Status:** in progress
**Out of scope:** Reloading `--dmenu` windows (short-lived processes), a `--reload` CLI flag, reloading the `terminal` env precedence beyond what `config::get()` already reads.
**Total Tasks:** 2

### Task 1: Make `config::get()` replaceable and add `config::reload()`

**Done when:** `cargo test config::` passes, including a test that a swapped config is returned by the slot and an invalid file reloads to defaults with warnings.

### Task 2: Watch the config file in the daemon and apply changes

**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release && sh scripts/daemon-smoke.sh` pass, and editing `config.json` changes the running daemon's CSS provider, width, top margin and catalog.
