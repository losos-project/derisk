# derisk-dialogs

What derisk's dialogs are asked on behalf of other programs, and what the
person answered.

derisk's portal has no windows, so it runs `derisk-gpui` with the dialog's
name, writes the question to its standard input as a line of JSON, and reads
the answer from its standard output the same way. Without an answer the person
closed the dialog, which is neither a yes nor a no.

| Dialog | Asked | Answer |
| --- | --- | --- |
| `ask` | a `Question`, then its picture's bytes | an `Answer` |
| `open-with` | an `Offer`, and another one when the apps change | the app's ID |
| `print` | a `Printing` | a `Printout` |

Part of [derisk](https://github.com/losos-project/derisk), where it is built as
a member of the derisk Cargo workspace; see the README there.

Licensed under GPL-3.0-only (see `LICENSE`).
