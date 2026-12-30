# derisk-pam

A safe client of Linux-PAM: one transaction, and the conversation its modules
ask questions through. It holds the calls to libpam and nothing else; what an
answer means is for its caller, `derisk-dm`, to decide.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
