# Plan: Delete selected `--dmenu` items with `Del` via `--on-delete`

> **Issue:** #20

**Goal:** Add `--on-delete CMD` to `noir-launcher --dmenu` so pressing `Del` executes the command for the selected item and removes it from the open list, and wire `clip-pick` to delete `cliphist` entries.
**Origin:** /dev implement
**Status:** reviewed
**Out of scope:** Deleting files or Obsidian notes; multi-select deletion; committing in `~/.dotfiles`.
**Total Tasks:** 3

## Refinements

- [ ] Harden `--on-delete`: pass the selected line via stdin instead of `$1` so clipboard content (which may hold secrets) never appears in `ps` output; keep `$1` working as a fallback for the current `clip-pick --delete` contract
- [ ] Refresh Task 3's done-when path: `bash -n ~/.dotfiles/bin/utils/clip-pick` no longer exists after the `bin/` bundling; point it at `bin/clip-pick` plus the installed copy

## Review

**Date:** 2026-12-12
**Range:** 60a6ef7..0ed8d97
**Reviewer:** Muse Code, session grassy-aphelion (did not implement this plan)
**Gates:** PASS
- cargo test cli: PASS (16 ok)
- fmt + clippy + test + release build + daemon-smoke: PASS (94 ok, smoke PASS)
- check_test_tamper: PASS (no test weakened)
- Task 3 checks: equivalent PASS on `bin/clip-pick` (syntax ok), `grep on-delete README` (documents contract), `sh scripts/install.sh` (exit 0); literal path `~/.dotfiles/bin/utils/clip-pick` gone after `bin/` bundling (Low 2)

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | Low | `ui.rs` `run_dmenu_delete` + `clip-pick --delete TEXT`: clipboard content travels via argv (`$1`), briefly visible in `ps`; the plan mandates `$1` | refinement |
| 2 | Low | Task 3 done-when references `~/.dotfiles/bin/utils/clip-pick`, moved to repo `bin/` by the later bundling commit; goal verified working on the new path | refinement |

### Task 1: Parse `--on-delete CMD` in `src/cli.rs` and pass to `ui::run_dmenu`

**Done when:** `cargo test cli` prints `test result: ok`

### Task 2: Execute `--on-delete` on `Delete` in `src/ui.rs` and update the open list

**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release && sh scripts/daemon-smoke.sh` prints `test result: ok` and `daemon-smoke: PASS`

### Task 3: Add `--delete` to `clip-pick`, document `--on-delete` in `README.md`, and install

**Done when:** `bash -n ~/.dotfiles/bin/utils/clip-pick` exits 0, `grep -n 'on-delete' README.md` matches, and `sh scripts/install.sh` exits 0
