"""Rebuild the overlay fonts from the launcher's Archivo and Limelight. Requires fonttools[woff] (tested with 4.66.0)."""

from pathlib import Path

from fontTools import subset
from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.ttLib.reorderGlyphs import reorderGlyphs
from fontTools.ttLib.tables._k_e_r_n import KernTable_format_0
from fontTools.varLib.instancer import instantiateVariableFont

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parents[2] / "launcher/src/fonts"
FACES = [
    ("Regular", 500, 100),
    ("SemiBold", 600, 100),
    ("Bold", 700, 100),
    ("Heading", 800, 108),
    ("ItalicBold", 800, 112),
    ("ItalicBlack", 900, 118),
]
CHARS = [*range(32, 127), *range(160, 256), *map(ord, "…‘’“”–↑↓−")]


def lookups(font, table, feature):
    layout = font[table].table
    record = next(item for item in layout.FeatureList.FeatureRecord if item.FeatureTag == feature)
    return [layout.LookupList.Lookup[index] for index in record.Feature.LookupListIndex]


def tabular_digits(font):
    # ab_glyph reads the cmap directly, without applying GSUB.
    [lookup] = lookups(font, "GSUB", "tnum")
    [table] = lookup.SubTable
    digits = {d: table.mapping[font.getBestCmap()[d]] for d in range(ord("0"), ord("9") + 1)}
    for cmap in font["cmap"].tables:
        if cmap.isUnicode():
            cmap.cmap.update(digits)
    assert len({font["hmtx"][g][0] for g in table.mapping.values()}) == 1


def legacy_kern(font):
    # Archivo has one PairPos lookup. Explicit pairs (even zeroes) take
    # precedence over the class pairs in the following subtable.
    [lookup] = lookups(font, "GPOS", "kern")
    assert lookup.LookupType == 2
    pairs = {}
    for table in lookup.SubTable:
        assert table.ValueFormat1 == 4 and table.ValueFormat2 == 0
        for i, left in enumerate(table.Coverage.glyphs):
            if table.Format == 1:
                for pair in table.PairSet[i].PairValueRecord:
                    pairs.setdefault((left, pair.SecondGlyph), pair.Value1.XAdvance)
            else:
                assert table.Format == 2
                row = table.Class1Record[table.ClassDef1.classDefs.get(left, 0)]
                for right in font.getBestCmap().values():
                    value = row.Class2Record[table.ClassDef2.classDefs.get(right, 0)].Value1
                    pairs.setdefault((left, right), value.XAdvance)
    kern = KernTable_format_0()
    kern.version = 0
    kern.coverage = 1
    kern.kernTable = {pair: amount for pair, amount in pairs.items() if amount}
    font["kern"] = newTable("kern")
    font["kern"].version = 0
    font["kern"].kernTables = [kern]


def finish(font, face):
    # Give each static instance its own name instead of the variable font's default.
    family = f"Overlay {face}"
    for key, value in [(1, family), (2, "Regular"), (4, family), (6, f"Overlay-{face}")]:
        font["name"].setName(value, key, 3, 1, 0x409)
    # Consecutive glyph IDs let the cmap encode whole ranges at once.
    order = [".notdef", *font.getBestCmap().values(), *font.getGlyphOrder()]
    reorderGlyphs(font, list(dict.fromkeys(order)))
    assert font["head"].unitsPerEm == 1000 and font["OS/2"].sCapHeight == 686
    font.save(HERE / f"{face}.ttf")


def make_display():
    """Limelight, scaled so its capitals are as tall as Archivo's and its digits equally wide."""
    font = TTFont(SOURCE / "limelight-latin.woff2", recalcTimestamp=False)
    font.flavor = None
    glyphs = font["glyf"]
    cap = glyphs[font.getBestCmap()[ord("H")]].yMax
    scale_upem(font, round(font["head"].unitsPerEm * 686 / cap))
    font["head"].unitsPerEm = 1000
    font["OS/2"].sCapHeight = 686
    cmap = font.getBestCmap()
    digits = [cmap[d] for d in range(ord("0"), ord("9") + 1)]
    wide = max(font["hmtx"][g][0] for g in digits)
    for g in digits:
        advance, _ = font["hmtx"][g]
        glyphs[g].coordinates.translate(((wide - advance) // 2, 0))
        glyphs[g].recalcBounds(glyphs)
        font["hmtx"][g] = (wide, glyphs[g].xMin)
    options = subset.Options(hinting=False, layout_features=[], name_IDs=[0, 13, 14])
    options.drop_tables += ["STAT", "gasp", "kern"]
    keep = subset.Subsetter(options=options)
    keep.populate(unicodes=CHARS)
    keep.subset(font)
    # Limelight has no kerning and no arrows. Borrow the arrows from Archivo.
    archivo = TTFont(HERE / "Bold.ttf")
    order = font.getGlyphOrder()
    for code in map(ord, "↑↓"):
        name = f"arrow{code:x}"
        order.append(name)
        glyphs.glyphs[name] = archivo["glyf"][archivo.getBestCmap()[code]]
        font["hmtx"].metrics[name] = archivo["hmtx"][archivo.getBestCmap()[code]]
        for table in font["cmap"].tables:
            if table.isUnicode():
                table.cmap[code] = name
    font.setGlyphOrder(order)
    for tag in ("GPOS", "GDEF", "GSUB"):
        if tag in font:
            del font[tag]
    finish(font, "Display")


def make_face(face, weight, width):
    source = "archivo-italic-latin.woff2" if face.startswith("Italic") else "archivo-latin.woff2"
    font = TTFont(SOURCE / source, recalcTimestamp=False)
    font.flavor = None
    instantiateVariableFont(font, {"wght": weight, "wdth": width}, inplace=True)
    tabular_digits(font)
    options = subset.Options(hinting=False, layout_features=["kern"], name_IDs=[0, 13, 14])
    options.drop_tables += ["STAT", "gasp"]
    keep = subset.Subsetter(options=options)
    keep.populate(unicodes=CHARS)
    keep.subset(font)
    legacy_kern(font)
    for tag in ("GPOS", "GDEF", "GSUB"):
        del font[tag]

    finish(font, face)


if __name__ == "__main__":
    lines = [
        line
        for name in ("OFL.txt", "OFL-Josefin.txt", "OFL-Limelight.txt")
        for line in ["", *(SOURCE / name).read_text(encoding="utf-8").splitlines()]
    ][1:]
    (HERE / "OFL.txt").write_text("".join(line.rstrip() + "\n" for line in lines), encoding="utf-8", newline="\n")
    for face in FACES:
        make_face(*face)
    make_display()
