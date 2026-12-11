# AGENTS.md

Instructions for AI coding agents working on noir-launcher.

## Project

Minimal Wayland launcher in Rust (GTK4 and `gtk4-layer-shell`) for niri. It launches `.desktop` apps, evaluates math and runs dotfiles scripts annotated with `# @launcher.*` headers. Read `docs/BRIEF.md`, `docs/MVP-SCOPE.md` and `docs/PRODUCT.md` before changing scope.

## Language

This repository is public on GitHub. **Every implementation document is written in English:** code, identifiers, comments, commit messages, README, docs, specs, plans, ADRs, issues and pull requests. Never add pt-BR text anywhere in the repository, including test fixtures and UI strings. Translate any pt-BR text you find. Chat with the maintainer may be in pt-BR; nothing from chat is copied into files untranslated.

## Public repository hygiene

- No absolute home paths (`/home/<user>/...`); use `~` or `$HOME`.
- No secrets, tokens, personal data or client names in tracked files or history.
- No em dashes or en dashes for asides in prose; use commas, periods or parentheses.

## Rules

- Logic needs a failing unit test first (`cargo test`); text, CSS and config changes need none.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before claiming completion.
- Cold open time is the product. Measure with `hyperfine` before and after any change on the startup path.
- Respect the MVP boundary: no clipboard history, file search, emoji picker, plugin API or extensions (see `docs/MVP-SCOPE.md`).
- Theme: Terminal Noir (Noir variant). Do not invent colors; take them from the Terminal Noir palette.
- Validate script paths and never execute anything outside the configured scripts directory.
- Do not run git commit or push unless the maintainer asks.

## Layout

- `src/desktop.rs`: `.desktop` parsing
- `src/scripts.rs`: `# @launcher.*` header parsing
- `src/search.rs`: matching and ranking
- `src/calc.rs`: math evaluation
- `src/exec.rs`: process launching
- `src/ui.rs`, `src/style.css`: GTK window and styling
