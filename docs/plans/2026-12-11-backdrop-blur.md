# Plan: Backdrop dim and blur through an Umbriel layer rule

> **Issue:** #10

**Goal:** Dim and blur the desktop behind the launcher with a compositor layer rule, and keep a plain dim as the fallback.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** a1cc60af651686ac08d0361fe556fb48adca4347
**Status:** reviewed
**Total Tasks:** 3

## Read first
- `~/.dotfiles/configs/umbriel/base.toml`: the `[[layer_rule]]` blocks near the end; the Vicinae rule is the model.
- `src/ui.rs`: the window sets `set_namespace("noir-launcher")` and uses `Layer::Overlay`.
- `src/style.css`: `.launcher-box` and the transparent `window` background.
- `docs/PRD.md`: feature F8 (F8.1 to F8.4) and open question Q6.
- `docs/DESIGN.md`: sections `Elevation & Depth` and the `backdrop` component.
- `docs/design/paper/results.png`: the target look.

## Context
- The compositor is Umbriel 1.0.0, not stock niri. It applies blur and dimming per layer surface through `[[layer_rule]]` entries. See `https://docs.noctalia.dev/umbriel/layer-rules/`.
- The Vicinae rule already in the config is:
  `[[layer_rule]]`, `match.namespace = "^vicinae$"`, `blur = true`, `blur_ignore_alpha = 0.5`, `dim_behind = 0.4`.
- GTK cannot blur what lies behind a window. Because the compositor can dim and blur behind a layer surface, no second full-screen window is needed. This replaces the PRD wording of F8 ("a full-screen layer-shell surface").
- F8.4 (click outside closes) is already met: a click outside moves focus to another window, and the focus-loss handler hides the launcher (plan `centered-input`). Task 3 verifies it.
- `blur_ignore_alpha` skips the transparent rounded corners of the box so no square blur edge shows.
- The Paper design uses a scrim of `--color-background` at 50%, so start with `dim_behind = 0.5`.
- The config is read from `~/.dotfiles/configs/umbriel/base.toml` (the dotfiles repository, not this one).

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| One `layer_rule` for namespace `^noir-launcher$`, no extra window | Smaller, faster to open, no second surface to toggle | A full-screen backdrop window with `backdrop-filter` |
| Start at `blur = true`, `blur_ignore_alpha = 0.5`, `dim_behind = 0.5` | Matches the Paper design and the Vicinae rule | Custom blur radius (the global radius is already set) |
| Fallback is `dim_behind` alone, with `blur = true` removed | The maintainer said: if blur looks wrong, use plain transparency | Dropping the dim too |
| Do not commit in the dotfiles repository | It is another repository | Committing from this plan |

## Out of scope
- A second layer-shell window.
- User-adjustable blur strength.
- Fade animations.

## Constraints
- Commit each task with /git commit in this repository only. Do not push.
- English only in docs and commits. No absolute home paths in tracked files of this repository.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` if any Rust file changes.
- Do not change the Terminal Noir colors.

## Verify all
`grep -n -A5 'noir-launcher' ~/.dotfiles/configs/umbriel/base.toml` → shows a `[[layer_rule]]` with `dim_behind`

## Tasks

### Task 1: The launcher layer is dimmed and blurred

**Acceptance:**
- Given the Umbriel config holds the rule for `^noir-launcher$` When the launcher shows Then the desktop behind it is dimmed and blurred
- Given the rounded corners of the box Then no square blur edge appears
- Given the launcher hides Then the dim and blur disappear at once

**Touches:** `~/.dotfiles/configs/umbriel/base.toml` (dotfiles repository)
**Done when:** `grep -c 'noir-launcher' ~/.dotfiles/configs/umbriel/base.toml` prints `1` or more, and a screenshot taken while the launcher is open shows the effect
**Refactor:** none

Note: find how Umbriel reloads its config (the docs page above or `umbriel --help`) and reload before testing. Take the screenshot with `grim` or the Umbriel screenshot action, and view it.

**Result:** Umbriel rendered the same background pixels with and without blur. The opaque box covers the layer area where the compositor can blur. The selected rule applies `dim_behind = 0.5` only. The capture shows dimming without a square edge, and an outside click removes the layer and its effect.

### Task 2: Measure the cost and decide on blur

**Acceptance:**
- Given `scripts/bench-cold-open.sh` When run with and without the rule Then both result sets are recorded in `docs/MVP-SCOPE.md` under F8 with the date
- Given the maintainer opens the launcher ten times with the rule on Then the maintainer confirms the opening does not feel slower, or the rule falls back to `dim_behind` alone

**Touches:** `docs/MVP-SCOPE.md`, `~/.dotfiles/configs/umbriel/base.toml`
**Done when:** `grep -c 'F8' docs/MVP-SCOPE.md` prints a number larger than before and the F8 note states the chosen mode (`blur and dim` or `dim only`)
**Refactor:** none

Note: the script measures the app side only. Blur runs in the compositor, so the maintainer's own feel is the second check. Record both.

### Task 3: Keep the documents true

**Acceptance:**
- Given F8 in `docs/PRD.md` Then F8.1 to F8.4 describe the compositor layer rule, not a second window, and F8.4 states that focus loss closes the launcher
- Given `docs/DESIGN.md` Then `Elevation & Depth` says the compositor dims and blurs, and names the chosen `dim_behind` value
- Given Q6 in the PRD Then it records the chosen blur and dim values
- Given a click outside the box Then the launcher hides (manual check)

**Touches:** `docs/PRD.md`, `docs/DESIGN.md`
**Done when:** `grep -n 'dim_behind' docs/PRD.md docs/DESIGN.md` prints at least two lines
**Refactor:** none

## Review

**Date:** 2026-12-11
**Range:** a1cc60af651686ac08d0361fe556fb48adca4347..2d0ed89
**Reviewer:** Antigravity independent review
**Gates:** PASS, `grep -n -A5 'noir-launcher' ~/.dotfiles/configs/umbriel/base.toml` (dim_behind = 0.5), `grep -c 'F8' docs/MVP-SCOPE.md` (5), `grep -n 'dim_behind' docs/PRD.md docs/DESIGN.md` (3 lines), `check_test_tamper.py` (OK)

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | None | - |
