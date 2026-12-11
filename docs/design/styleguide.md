---
sources:
  design_md: dfae84bafa096cc8520eca51cc041d087e66ae92b09c923e574f51f9a235241b
  css: d67094f6e1c75639b6072eddfb14d9bced0e2775eaf4c61d27551cc77fff9d8b
  components: none (GTK app, no component library; widgets are styled by src/style.css)
generated: 2026-12-11 (refreshed after the design refinement)
---

# noir-launcher styleguide

Terminal Noir 0.4.0, Noir (dark) variant only. Source of truth for hex values: `terminalnoir/palette/palette.json`.

## Tokens

| Token | Hex | Role |
|---|---|---|
| `--color-background` | #0B0B0C | Launcher box |
| `--color-card` | #121214 | Badges, icon tiles |
| `--color-secondary` | #18181B | Selected row |
| `--color-border` | #222226 | Hairlines |
| `--color-foreground` | #F4F4F5 | Titles, input text |
| `--color-muted-foreground` | #A1A1AA | Subtitles, category, hints |
| `--color-faint` | #6B6B74 | Placeholder |
| `--color-primary` | #F5A623 | Box border, selected title, caret |
| `--color-success` | #34D399 | Reserved |

## Type

Inter for interface text; JetBrains Mono for calculator results. Input 16/400, row title 14/600, subtitle 12/400, category 12/400.

## Space and shape

Scale 4, 8, 12, 16, 24. Radius: 4 reserved, 6 tiles and badges, 8 rows and the box. Box border 2px primary; all other edges are 1px `--color-border`.

## Components (GTK widgets)

| Name | CSS class | Notes |
|---|---|---|
| Box | `.launcher-box` | 640px wide, background, 2px primary border, radius 8, padding 12px vertical and 18px horizontal (GTK adds a 6px shift, so 18px gives the 14px inset of the Paper design) |
| Input | `entry.search-input` | Transparent, 40px high, 10px horizontal padding, 16px, caret primary, placeholder `muted-foreground` at full opacity |
| Row | `row.result-row` | Height 40, padding 0 10, radius 8, rows 2px apart; selected uses secondary |
| Icon slot | `CenterBox` in `populate_list` | 32px, fixed; app icons 28px with no tile |
| Glyph tile | `.glyph-tile` | 32px, `surface` background, 1px border, radius 6, 18px Lucide glyph |
| Calculator row | `.calc-row` | Title and subtitle in JetBrains Mono |
| Category | `.row-category` | Right slot 88px wide, right-aligned, muted 12px |

## Patterns

List row: [icon slot 32] [title + inline muted subtitle, flex 1] [category slot 88]. Rows form three lanes; every row has all three slots.

## Icons

App icons come from the system icon theme (Terminal-Noir inherits Adwaita and hicolor). Script, calculator and menu glyphs are Lucide, 18px, stroke 2, embedded from `assets/icons/` (ISC license in `assets/icons/LICENSE`).

## Rules

No raw hex outside this list. No new radius. No second accent. No shadows or gradients. The scrim (#0B0B0C at 50%) is the only alpha over the page.
