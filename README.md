# noir-launcher (POC)

Proof of concept of a minimal Rust launcher (`gtk4-layer-shell`) to replace Vicinae on Umbriel and niri, integrated with the scripts in `~/.dotfiles`.

## Problem

Vicinae ships more features than are used day to day. The POC must prove that an own binary opens fast at the center of the screen (only the input visible, with a Terminal Noir border), launches `.desktop` applications, solves basic math and runs scripts and submenus from `~/.dotfiles`.

## Success criteria

- [ ] A shortcut (`Mod+D` / `Ctrl+Space` in testing) opens the centered input in under 50 ms, with no visible list while the field is empty.
- [ ] Typing filters installed `.desktop` applications and `Enter` opens the selected one (closing the launcher).
- [ ] Basic math expressions (e.g. `2+2*10`) show the result inline and copy it to the clipboard on confirm.
- [ ] Dotfiles scripts annotated with `# @launcher.title` (and submenus such as Apps, Scripts, Install, Webapps) appear in search and run correctly.
- [ ] Daily use for a few days without missing Vicinae for these three core functions.

Project docs: `~/hub/projects/devtools/noir-launcher/docs/`.
