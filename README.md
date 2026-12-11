# noir-launcher

A small Wayland launcher for apps, quick math and your own shell scripts.

![Design reference for noir-launcher: a centered input with an amber border and a list of apps and scripts, each with an icon on the left](docs/design/paper/results.png)

*Design reference drawn in Paper. The built interface is converging on it; icons on the left of each row are still being added.*

**Status:** alpha. It is used daily on one setup (CachyOS with the Umbriel compositor). Other setups are untested.

## Why

Full launchers such as Vicinae or Walker bring extension systems, clipboard history, file search and background services. Suppose you only open apps, do quick math and run a few shell scripts. Then that is a lot of surface to keep running and to trust. Minimal launchers such as Fuzzel cover apps but know nothing about your scripts. noir-launcher does those three jobs and nothing else. It reads script metadata from a comment header.

## Features

- Open any installed app by typing part of its name, generic name or keywords.
- Type `2+2*10` and see `22`; press Enter to copy the result.
- Run your own scripts, listed by the title you give them in a header comment.
- Stay resident, so the shortcut only shows or hides the window.
- Close with Esc, or by clicking another window.

## Install

Requirements:

- A Wayland compositor that supports the layer-shell protocol.
- A Rust toolchain (built with 1.96).
- `gtk4`, `gtk4-layer-shell` and `wl-clipboard` (on Arch: `sudo pacman -S gtk4 gtk4-layer-shell wl-clipboard`).

```sh
git clone https://github.com/nandomoreirame/noir-launcher.git
cd noir-launcher
cargo build --release
sh scripts/toggle.sh
```

The last command starts the resident process and shows the window. Run it again to hide the window.

## Usage

Bind a shortcut to `scripts/toggle.sh`. It asks the running process to toggle its window over D-Bus, and starts `target/release/noir-launcher` when no process is running. For Umbriel, in your config:

```toml
"Mod+D" = { action = "spawn sh /path/to/noir-launcher/scripts/toggle.sh", repeat = false }
```

Type to search. Press Enter to open the selected item. Press Esc to close.

### Scripts

Add a header comment near the top of a script, within its first 40 lines:

```sh
#!/usr/bin/env bash
# @launcher.title Create WebApp
# @launcher.description Install a site as an isolated browser app
# @launcher.category Webapps
# @launcher.keywords ["webapp", "chrome", "site"]
# @launcher.terminal true
```

| Field | Required | Meaning |
|---|---|---|
| `title` | yes | Name shown in the list. A script without a title is not listed. |
| `description` | no | Text shown next to the title. |
| `category` | no | `Install`, `Webapps`, `System` or `Scripts` (the default). |
| `keywords` | no | Extra words that match a search. |
| `terminal` | no | `true` runs the script in a terminal. |

The script file must be executable. By default the launcher reads `~/.dotfiles/bin/sys`, `~/.dotfiles/bin/utils` and `~/.dotfiles/configs/launcher/scripts`. Set `NOIR_LAUNCHER_SCRIPT_DIRS` to a colon-separated list of directories to read others instead.

### Environment

| Variable | Effect |
|---|---|
| `NOIR_LAUNCHER_SCRIPT_DIRS` | Directories to scan for scripts, separated by `:`. |
| `TERMINAL` | Terminal used for scripts with `terminal true`. Defaults to `ghostty`. |
| `GSK_RENDERER=cairo` | Draws on the CPU. Starts faster on the maintainer's machine; see [`docs/MVP-SCOPE.md`](docs/MVP-SCOPE.md) for the measurements. |

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
```

`sh scripts/bench-cold-open.sh` measures opening time and needs a Wayland session and `hyperfine`. Project documents live in [`docs/`](docs/): the brief, the PRD, the MVP scope and the design. `AGENTS.md` holds instructions for AI coding agents; humans can ignore it.

## Security

- **Network:** none. The program has no network code and no telemetry.
- **D-Bus:** the single-instance mechanism uses the session bus under the name `dev.nandomoreira.noir-launcher`. Any process of the same user session can ask the running launcher to show or hide its window. The call carries no data.
- **Commands:** the launcher runs programs as your user. It runs three kinds of command:
  - the `Exec` line of an installed `.desktop` file, through `sh -c`, with the field codes removed;
  - the terminal named by `TERMINAL`, for terminal scripts;
  - `wl-copy`, to copy a calculator result.
- **Scripts:** a script runs only when its resolved path lies inside one of the configured script directories. The check resolves symlinks and runs when the list is built and again right before the script starts.
- **Reporting:** report vulnerabilities through the private vulnerability reporting of this repository (the Security tab).

## Contributing

Issues are welcome. This is a personal tool for one setup, so pull requests that add features outside the three jobs are unlikely to be merged. Read [`docs/MVP-SCOPE.md`](docs/MVP-SCOPE.md) for what is in and out.

## Acknowledgements

- [Vicinae](https://github.com/vicinaehq/vicinae), the launcher this one replaces for the author, and the reference for the layout.
- [Walker](https://github.com/abenz1267/walker), [Fuzzel](https://codeberg.org/dnkl/fuzzel) and [omarchy-tiny-launcher](https://github.com/omacom/omarchy-tiny-launcher) for showing how small a launcher can be.
- [Terminal Noir](https://terminalnoir.web.app), the color theme.

## License

MIT, copyright Fernando Moreira. See [`LICENSE`](LICENSE).
