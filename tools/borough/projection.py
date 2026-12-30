"""Measure oblique strokes and register a PixelLab candidate to two screen axes."""

from dataclasses import dataclass
from math import atan, ceil, degrees, radians, tan

import cv2
import numpy as np
from PIL import Image, ImageEnhance

IDEAL = degrees(atan(0.5))


@dataclass(frozen=True)
class Edges:
    """Compound evidence from parallel strokes on one face, e.g. a car sill."""

    angle: float
    length: int

    def reliable(self, width):
        """Ignore weak marks and non-floor lines such as the legs of a tower."""
        return self.length >= max(40, width * 0.3) and 17 <= abs(self.angle) <= 36

    def slope(self, sign, width):
        """Keep an unmeasured axis at 2:1 and allow for subpixel raster noise."""
        if not self.reliable(width) or abs(abs(self.angle) - IDEAL) < 0.65:
            return sign * 0.5
        return tan(radians(self.angle))


def _mode(angles, lengths):
    """Locate the direction with the most nearby support, weighted by length."""
    if len(angles) < 2:
        return Edges(0, 0)
    bins = np.rint(angles * 4).astype(int) + 360
    histogram = np.bincount(bins, weights=lengths, minlength=721)
    tent = 16 - np.abs(np.arange(-16, 17))
    peak = (np.argmax(np.convolve(histogram, tent, mode="same")) - 360) / 4
    nearby = abs(angles - peak) < 4
    weight = lengths[nearby]
    return Edges(
        round(float(np.average(angles[nearby], weights=weight)), 1),
        round(float(weight.sum())),
    )


def measure(image):
    """Find signed angles in screen space, e.g. (−26.6°, +26.6°) for a crate."""
    pixels = np.asarray(image.convert("RGBA"))
    grey = cv2.cvtColor(pixels, cv2.COLOR_RGBA2GRAY)
    grey[pixels[:, :, 3] < 70] = 128
    lines = cv2.createLineSegmentDetector(cv2.LSD_REFINE_STD).detect(grey)[0]
    if lines is None:
        return Edges(0, 0), Edges(0, 0)
    dx, dy = (lines[:, 0, 2:] - lines[:, 0, :2]).T
    length = np.hypot(dx, dy)
    slope = (np.degrees(np.arctan2(dy, dx)) + 90) % 180 - 90
    useful = (length >= max(10, min(40, image.width * 0.09))) & (abs(slope) < 68)
    return tuple(
        _mode(slope[face], length[face])
        for face in (useful & (slope < 0), useful & (slope >= 0))
    )


def prepare(image):
    """Remove empty margin and grade raw Pixen output to the district palette."""
    rgba = image.convert("RGBA")
    bounds = rgba.getbbox()
    if bounds is None:
        raise ValueError("empty candidate")
    colour = ImageEnhance.Color(rgba.crop(bounds)).enhance(0.76)
    return ImageEnhance.Brightness(colour).enhance(0.86)


def rectify(image, planes):
    """Map measured slopes onto ±0.5 with one vertical shear, preserving uprights."""
    left, right = planes
    if not (-1 < left < -0.2 and 0.2 < right < 1):
        raise ValueError("measure the two receding edges, left then right")
    if (left, right) == (-0.5, 0.5):
        return image
    stretch = 1 / (right - left)
    shear = 0.5 - stretch * right
    shift = max(0, -shear * image.width)
    rows = ceil(image.height * stretch + image.width * abs(shear))
    adjusted = image.transform(
        (image.width, rows),
        Image.Transform.AFFINE,
        (1, 0, 0, -shear / stretch, 1 / stretch, -shift / stretch),
        Image.Resampling.BICUBIC,
    )
    return adjusted.crop(adjusted.getbbox())


def fit(image, width, axis, angles=None):
    """Rectify only known faces and preserve the aspect of curved profiles."""
    if axis == "q":
        corrected = image
    elif angles is not None:
        corrected = rectify(image, [tan(radians(deg)) for deg in angles])
    else:
        left, right = measure(image)
        corrected = rectify(
            image, (left.slope(-1, image.width), right.slope(1, image.width))
        )
    if width == corrected.width:
        return corrected
    height = max(1, round(corrected.height * width / corrected.width))
    return corrected.resize((width, height), Image.Resampling.LANCZOS)
