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

# A square Sculta plate fills a three-cell wall before the 2:1 shear.
WALL_ASPECT = 168 / 192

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
    aligned = name in {"laundry", "sorting", "loggia"}
    for triangle, colour in _triangles(scene):
        x, height, z = triangle.T
        # Keep the trim 0.5 m behind the opening fixed when correcting depth.
        rise = (z + 0.5) * WALL_ASPECT - 0.5 if aligned else z
        points = np.stack((49 * (x - z), 234 - 62 * height + 49 * rise, z), axis=1)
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


def _velvet(source):
    """Bake the fabric's nap and warm grazing light into a hand-sized swatch."""
    with (
        Image.open(source / "albedo.png") as colour,
        Image.open(source / "normal.png") as normal,
        Image.open(source / "roughness.png") as roughness,
    ):
        dye = np.asarray(colour.convert("RGB"), dtype=float)
        fibres = np.asarray(normal.convert("RGB"), dtype=float) / 127.5 - 1
        rough = np.asarray(roughness.convert("L"), dtype=float) / 255
    diffuse = np.clip(fibres @ [-0.58, 0.46, 0.67], 0, 1)
    sheen = (1 - rough) * (1 - diffuse)
    lit = dye * (0.38 + 0.8 * diffuse[:, :, None])
    lit += sheen[:, :, None] * [114, 39, 21]
    return Image.fromarray(lit.clip(0, 255).astype(np.uint8))


def _tuft(chair):
    """Sew a diamond pattern into the sampled nap before trimming the corners."""
    pen = ImageDraw.Draw(chair)
    for row in range(10, 49, 14):
        for col in range(8, 33, 16):
            pen.line(
                (
                    col - 8,
                    row + 7,
                    col,
                    row,
                    col + 8,
                    row + 7,
                    col,
                    row + 14,
                    col - 8,
                    row + 7,
                ),
                "#621024",
            )
            pen.ellipse((col - 1, row - 1, col + 1, row + 1), "#360a15")
            pen.point((col, row + 1), "#e77453")


def _seat_back(image, chair, left):
    """Fit the piping and frame to a rounded velvet back."""
    _tuft(chair)
    p = ImageDraw.Draw(image)
    mask = Image.new("L", chair.size)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, 33, 53), radius=9, fill=255)
    p.rounded_rectangle(
        (left - 1, 89, left + 36, 146),
        radius=9,
        fill="#44111c",
        outline="#170e1a",
        width=2,
    )
    image.paste(chair, (left, 94), mask)
    p.rounded_rectangle(
        (left, 94, left + 33, 151), radius=9, outline="#42101c", width=2
    )
    p.arc((left + 2, 95, left + 31, 111), 176, 350, "#ec9565", 2)
    p.line((left + 1, 104, left + 1, 139), "#e79b63")
    p.line((left + 32, 103, left + 32, 140), "#a76037")


def _seat_cushion(image, cushion, left):
    """Project the seat base towards the audience along the second grid axis."""
    p = ImageDraw.Draw(image)
    reach = cushion.width - 1
    drop = round(reach * WALL_ASPECT)
    fabric = cushion.resize((cushion.width, drop + 1))
    for row in range(drop + 1):
        edge = left - round(row * reach / drop)
        image.paste(fabric.crop((0, row, fabric.width, row + 1)), (edge, 140 + row))
    p.line((left, 140, left + reach, 140), "#471322", 3)
    p.line((left + 1, 141, left + reach - 1, 141), "#c84c42")
    p.line((left + reach, 140, left, 140 + drop), "#bc443c", 2)


def _upholster(image, source):
    """Dress the four backs of the Sculta loggia in piped and tufted velvet."""
    nap = _velvet(source / "oxblood")
    p = ImageDraw.Draw(image)
    for index, left in enumerate((41, 85, 129, 172)):
        x, y = index * 21, (index * 29) % 70
        chair = nap.crop((x, y, x + 34, y + 50))
        _seat_back(image, chair, left)
        _seat_cushion(image, nap.crop((x + 7, y + 3, x + 41, y + 37)), left)
    end = 123 + round(31 * WALL_ASPECT)
    for x in (75, 119, 163):
        front = x - 31
        p.line((front, end, front, end + 16), "#301021", 5)
        p.line((front, end, front, end + 16), "#bf7947", 2)
        p.line((front, end, x, 123), "#290f1d", 8)
        p.line((front, end, x, 123), "#985128", 5)
        p.line((front, end - 2, x, 121), "#ffce7d", 2)
        p.ellipse((front - 3, end - 4, front + 4, end + 3), "#d89454", "#411920")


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
            if name == "loggia":
                _upholster(image, args.source)
            image.save(args.source / f"{key}.png")


if __name__ == "__main__":
    main()
