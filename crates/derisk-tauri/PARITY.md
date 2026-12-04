# Feature parity with the current derisk

A strict 1:1 port: the Tauri Store must do what the egui Store
(`crates/derisk-store/src/app.rs`, hosted in process by `crates/derisk-apps`)
does, and nothing else, including the Store's own sidebar. The desktop's
shell chrome (top bar, palette, global menu, tray, per-VM machine dots) is
the compositor workstream's (PR #211) and not listed here.

Status: **done** (in the Rust backend and its tests), **ui** (backend done,
page being written in `ui/`), **pending**, **unchanged** (not part of this
port; the existing code keeps doing it).

## The Store window

| Feature in the egui Store | Where in app.rs | Status |
| --- | --- | --- |
| Loading the catalogue, its error and "Try again" | `loading` | ui |
| Explore: catalogue size, Updates with "Update all", "What's new in your apps", category tiles with counts, "Just released on Flathub" | `explore`, `updates_section`, `categories`, `news` | ui |
| A category page: "All" and its sections, a grid of cards | `category`, `grid`, `card` | ui |
| Cards: icon, name, summary, "Update ready" / "Installed" | `card`, `paint_icon` | ui |
| Search: the "Search Flathub" field in the header, results page | `header`, `search`, `results` | ui |
| Back | `header` | ui |
| An app's page: header, Install / Open / Update / Remove with the confirmation, About, What's new and Earlier releases, Details, links, Ratings and reviews | `app_page`, `actions`, `reviews`, `ratings`, `review`, `notes`, `release`, `link_name` | ui |
| "No such app" | `app_page` | ui |
| Installed apps | `installed_page` | ui |
| Status bar: work and progress, flatpak's last line, the message and Dismiss, the idle line, Refresh | `status_bar` | ui |
| Installing into a machine instead of this computer ("Installed in work", "Apps install into the work machine") | `machine` | done |
| Opening a `.flatpakref` / `.flatpakrepo` (`%F` in the desktop file) | `open_file`, `install_file` | done (`derisk-tauri FILE`) |
| The desktop action "Installed Apps" (`--action installed`) | `show_installed` | done (`--action installed`) |
| Flatpak, AppStream, reviews and icons on worker threads | `derisk-store` worker | done (the same crate, reused) |
| derisk's theme tokens, light and dark | `derisk_frame::begin` | done at start; following a theme change while open is pending |
| derisk-frame layout: page widths, margins, header, cards, tiles, rows, action bar | `derisk-frame` | ui |
| Left sidebar: "Flathub" with Explore and "Installed (n to update)", then "Categories" with the categories that have apps; no item marked while searching | `sidebar` | ui (the backend sends it as `nav`) |

## The desktop around it

None of this is reimplemented. The Tauri window is an ordinary xdg-shell
toplevel with `app_id` `org.derisk.store` and no client-side header
(`decorations(false)`), so the compositor treats it as it treats every
Wayland client.

| Feature | Where it lives | Status |
| --- | --- | --- |
| Tiling, floating, snapping | `crates/derisk` shell | unchanged |
| Window buttons and title in the top bar, tinted in the machine's colour | `crates/derisk` | unchanged |
| Global menu: the shell's Window menu (the egui Store registers no app menus, so neither does this) | `crates/derisk/src/menu.rs` | unchanged |
| Unified search: the command palette, Super+Space, which finds the Store and its "Installed Apps" action from `derisk-apps` | `crates/derisk/src/palette.rs`, `PaletteUi` in `crates/derisk/src/ui.rs` | unchanged |
| Tray items, themed | `crates/derisk/src/tray.rs` | unchanged |
| The compositor's shell chrome, tiling, the top bar, palette, global menu, tray, per-VM machine dots | `crates/derisk`, PR #211 | unchanged (another workstream) |
| The in-process egui Store in `derisk-apps` | `crates/derisk-apps` | unchanged until the Tauri Store reaches parity |
| Machines, Settings, Files, Editor, Monitor, Calculator, Android apps | their crates | not ported yet (egui stays) |

## Compatibility layers

How derisk runs foreign software. Each UI surface the egui apps have for
them must exist 1:1 in the Tauri port.

| Compatibility layer | UI surface in egui | Status |
| --- | --- | --- |
| Flatpak in a machine (the Store installing into a machine instead of this computer) | Store: "Installed in {machine}", "Apps install into the {machine} machine and open on your desktop from there.", the idle line | done in the Store backend; ui |
| `.flatpakref` / `.flatpakrepo` files | Store opened on the file (`%F`) | done (`derisk-tauri FILE`) |
| Machines (VMs) | Machines app: sidebar of machines with label dots and New machine, action bar, one machine's page (Start, Shut down, Force off, Label, Made from, Memory, Processors), Apps, Remove, new-machine form, plugin card, confirmations | pending |
| Linux guests (the LosOS tools CD, `losos-guest-run`) and templates | Machines app: guest apps on a machine's page, "Made from" | pending (with Machines) |
| WinApps (Windows machines) | no egui app window of its own; windows come from the session | unchanged |
| Android (a person's Pixel, its apps) | Android app (`derisk-android`) | not ported yet |

## Packaging and wiring

| Item | Status |
| --- | --- |
| Nix package of `derisk-tauri` (webkitgtk, Bun build of `ui/`, no unpinned downloads) | pending |
| `losos-ds` from `dasmatus/losos` as a pinned flake input (`losos-ds-src`, same rev as #211) | done; the bun build reads it through `LOSOS_DS` |
| Launching the Tauri Store from `derisk launch org.derisk.store` | pending |
