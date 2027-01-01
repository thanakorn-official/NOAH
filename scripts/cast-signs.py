"""The solid signs of Phosphor Icons as one picture for Cast, whose window is no web page.

    python scripts/cast-signs.py <@phosphor-icons/core>/assets Toolkits/CastNoah/crates/host/assets/signs.png

Needs fonttools and Pillow. White on nothing, side by side in the order of `SIGNS`, which `parts.rs` of Cast has as well."""
import re
import sys
from pathlib import Path

from fontTools.pens.recordingPen import DecomposingRecordingPen
from fontTools.svgLib.path import parse_path
from PIL import Image, ImageChops, ImageDraw

SIGNS = ["gear-six", "warning-circle", "device-mobile", "monitor", "cursor"]
SIDE, FINE = 64, 8


def outlines(path: str) -> list[list[tuple[float, float]]]:
    """Each closed outline as the points along it."""
    pen = DecomposingRecordingPen({})
    parse_path(path, pen)
    found, points = [], []
    for name, at in pen.value:
        if name == "moveTo":
            points = [at[0]]
        elif name == "lineTo":
            points.append(at[0])
        elif name in ("curveTo", "qCurveTo"):
            hooks = [points[-1], *at]
            for step in range(1, 25):
                t, row = step / 24, hooks
                while len(row) > 1:
                    row = [tuple(a + (b - a) * t for a, b in zip(p, q)) for p, q in zip(row, row[1:])]
                points.append(row[0])
        else:
            found.append(points)
    return found


def main(assets: str, out: str) -> None:
    sheet = Image.new("RGBA", (SIDE * len(SIGNS), SIDE), (255, 255, 255, 0))
    for i, name in enumerate(SIGNS):
        svg = (Path(assets) / "fill" / f"{name}-fill.svg").read_text(encoding="utf-8")
        whole = Image.new("1", (SIDE * FINE, SIDE * FINE))
        for path in re.findall(r'\bd="([^"]+)"', svg):
            for points in outlines(path):
                one = Image.new("1", whole.size)
                # Phosphor draws on a square of 256. An outline within another is a hole.
                ImageDraw.Draw(one).polygon([(x / 256 * whole.width, y / 256 * whole.height) for x, y in points], fill=1)
                whole = ImageChops.logical_xor(whole, one)
        solid = whole.convert("L").resize((SIDE, SIDE), Image.Resampling.BOX)
        white = Image.new("RGBA", solid.size, (255, 255, 255, 0))
        white.putalpha(solid)
        sheet.paste(white, (i * SIDE, 0))
    sheet.save(out, optimize=True)


main(*sys.argv[1:])
