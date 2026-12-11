---
version: alpha
status: draft # /design document sets final after extracting the built system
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
    fontSize: 11px
    fontWeight: 600
    lineHeight: 1
  mono:
    fontFamily: JetBrains Mono
    fontSize: 13px
    fontWeight: 400
    lineHeight: 1.5
rounded:
  sm: 4px
  md: 6px
  lg: 8px
  full: 9999px
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 24px
components:
  launcher-box:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    rounded: "{rounded.lg}"
    padding: "{spacing.md}"
  result-row:
    backgroundColor: "{colors.background}"
    textColor: "{colors.foreground}"
    typography: "{typography.headline-md}"
    rounded: "{rounded.lg}"
    padding: "{spacing.sm}"
  result-row-selected:
    backgroundColor: "{colors.secondary}"
    textColor: "{colors.primary}"
    typography: "{typography.headline-md}"
    rounded: "{rounded.lg}"
    padding: "{spacing.sm}"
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
- **Neutral (#6B6B74):** faint text; placeholder and delimiters of interactive targets.

Surfaces: `background` #0B0B0C for the box, `surface` #121214 for badges, `border` #222226 for hairlines. Text: `foreground` #F4F4F5, `muted-foreground` #A1A1AA.

Minimum contrast 4.5:1 for normal text and 3:1 for large text and icons. No information is conveyed by color alone: the selected row also changes its title color and background.

### Named Rules

- Text on the primary color always uses `#0B0B0C` (`accent.onPrimary`); amber on amber fails contrast.
- Caret and selection follow the theme: `caret-color` is primary.
- Do not invent colors; every hex above comes from the palette.

## Typography

- **Inter:** all interface text (input, titles, subtitles, badges).
- **JetBrains Mono:** calculator results and any key or identifier shown, with tabular numbers.

Input 16px, result title 14px semibold, subtitle 12px, badge 11px. Running text is never long enough to need a measure rule: each row is one line.

### Named Rules

- Never use mono as a costume for prose.
- Tracking stays at normal; never tighter than -0.04em.

## Layout

One box centered on the screen, fixed comfortable width (about 640px, to confirm on the real setup), height grows with the result list up to a cap, then scrolls. The input row holds an optional submenu badge and the input. The list sits under a 1px hairline.

Spacing uses the scale in the front matter (4, 8, 12, 16, 24). No value outside the scale. There are no breakpoints: the box is an overlay, not a page.

## Elevation & Depth

Solid surfaces establish depth. The box uses `background`, the badge uses `surface`, and the selected row uses `secondary`. The primary border marks the focused box.

For F8, Umbriel dims the output below the `noir-launcher` layer with `dim_behind = 0.5`. It can blur content within the layer footprint. The opaque box hid that blur in the trial, so the active configuration uses dimming alone. The `scrim` token describes the Paper mockup.

## Shapes

- Box and rows: 8px (`rounded.lg`).
- Badges and controls: 6px (`rounded.md`).
- Chips and key hints: 4px (`rounded.sm`).
- Never pills.

Borders are 1px hairlines in `border`; the launcher box uses a 2px primary border as intentional emphasis. No icon library in the MVP; app icons come from the icon theme.

## Components

Own GTK widgets styled with CSS. Components: `launcher-box`, `search-input`, `submenu-badge`, `result-row`, `result-row-selected`, `badge`.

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
