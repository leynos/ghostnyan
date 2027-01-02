"""Fit ornamental PixelLab surfaces to the structural grid at bake time."""

import numpy as np
from PIL import Image, ImageDraw


def _canopy(tiles):
    """Map the three visible beam seats to a four-cell square under the ridge."""
    y, x = np.indices((524, 830))
    # Keep the original swept tips. Straighten the ridge from (296,110)
    # to (532,0) and seat the beam corners at (191,411) and (639,411).
    u = np.interp(x, [0, 191, 415, 639, 829], [0, 178, 411, 649, 829])
    ridge = np.interp(x, [0, 298, 532, 829], [0, -7, 0, 0])
    beam = np.interp(x, [0, 191, 415, 639, 829], [0, -17, 0, -14, 0])
    blend = np.clip((y - 110) / 270, 0, 1)
    v = y + ridge * (1 - blend) + beam * blend
    return Image.fromarray(
        np.asarray(tiles)[np.maximum(0, v.round().astype(int)), u.round().astype(int)]
    )


def _surround(stone):
    """Let the chamber's hinged grille show through the portico's jambs."""
    p = ImageDraw.Draw(stone)
    p.polygon(
        [
            (118, 307),
            (119, 158),
            (130, 143),
            (146, 142),
            (168, 157),
            (180, 182),
            (180, 331),
        ],
        (0, 0, 0, 0),
    )
    return stone


def build(source, output):
    """Rebuild the fittings, e.g. build(patterns / 'joinery', scenery)."""
    with Image.open(source / "pagodaroof.png") as roof:
        _canopy(roof.convert("RGBA")).save(output / "p.pagodaroof.png")
    with Image.open(source / "portico.png") as arch:
        _surround(arch.convert("RGBA")).save(output / "p.portico.png")
    with Image.open(source / "sarcophagus.png") as exhibit:
        exhibit.crop((0, 0, 57, 148)).save(output / "p.sarcophagus.png")
    with Image.open(source / "lookout.png") as balcony:
        panel = balcony.convert("RGBA")
        ImageDraw.Draw(panel).polygon(
            [(0, 168), (62, 205), (166, 153), (166, 244), (0, 244)], (0, 0, 0, 0)
        )
        panel.crop((0, 0, 167, 206)).resize((250, 309), Image.Resampling.NEAREST).save(
            output / "p.lookout.png"
        )
