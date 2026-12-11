# Product

## Platform

desktop: Wayland overlay (layer-shell) on niri, initial target Umbriel

## Stack

Rust (edition 2021), GTK4 0.9, `gtk4-layer-shell` 0.4, CSS styling.

## Users

The author: a software engineer on CachyOS with Umbriel (niri) who launches apps, does quick math and runs dotfiles scripts from the keyboard.

## Product Purpose

Replace Vicinae with a small binary for three jobs. Vicinae carries an extension ecosystem and a daemon that go unused. Success: opens in under 50 ms and Vicinae is not needed for these jobs for 14 days.

## Positioning

Walker, Fuzzel and Vicinae cover generic launching. noir-launcher differs by reading `# @launcher.*` headers from dotfiles scripts natively. The cost: no extensions, no clipboard or file search, single-setup support.

## Operating Context

Invoked from a global shortcut many times a day, in short bursts, with the keyboard only. Attention is on the task being interrupted, so the launcher must appear instantly and disappear after one action.

## Capabilities and Constraints

- Must: launch `.desktop` apps, evaluate math, run annotated scripts.
- Cold open under 50 ms (kill threshold ~150 ms).
- No network access, no telemetry, one resident daemon process that only toggles the launcher window (accepted by the author after cold open measured 261 ms).
- Runs user scripts: only scripts the user placed in the configured directory are listed.

## Brand Commitments

Name: noir-launcher, part of the Noir family (Terminal Noir theme). Voice: terse and technical. English in all code and documentation.

## Evidence on Hand

- POC: 1,289 lines of Rust, 8 passing tests.
- Cold open: baseline pending.
- Daily script usage: baseline pending.

## Product Principles

1. **Instant or nothing:** any feature that slows cold open is rejected.
2. **Keyboard only:** no feature that needs the mouse.
3. **Scripts are the plugin system:** extend through headers, never through an API.
4. **Small enough to read in one sitting:** no feature that needs a second subsystem.

## Accessibility & Inclusion

Full keyboard operation; input focused on open; Escape always closes. Text contrast follows the Noir palette. Screen reader support through GTK accessibility defaults (to verify). Interface language is English.
