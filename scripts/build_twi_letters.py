"""Archivo and Archivo Black, the letters of the Celer look, don't have the Twi letters. This makes the four that are missing
out of their own shapes: open o is c turned around, open e is 3 turned around. The result is in git, so this is only
needed after an update of the fonts. The licence (OFL) allows it: ui/public/fonts-OFL.txt.

Needs: pip install fonttools brotli
Usage: python scripts/build_twi_letters.py
"""
import pathlib

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.reverseContourPen import ReverseContourPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.ttGlyphPen import TTGlyphPen
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

UI = pathlib.Path(__file__).parent.parent / "ui"
FONTS = UI / "node_modules"


def make(source: TTFont, name: str, out: pathlib.Path):
    shapes, cmap, upm = source.getGlyphSet(), source.getBestCmap(), source["head"].unitsPerEm
    x_height = source["OS/2"].sxHeight

    def bounds(char):
        pen = BoundsPen(shapes)
        shapes[cmap[ord(char)]].draw(pen)
        return pen.bounds

    glyphs, widths = {".notdef": TTGlyphPen(None).glyph()}, {".notdef": (500, 0)}
    # letter, made from, how high it should be (None = as it is), how wide compared with that
    for letter, base, height, wide in [("ɔ", "c", None, 1), ("Ɔ", "C", None, 1), ("Ɛ", "3", None, 1), ("ɛ", "3", x_height, 1.12)]:
        left, bottom, right, top = bounds(base)
        small = 1
        if height:  # as high as c, with the little it goes past the lines
            _, low, _, high = bounds("c")
            small = (high - low) / (top - bottom)
            bottom = bottom * small - low
        else:
            bottom = 0
        across = small * wide
        advance = round(source["hmtx"][cmap[ord(base)]][0] * across)
        pen = TTGlyphPen(None)
        # Mirrored: x becomes advance - x. The shape then runs the wrong way round, so it is drawn reversed.
        shapes[cmap[ord(base)]].draw(TransformPen(ReverseContourPen(pen), (-across, 0, 0, small, advance, -bottom)))
        glyphs[letter] = pen.glyph()
        widths[letter] = (advance, 0)

    order = list(glyphs)
    names = {c: (".notdef" if c == ".notdef" else f"uni{ord(c):04X}") for c in order}
    font = FontBuilder(upm, isTTF=True)
    font.setupGlyphOrder([names[c] for c in order])
    font.setupCharacterMap({ord(c): names[c] for c in order if len(c) == 1})
    font.setupGlyf({names[c]: g for c, g in glyphs.items()})
    font.setupHorizontalMetrics({names[c]: (w, font.font["glyf"][names[c]].xMin if hasattr(font.font["glyf"][names[c]], "xMin") else 0) for c, (w, _) in widths.items()})
    font.setupHorizontalHeader(ascent=source["hhea"].ascent, descent=source["hhea"].descent)
    font.setupNameTable({"familyName": name, "styleName": "Regular", "copyright": "Made from Archivo, Copyright The Archivo Project Authors (https://github.com/Omnibus-Type)", "licenseDescription": "SIL Open Font License 1.1"})
    font.setupOS2(sTypoAscender=source["OS/2"].sTypoAscender, sTypoDescender=source["OS/2"].sTypoDescender)
    font.setupPost()
    font.font.flavor = "woff2"
    font.save(out)
    print(out, out.stat().st_size, "bytes")


if __name__ == "__main__":
    (UI / "public/fonts").mkdir(exist_ok=True)
    make(TTFont(FONTS / "@fontsource/archivo-black/files/archivo-black-latin-400-normal.woff2"), "Celer Twi Black", UI / "public/fonts/twi-black.woff2")
    variable = TTFont(FONTS / "@fontsource-variable/archivo/files/archivo-latin-wght-normal.woff2")
    make(instantiateVariableFont(variable, {"wght": 800}), "Celer Twi Bold", UI / "public/fonts/twi-bold.woff2")
