# Plan: Design refinement against the Paper layout

> **Issue:** #15

**Goal:** Make the built launcher match the Paper screens, with an icon on the left of every row, and replace the draft design document with one extracted from the real UI.
**Origin:** /dev plan (2026-12-11)
**Kind:** feature
**Base:** cb9ca4d03fef9ee9cca6a1ff8ecb259927676383
**Status:** reviewed
**Total Tasks:** 7

## Read first
- `docs/design/paper/results.png`, `calculator.png`, `empty.png`: the frozen reference screens.
- `docs/design/paper/noir-launcher.blocks.json` and `noir-launcher.tokens.css`: exact sizes, colors and tokens.
- `docs/design/styleguide.md` and `docs/design/icon-map.md`: the rules and the icon sources.
- `src/ui.rs`: `populate_list` builds each row as a horizontal box with a vertical text column and a badge label.
- `src/style.css`: the POC styles (3px box border, 14px radius, stacked title and subtitle, bordered badge).
- `src/search.rs`: `EntryKind` has `Calc`, `App { exec, terminal, icon }`, `Script { path, category, terminal }` and `Submenu { category }`.
- `docs/DESIGN.md`: the draft (`status: draft`) to replace.
- `docs/MVP-SCOPE.md`: the recorded cold-open and resident-presentation baseline table.

## Context
- Run this plan last. The plans `inline-calculator`, `dotfiles-scripts`, `backdrop-blur` and `category-submenus` all touch `src/ui.rs`, and the backdrop plan settles Q6.
- Target row (from the Paper blocks): height 40, padding `0 10`, gap 12, radius 8. Three lanes: icon slot 32 wide and fixed, title and subtitle on one baseline (title Inter 14/20 semibold, subtitle Inter 12/16 muted, 8 apart), and a 88 wide category slot, right-aligned, Inter 12 muted. The selected row uses `#18181B` with an amber title.
- App icons: the `.desktop` `Icon=` value, shown at 28 px inside the 32 px slot, with no tile.
- Script and calculator glyphs: Lucide, 18 px, stroke 2, inside a 32 px tile with `#121214` background, a 1px `#222226` border and a 6px radius. Glyph color `#A1A1AA`; the calculator glyph uses `#F5A623`.
- Box: 640 wide, padding 12, 2px border `#F5A623`, radius 8, background `#0B0B0C`. The POC uses 3px and 14px. The Paper design and DESIGN.md use 2px and 8px. This answers Q5.
- Input: Inter 16/24, caret `#F5A623`, placeholder `#A1A1AA` (the POC `#6B6B74` fails the 4.5:1 contrast).
- Category words in Paper: `Application`, `Script`, `Calculator`. The code prints `App`, `Calc` and the script category today.
- Calculator row: title and subtitle in JetBrains Mono (14 semibold amber, 12 muted).
- The icon theme is `Terminal-Noir`, which inherits Adwaita and hicolor, so `.desktop` icon names resolve through the GTK icon theme.
- Lucide icons in the mock: `video`, `eraser`, `calculator`, `gamepad-2`. This plan needs `package`, `globe`, `settings`, `terminal`, `calculator` and `folder`. Get the SVGs from a project that has `lucide-react` installed, for example `~/hub/projects/personal/radar-board/node_modules/lucide-react`, or with `python3 ~/.claude/skills/design/scripts/lucide_svg.py <names> --project ~/hub/projects/personal/radar-board`.
- The cold-open budget stays: icons must not add more than 10 ms to the resident presentation baseline.

## Decisions
| Decision | Why | Rejected |
|---|---|---|
| Load an icon only for the rows that are visible (at most 8, or all in a submenu) | Cold open stays cheap | Preloading every icon |
| Resolve `Icon=` with `Image::from_icon_name`, or `Image::from_file` for an absolute path; fall back to `application-x-executable` | Uses the system theme | A custom icon cache |
| Glyph by category: `Install` is `package`, `Webapps` is `globe`, `System` is `settings`, `Scripts` and any other is `terminal`, calculator is `calculator`, submenu is `folder` | One consistent set, no new header field | A per-script `# @launcher.icon` field (later, if needed) |
| Embed the SVGs at compile time and render them without a new crate (`gtk4::gdk_pixbuf` is re-exported by `gtk4`) | No new dependency | Adding a crate, or reading files at run time |
| Fixed 32 px icon slot on every row, even without an icon | The lanes stay aligned | Collapsing the slot |
| Colors in Rust and CSS come only from the styleguide tokens | No raw hex outside the palette | New colors |

## Out of scope
- A launcher app icon and a logo.
- Animations and hover states (keyboard only).
- A per-script icon header.
- Light theme.

## Constraints
- TDD on core logic (icon source classification and glyph mapping); CSS and layout verify by running the app and the screenshot check.
- Commit each task with /git commit. Do not push.
- English only. No absolute home paths in tracked files.
- Run `cargo fmt --check` and `cargo clippy -- -D warnings` before each commit.
- Respect the Craft floor: contrast of 4.5:1 for text, no shadows, no gradients, one accent.

## Verify all
`cargo fmt --check && cargo clippy -- -D warnings && cargo test && npx @google/design.md lint docs/DESIGN.md` → `test result: ok` and `"errors": 0`

## Tasks

### Task 1: Rows use the Paper anatomy

**Acceptance:**
- Given any result row Then it has an icon slot, one text line with title and subtitle on the same baseline, and a right-aligned category slot of fixed width
- Given the row kinds Then the category words are `Application`, `Script` (or the script category for `Install`, `Webapps`, `System`), `Calculator` and `Menu`
- Given the selected row Then the background is `#18181B` and the title is `#F5A623`
- Given a long subtitle Then it ellipsizes and never pushes the category slot

**Touches:** `src/ui.rs`, `src/style.css`
**Done when:** `cargo build --release` exits 0 and a screenshot of the query `co` shows the three lanes (check in Task 6)
**Refactor:** remove the vertical `text_col` box and the bordered `row-badge` class

### Task 2: Apps show their icon on the left

**Acceptance:**
- Given a `.desktop` `Icon=` that is a theme name Then the icon shows at 28 px in the left slot
- Given an `Icon=` that is an absolute path Then the file loads at 28 px
- Given a missing or unknown icon Then the fallback icon shows and the slot keeps its width
- Given `classify_icon("firefox")` Then it returns a theme name, and given `classify_icon("/usr/share/pixmaps/x.png")` Then it returns a path

**Touches:** `src/ui.rs`, `src/icons.rs (new)`, `src/main.rs`
**Done when:** `cargo test icons` prints `test result: ok`
**Refactor:** none

### Task 3: Scripts, calculator and submenus show a Lucide glyph in a tile

**Acceptance:**
- Given a script with category `Install` Then the `package` glyph shows in a 32 px tile with a 1px `#222226` border and a 6px radius
- Given the categories `Webapps`, `System`, `Scripts` and an unknown one Then the glyphs are `globe`, `settings`, `terminal` and `terminal`
- Given the calculator row Then the `calculator` glyph shows in amber
- Given a submenu row Then the `folder` glyph shows
- Given `glyph_for` Then a unit test covers every mapping

**Touches:** `src/icons.rs`, `src/ui.rs`, `assets/icons/*.svg (new)`, `assets/icons/LICENSE (new)`, `src/style.css`
**Done when:** `cargo test glyph` prints `test result: ok`
**Refactor:** none

Note: `assets/icons/LICENSE` holds the Lucide ISC notice. Replace `currentColor` in each SVG with the palette hex at load time, and render at 18 px.

### Task 4: Box, input and calculator row follow DESIGN.md

**Acceptance:**
- Given `src/style.css` Then `.launcher-box` has a 2px `#F5A623` border, an 8px radius and 12px padding, and no `3px` border or `14px` radius remains
- Given the empty input Then the placeholder reads `Search apps, scripts or type a calculation` in `#A1A1AA`
- Given the calculator row Then its title and subtitle use JetBrains Mono
- Given Q5 in `docs/PRD.md` Then it is marked resolved with the chosen values

**Touches:** `src/style.css`, `src/ui.rs`, `docs/PRD.md`
**Done when:** `grep -c '3px solid\|border-radius: 14px' src/style.css` prints `0`
**Refactor:** none

### Task 5: The cold-open budget holds

**Acceptance:**
- Given `sh scripts/bench-cold-open.sh` on the release build Then the resident presentation result is no more than 10 ms above the baseline table in `docs/MVP-SCOPE.md`
- Given the new numbers Then they are recorded in `docs/MVP-SCOPE.md` with the date
- Given a regression above the budget Then lazy icon loading or the glyph cache is fixed before the plan continues

**Touches:** `docs/MVP-SCOPE.md`
**Done when:** `sh scripts/bench-cold-open.sh` prints its median lines and the note in `docs/MVP-SCOPE.md` states the difference from the baseline
**Refactor:** none

### Task 6: The built UI matches the Paper screens

**Acceptance:**
- Given the daemon is running When the query is `co`, `2+2*10` and empty Then a screenshot of each state is compared with `docs/design/paper/results.png`, `calculator.png` and `empty.png`
- Given the comparison Then every difference larger than 2 px in size, spacing or radius, and every color difference, is fixed or listed in the report with a reason
- Given the lanes Then the icon, title and category columns line up across rows

**Touches:** `src/style.css`, `src/ui.rs`
**Done when:** the final report lists the three comparisons and `0 unresolved differences`, or each remaining difference
**Refactor:** none

Note: take the screenshots with `grim` (a region around the box) or the Umbriel screenshot action, then read them. Do not commit screenshots that show the maintainer's installed apps.

### Task 7: DESIGN.md is extracted from the built UI

**Acceptance:**
- Given `/design document` Then `docs/DESIGN.md` carries tokens read from `src/style.css` and `status: final`
- Given `/design styleguide` Then `docs/design/styleguide.md` hashes match the new `DESIGN.md` and `src/style.css`
- Given `npx @google/design.md lint docs/DESIGN.md` Then it reports 0 errors
- Given Q6 in `docs/PRD.md` Then it records the backdrop values from the `backdrop-blur` plan

**Touches:** `docs/DESIGN.md`, `docs/design/styleguide.md`, `docs/PRD.md`
**Done when:** `grep -c 'status: final' docs/DESIGN.md` prints `1`
**Refactor:** none

## Verification

- `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo test` passed: 44 tests. `npx @google/design.md lint docs/DESIGN.md` reported 0 errors. `check_test_tamper.py` printed `OK no test weakened`.
- Red evidence: `cargo test glyph` failed to compile before `glyph_for` and `Glyph` existed; `cargo test calculator_row` failed with `left: "= 22"`, `right: "22"` before the title became the result. The tests for `classify_icon` came from the first session and passed on arrival.
- Task 6 comparison used a private launcher instance with `NOIR_LAUNCHER_QUERY` and `grim`, against `docs/design/paper/`. Box heights at 1x match the Paper layout: empty 68.2 px (Paper 68), calculator 116.7 px (117), eight rows 411.4 px (411). The row inset is 13.6 px (14). The placeholder color measured 154,154,163 against `#A1A1AA`.
- Fixes made during the comparison: input height 40 px, list padding, an 8 px bottom offset that GTK adds under the list, an 18 px horizontal box padding that gives the 14 px inset, the calculator row copy (`22` and `2+2*10`), and the placeholder opacity.
- Differences left, with the reason: the Paper placeholder starts 10 px after the caret, while GTK draws it at the caret; the Paper list shows six rows and the real list shows eight, because the real catalog is larger; icons and subtitles differ because Paper used illustrative apps.
- Cold-open budget: the largest increase over the baseline was 2.6 ms (see `docs/MVP-SCOPE.md`). The first keystroke after the daemon starts pays about 79 ms for the first icon lookups.
- `NOIR_LAUNCHER_QUERY=<text>` is a development aid that starts the window with a query typed. The screenshot check needs it because no key injection tool is installed.

## Review

**Date:** 2026-12-11
**Range:** cb9ca4d03fef9ee9cca6a1ff8ecb259927676383..36d108f
**Reviewer:** Antigravity independent review
**Gates:** PASS, `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` (49 passed), `cargo test icons` (3 passed), `cargo test glyph` (1 passed), `cargo build --release`, `npx @google/design.md lint docs/DESIGN.md` (0 errors), `check_test_tamper.py` (OK), live screenshots (`empty`, `2+2*10`, `co`) verified

| # | Severity | Finding | Status |
|---|---|---|---|
| - | - | None | - |
