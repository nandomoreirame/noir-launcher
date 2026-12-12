# Plan: Delete selected `--dmenu` items with `Del` via `--on-delete`

> **Issue:** #20

**Goal:** Add `--on-delete CMD` to `noir-launcher --dmenu` so pressing `Del` executes the command for the selected item and removes it from the open list, and wire `clip-pick` to delete `cliphist` entries.
**Origin:** /dev implement
**Status:** in progress
**Out of scope:** Deleting files or Obsidian notes; multi-select deletion; committing in `~/.dotfiles`.
**Total Tasks:** 3

### Task 1: Parse `--on-delete CMD` in `src/cli.rs` and pass to `ui::run_dmenu`

**Done when:** `cargo test cli` prints `test result: ok`

### Task 2: Execute `--on-delete` on `Delete` in `src/ui.rs` and update the open list

**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release && sh scripts/daemon-smoke.sh` prints `test result: ok` and `daemon-smoke: PASS`

### Task 3: Add `--delete` to `clip-pick`, document `--on-delete` in `README.md`, and install

**Done when:** `bash -n ~/.dotfiles/bin/utils/clip-pick` exits 0, `grep -n 'on-delete' README.md` matches, and `sh scripts/install.sh` exits 0
