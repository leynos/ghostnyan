#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["pillow==12.3.0", "numpy==2.3.5", "trimesh==5.2.6"]
# ///
"""Bake Sculta scenes into recessed elevations for the district painter."""

import argparse
import subprocess
from pathlib import Path
from tempfile import TemporaryDirectory

import numpy as np
import trimesh
from PIL import Image, ImageColor, ImageDraw

COLOURS = {
    "back": "654334",
    "floor": "876453",
    "cases": "ffe2ac",
    "rims": "ab8263",
    "glass": "282334",
    "panel": "433a3b",
    "lamp": "fffac0",
    "shelf": "604237",
    "powder": "df643e",
    "post": "382733",
    "crate": "db8953",
    "belt": "59535b",
    "bins": "ad6643",
    "iron": "704638",
    "tower": "492c16",
    "plant": "281a11",
    "chimney": "150e0d",
    "ceramic": "dbc6a9",
    "base": "8f827a",
    "stone": "d7bd9e",
    "cheek": "b6977c",
    "plinth": "95715c",
    "seat": "a83538",
    "velvet": "261320",
    "dais": "723129",
    "cushion": "e85435",
    "gilt": "ffc865",
    "ribs": "5f9bb2",
    "trough": "1f4d59",
}
ROOMS = {
    "laundry": "estate1",
    "sorting": "dispatch1",
    "relay": "relay1",
    "bust": "exhibit1",
    "niche": "exhibit2",
    "loggia": "boxes1",
    "chilled": "market2",
    "glasshouse": "garden3",
    "towers": "garden4",
}


def _triangles(scene):
    """Resolve Sculta's shared geometry, including scaled instances."""
    for name in sorted(scene.graph.nodes_geometry):
        matrix, mesh = scene.graph[name]
        part = scene.geometry[mesh].copy().apply_transform(matrix)
        rgb = np.array(ImageColor.getrgb("#" + COLOURS[name]))
        for triangle, normal in zip(part.triangles, part.face_normals, strict=True):
            light = 0.47 + 0.52 * max(0, normal @ [-0.42, 0.83, 0.51])
            if name == "lamp":
                light = 1.2
            yield triangle, rgb * light


def _draw(surface, depth, points, colour):
    """Rasterize the projected triangle into a depth-tested clip rectangle."""
    a, b, c = points
    p, q = b - a, c - a
    det = p[0] * q[1] - q[0] * p[1]
    if abs(det) < 1e-6:
        return
    x0, y0 = np.maximum(0, np.floor(points.min(axis=0)[:2]).astype(int))
    x1, y1 = np.minimum(
        surface.shape[:2], np.ceil(points.max(axis=0)[:2]).astype(int) + 1
    )
    if x1 <= x0 or y1 <= y0:
        return
    y, x = np.mgrid[y0:y1, x0:x1]
    u = ((x - a[0]) * q[1] - (y - a[1]) * q[0]) / det
    v = ((y - a[1]) * p[0] - (x - a[0]) * p[1]) / det
    z = a[2] + u * p[2] + v * q[2]
    mask = (u >= -1e-5) & (v >= -1e-5) & (u + v <= 1.00001) & (z > depth[y, x])
    depth[y[mask], x[mask]] = z[mask]
    surface[y[mask], x[mask]] = colour


def _view(scene, name):
    """Undo the wall shear in advance so depth recedes along the other axis."""
    surface = np.full((224, 224, 3), 22.0)
    depth = np.full((224, 224), -np.inf)
    for triangle, colour in _triangles(scene):
        x, height, z = triangle.T
        points = np.stack((49 * (x - z), 234 - 62 * height + 49 * z, z), axis=1)
        _draw(surface, depth, points, colour)
    y, _ = np.indices(depth.shape)
    edge = np.diff(depth.clip(-2, 2), axis=1, prepend=-2) > 0.09
    surface[edge] *= 0.6
    rng = np.random.default_rng(74)
    surface += rng.normal(0, 5, depth.shape)[:, :, None]
    if name in {"laundry", "sorting"}:
        glow = np.exp(-(((y - 56) / 56) ** 2))
        surface += glow[:, :, None] * [80, 39, 5]
    if name in {"glasshouse", "chilled", "towers"}:
        surface = surface[:, :, [2, 1, 0]] * [0.63, 1.13, 1.56]
    if name == "loggia":
        surface += np.exp(-(((y - 109) / 42) ** 2))[:, :, None] * [50, 20, 11]
    image = Image.fromarray(np.clip(surface, 0, 255).astype(np.uint8))
    _detail(image, name)
    return image


def _detail(image, name):
    """Pick out hardware and reflections at the final pixel pitch."""
    p = ImageDraw.Draw(image)
    if name == "laundry":
        for x in range(49, 224, 54):
            p.arc((x - 14, 140, x + 14, 180), 187, 271, "#ffdda1", 2)
            p.line((x - 13, 114, x + 13, 114), "#bd9c74")
            p.rectangle((x + 6, 112, x + 12, 115), "#ffe08c")
    elif name == "sorting":
        for x, y in [(48, 125), (96, 141), (140, 132), (183, 142)]:
            p.line((x, y, x, y + 25), "#573637", 2)
            p.rectangle((x + 4, y + 5, x + 13, y + 11), "#fff0c9")
        for x in range(20, 214, 11):
            p.line((x, 164, x + 4, 160), "#ecc38a")
    elif name == "relay":
        for i, x in enumerate((51, 109, 167)):
            for offset in (-6, 5):
                line = [
                    (x + offset, 134),
                    (x + offset, 165 - i * 5),
                    (x + offset - 8, 176 - i * 5),
                    (0, 176 - i * 5),
                ]
                p.line(line, "#130f1c", 8)
                p.line(line, "#a33929" if i == 2 else "#646276", 3)
            p.rectangle((x - 7, 38, x + 7, 52), "#8d5d3f", "#281e25")


def main():
    """Bake all models, e.g. uv run --script tools/rooms.py --sculta sculta."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sculta", default="sculta")
    parser.add_argument(
        "--source", type=Path, default=Path(__file__).parent / "borough/patterns/rooms"
    )
    args = parser.parse_args()
    with TemporaryDirectory() as directory:
        for name, key in ROOMS.items():
            path = Path(directory) / f"{name}.glb"
            subprocess.run(
                [
                    args.sculta,
                    "eval",
                    "--strict",
                    "--scene",
                    "--out",
                    path,
                    args.source / f"{name}.sculta",
                ],
                check=True,
                timeout=30,
            )
            image = _view(trimesh.load_scene(path), name)
            image.save(args.source / f"{key}.png")


if __name__ == "__main__":
    main()
