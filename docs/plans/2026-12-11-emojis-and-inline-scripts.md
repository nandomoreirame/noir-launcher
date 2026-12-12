# Plan: Embedded emoji picker and inline script output

> **Issue:** #18

**Goal:** Add an embedded `:` / `--emoji` emoji picker and `# @launcher.output true` inline script mode (validated with a dotfiles Google Translate script), with Enter copying the chosen result to the clipboard.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** 68af294
**Status:** reviewed
**Total Tasks:** 6

## Read first
- `src/cli.rs`: `Mode`, `USAGE`, `parse_args`.
- `src/main.rs`: dispatches `Mode` to `ui::run`.
- `src/ui.rs`: `connect_command_line`, `refresh_list`, `activate_selected`, `populate_list`, `active_submenu`, `NOIR_LAUNCHER_QUERY`.
- `src/search.rs`: `EntryKind`, `SearchItem`, `rank_items`.
- `src/exec.rs`: `Execution`, `execute_item`, `copy_to_clipboard`, `copy_error_message`.
- `src/scripts.rs`: `ScriptEntry`, `parse_script_metadata`, `validated_script_path`.
- `src/usage.rs`: `usage_key` and `UsageStore`.
- `src/icons.rs`: `glyph_for` and `Glyph`.
- `src/style.css`: `.row-icon`, `.glyph-tile`, and row layout styles.
- `scripts/toggle.sh`: D-Bus activation and binary fallback.
- `scripts/daemon-smoke.sh`: private D-Bus Wayland smoke test.
- `scripts/bench-cold-open.sh`: cold-open and resident presentation benchmark.
- `docs/MVP-SCOPE.md`: cold-open and resident presentation baselines.

## Context
- Currently, emojis and Google Translate are handled via Vicinae. The maintainer wants both in noir-launcher without adding an HTTP/TLS stack or async runtime (`tokio`, `reqwest`) to `Cargo.toml`.
- `curl`, `python3`, and `wl-copy` are installed on the system; `trans` (`translate-shell`) is not installed.
- For emojis: Option A was chosen (embedded dataset in the binary, `:` prefix in search, and `--emoji` CLI flag to open directly in emoji mode for a dedicated compositor keybind).
- For inline scripts: Option A was chosen (pressing Enter on a script with `# @launcher.output true` opens an inline prompt mode with the script title in the badge; typing runs the script with the query as its argument and lists stdout lines as copyable rows; pressing Enter on a row copies it with `wl-copy -n`).
- Cold-open speed is critical: the emoji table must not be merged into the main app/script catalog at startup, and inline script execution must run off the GTK main thread with debouncing.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Embed emojis in `assets/emojis.tsv` via `include_str!` and search them only when query starts with `:` | Zero disk I/O at startup and zero noise in normal app search | Merging ~1,800 emojis into `build_catalog`, or reading a file at runtime |
| Add `--emoji` flag to `noir-launcher` and `scripts/toggle.sh` | Allows binding a dedicated shortcut (e.g. `Mod+Ctrl+E`) that opens directly in `:` mode | A separate binary |
| Add `# @launcher.output true` header to `src/scripts.rs` | Keeps existing launch-and-close scripts unchanged while enabling inline output scripts | A hardcoded script list or plugin API |
| Run inline scripts in a worker thread with ~300 ms debounce and `validated_script_path` | Keeps the GTK UI responsive and preserves INV1 path validation | Blocking the UI thread or adding `reqwest`/`tokio` |
| Implement Google Translate as `~/.dotfiles/bin/utils/translate` using `curl` | Zero network dependencies in Rust | Built-in HTTP client in `noir-launcher` |

## Out of scope
- Skin tone modifiers or custom emoji packs.
- Adding `reqwest`, `tokio`, or any new crate to `Cargo.toml`.
- Changing the maintainer's Umbriel keybinds automatically (the maintainer binds `--emoji` when ready).

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with `/git commit` in this repository only. Do not push. Do not commit in `~/.dotfiles`.
- English only in code, comments, tests, docs, and commits. No `/home/<user>/` paths in tracked files.
- Run `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` before each commit.
- Cold open and resident first-frame times must stay within 10 ms of the baseline in `docs/MVP-SCOPE.md`.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && sh scripts/daemon-smoke.sh` → `test result: ok` and `daemon-smoke: PASS`

## Tasks

### Task 1: `--emoji` flag opens the launcher in `:` mode

**Acceptance:**
- Given `--emoji` passed to `cli::parse_args` When parsed Then it returns `Ok(Mode::Emoji)` and `--emoji` appears in `cli::USAGE`; precedence is `help > version > background > emoji > normal`
- Given a resident or newly started launcher When invoked with `--emoji` Then the window shows (or stays open if already visible) with `":"` in the input and `entry.set_position(-1)` after `entry.grab_focus()` so the cursor is at the end (`NOIR_LAUNCHER_QUERY` takes precedence if set)
- Given `scripts/toggle.sh --emoji` When invoked Then it runs the installed or local `noir-launcher --emoji` binary so `HANDLES_COMMAND_LINE` forwards `--emoji` to the resident instance (bare `scripts/toggle.sh` keeps the fast `gdbus Activate` path)

**Touches:** `src/cli.rs`, `src/main.rs`, `src/ui.rs`, `scripts/toggle.sh`
**Done when:** `cargo test cli` prints `test result: ok` and `sh scripts/daemon-smoke.sh` prints `daemon-smoke: PASS`
**Refactor:** keep `connect_command_line` argument inspection in one helper function

### Task 2: Embedded emoji catalog, `:` search, clipboard copy, and usage tracking

**Acceptance:**
- Given `assets/emojis.tsv` (`glyph<TAB>name<TAB>space-separated keywords`, generated from Unicode emoji data) When `search_emojis(":fire", 8, &usage)` runs Then matching emojis are returned with `EntryKind::Emoji { glyph }`, `title = name`, `subtitle = keywords`
- Given a query starting with `:` When `rank_items` runs Then it searches only the emoji catalog: bare `":"` returns top `limit` emojis sorted by `usage.count("emoji:<glyph>")` descending then catalog order; non-empty `":<term>"` ranks by `fuzzy_score` with `usage.count` tie-breaker
- Given a normal query without leading `:` (such as `"fire"`) When `rank_items` runs Then no `EntryKind::Emoji` items appear
- Given `execute_item` on `EntryKind::Emoji { glyph }` When invoked Then it copies `glyph` via `wl-copy -n` (printing an error to stderr on failure, keeping `copy_error_message` intact for existing calc tests) and returns `Execution::Launched` so `usage_key` (`"emoji:<glyph>"`) is recorded in `usage.tsv`
- Exhaustive `match` arms in `src/ui.rs` and `src/icons.rs` (`glyph_for` returns `None` for `EntryKind::Emoji`) are updated so the crate compiles and tests pass

**Touches:** `assets/emojis.tsv (new)`, `src/emojis.rs (new)`, `src/main.rs`, `src/search.rs`, `src/exec.rs`, `src/usage.rs`, `src/icons.rs`, `src/ui.rs`
**Done when:** `cargo test emojis` and `cargo test usage` print `test result: ok`
**Refactor:** share `copy_to_clipboard` between `EntryKind::Calc` and `EntryKind::Emoji`

### Task 3: Emoji row rendering in the launcher UI

**Acceptance:**
- Given an `EntryKind::Emoji { glyph }` row When `populate_list` renders it Then the 32 px left `.row-icon` slot displays a centered `gtk4::Label` (`.emoji-glyph`, 20 px, no `.glyph-tile` border), the text lane shows name and keywords on one baseline, and the category lane shows `"Emoji"`
- Given `NOIR_LAUNCHER_QUERY=":smile"` When the launcher opens Then matching emoji rows appear aligned with the Paper 3-lane layout

**Touches:** `src/ui.rs`, `src/style.css`
**Done when:** `cargo build --release` exits 0 and a private Wayland run with `NOIR_LAUNCHER_QUERY=":smile"` shows aligned emoji rows
**Refactor:** none

### Task 4: `# @launcher.output` header and inline script runner

**Acceptance:**
- Given `# @launcher.output true` in a script header When `parse_script_metadata` runs Then `ScriptEntry.output` is `true` (propagated to `EntryKind::Script { .., output }` in `src/search.rs`, `src/ui.rs`, and test fixtures); when omitted or `false`, `output` is `false`
- Given `EntryKind::Copy { text }` When `execute_item` runs Then it copies `text` via `wl-copy -n` and returns `Execution::Dismiss`, and `usage_key` returns `None`
- Given `run_inline_script(path, query) -> Result<Vec<String>, String>` in `src/exec.rs` When `path` is inside configured roots Then it executes `Command::new(&resolved).arg(query)` and returns non-empty trimmed stdout lines (returning `Err` on non-zero exit or spawn failure); when `path` is outside roots Then it refuses to run and returns `Err`

**Touches:** `src/scripts.rs`, `src/search.rs`, `src/exec.rs`, `src/usage.rs`, `src/icons.rs`, `src/ui.rs`
**Done when:** `cargo test scripts` and `cargo test exec` print `test result: ok`
**Refactor:** none

### Task 5: Inline script prompt mode in the UI

**Acceptance:**
- Given an `EntryKind::Script { output: true, .. }` row When the user presses Enter Then the launcher stays open, shows the script title in `submenu_badge`, clears the input, and focuses the entry
- Given inline script mode is active When the user types a non-empty query Then after a ~300 ms debounce it runs `run_inline_script` in a worker thread with a generation counter (`Rc<Cell<u64>>`, incremented on keystroke, exit, and hide so stale results are discarded) and displays each returned line as `EntryKind::Copy` (`title = line`, `subtitle = script_title`, `category = "Copy"`, `Glyph::Terminal` tile); clearing the input cancels pending results and hides the list, and `Err` logs to stderr and clears the list
- Given inline script mode is active When the user presses `Down`, `Tab`, `Ctrl+J`, or `Ctrl+N` Then it does not fall back to `rank_items`
- Given inline script results are shown When the user presses Enter on a row Then it copies that line to the clipboard and hides the window
- Given inline script mode is active When the user presses Escape or Backspace on an empty input Then it exits inline script mode and clears the badge

**Touches:** `src/ui.rs`
**Done when:** `cargo fmt --check && cargo clippy -- -D warnings && cargo test` prints `test result: ok`
**Refactor:** unify submenu and inline-script exit cleanup (Escape / empty Backspace / hide) in one helper

### Task 6: Google Translate dotfiles script, docs, and cold-open check

**Acceptance:**
- Given `~/.dotfiles/bin/utils/translate` with `# @launcher.title Translate`, `# @launcher.category Webapps`, `# @launcher.output true` When run with `"en:pt hello world"` or `"hello world"` (default `auto:pt`) Then it queries `https://translate.googleapis.com/translate_a/single` via `curl -sG --max-time 5` and extracts the translated text with `python3` to stdout
- Given `sh scripts/bench-cold-open.sh` When run on the release build Then cold-open and resident first-frame times stay within 10 ms of the baseline in `docs/MVP-SCOPE.md` and are recorded there
- Given `README.md` Then `--emoji` and `# @launcher.output` are documented in English

**Touches:** `~/.dotfiles/bin/utils/translate (new, dotfiles repo)`, `docs/MVP-SCOPE.md`, `README.md`
**Done when:** `~/.dotfiles/bin/utils/translate "en:pt hello"` prints a Portuguese translation, `sh scripts/bench-cold-open.sh` prints its median lines, and `cargo test` passes
**Refactor:** none

## Refinements

- [ ] `~/.dotfiles/bin/utils/translate:27`: widen the language-pair pattern beyond 2-character codes so region tags such as `pt-BR:en` are parsed instead of falling through as plain text.

## Review

**Date:** 2026-12-11
**Range:** 68af294..8092f68
**Reviewer:** Antigravity CLI, session independent of the implementation
**Gates:** PASS
- `cargo fmt --check`, `cargo clippy -- -D warnings`: clean
- `cargo test`: 71 passed (70 before the review fixes)
- `sh scripts/daemon-smoke.sh`: `daemon-smoke: PASS`
- `check_test_tamper.py`: no test weakened
- `~/.dotfiles/bin/utils/translate "en:pt hello"`: prints `olá`

| # | Severity | Finding | Status |
|---|---|---|---|
| 1 | High | `src/ui.rs` connect_activate: `set_position(-1)` ran before `grab_focus()`, so GTK selected the `:` and the first keystroke replaced it; `--emoji` also kept an active submenu or inline script mode | fixed e81a355 |
| 2 | Medium | `assets/emojis.tsv`: 1,875 skin tone variants, listed as out of scope | fixed 12c3236 |
| 3 | Medium | `src/ui.rs`: a permanent 50 ms timer ran in the resident daemon even when idle | fixed 8092f68 |
| 4 | Low | `translate` language-pair pattern accepts only 2-letter codes | refinement |
