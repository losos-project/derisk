# derisk-machines

The virtual machines on this computer, as derisk shows and drives them: their
labels, templates and states from their definitions, starting and stopping
them, and running programs in them through the QEMU guest agent.

It asks `org.losos.Machines` on the system bus, the service with which LosOS
keeps its machines, through `losos-machines` from losos-project/common. On an
older LosOS without that service it asks libvirt. On wasm32 it has the labels
and the XML parsing only.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
