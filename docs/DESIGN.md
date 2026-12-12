---
version: alpha
status: final # extracted from src/style.css and src/ui.rs on 2026-12-11
name: noir-launcher
description: "A single centered input in Terminal Noir (Noir variant), with near-black surfaces, one amber accent and no decoration."
colors:
  primary: "#F5A623"
  secondary: "#18181B"
  tertiary: "#34D399"
  neutral: "#6B6B74"
  background: "#0B0B0C"
  surface: "#121214"
  border: "#222226"
  foreground: "#F4F4F5"
  muted-foreground: "#A1A1AA"
  scrim: "#0B0B0C"
  success: "#34D399"
  warning: "#FACF9E"
  destructive: "#FFB7B0"
typography:
  display:
    fontFamily: Inter
    fontSize: 16px
    fontWeight: 400
    lineHeight: 1.2
  headline-md:
    fontFamily: Inter
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.2
  body-md:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: 400
    lineHeight: 1.4
  label-sm:
    fontFamily: Inter
    fontSize: 12px
    fontWeight: 600
    lineHeight: 1
  mono:
    fontFamily: JetBrains Mono
    fontSize: 14px
    fontWeight: 600
    lineHeight: 1.4
rounded:
  sm: 4px
  md: 6px
  lg: 8px
  full: 9999px
spacing:
  xs: 4px
  sm: 8px
  row: 10px
  md: 12px
  lg: 16px
  xl: 24px
components:
  launcher-box:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.lg}"
    padding: "{spacing.md}"
  search-input:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.display}"
    padding: "{spacing.row}"
  result-row:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.headline-md}"
    rounded: "{rounded.lg}"
    padding: "{spacing.row}"
  result-row-selected:
    backgroundColor: "{colors.secondary}"
    textColor: "{colors.primary}"
    typography: "{typography.headline-md}"
    rounded: "{rounded.lg}"
    padding: "{spacing.row}"
  glyph-tile:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.muted-foreground}"
    rounded: "{rounded.md}"
    size: 32px
  calculator-row:
    backgroundColor: "{colors.secondary}"
    textColor: "{colors.primary}"
    typography: "{typography.mono}"
    rounded: "{rounded.lg}"
    padding: "{spacing.row}"
  backdrop:
    backgroundColor: "{colors.scrim}" # Paper reference
  badge:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.muted-foreground}"
    typography: "{typography.label-sm}"
    rounded: "{rounded.md}"
    padding: "{spacing.xs}"
---

# noir-launcher - Design

<!--
Format: Google Labs DESIGN.md spec (version alpha), https://github.com/google-labs-code/design.md
Palette source: Terminal Noir 0.4.0, Noir (dark) variant. Hex values come from palette.json.
Strictly visual: who the product is for and why lives in PRODUCT.md, never here.
-->

## Overview

A dark, dense and quiet overlay. One centered box holds an input and, once the user types, a short list. The interface is a tool that appears for a second and leaves, so it carries no logo, no animation of its own and no decoration. Mode is dark only (Noir). Discarded: a light Paper variant (one user, one theme) and shadows (depth comes from surface steps).

**References:** Terminal Noir theme: the palette and radius rules. Vicinae and Walker: the centered-input pattern, without their chrome.

## Colors

One neutral family stepped by luminance, plus one accent.

- **Primary (#F5A623):** the amber accent. Border of the launcher box, caret, selected row title. Used only where the eye should go.
- **Secondary (#18181B):** elevated surface; selected row background.
- **Tertiary (#34D399):** emerald status color, reserved for success feedback if any is added.
- **Neutral (#6B6B74):** faint text, reserved. The built UI does not use it: the placeholder uses `muted-foreground`, because `neutral` fails the 4.5:1 contrast on `background`.

Surfaces: `background` #0B0B0C for the box, `surface` #121214 for badges and icon tiles, `border` #222226 for hairlines. Text: `foreground` #F4F4F5, `muted-foreground` #A1A1AA.

Minimum contrast 4.5:1 for normal text and 3:1 for large text and icons. No information is conveyed by color alone: the selected row also changes its title color and background.

The hex values above are the compiled defaults. Users may override any of them in `config.json` under `theme.colors` (validated as `#RRGGBB` or `#RRGGBBAA`); the radius values below are the `theme.radius` default of 8px, with badges and glyph tiles using the radius minus 2px.

### Named Rules

- Text on the primary color always uses `#0B0B0C` (`accent.onPrimary`); amber on amber fails contrast.
- Caret and selection follow the theme: `caret-color` is primary.
- Do not invent colors; every hex above comes from the palette.

## Typography

- **Inter:** all interface text (input, titles, subtitles, badges).
- **JetBrains Mono:** the calculator row only: the result at 14px semibold and the expression at 12px.

Input 16px, result title 14px semibold, subtitle and category 12px, submenu badge 12px semibold. Running text is never long enough to need a measure rule: each row is one line.

### Named Rules

- Never use mono as a costume for prose.
- Tracking stays at normal; never tighter than -0.04em.

## Layout

One box centered horizontally, 640px wide, 280px below the top edge. Its height grows with the result list up to a cap, then scrolls. The input row is 40px high and holds an optional submenu badge and the input. The list sits under a 1px hairline with 8px above the first row.

Every row is 40px high with 10px of horizontal padding and 12px between its three lanes: a 32px icon slot, one text line (title and subtitle on the same baseline, 8px apart) and an 88px category slot aligned to the right. Rows are 2px apart.

Spacing uses the scale in the front matter (4, 8, 12, 16, 24) plus the 10px row inset. No value outside the scale. There are no breakpoints: the box is an overlay, not a page.

## Elevation & Depth

Solid surfaces establish depth. The box uses `background`, the badge uses `surface`, and the selected row uses `secondary`. The primary border marks the focused box.

For F8, Umbriel dims the output below the `noir-launcher` layer with `dim_behind = 0.5`. It can blur content within the layer footprint. The opaque box hid that blur in the trial, so the active configuration uses dimming alone. The `scrim` token describes the Paper mockup.

## Shapes

- Box and rows: 8px (`rounded.lg`).
- Badges and controls: 6px (`rounded.md`).
- Chips and key hints: 4px (`rounded.sm`).
- Never pills.

Borders are 1px hairlines in `border`; the launcher box uses a 2px primary border as intentional emphasis. App icons come from the system icon theme at 28px inside the 32px slot, with no tile. Scripts, the calculator and submenus use Lucide glyphs (ISC license) at 18px with a 2px stroke, in a 32px tile with a 1px border and a 6px radius: `package`, `globe`, `settings`, `terminal`, `calculator` and `folder`. The glyph is `muted-foreground`, and amber for the calculator.

## Components

Own GTK widgets styled with CSS. Components: `launcher-box`, `search-input`, `submenu-badge`, `result-row`, `result-row-selected`, `glyph-tile`, `calculator-row` and the 88px category label. The placeholder reads `Search apps, scripts or type a calculation`.

Every interactive component has `default`, `focus-visible` and `selected` states. Hover is absent by design (keyboard only). Screens: `empty` (input only), `results`, `no-results` (empty list) and `calculator` (mono result row). There is no loading state because indexing finishes before the first frame; if that stops being true, measure it as a cold-open regression.

Motion: none in the MVP. Anything that animates costs cold-open time. If added later it respects reduced motion.

### Motion

No tokens defined. Duration and easing are intentionally omitted until a measured need exists.

## Do's and Don'ts

- Do keep the selected row visible with both a background and a title color change.
- Do keep the caret in the primary color.
- Do highlight selected rows with `secondary` plus a primary title; do not rely on `accent` equal to `popover`.
- Don't hardcode a color that is not in the palette.
- Keep the compositor dim uniform across the output.
- Avoid shadows, gradients and extra accent hues.
- Don't add icons, logos or animation that cost cold-open time.
