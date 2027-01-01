"""The rules Slop Sans adds to Inter's: which letters it has, what it underlines."""

import fontTools.merge  # noqa: F401, gives lookups their mapLookups
from fontTools.otlLib.builder import (
    buildCoverage,
    buildLookup,
    buildMultipleSubstSubtable,
    buildSingleSubstSubtable,
)
from fontTools.ttLib.tables import otTables

MARK = 3  # GDEF's glyph class for what sits on a letter
FILTERED = 0x10  # a lookup that passes over marks outside a set


def add_rules(font, release, flags):
    """After Inter's own rules, choose the release's letters and underline."""
    here, there = font.getBestCmap(), release.getBestCmap()
    known = set(font.getGlyphOrder())
    chosen = {here[c]: there[c] for c in here if there.get(c, here[c]) != here[c]}
    chosen = {old: new for old, new in chosen.items() if new in known}
    split = {flag: [flag[:-5] + ".line", flag[:-5]] for flag in flags}

    gsub = font["GSUB"].table
    lookups = gsub.LookupList.Lookup
    first = len(lookups)
    lookups.append(buildLookup([buildSingleSubstSubtable(chosen)]))
    [calt] = [
        record.Feature
        for record in release["GSUB"].table.FeatureList.FeatureRecord
        if record.FeatureTag == "calt"
    ]
    moved = release["GSUB"].table.LookupList.Lookup
    places = {index: first + 1 + index for index in range(len(moved))}
    for lookup in moved:
        lookup.mapLookups(places)
    lookups.extend(moved)
    lookups.append(buildLookup([buildMultipleSubstSubtable(split)]))
    gsub.LookupList.LookupCount = len(lookups)

    underline = otTables.FeatureRecord()
    underline.FeatureTag, underline.Feature = "calt", otTables.Feature()
    underline.Feature.FeatureParams = None
    underline.Feature.LookupListIndex = [
        *(places[index] for index in calt.LookupListIndex),
        len(lookups) - 1,
    ]
    records = gsub.FeatureList.FeatureRecord
    for record in records:
        if record.FeatureTag == "ccmp":
            record.Feature.LookupListIndex.append(first)
    records.append(underline)
    for record in gsub.ScriptList.ScriptRecord:
        script = record.Script
        for system in [script.DefaultLangSys, *(r.LangSys for r in script.LangSysRecord)]:
            tags = {records[index].FeatureTag for index in system.FeatureIndex}
            assert "ccmp" in tags, f"{record.ScriptTag} would keep Inter's letters"
            system.FeatureIndex.append(len(records) - 1)


def keep_kerning(font, lines):
    """Kern two letters as before with a piece of line between them."""
    gdef = font["GDEF"].table
    classes = gdef.GlyphClassDef.classDefs
    marks = [name for name, kind in classes.items() if kind == MARK]
    classes.update(dict.fromkeys(lines, MARK))
    sets = gdef.MarkGlyphSetsDef
    sets.Coverage.append(buildCoverage(marks, font.getReverseGlyphMap()))
    sets.MarkSetCount = len(sets.Coverage)
    gpos = font["GPOS"].table
    for record in gpos.FeatureList.FeatureRecord:
        for index in record.Feature.LookupListIndex if record.FeatureTag == "kern" else []:
            lookup = gpos.LookupList.Lookup[index]
            if lookup.LookupFlag == 0:
                lookup.LookupFlag = FILTERED
                lookup.MarkFilteringSet = sets.MarkSetCount - 1
