"""Slop Sans for a desktop: build.py SlopSans.ttf InterVariable.ttf InterVariable-Italic.ttf OUT.ttc

The release is one upright weight of Inter that lost Inter's rules for rarer
accents, and holds a passage scorer that never draws anything. This goes the
other way and gives Inter, at four weights, upright and italic, the release's
letters and its rules for underlining. Only the red line is in colour: in the
release every letter is, and GPUI draws those in grey whatever the text has.
"""

import sys

from fontTools import subset
from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTCollection, TTFont, newTable
from fontTools.ttLib.tables.DefaultTable import DefaultTable
from fontTools.varLib.instancer import instantiateVariableFont

from rules import add_rules, keep_kerning

WEIGHTS = {400: "Regular", 500: "Medium", 600: "SemiBold", 700: "Bold"}
FEATURES = "ccmp locl tnum pnum frac numr dnom ordn sups subs zero case kern mark mkmk"


def inter_at(path, weight, letters):
    """Inter at `weight`, with what its language rules and `letters` need."""
    font = instantiateVariableFont(
        TTFont(path, recalcTimestamp=False), {"wght": weight, "opsz": 14}
    )
    options = subset.Options()
    options.layout_features = FEATURES.split()
    options.notdef_outline = True
    options.glyph_names = True
    options.drop_tables += ["STAT", "avar"]
    subsetter = subset.Subsetter(options)
    known = set(font.getGlyphOrder())
    subsetter.populate(unicodes=font.getBestCmap(), glyphs=known & letters)
    subsetter.subset(font)
    return font


def draw(font, name, source, width, scale=1):
    """Draw `name` as `source` (a font's glyph set) has it, stretched sideways."""
    recording, pen = DecomposingRecordingPen(source), TTGlyphPen(None)
    source[name].draw(recording)
    recording.replay(TransformPen(pen, (scale, 0, 0, 1, 0, 0)))
    glyph = pen.glyph()
    font["glyf"][name] = glyph
    glyph.recalcBounds(font["glyf"])
    font["hmtx"][name] = (width, getattr(glyph, "xMin", 0))


def add_lines(font, release, flags):
    """Add each underlined letter's piece of line, as wide as the letter is here.

    An underlined letter itself is never drawn: the rules name it, and the
    last of them puts the line and the plain letter in its place.
    """
    own = release.getGlyphSet()
    lines = [flag[:-5] + ".line" for flag in flags]
    font.setGlyphOrder(font.getGlyphOrder() + flags + lines)
    font["glyf"].glyphOrder = font.getGlyphOrder()
    for flag, line in zip(flags, lines):
        letter = flag[:-5]
        draw(font, line, own, 0, font["hmtx"][letter][0] / own[letter].width)
        font["glyf"][flag] = TTGlyphPen(None).glyph()
        font["hmtx"][flag] = (font["hmtx"][letter][0], 0)
    font["CPAL"] = release["CPAL"]
    font["COLR"] = newTable("COLR")
    font["COLR"].version = 0
    layers = release["COLR"].ColorLayers
    font["COLR"].ColorLayers = {
        line: [layer for layer in layers[flag] if layer.name == line]
        for flag, line in zip(flags, lines)
    }
    return lines


def name_face(font, weight, italic, version):
    """Name the face so that fontconfig and GTK find it as one of the family."""
    slant = "Italic" if italic else ""
    style = f"{WEIGHTS[weight]} {slant}".strip().removeprefix("Regular ")
    plain = weight in (400, 700)
    font["name"].names = [n for n in font["name"].names if n.nameID in (0, 13, 14)]
    for key, value in {
        1: "Slop Sans" if plain else f"Slop Sans {WEIGHTS[weight]}",
        2: style if plain else slant or "Regular",
        3: f"Slop Sans {style} {version} LosOS",
        4: f"Slop Sans {style}",
        5: version,
        6: f"SlopSans-{style.replace(' ', '')}",
        16: "Slop Sans",
        17: style,
    }.items():
        font["name"].setName(value, key, 3, 1, 0x409)
    bold, regular = weight == 700, weight == 400 and not italic
    os2 = font["OS/2"]
    os2.usWeightClass = weight
    os2.fsSelection = os2.fsSelection & 0x80 | italic | bold << 5 | regular << 6
    font["head"].macStyle = bold | italic << 1


def face(path, release_path, weight, italic, compiled):
    """One face; `compiled` keeps the rules, the same for each weight."""
    release = TTFont(release_path)
    flags = [name for name in release.getGlyphOrder() if name.endswith(".flag")]
    letters = {n for n in release.getGlyphOrder() if not n.endswith((".flag", ".line"))}
    font = inter_at(path, weight, letters)
    if weight == 400 and not italic:
        own = release.getGlyphSet()
        for name in letters & set(font.getGlyphOrder()):
            draw(font, name, own, own[name].width)
    lines = add_lines(font, release, flags)
    keep_kerning(font, lines)
    if italic not in compiled:
        add_rules(font, release, flags)
        compiled[italic] = font.getGlyphOrder(), font["GSUB"].compile(font)
    order, rules = compiled[italic]
    assert order == font.getGlyphOrder()
    font["GSUB"] = DefaultTable("GSUB")
    font["GSUB"].data = rules
    for edge in ("usWinAscent", "usWinDescent"):
        setattr(font["OS/2"], edge, getattr(release["OS/2"], edge))
    name_face(font, weight, italic, release["name"].getDebugName(5))
    return font


def main():
    release, upright, slanted, out = sys.argv[1:]
    compiled, collection = {}, TTCollection()
    for italic, path in enumerate((upright, slanted)):
        for weight in WEIGHTS:
            collection.fonts.append(face(path, release, weight, italic, compiled))
    collection.save(out, shareTables=True)


if __name__ == "__main__":
    main()
