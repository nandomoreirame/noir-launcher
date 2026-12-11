# noir-launcher (idea snapshot)

> Backlog snapshot of the original idea, translated to English. Status: promoted to project on 2026-12-11.

Minimal Wayland launcher (Umbriel and niri) in Rust with `gtk4-layer-shell`, meant to replace Vicinae as the default launcher with minimal weight and native integration with `~/.dotfiles`.

## Problem, user and gap

- **Problem:** Vicinae brings a large ecosystem (Raycast extensions, daemon and unused modules) for someone who only needs to open programs, do quick math and trigger the OS's own scripts and submenus (install packages, create webapps, system utilities).
- **User:** the author, on the CachyOS desktop with Umbriel (or niri) and the Terminal Noir theme.
- **Gap:** ready launchers such as Vicinae or Walker cover the basics but keep external dependencies and formats; none natively reads the scripts in `~/.dotfiles/bin/` with metadata headers (`# @launcher.title`) and own submenus without a third-party project.

## POC decisions (2026-12-11)

- **Stack:** Rust + `gtk4-layer-shell` (fast opening, direct CSS to reproduce the centered input with a gold Terminal Noir border).
- **Minimal cut (POC):** a central window with only the input until the user types, `.desktop` app search, dotfiles script execution and a basic built-in calculator.
- **Script discovery:** header parsing in scripts (`# @launcher.title`, `# @launcher.category`) combined with a submenu catalog (Apps, Scripts, Install, Webapps).
- **Out of the POC:** clipboard history, file search, emoji and replacement of external extensions (left for the MVP or out of scope).

## Status

2026-12-11: **go (POC)**, then approved as a project the same day. See `../BRIEF.md` and `../MVP-SCOPE.md`.
