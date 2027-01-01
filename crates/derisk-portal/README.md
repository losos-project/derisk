# derisk-portal

The xdg-desktop-portal backend for derisk: appearance, files, screenshots, wallpaper, background apps, keeping the screen on, and what the person is asked for an app: permissions, their name, new web apps, which app opens a file, and how a document is printed. It also asks for the passwords that gnome-keyring and GPG need, in place of gcr's own program.

Builds `xdg-desktop-portal-derisk`. `data/` holds `derisk.portal`, `derisk-portals.conf`, its D-Bus service and its systemd user unit.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
