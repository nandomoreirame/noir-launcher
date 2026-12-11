---
sources:
  design_md: 57149b4ed309d6262b0fc3b863b18b4f471cd16798a516429e534b05c47a8f76
  css: 70f0054fad0cb03fa5196b08ae1730fb5e461d9a9e75603778a5c2dcb4764f11
  components: none (GTK app, no component library; widgets are styled by src/style.css)
generated: 2026-12-11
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
| Box | `.launcher-box` | 640px wide, background, 2px primary border, radius 8, padding 12 |
| Input | `entry.search-input` | Transparent, 16px, caret primary |
| Row | `row.result-row` | Height 40, padding 8 10, radius 8; selected uses secondary |
| Icon tile | new | 32px slot, shrink-0; app icons 28px image, script icons 18px glyph on a card tile |
| Category | `.row-badge` | Right slot 88px wide, right-aligned, muted 12px |

## Patterns

List row: [icon slot 32] [title + inline muted subtitle, flex 1] [category slot 88]. Rows form three lanes; every row has all three slots.

## Icons

App icons come from the system icon theme (Terminal-Noir inherits Adwaita and hicolor). Script icons are Lucide, 18px, stroke 2, muted, from `lucide_svg.py`.

## Rules

No raw hex outside this list. No new radius. No second accent. No shadows or gradients. The scrim (#0B0B0C at 50%) is the only alpha over the page.
