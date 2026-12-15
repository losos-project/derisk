# derisk-motion

The desktop's motion: easing curves, the startup animation's timeline and the
login screen's arrival and exit. They are pure functions of elapsed time, so
the compositor's chrome, a GPUI client and a test can all sample them.

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a library of the shell and of `derisk-gpui`.
