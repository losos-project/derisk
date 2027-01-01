# derisk-dialogs

What derisk's dialogs are asked on behalf of other programs, and what the
person answered.

A `Question`, for a yes or a no, goes to derisk's session, which draws it itself
over the desktop (`question` on its agent socket) and sends back an `Answer`.

For the rest derisk's portal, which has no windows, runs `derisk-gpui` with the
dialog's name, writes what it asks to its standard input as a line of JSON, and
reads the answer from its standard output the same way. Without an answer the
person closed the dialog, which is neither a yes nor a no. Where there is no
session, as in a virtual machine, a `Question` is asked like that as well.

| Dialog | Asked | Answer |
| --- | --- | --- |
| `ask` | a `Question` | an `Answer` |
| `open-with` | an `Offer`, and another one when the apps change | the app's ID |
| `print` | a `Printing` | a `Printout` |

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
