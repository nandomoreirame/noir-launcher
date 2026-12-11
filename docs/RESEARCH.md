# noir-launcher - Research

> **Status:** approved
> **Created:** 2026-12-11
> **Related documents:** BRIEF.md, MVP-SCOPE.md

---

## Question

Which lightweight Wayland launchers exist in Rust or C, and what do they lack to replace Vicinae with direct dotfiles integration?

## Method

| Item | Value |
|------|-------|
| Search terms | `abenz1267/walker`, `wayland launcher`, `fuzzel` |
| Sources | GitHub (`gh search repos`, `gh repo view`) |
| Query date | 2026-12-11 |
| Filters | no forks, pushed within the last 18 months |

## Projects found

| Project | What it does | Stars | Last push | License | Gap |
|---------|--------------|-------|-----------|---------|-----|
| [abenz1267/walker](https://github.com/abenz1267/walker) | Multi-purpose Rust launcher used by Omarchy, with menus and plugins | 3119 | 2026-12-10 | GPL-3.0 | Daemon architecture and own configuration; large to maintain from scratch |
| [Mjoyufull/fsel](https://github.com/Mjoyufull/fsel) | Fast app launcher and fuzzy finder TUI in Rust | 498 | 2026-11-14 | BSD-2-Clause | TUI inside a terminal, not a native layer-shell window |
| [e-tho/iwmenu](https://github.com/e-tho/iwmenu) | Launcher-driven Wi-Fi manager in Rust | 471 | 2026-11-07 | GPL-3.0 | Network niche; relies on external launchers |
| [kennylevinsen/wldash](https://github.com/kennylevinsen/wldash) | Wayland launcher and dashboard in Rust | 203 | 2025-05-08 | GPL-3.0 | Fixed dashboard, heavier than a minimal input bar |
| [borngraced/awari](https://github.com/borngraced/awari) | Wayland launcher in Rust with GPUI and fff search | 12 | 2026-09-14 | Custom | Early project with a custom license |
| [omacom/omarchy-tiny-launcher](https://github.com/omacom/omarchy-tiny-launcher) | Minimal Wayland launcher (apps, system actions and Omarchy commands via Tab) | 2 | 2026-12-04 | MIT | Tied to Omarchy and written in C |

Numbers are valid for the query date above.

## What is already saturated

Generic Wayland launchers with fuzzy `.desktop` search, clipboard and plugins (Vicinae, Walker, Rofi, Fuzzel, Anyrun).

## The gap

No ready launcher combines instant opening as a single central bar (no visible list until typing), a native Terminal Noir theme and direct reading of dotfiles scripts through metadata headers and OS submenus (install packages, create webapps, maintenance).

## Positioning

An own Rust binary (`gtk4-layer-shell`) built for the dotfiles, trading compatibility with third-party extensions for simplicity, full control of the code and no bloat.

## Reuse

| Project | Use as | Reason |
|---------|--------|--------|
| [abenz1267/walker](https://github.com/abenz1267/walker) | reference | Good UX ideas for Omarchy-style submenus; GPL-3.0 prevents copying code into a non-GPL project |
| [omacom/omarchy-tiny-launcher](https://github.com/omacom/omarchy-tiny-launcher) | reference | MIT; direct model of an apps plus OS actions launcher |
| [Mjoyufull/fsel](https://github.com/Mjoyufull/fsel) | reference | BSD-2-Clause; reference for fuzzy matching and `.desktop` parsing in Rust |

## Open questions

- Can `gtk4-layer-shell` open cold in under 50 ms on Umbriel/niri without a background daemon, or is an optional daemon mode needed? (tracked as H1 and RISK-001)
- Which scripts from `~/.dotfiles/bin/` enter the first catalog with `# @launcher.*` headers? (tracked as H2)
