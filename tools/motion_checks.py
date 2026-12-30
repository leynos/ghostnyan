"""Shared pixel checks for published and freshly generated motion pages."""

import json

import numpy as np
from PIL import Image
from scipy.ndimage import label


def assert_role_markers(case, pages, art):
    """Compare every tenant motion frame with its source marker pixels."""
    people = json.loads((art / "guide.json").read_text())["people"]
    frames = json.loads((pages / "tenants.json").read_text())
    with Image.open(art / "field.png") as still, Image.open(
        pages / "tenants.png"
    ) as motion:
        case.assertEqual(motion.mode, "RGBA", "tenant atlas retains full colour")
        still = still.convert("RGBA")
        motion = motion.convert("RGBA")
        for person in people[45:53]:
            identity = person["i"]
            x, y, width, height = person["frame"]
            original = np.asarray(
                still.crop((x, y, x + width, y + height)), dtype=np.float32
            )
            red, green, blue = (original[:, :, channel] for channel in range(3))
            if identity <= 50:
                mask = (green > red * 1.18) & (green > blue * 1.32) & (green > 75)
                minimum = 4
            else:
                mask = (
                    (red > green * 1.55)
                    & (blue > green * 1.55)
                    & (red > 110)
                    & (blue > 90)
                )
                minimum = 70
                case.assertIn("magenta rosette", person["meta"])
            colours = {
                tuple(rgb) for rgb in original[mask, :3].astype(np.uint8)
            }
            for pose, (x, y, width, height, *_) in enumerate(frames[str(identity)]):
                tile = motion.crop((x, y, x + width, y + height))
                case.assertEqual(tile.getchannel("A").getextrema(), (0, 255))
                rgba = np.asarray(tile)
                sample = rgba[rgba[:, :, 3] > 0, :3]
                painted = sum(tuple(rgb) in colours for rgb in sample)
                case.assertGreaterEqual(
                    painted,
                    minimum,
                    f"marker on cast {identity} pose {pose} lost its original hue",
                )

def connected(image, rect):
    """Ignore isolated flecks, but fail a loose belt, boot or visible accessory."""
    x, y, w, h, _, _ = rect
    opaque = image[y : y + h, x : x + w] > 76
    components, count = label(opaque, np.ones((3, 3)))
    if count == 0:
        return False
    sizes = np.bincount(components.ravel())[1:]
    return sizes.sum() - sizes.max() < 16
