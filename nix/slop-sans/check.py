"""Shape text with the built font: check.py SlopSans.ttf SlopSans.ttc

A stock phrase has a line under every letter and other text has none, nothing
but the lines is in colour, text is as wide as in the release, and a letter
with a dot loses it under an accent, as Lithuanian needs.
"""

import sys

import uharfbuzz as hb
from fontTools.ttLib import TTCollection

PHRASES = {
    "Let that sink in.": 16,
    "AVATAR Type To. Keyboard layout": 0,
    "Ľúbivý kôň šťastne ŕ Ž": 0,
}


def shape(path, index, text):
    font = hb.Font(hb.Face(hb.Blob.from_file_path(path), index))
    buffer = hb.Buffer()
    buffer.add_str(text)
    buffer.guess_segment_properties()
    hb.shape(font, buffer)
    names = [font.glyph_to_string(glyph.codepoint) for glyph in buffer.glyph_infos]
    return names, sum(place.x_advance for place in buffer.glyph_positions)


def main():
    release, built = sys.argv[1:]
    for index, face in enumerate(TTCollection(built).fonts):
        coloured = [n for n in face["COLR"].ColorLayers if not n.endswith(".line")]
        assert not coloured, f"face {index} has {coloured[:5]} in colour"
        for text, lines in PHRASES.items():
            names, width = shape(built, index, text)
            assert ".notdef" not in names, f"face {index} lacks a letter of {text}"
            drawn = sum(name.endswith(".line") for name in names)
            assert drawn == lines, f"face {index} underlines {drawn} letters of {text}"
            if index == 0:
                assert width == shape(release, 0, text)[1], f"{text} changed its width"
        names, _ = shape(built, index, "j\u0303")
        assert names == ["uni0237", "tildecomb"], f"face {index} draws {names}"


if __name__ == "__main__":
    main()
