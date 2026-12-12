# Plan: Settings and theme through a JSON config file

> **Issue:** #21

**Goal:** Read `~/.config/noir-launcher/config.json` at startup so the user can change window settings and the Terminal Noir theme without editing source.
**Origin:** /dev plan (2026-12-12)
**Kind:** feature
**Status:** reviewed
**Base:** 34d6cab4af8bf5e3f28828782a31b1927b73c23b
**Total Tasks:** 4

## Read first
- `AGENTS.md`: language, hygiene and test rules for this public repo.
- `src/style.css`: every color, font and radius that the theme must control.
- `src/ui.rs`: `layer_window` (width, top margin), `load_css`, `MAX_VISIBLE_RESULTS`, `build_window`.
- `src/scripts.rs`: `configured_script_dirs` and the `NOIR_LAUNCHER_SCRIPT_DIRS` override.
- `src/exec.rs`: the `TERMINAL` lookup near line 108.
- `src/usage.rs`: `state_file`, the XDG path pattern to copy (ignores a non-absolute `XDG_CONFIG_HOME`-style value and falls back to `$HOME`).
- `src/icons.rs`: `GLYPH_ACCENT` and `GLYPH_MUTED`, hardcoded glyph colors that must follow the theme.
- `scripts/bench-cold-open.sh`: the benchmark that prints per-mode timings (needs `hyperfine` and a Wayland session).
- `docs/MVP-SCOPE.md`: line 90 already allows "a small config file"; do not widen scope beyond it.
- `docs/DESIGN.md`: the Terminal Noir palette and its tokens.

## Context
- The launcher has no config file today. Width (640), top margin (280), max visible results (8), the terminal (`TERMINAL` env, default `ghostty`) and all colors are hardcoded or env-only.
- Cold open time is the product. The config read must stay in the sub-millisecond range and must not add work to the daemon's show path.
- The CSS is one static file embedded with `include_str!("style.css")` and loaded once in `load_css`.
- `Cargo.toml` has only `gtk4` and `gtk4-layer-shell`. Reading JSON needs `serde` and `serde_json`. Rule 11 applies: audit them.
- The repo is public. Every document, comment and string is English.
- A running daemon builds its window once. Config changes apply after the daemon restarts.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Path `$XDG_CONFIG_HOME/noir-launcher/config.json`, fallback `~/.config/noir-launcher/config.json` | Same XDG pattern as `usage.rs` | A path flag; a project-local file |
| Missing file means defaults, silently | The launcher must work with zero setup | Create a default file on first run |
| Invalid JSON or an invalid value falls back to the default and prints one warning line to stderr | A typo must never block the launcher | Hard failure at startup |
| Unknown keys are ignored | Forward compatible | `deny_unknown_fields` |
| Precedence: env var, then config, then default | Existing env vars keep working | Config overrides env |
| Theme is a CSS template: `style.css` holds `{{token}}` placeholders and Rust substitutes validated values | One source of truth, no second stylesheet | GTK `@define-color` (deprecated); a full user CSS file |
| Colors accept only `#RRGGBB` or `#RRGGBBAA`; font families accept only letters, digits, spaces, `-` and `_` | A value must never inject CSS | Free-form CSS strings |
| `serde` (feature `derive` not needed) + `serde_json`, parse into `serde_json::Value` and read each key leniently | A wrong type in one key must not discard the whole file | Derive-based typed structs (one bad field fails everything) |
| Config is loaded once and stored in a `std::sync::OnceLock<Config>` read through `config::get()` | `execute_item`, `validated_script_path` and `spawn_command` run on threads and take no config today | Threading a `&Config` through every signature |
| `--dmenu` uses the same config for theme, width and top margin | One look for every window; the dmenu path calls `layer_window` and `load_css` itself | A separate dmenu theme |
| `max_results` limits ranking only (`rank_items`, `submenu_entries`); the scroller's `max_content_height(360)` stays | Smaller scope; values above 8 scroll | Resizing the scroller |
| `script_dirs` is `Option<Vec<PathBuf>>`: absent keeps the four defaults, an empty array is invalid and keeps them, entries must be strings starting with `/` or `~/` | Matches today's defaults and avoids an empty index | Empty array meaning no scripts |
| `terminal` must be one word without whitespace or shell metacharacters (`[A-Za-z0-9._/-]+`); empty `TERMINAL` env counts as unset | It becomes an argv0 in `setsid` | Free-form command line |

## Out of scope
- Live reload and a `--reload` flag; restart the daemon instead.
- Font sizes, spacing and layout beyond the keys below.
- Keybinding settings.
- A light theme or theme presets.
- Writing the config from the UI.

## Constraints
- TDD on core logic: failing test first, then code, then refactor.
- Commit each task with /git commit. Do not push.
- English only in code, docs, comments and commit messages. No absolute home paths. No dashes for asides.
- The plan authorizes one commit per task via /git commit despite the AGENTS.md default; push stays forbidden.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before claiming completion.
- Measure cold open with `hyperfine` before and after (`sh scripts/bench-cold-open.sh`).
- Run `cargo audit` after adding dependencies.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && cargo build --release && sh scripts/daemon-smoke.sh` → `test result: ok` and `daemon-smoke: PASS` (the smoke script needs a Wayland session; without one, say so and skip it)

## Tasks

### Task 1: Load a typed config with safe defaults

**Acceptance:**
- Given no config file When the config loads Then every field equals today's hardcoded value (`script_dirs` stays `None`, so the four default directories apply).
- Given a file with `{"window":{"width":720}}` When it loads Then width is 720 and all other fields keep defaults.
- Given malformed JSON When it loads Then it returns the defaults plus one warning string.
- Given `"width": -5`, `"max_results": 0`, `"width": "big"`, `"width": 720.5` or `"width": 5000` When it loads Then that field keeps its default and a warning names the key; other valid fields still apply.
- Given `"script_dirs": []`, a non-array, or an entry that is not a string or not absolute/`~/` When it loads Then `script_dirs` keeps its default and a warning names the key.
- Given `"terminal": ""` or `"terminal": "ghostty -e"` When it loads Then it keeps the default and a warning names the key.
- Given a relative `XDG_CONFIG_HOME` When the path resolves Then it is ignored and `$HOME/.config` is used.
- Given `XDG_CONFIG_HOME` unset When the path resolves Then it is `~/.config/noir-launcher/config.json`.
**Touches:** `Cargo.toml`, `Cargo.lock`, `src/config.rs (new)`, `src/main.rs`
**Done when:** `cargo test config::` prints `test result: ok` with at least 8 tests passed (`cargo test config:: 2>&1 | grep -E 'test result: ok. [8-9]|test result: ok. [1-9][0-9]'`), and `cargo audit` exits 0 (`cargo-audit` is installed; it needs network for the advisory database)
**Refactor:** none

Schema (all keys optional):

```json
{
  "window": { "width": 640, "top_margin": 280, "max_results": 8 },
  "terminal": "ghostty",
  "script_dirs": ["~/.dotfiles/bin/utils"],
  "theme": {
    "colors": {
      "background": "#0B0B0C", "accent": "#F5A623", "surface": "#121214",
      "selected": "#18181B", "border": "#222226",
      "foreground": "#F4F4F5", "muted": "#A1A1AA"
    },
    "fonts": { "sans": "Inter", "mono": "JetBrains Mono" },
    "radius": 8
  }
}
```

Ranges: `width` 320 to 1600, `top_margin` 0 to 2000, `max_results` 1 to 20, `radius` 0 to 24. Expand a leading `~` in `script_dirs`. Split two pure functions so tests need no GTK or disk: `config_path(xdg_config_home: Option<&Path>, home: Option<&Path>) -> Option<PathBuf>` and `parse_config(json: &str, home: Option<&Path>) -> (Config, Vec<String>)`; a thin `load()` reads the file and prints each warning as `noir-launcher: config: <message>` on stderr. `config::get()` returns the `OnceLock` value and is the only place that calls `load()`. Dead code: add `#![allow(dead_code)]` on the module in this task and remove it in Task 2. Add `serde_json = "1"` only; `serde` is not needed when reading `Value`.

### Task 2: Apply window and behavior settings

**Acceptance:**
- Given `window.width` set When the window builds Then `layer_window` receives that width instead of 640.
- Given `window.top_margin` set When the window builds Then the top margin uses it instead of 280.
- Given `window.max_results` set When results rank Then `rank_items` and `submenu_entries` return at most that many items (dmenu keeps its own 50 cap; the scroller height stays).
- Given `--dmenu` When its window builds Then it uses the config width and top margin like the main window.
- Given `terminal` set and `TERMINAL` unset When a terminal script launches Then the config value is the terminal; given `TERMINAL` set Then the env var wins.
- Given `script_dirs` set and `NOIR_LAUNCHER_SCRIPT_DIRS` unset When scripts index Then the config list replaces the defaults; given the env var set Then it wins.
**Touches:** `src/ui.rs`, `src/exec.rs`, `src/scripts.rs`, `src/config.rs`
**Done when:** `cargo test` prints `test result: ok` and `cargo clippy -- -D warnings` exits 0; width, margin and dmenu wiring are covered by the Verify all smoke run, not by unit tests
**Refactor:** replace the `MAX_VISIBLE_RESULTS` constant and the literal `640` and `280` with config reads; extract the terminal and script-dir precedence into pure helper functions that the tests call.

Call `config::get()` first in `ui::run` and `ui::run_dmenu`, and read it wherever a value is needed. Update both `layer_window(app, 640)` call sites (main window and dmenu) and the `load_css()` call in `layer_window`; keep a single `load_css()` call per process. Pure helpers: `resolve_terminal(env: Option<&str>, config: Option<&str>) -> String` and `resolve_script_dirs(env: Option<&OsStr>, config: Option<&[PathBuf]>, defaults: Vec<PathBuf>) -> Vec<PathBuf>`; an env var set to an empty string counts as unset for `TERMINAL` and keeps today's behavior (set, empty) for `NOIR_LAUNCHER_SCRIPT_DIRS`. Do not re-read the file per keystroke or per show.

### Task 3: Apply the theme from the config

**Acceptance:**
- Given no theme config When the CSS renders Then the output is byte-identical to the current `style.css` with today's values.
- Given `theme.colors.accent` is `#00FF88` When the CSS renders Then every former `#F5A623` is `#00FF88`.
- Given a color like `red; } window { display: none` or `#12` When it validates Then it is rejected, the default applies and a warning prints.
- Given a font family containing `;` or `{`, empty, or longer than 64 chars When it validates Then it is rejected and the default applies; the CSS keeps the `sans-serif` and `monospace` fallbacks after the family.
- Given `theme.colors.accent` or `muted` set When glyphs render Then `GLYPH_ACCENT` and `GLYPH_MUTED` follow the config (replace the constants in `src/icons.rs` with values from `config::get()`).
- Given any rendered CSS When scanned Then it contains no leftover `{{` (a test fails otherwise).
- Given `theme.radius` set When the CSS renders Then `.launcher-box`, `list.results-list row.result-row` and `.inline-output-scroll` use the value, and `.submenu-badge` and `.glyph-tile` use the value minus 2 (floor 0). Document this mapping in the README.
**Touches:** `src/style.css`, `src/config.rs`, `src/ui.rs`, `src/icons.rs`
**Done when:** `cargo test theme` prints `test result: ok` with at least 5 tests passed
**Refactor:** none

Replace each hardcoded color, font family and radius in `src/style.css` with a placeholder. Token map: `#0B0B0C` `{{background}}`, `#F5A623` `{{accent}}`, `#121214` `{{surface}}` (glyph tile, inline output box), `#18181B` `{{selected}}` (selected row, badge background), `#222226` `{{border}}`, `#F4F4F5` `{{foreground}}`, `#A1A1AA` `{{muted}}`; fonts `Inter` `{{font_sans}}` and `JetBrains Mono` `{{font_mono}}`; radii `{{radius}}` and `{{radius_small}}`. Capture the original CSS as the golden string before editing the file. Add a pure `render_css(template, &Theme) -> String` in `src/config.rs` and call it from `load_css`. One test compares `render_css(include_str!("style.css"), &Theme::default())` with a golden string of the original CSS captured before the edit.

### Task 4: Document the config and prove cold open did not regress

**Acceptance:**
- Given the README When a user reads the Configuration section Then it lists the path, every key with default and range, the env-over-config precedence and the restart note.
- Given the README Security section When read Then it states the config is local, read-only, validated, and that `script_dirs` widens what the launcher may execute.
- Given `docs/DESIGN.md` When read Then it says the palette tokens are the defaults and users may override them in `config.json`.
- Given a before and after `scripts/bench-cold-open.sh` run (3 runs each, median) When compared Then cold open and daemon toggle medians are within 5% or 5 ms of the baseline, whichever is larger.
**Touches:** `README.md`, `docs/DESIGN.md`, `examples/config.json (new)`, `CHANGELOG.md`
**Done when:** `grep -n 'config.json' README.md` matches, `python3 -c "import json; json.load(open('examples/config.json'))"` exits 0, and the recorded after-numbers meet the 5% rule against the baseline
## Baseline

Captured 2026-12-12 before Task 1 (`sh scripts/bench-cold-open.sh`, Wayland `wayland-0`, release build):

- median default cold process: 300.6 ms
- median default binary resident command: 114.9 ms
- median default binary resident first frame: 126.7 ms
- median default D-Bus shortcut resident command: 33.2 ms
- median default D-Bus shortcut resident first frame: 40.2 ms

## Review

**Date:** 2026-12-12
**Range:** 34d6cab4af8bf5e3f28828782a31b1927b73c23b..386ff74
**Reviewer:** Antigravity CLI (independent session)
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (112 passed), `cargo build --release`, `cargo audit` (0 vulnerabilities), `check_test_tamper` (OK), `daemon-smoke.sh` (PASS), `bench-cold-open.sh` (96.4 ms cold / 31.7 ms binary cmd / 46.1 ms binary frame / 7.8 ms D-Bus cmd / 33.3 ms D-Bus frame, all faster than baseline)

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | No findings | - |
