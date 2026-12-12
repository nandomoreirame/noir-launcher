# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.0] - 2026-12-11

### Added

- Add embedded emoji picker (`:` prefix in search and `--emoji` CLI / `noir-launcher-toggle --emoji` flag) with fuzzy matching, usage-based tie-breaking, and clipboard copy.
- Add inline script mode (`# @launcher.output true`) with debounced background execution, a wrapped multiline output block, and a `Copy result` action row that copies the full output to the clipboard.
- Add `--script NAME` CLI and `noir-launcher-toggle` flag to open directly in a named inline output script prompt.
- Add installed web app detection from `.desktop` entries (`X-Webappbar-Id`, `WebApp` category, and Chromium `--app=`/`--app-id=` flags) so web apps appear in the `Webapps` submenu.
- Add desktop screenshots under `screenshots/` and update `README.md` with `--emoji`, `--script`, and inline output documentation.

### Changed

- Poll inline script worker results only while a run is active, eliminating idle wakeups in the resident daemon.
- Exclude out-of-scope Unicode skin tone modifier variants from the embedded emoji catalog.

### Fixed

- Place the input cursor after `:` and exit any active submenu or inline script mode when opening with `--emoji`.
- Upload Linux release binaries in CI even when the GitHub release already exists.

---

## [0.1.0] - 2026-12-11

### Added

- Add GTK4 and `gtk4-layer-shell` Wayland launcher with XDG `.desktop` app search, inline arithmetic calculator, and `# @launcher.*` script catalog.
- Add resident daemon mode with D-Bus activation, `--background` startup flag, `--help` and `--version` CLI flags, and catalog refresh after hiding.
- Add centered layer-shell input that dismisses on Escape or focus loss, plus category submenus (`Apps`, `Scripts`, `Install`, `Webapps`, `System`) with full scrollable browsing.
- Add configurable `NOIR_LAUNCHER_SCRIPT_DIRS` support and malformed `# @launcher.*` header resilience.
- Add Terminal Noir styling, app icons, embedded Lucide glyphs for scripts, calculator, and menus, and finalized `DESIGN.md` tokens.
- Add persistent TSV launch counters (`usage.tsv`) to break fuzzy score ties by usage frequency.
- Add `scripts/install.sh` and portable `noir-launcher-toggle` script for `$HOME/.local/bin` installation.
- Add MIT license, `SECURITY.md`, Arch Linux CI workflow, Linux release binary workflow, Dependabot config, and `README.md` documentation.

### Changed

- Index `.desktop` `GenericName` and `Keywords` fields in XDG directory precedence order and strip desktop field codes on launch.
- Update `gtk4-layer-shell` dependency from `0.4` to `0.5`.

### Fixed

- Report `wl-copy` clipboard failures on stderr without blocking window dismissal.
- Isolate desktop service activation in benchmark and smoke test scripts.

### Security

- Canonicalize configured script roots and validate indexed and launched script paths before execution.

---
