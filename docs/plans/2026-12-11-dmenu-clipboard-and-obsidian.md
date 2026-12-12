# Plan: Generic --dmenu mode for clipboard and Obsidian

> **Issue:** #19

**Goal:** Add a standalone `--dmenu` picker mode (with `--placeholder` and `--prompt`) to `noir-launcher` and replace the remaining Vicinae keybinds (clipboard history and Obsidian search and create note) with thin dotfiles scripts.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 6906b20
**Status:** reviewed
**Total Tasks:** 5

## Read first
- `src/cli.rs`: `Mode`, `USAGE`, `parse_args`.
- `src/main.rs`: dispatches `Mode` to `ui::run`.
- `src/search.rs`: `fuzzy_score`.
- `src/ui.rs`: `build_window`, `populate_list`, `move_selection`, `load_css`, key handling.
- `src/style.css`: Terminal Noir styles for the box, badge, entry and rows.
- `scripts/install.sh`: installs the binary and the toggle script.
- `scripts/daemon-smoke.sh`: private D-Bus Wayland smoke test.
- `scripts/bench-cold-open.sh`: cold-open and resident presentation benchmark.
- `docs/MVP-SCOPE.md`: scope boundary and the 10 ms baselines.
- `~/hub/projects/dotfiles/configs/umbriel/base.toml`: Umbriel keybinds and autostart (clipboard binds).
- `~/hub/projects/dotfiles/configs/umbriel/private.toml`: Umbriel private keybinds (Obsidian binds).

## Context
- App search, the emoji picker (`--emoji`) and Translate (`--script Translate`) already run in noir-launcher (release v0.2.0). Two Vicinae uses remain: clipboard history (`Mod+Alt+V` and `Ctrl+Mod+V`) and Obsidian search and create note (`Mod+Ctrl+O` and `Mod+Ctrl+N`). The Google Calendar and Beaver Habits shortcuts were removed and will not be migrated.
- `cliphist`, `wl-paste`, `wl-copy`, `fd` and `xdg-open` are installed. `wl-paste --watch cliphist store` is not in the Umbriel autostart yet.
- The Obsidian vault is at `~/hub/brain` (vault name `brain`, listed in `~/.config/obsidian/obsidian.json`).
- Clipboard and Obsidian logic stays in dotfiles scripts. The binary only gains one generic mode, so the MVP boundary holds (no clipboard database, file crawler or integrations inside noir-launcher).
- The dotfiles live in two checkouts: `~/.dotfiles` (scripts, `bin/utils`) and `~/hub/projects/dotfiles` (Umbriel configs). Edit the files; do not commit there.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Run `--dmenu` as a standalone `NON_UNIQUE` GTK app, not forwarded to the resident daemon | It must read the caller's stdin and write the pick to the caller's stdout; it returns exit 0 on pick and exit 1 on cancel; it skips the desktop, script and usage catalogs | Forwarding stdin and stdout over D-Bus |
| Support `--placeholder TEXT` and `--prompt TEXT`; Enter on a typed line with no match returns the typed text | Lets `clip-pick` and `obsidian-note search` label the prompt and search bar, and lets `obsidian-note create` ask for a title with empty stdin | A separate prompt-only flag, or keeping Vicinae for create note |
| Clipboard history through `cliphist` in `~/.dotfiles/bin/utils/clip-pick` | No clipboard persistence code in Rust; the tool is installed | A clipboard daemon inside noir-launcher |
| Obsidian through `fd` and `obsidian://` URIs in `~/.dotfiles/bin/utils/obsidian-note` | No Obsidian-specific code in Rust; works with the `brain` vault | A vault indexer inside noir-launcher |

## Out of scope
- Google Calendar and Beaver Habits integrations (shortcuts removed).
- Image previews in clipboard history (text entries only).
- New crates in `Cargo.toml`.
- Committing inside `~/.dotfiles` or `~/hub/projects/dotfiles`.

## Constraints
- TDD on core logic (`src/cli.rs`, `src/dmenu.rs`): failing test first, then code, then refactor.
- Commit each task in this repository with /git commit. Do not push. Do not commit in the dotfiles checkouts.
- English only in code, comments, tests, docs and commits. No `/home/<user>/` paths in tracked files; use `~` or `$HOME`.
- Run `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` before each commit.
- Cold open and resident first-frame times stay within 10 ms of the baseline in `docs/MVP-SCOPE.md`.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && sh scripts/daemon-smoke.sh` → `test result: ok` and `daemon-smoke: PASS`

## Tasks

### Task 1: `--dmenu`, `--placeholder` and `--prompt` parsing and pure line ranking

**Acceptance:**
- Given `--dmenu` When parsed by `cli::parse_args` Then it returns `Mode::Dmenu { placeholder: None, prompt: None }` and `--dmenu` appears in `cli::USAGE`; precedence is `help > version > background > dmenu > script > emoji > normal`
- Given `--dmenu --placeholder "Search"` or `--dmenu --placeholder=Search`, and the same for `--prompt` When parsed Then the values land in the mode; an empty or missing value is a usage error
- Given `--placeholder` or `--prompt` without `--dmenu` (and without `--help` or `--version`) When parsed Then it is a usage error
- Given text with blank or whitespace-only lines and `\r\n` endings When `dmenu::parse_lines(input: &str) -> Vec<String>` runs Then it strips trailing `\r`, skips lines where `line.trim().is_empty()`, and preserves non-blank lines in order
- Given an empty/whitespace-only query When `dmenu::rank_lines(query: &str, lines: &[String]) -> Vec<String>` runs Then it returns every line in input order; given a non-empty query it returns all fuzzy matches sorted by `fuzzy_score` descending with input order breaking ties

**Touches:** `src/cli.rs`, `src/dmenu.rs (new)`, `src/main.rs`
**Done when:** `cargo test cli` and `cargo test dmenu` print `test result: ok`
**Refactor:** share the `--flag value` and `--flag=value` parsing with the existing `--script` handling

### Task 2: Standalone `--dmenu` picker window

**Acceptance:**
- Given `printf 'a\nb\nc\n' | noir-launcher --dmenu` When the window opens Then it reads stdin, runs as a separate `NON_UNIQUE` process without loading the app, script or usage catalogs, and lists `a`, `b`, `c` using Terminal Noir styles (`populate_dmenu_list`: each `.result-row` holds one full-width `.row-title` `Label` with `xalign(0.0)`, `ellipsize(End)`, `hexpand(true)`, and no icon slot or category label)
- Given `--prompt Clipboard` Then `submenu_badge` shows `Clipboard` (when omitted, the badge stays hidden); given `--placeholder "Search clipboard"` Then the entry shows that placeholder (when omitted, placeholder is `""`)
- Given typed text When the user types Then all matching rows from `dmenu::rank_lines` are shown in the scrollable `ScrolledWindow`; `Up`, `Down`, `Tab`, `Ctrl+J`, `Ctrl+K`, `Ctrl+N` and `Ctrl+P` move the selection
- Given a selected row When the user presses Enter Then the line is printed to stdout and the process exits 0; given no rows and non-empty trimmed typed text, Enter prints the trimmed text and exits 0; given no rows and empty/whitespace-only input, Enter keeps the window open
- Given Escape, a close request or focus loss Then nothing is printed and the process exits 1
- Given `NOIR_LAUNCHER_DMENU_AUTOPICK=1` (test aid, like `NOIR_LAUNCHER_BENCH`) When `--dmenu` opens Then an idle callback activates the first row, prints it to stdout and exits 0 (or exits 1 if there are no rows)
- Given the resident daemon is running When `--dmenu` runs Then the daemon window is not toggled; `scripts/daemon-smoke.sh` verifies `printf 'alpha\nbeta\n' | NOIR_LAUNCHER_DMENU_AUTOPICK=1 ./target/release/noir-launcher --dmenu` prints `alpha` while the daemon stays hidden and alive

**Touches:** `src/ui.rs`, `src/main.rs`, `scripts/daemon-smoke.sh`
**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release && sh scripts/daemon-smoke.sh` prints `test result: ok` and `daemon-smoke: PASS`
**Refactor:** extract the window, CSS and layer-shell setup that `build_window` and the dmenu window share

### Task 3: Clipboard history with `clip-pick` and Umbriel keybinds

**Acceptance:**
- Given `~/.dotfiles/bin/utils/clip-pick` When run with `--help` Then it prints a `Usage:` line and exits 0; with an unknown flag it prints usage to stderr and exits 2
- Given clipboard entries stored by `cliphist` When `clip-pick` runs Then it resolves `noir-launcher` (`command -v noir-launcher` or `$HOME/.local/bin/noir-launcher`), exits 0 if `cliphist list` is empty, otherwise pipes `cliphist list` into `noir-launcher --dmenu --prompt Clipboard --placeholder "Search clipboard"`, decodes the chosen line with `cliphist decode` and copies it with `wl-copy`; on cancel it exits 0 without touching the clipboard
- Given `base.toml` and `private.toml` (which overrides `autostart`) Then `Mod+Alt+V` and `Ctrl+Mod+V` in `base.toml` spawn `$HOME/.dotfiles/bin/utils/clip-pick`, and `autostart` in both files runs `wl-paste --type text --watch cliphist store`

**Touches:** `~/.dotfiles/bin/utils/clip-pick (new)`, `~/hub/projects/dotfiles/configs/umbriel/base.toml`, `~/hub/projects/dotfiles/configs/umbriel/private.toml`
**Done when:** `bash -n ~/.dotfiles/bin/utils/clip-pick` exits 0, `~/.dotfiles/bin/utils/clip-pick --help` prints `Usage:`, `grep -c 'clip-pick' ~/hub/projects/dotfiles/configs/umbriel/base.toml` prints `2`, and `grep -c 'cliphist store' ~/hub/projects/dotfiles/configs/umbriel/private.toml` prints `1`
**Refactor:** none

### Task 4: Obsidian search and create note with `obsidian-note` and Umbriel keybinds

**Acceptance:**
- Given `~/.dotfiles/bin/utils/obsidian-note` When run with `--help` Then it prints a `Usage:` line and exits 0; with no or unknown subcommand it prints usage to stderr and exits 2
- Given `obsidian-note search` When run Then it resolves `noir-launcher` (`command -v noir-launcher` or `$HOME/.local/bin/noir-launcher`), lists `.md` files under `${OBSIDIAN_VAULT:-$HOME/hub/brain}` using `fd --type f --extension md --strip-cwd-prefix . "$vault"` (stripping `.md`), picks via `noir-launcher --dmenu --prompt Obsidian --placeholder "Search notes"`, URL-encodes the path with `python3` (`urllib.parse.quote`), and opens `xdg-open "obsidian://open?vault=<vault name>&file=<encoded>"`; on cancel it exits 0
- Given `obsidian-note create` When run Then it asks for a title with `noir-launcher --dmenu --prompt "New note" --placeholder "Note title"` on empty stdin, URL-encodes the title with `python3`, and opens `obsidian://new?vault=<vault name>&name=<encoded>`; an empty title does nothing
- Given `private.toml` Then `Mod+Ctrl+O` spawns `$HOME/.dotfiles/bin/utils/obsidian-note search` and `Mod+Ctrl+N` spawns `$HOME/.dotfiles/bin/utils/obsidian-note create`; the vault name is the basename of the vault path

**Touches:** `~/.dotfiles/bin/utils/obsidian-note (new)`, `~/hub/projects/dotfiles/configs/umbriel/private.toml`
**Done when:** `bash -n ~/.dotfiles/bin/utils/obsidian-note` exits 0, `~/.dotfiles/bin/utils/obsidian-note --help` prints `Usage:`, and `grep -c 'obsidian-note' ~/hub/projects/dotfiles/configs/umbriel/private.toml` prints `2`
**Refactor:** none

### Task 5: Docs, install and cold-open check

**Acceptance:**
- Given `README.md` Then `--dmenu`, `--placeholder` and `--prompt` are documented in English under `## Usage` with the stdin and stdout contract and exit codes
- Given `sh scripts/install.sh` and `sh scripts/bench-cold-open.sh` on the release build Then cold-open and resident first-frame times stay within 10 ms of the baseline in `docs/MVP-SCOPE.md` and are recorded there

**Touches:** `README.md`, `docs/MVP-SCOPE.md`
**Done when:** `sh scripts/bench-cold-open.sh` prints its median lines, and `cargo test` prints `test result: ok`
**Refactor:** none

## Refinements

- [ ] `src/ui.rs`: call `entry.grab_focus()` on `connect_show` in `run_dmenu` so the search entry is explicitly focused when the window maps.

## Review

**Date:** 2026-12-11
**Range:** 6906b20..6f5e3ce
**Reviewer:** Antigravity CLI, session independent of the implementation
**Gates:** PASS
- `cargo fmt --check`, `cargo clippy -- -D warnings`: clean
- `cargo test`: 89 passed
- `sh scripts/daemon-smoke.sh`: `daemon-smoke: PASS`
- `check_test_tamper.py`: no test weakened
- `clip-pick`, `obsidian-note`, `base.toml`, `private.toml`: syntax and keybind checks pass

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | High | `src/ui.rs` `run_dmenu`: `load_css()` was missing, leaving the `--dmenu` window unstyled | fixed 6f5e3ce |
| 2 | High | `~/hub/projects/dotfiles/configs/umbriel/private.toml`: `autostart` overrides `base.toml` and omitted `wl-paste --type text --watch cliphist store` | fixed in dotfiles |
| 3 | High | `~/.dotfiles/bin/utils/obsidian-note` & `clip-pick`: `obsidian-note search` stripped subdirectories (`--exec basename`), `create` wrote files directly instead of `obsidian://new`, and both lacked `$HOME/.local/bin` fallback | fixed in dotfiles |
| 4 | Low | `src/ui.rs` `run_dmenu`: `entry.grab_focus()` is not called on `connect_show` | refinement |
