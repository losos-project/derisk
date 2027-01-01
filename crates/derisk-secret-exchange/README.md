# derisk-secret-exchange

The password dialogs of gnome-keyring and GPG are asked over the session bus,
where others could listen. gcr, which both use, therefore has the two sides
agree on a key first. This is the dialog's side of that, `sx-aes-1`:
Diffie-Hellman in the 1536-bit group of RFC 3526, HKDF with SHA-256, and
AES-128 in CBC mode.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
