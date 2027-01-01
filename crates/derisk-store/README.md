# derisk-store

derisk Store app: the apps of flatpak's remotes, sorted into categories from
their AppStream data, with their release notes on the front page, installed,
updated and removed through flatpak.

On a system with `losos-catalogues` it also has the apps of Android, Windows,
macOS and Apple's other systems: from the AppStream lists that program keeps
in `/var/lib/losos-catalogues`, and from the stores it searches when a person
turns them on. The program installs them into their system.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
