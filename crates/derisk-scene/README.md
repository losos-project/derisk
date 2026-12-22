# derisk-scene

The pictures behind `derisk installer` and `derisk setup`, in six looks. This
crate only says what is where: a scene turns a moment of a flow into a list of
pieces (fills, SVG pictures, the salmon, lines, words) for a window size.
`derisk-gpui` paints them, moves them from page to page and writes the page on
top (`src/wizard/stage/`).

| Look | Name | What it shows |
| --- | --- | --- |
| `OpenWater` | `open-water` | The open sea; the salmon nears the coast |
| `Upriver` | `upriver` | A map of the river, a stretch for each page |
| `Apart` | `taken-apart` | The computer as sheets, laid one on the other |
| `Day` | `one-day` | A desk by a window: installed overnight, set up by day |
| `Redacted` | `redacted` | A sentence that is filled in and then blacked out |
| `Ladder` | `fish-ladder` | A fish ladder, a pool for each page |

`OpenWater` is the default, and on 19 December, the day the first batch of the
Epstein files came out in 2025, it is `Redacted` (`Look::on`). To see another
one, name it:

```bash
DERISK_LOOK=one-day derisk setup --force --dry-run
```

Both flows have the same stops, 0 to 6: five pages that ask something, the
work, and the end. Between two stops a scene is somewhere on the way, so the
way back is drawn too. Every shade is two colours of the brand's palette mixed
(`src/colour.rs`), and nothing here knows about GPUI.

The salmon is a photograph: see [art/CREDITS.md](art/CREDITS.md).
