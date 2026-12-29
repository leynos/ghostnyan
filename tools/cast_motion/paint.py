"""Rasterize the projected links and joint sleeves of a small articulated figure."""

import math
from dataclasses import dataclass

import numpy as np
from PIL import Image, ImageDraw

from .stride import TOE

ORIGIN = (112, 155)
SIZE = (224, 208)
INK = (18, 15, 23)


def point(x, height):
    """Use positive height above the floor throughout the wardrobe registrations."""
    return round(ORIGIN[0] + x), round(ORIGIN[1] - height)


def board():
    return Image.new("RGBA", SIZE)


def place(mark):
    x, y = point(*mark[:2])
    return np.array([x, y, mark[2]])


def piece(source, loop):
    """Cut a rigid accessory along the authored seam."""
    matte = Image.new("L", SIZE)
    ImageDraw.Draw(matte).polygon([point(*pair) for pair in loop], fill=255)
    result = board()
    result.paste(source, mask=matte)
    return result


def turn(source, anchor, degrees, displacement=(0, 0)):
    """Keep a painted joint pinned when rotating an attachment around it."""
    if abs(degrees) < 0.01:
        return source.copy() if displacement == (0, 0) else shift(source, *displacement)
    return source.rotate(
        degrees, Image.Resampling.BICUBIC, center=point(*anchor), translate=displacement
    )


def shift(source, x, y):
    image = board()
    image.paste(source, (round(x), round(y)))
    return image


def sample(image, start, end, radius):
    """Read an armour strip along a segment selected in an unobstructed pose."""
    a, b = [np.array(point(*p)) for p in (start, end)]
    height = round(np.linalg.norm(b - a))
    tangent = (b - a) / max(height, 1)
    across = np.array([tangent[1], -tangent[0]])
    column, row = np.meshgrid(np.arange(-radius, radius + 1), np.arange(height + 1))
    u, v = (
        a[:, None, None] + tangent[:, None, None] * row + across[:, None, None] * column
    )
    rgba = np.asarray(image)[v.round().astype(int), u.round().astype(int)]
    rgb = np.where(rgba[:, :, 3, None] >= 70, rgba[:, :, :3], INK)
    return rgb.astype(float)


@dataclass(frozen=True)
class Fabric:
    thigh: np.ndarray
    shin: np.ndarray
    cap: np.ndarray
    boot: np.ndarray

    @classmethod
    def scan(cls, image, body, marks):
        """Keep the knee cap upright as the two long bones meet beneath it."""
        hip, knee, ankle = marks
        size = round(body.radius * 0.86)
        x, y = knee
        u, v = ankle
        return cls(
            sample(image, hip, knee, size),
            sample(image, knee, ankle, size),
            sample(image, (x, y + size), (x, y - size), size),
            sample(image, (u, v + 1), (u, v - 6), size),
        )


class Surface:
    """Paint the nearer sleeve at crossing knees, including the order within each leg."""

    def __init__(self):
        self.depth = np.full(SIZE[::-1], -1000.0)
        self.colour = np.zeros((*SIZE[::-1], 4), np.uint8)

    def link(self, ends, radii, material, light=1.0):
        """Project tapered armour, capping each end with a round joint."""
        a, b = (place(mark) for mark in ends)
        thickness = math.ceil(max(radii)) + 1
        left, top = np.minimum(a[:2], b[:2]).astype(int) - thickness
        right, bottom = np.maximum(a[:2], b[:2]).astype(int) + thickness + 1
        if not all((left >= 0, top >= 0, right <= SIZE[0], bottom <= SIZE[1])):
            raise ValueError(f"unregistered joint {a} to {b}")
        rect = np.s_[top:bottom, left:right]
        y, x = np.mgrid[top:bottom, left:right]
        dx, dy, dz = b - a
        extent = max(1, dx * dx + dy * dy)
        distance = ((x - a[0]) * dx + (y - a[1]) * dy) / extent
        t = np.clip(distance, 0, 1)
        lateral = ((x - a[0]) * dy - (y - a[1]) * dx) / math.sqrt(extent)
        radius = radii[0] + (radii[1] - radii[0]) * t
        length = np.hypot(x - a[0] - t * dx, y - a[1] - t * dy)
        normal = np.sqrt(np.maximum(radius**2 - length**2, 0))
        depth = a[2] + t * dz + normal
        valid = (length <= radius) & (depth > self.depth[rect])
        h, w = material.shape[:2]
        index = np.clip(0.5 + lateral / (2 * radius), 0, 1)
        pixels = material[
            (t * (h - 1)).round().astype(int), (index * (w - 1)).round().astype(int)
        ]
        shade = (0.72 + 0.35 * normal / radius - 0.09 * lateral / radius) * light
        rgb = np.clip(pixels * shade[:, :, None], 0, 255)
        rgb[length > radius - 0.93] = INK
        self.depth[rect][valid] = depth[valid]
        self.colour[rect][valid, :3] = rgb[valid]
        self.colour[rect][valid, 3] = 255

    def shoe(self, camera, ankle, body, material):
        """Project the sole and toe from the world direction of the walker."""
        fabric, shade = material
        radius = body.radius
        sole = ankle + [0, 0, -body.ankle * 0.56]
        lift = min(max(0.0, ankle[2] - body.ankle) / 13, 1.0)
        pitch = lift * max(0.0, min(1.0, (13 - ankle[0]) / 22))
        reach = body.length * TOE * (1 - 0.35 * pitch)
        heel = camera.project(sole - [radius * 0.34, 0, 0])
        tip = camera.project(sole + [reach, 0, -pitch * reach])
        boot = fabric.boot * (0.83 if body.reverse else 0.57)
        self.link((heel, tip), (radius * 0.97, radius * 0.8), boot, shade)
        offset = np.array([0, -radius * 0.46, radius * 0.48])
        self.link(
            (heel + offset, tip + offset), (radius * 0.52, radius * 0.41), boot, 0.72
        )
        if body.reverse:
            for toe in (-1, 1):
                claw = camera.project(sole + [reach * 1.25, toe * radius, -1])
                self.link((heel, claw), (radius * 0.56, 1.7), fabric.shin, shade)

    def leg(self, body, camera, joints, fabric):
        """Render a complete limb before adding the attached gear."""
        radius = body.radius
        hip, knee, ankle = [camera.project(v) for v in joints]
        shade = 0.68 if knee[2] < 6 else 0.9
        self.link((hip, knee), (radius * 1.13, radius * 0.86), fabric.thigh, shade)
        self.link((knee, ankle), (radius, radius * 0.78), fabric.shin, shade)
        centre = knee + camera.project([0 if body.reverse else 2, 0, 0])
        half = np.array([0, radius * 0.31, 0])
        self.link(
            (centre + half, centre - half), (radius, radius * 0.85), fabric.cap, shade
        )
        self.shoe(camera, joints[-1], body, (fabric, shade))

    def raster(self):
        return Image.fromarray(self.colour)
