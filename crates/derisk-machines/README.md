# derisk-machines

The libvirt machines on this computer, as derisk shows and drives them: their
labels, templates and states from libvirt's domain XML, starting and stopping
them, and running programs in them through the QEMU guest agent.

It talks to libvirt's daemon in the daemon's own RPC protocol over its unix
socket (`losos-libvirt`, from losos-project/common), so building it needs no libvirt
headers or library, and what runs it needs only the daemon. On wasm32 it has
the labels and the XML parsing only.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
