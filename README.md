# derisk

An adaptive, agent-first Wayland desktop environment built on
[mcsapi](https://github.com/losos-project/mcsapi) that adapts to you. It is the
desktop of [LosOS Desktop](https://github.com/losos-project/desktop), and runs on
other distributions too.

derisk takes the good parts from many desktops:

| Feature | Inspired by |
| --- | --- |
| Automatic tiling with floating windows | tiling WMs |
| Drag a window to an edge or corner to snap it; Snap Assist offers the other half | Windows |
| No window headers: the top bar shows the focused window's buttons and title, tinted in its virtual machine's colour | macOS, Qubes |
| Global menu in the top bar | macOS, KDE |
| Overview with workspaces, all windows and widgets | GNOME, iPadOS |
| Tray icons in one colour, which stands out from the bar | macOS, GNOME |
| Adaptive profiles: desktop, and tablet for touchscreens | iPadOS |
| App suggestions learned from when you launch apps | Android, iOS |
| Command palette (Super+Space) for apps, windows, commands, files and requests in plain words | Raycast, Spotlight, VS Code |
| Built-in assistant, and an agent protocol for everything the desktop can do | |
| Every app runs as a systemd unit | |

## Documentation

The documentation is in the
[LosOS Desktop wiki](https://losos-project.github.io/desktop/derisk), and its
source is [`docs/`](https://github.com/losos-project/desktop/tree/main/docs) in
LosOS Desktop's repository.

| Page | What it covers |
| --- | --- |
| [derisk](https://losos-project.github.io/desktop/derisk) | Keyboard shortcuts, and what is missing |
| [Command palette](https://losos-project.github.io/desktop/command-palette) | What it finds, and its prefixes |
| [Plugins](https://losos-project.github.io/desktop/derisk-plugins) | WebAssembly plugins for the palette and the overview |
| [Agents](https://losos-project.github.io/desktop/agent-protocol) | The agent protocol, MCP, computer use, accessibility |
| [Windows](https://losos-project.github.io/desktop/derisk-windows) | Machines' windows, the clipboard, dialogs, screen sharing |
| [Session](https://losos-project.github.io/desktop/derisk-session) | systemd units, notifications, the tray, command-line options |
| [Locking and logging in](https://losos-project.github.io/desktop/derisk-lock-and-login) | The lock screen, polkit, the display manager |
| [Themes and wallpaper](https://losos-project.github.io/desktop/themes) | Theme files and wallpapers |
| [Apps](https://losos-project.github.io/desktop/derisk-apps) | Files, Settings, Store and the others |
| [Working on derisk](https://losos-project.github.io/desktop/derisk-development) | Every crate, the code rules, the browser demo, Flatpaks, releases |

## Try it

```console
$ cargo run --release --features host -- session --launch derisk-terminal
```

`derisk session` runs the desktop in a window of your current X11 or Wayland
session. The apps launch by name, from the command palette or a terminal:

```console
$ derisk do open files and snap it right     # plain words
$ derisk send '{"method":"state"}'           # the agent protocol
```

## Building

derisk needs Rust 1.100 and the system libraries mcsapi links against, for example
on Debian or Ubuntu:

```console
$ sudo apt install libxkbcommon-dev libwayland-dev libegl-dev libgles-dev libinput-dev libudev-dev libgbm-dev libseat-dev libdrm-dev libpam0g-dev
$ cargo build
$ cargo test --workspace
```

With Nix, `nix develop` opens a shell that has all of them, `nix build` builds
derisk, and `nix flake check` runs rustfmt, clippy, the tests and the code
rules, which `CLAUDE.md` lists. [Design rules](https://losos-project.github.io/desktop/design-rules)
says what an interface may not do, and how to check it.

## License

GPL-3.0-only
