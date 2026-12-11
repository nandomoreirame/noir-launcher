# noir-launcher - Brief

> **Status:** approved
> **Created:** 2026-12-11
> **Updated:** 2026-12-11

---

## Problem (in one sentence)

The author needs only a fast launcher for apps, quick math and dotfiles scripts, but Vicinae ships a large extension ecosystem, a daemon and modules that go unused.

**How it was discovered:** own daily use of Vicinae on CachyOS with Umbriel (niri).
**Pain frequency:** daily (every launch of an app or script).
**Cost of NOT solving it:** an extension ecosystem and a dependency surface kept for three features; launcher behavior stays outside the dotfiles' control.
**Current workaround:** keep using Vicinae, with its Raycast-style extensions disabled or ignored.

## Solution (in one sentence)

noir-launcher opens a single centered input on Wayland, searches installed `.desktop` apps, evaluates math inline and runs dotfiles scripts annotated with `# @launcher.*` headers.

## Target Audience

### Main persona

| Field | Value |
|-------|-------|
| Who they are | The author: a software engineer on CachyOS with Umbriel (niri), Terminal Noir theme |
| Job to be done | Open an app, run a calculation or trigger an OS script in under a second, without leaving the keyboard |
| Defines success as | Opens in under 50 ms, and Vicinae is never needed for these three jobs |
| Where they are today | Vicinae |
| Access for testing | Yes (the author) |

### Personas out of scope

- Users of other desktops or compositors: no support promised; the code is public but built for one setup.
- Users who need Raycast extensions, clipboard history or file search: they have Vicinae, Walker or Rofi.

## Value Proposition

### Competitive differentiator

It reads dotfiles scripts directly through `# @launcher.title`, `# @launcher.category`, `# @launcher.description`, `# @launcher.keywords` and `# @launcher.terminal` headers, and groups them into OS submenus (Apps, Scripts, Install, Webapps, System). No other launcher found reads this format natively.

### Versus current alternatives

| Alternative | How it solves it today | Limitation | Our answer |
|-------------|------------------------|------------|------------|
| Vicinae | Full launcher with extensions | Large ecosystem and daemon for unused features | Single small binary, three features |
| Walker | Multi-purpose launcher with plugins | GPL-3.0, own config and daemon architecture | Reference only; own code |
| Fuzzel / omarchy-tiny-launcher | Minimal app launchers | No dotfiles script metadata; tiny-launcher is C and tied to Omarchy | Rust and script headers |

## Business Model

**Current phase:** personal use, open source (public GitHub repository), no monetization. Stated explicitly: this is a personal tool shared publicly, not a product.

**Future phases (to explore):** none.

## Success Metrics

### North Star Metric

**Time to visible:** under 50 ms from shortcut to focused input. First baseline (2026-12-11, POC without daemon): 261 ms median process time, so the product runs as a resident daemon; the metric is now the shortcut-to-visible time of the resident window (to be measured).

Opening speed is the one claim that justifies replacing a working launcher.

### Secondary metrics

| Metric | Target | How to measure |
|--------|--------|----------------|
| Days of daily use without opening Vicinae | 14 | Author's own log |
| Annotated scripts in the first catalog | Baseline pending (count the scripts opened daily) | Count of `# @launcher.title` headers in `~/.dotfiles/bin/` |

## MVP Scope (summary)

The detail lives in `MVP-SCOPE.md`. Only the boundary stays here.

### In

- Centered input, empty until the user types
- `.desktop` app search and launch
- Inline calculator with copy on confirm
- Dotfiles scripts with `# @launcher.*` headers
- Resident window toggled by the shortcut (daemon mode)
- Later (P1): category submenus and a dimmed, lightly blurred backdrop

### Out

- Clipboard history, file search, emoji picker: each has a dedicated OS tool and would need a daemon
- Raycast-compatible extensions: they are the bloat that motivated the project
- Other desktops: single-user tool

## Timeline

| Phase | Duration | Delivery |
|-------|----------|----------|
| POC (done) | 1 day | 1,196 lines of Rust, 8 passing tests, all four modules present; cold open measured at 261 ms |
| MVP hardening | Baseline pending | Resident daemon, measured shortcut-to-visible time, real catalog, shortcut wired in niri |
| Trial | 14 days | Daily use without Vicinae |

**Real hours available per week:** baseline pending (side project).

## Main Risks

| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| RISK-001 | GTK4 cold open above 50 ms | Occurred (261 ms) | High | Resident daemon mode (F6) adopted as P0; cairo renderer evaluated |
| RISK-002 | `gtk4-layer-shell` 0.4 misbehaves on Umbriel/niri | Low | High | POC already builds and runs; confirm on the real shortcut |
| RISK-003 | Maintaining a launcher is a recurring cost | Medium | Medium | Kill rule: if Vicinae is still needed after 2 weeks, stop |
| RISK-004 | Scripts without headers stay invisible | High | Low | Annotate the daily-use scripts by hand first |
| RISK-005 | A full-screen backdrop with blur slows the first frame | Medium | Medium | Measure with and without it; fall back to plain transparency |

## Hypotheses to Validate

| # | Hypothesis | How to validate | Sign that it is wrong |
|---|------------|-----------------|-----------------------|
| H1 | A GTK4 binary opens cold in under 50 ms | `hyperfine` on the real shortcut, 20 runs | Median above 150 ms. **Refuted 2026-12-11: 261 ms.** |
| H3 | A resident window shows within 50 ms of the shortcut | Measure shortcut to first frame, 20 runs | Median above 150 ms |
| H2 | Annotated scripts cover the author's daily script use | Count scripts launched per day vs. annotated | Frequently launched scripts have no header |

## Useful Links

- Repository: to be created (public on GitHub)
- References: Walker, omarchy-tiny-launcher, fsel (see `RESEARCH.md`)

## Notes and Additional Context

- The POC code lives in the hub `pocs/noir-launcher` folder and migrates into this project.
- Code, identifiers, comments, docs and commits are in English because the repository will be public.
