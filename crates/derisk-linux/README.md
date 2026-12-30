# derisk-linux

The Linux calls that std, nix and rustix have no safe function for: `fork`,
taking a controlling terminal from another session, and the state of the
virtual terminals. It holds these calls and nothing else.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
