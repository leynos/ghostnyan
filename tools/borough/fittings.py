"""Share artist-approved furniture axes between the importer and Voxel Forge."""

from collections import defaultdict
from dataclasses import dataclass
from functools import cache
from hashlib import sha256
from pathlib import Path

from .mounts import pivot

ROOT = Path(__file__).parent
SCENERY = ROOT.parents[1] / "examples/tenement/district/scenery"


@dataclass(frozen=True)
class Fitting:
    """A reviewed cutout, e.g. a bench whose seat slopes down to the left (y)."""

    width: int
    height: int
    axis: str
    pixels: str

    def __post_init__(self):
        if min(self.width, self.height) < 1 or self.axis not in {"x", "y", "b", "q"}:
            raise ValueError(f"invalid registration: {self}")

    def faces(self, size):
        """Mirror a y-aligned bench on a 3 × 1 plinth, never on a 1 × 3."""
        a, b = size
        return (a > b and self.axis == "y") or (b > a and self.axis == "x")

    def receipt(self, key, uses):
        """Emit one candidate line for an artist to sign off after inspection."""
        framesize = (
            (self.height, self.height)
            if key == "torrent"
            else (self.width, self.height)
        )
        left, top = pivot(key, framesize)
        poses = sorted(f"{'-' if flip else ''}{w}x{h}" for (w, h), flip in uses)
        stamp = f"{key} {self.width} {self.height} {self.axis} {self.pixels}"
        return f"{stamp} {left},{top} {','.join(poses) or 'spare'}"


def signature(image, axis):
    """Fingerprint actual pixels, so a PNG encoder change leaves the review valid."""
    return Fitting(
        *image.size, axis, sha256(image.convert("RGBA").tobytes()).hexdigest()[:20]
    )


@cache
def register():
    """Read the two halves of the kit, e.g. register()['sofa'].axis."""
    stock = {}
    for part in ("a-l", "m-z"):
        for row in (ROOT / f"fittings-{part}.txt").read_text().splitlines():
            name, w, h, axis, pixels, *_ = row.split()
            if name in stock:
                raise ValueError(f"duplicate review: {name}")
            stock[name] = Fitting(int(w), int(h), axis, pixels)
    return stock


def validate(root, stock):
    """Refuse new, changed or missing cutouts before paint.py updates the index."""
    issues = []
    found = set()
    for path in sorted(root.glob("p.*.png")):
        key = path.stem.removeprefix("p.")
        found.add(key)
        if issue := _cutout_issue(path, stock.get(key)):
            issues.append(issue)
    issues.extend("missing " + key for key in sorted(stock.keys() - found))
    if issues:
        raise ValueError("Run tools/qualify.py before indexing: " + ", ".join(issues))


def _cutout_issue(path, item):
    """Compare the reviewed dimensions and raw pixels of one cutout."""
    from PIL import Image

    key = path.stem.removeprefix("p.")
    if item is None:
        return "unreviewed " + key
    with Image.open(path) as image:
        if signature(image, item.axis) != item:
            return "changed " + key
    return None


def placement(name, size):
    """Return key and shared registration, e.g. ('-p.pew', '@2x1') for a pew."""
    key = name if "." in name or name == "service" else "p." + name
    if not key.lstrip("-").startswith("p."):
        return key, ""
    fitting = register()[key.lstrip("-").removeprefix("p.")]
    if not key.startswith("-") and fitting.faces(size):
        key = "-" + key
    width, height = size
    return key, f"@{width}x{height}" if size != (1, 1) else ""


def span(text):
    """Reject an empty or out-of-bounds reservation, e.g. 4x0."""
    a, b = map(int, text.split("x"))
    if not 1 <= a <= 29 or not 1 <= b <= 21:
        raise ValueError("footprint exceeds district")
    return a, b


def _missing_module(name, names):
    """Only named modules in a supplied asset registry may be reserved."""
    return names is not None and "." in name and name not in names


def _reservation(line, stage, names):
    """Read one stamped fitting and reject unknown named modules."""
    key, _, size = line.split()[0].lstrip("+:").partition("@")
    name = key.lstrip("-")
    kind, _, panel = name.partition(".")
    if kind in {"door", "cut", "breach"}:
        name = "w." + panel
    if _missing_module(name, names):
        raise ValueError(f"stage {stage}: missing module {name}")
    if not name.startswith("p."):
        return None
    return name[2:], (span(size or "1x1"), key.startswith("-"))


def reservations(source=SCENERY.parents[1] / "play/sections", names=None):
    """Sample every distinct orientation and footprint, including mirrored props."""
    sites = defaultdict(dict)
    for stage, section in enumerate(source.read_text().split("\n\n"), 1):
        for line in section.splitlines()[63:]:
            found = _reservation(line, stage, names)
            if found is not None:
                name, shape = found
                sites[name].setdefault(shape, stage)
    return sites


def certificates(stock, sites):
    """Propose receipts for review, including mirroring, span and contact point."""
    rows = {"a-l": [], "m-z": []}
    for name, spec in sorted(stock.items()):
        part = "a-l" if name < "m" else "m-z"
        rows[part].append(spec.receipt(name, sites.get(name, {})))
    return rows


def check_uses(batches, root=ROOT):
    """Require a fresh comparison if a plinth or pivot changes before indexing."""
    for part, lines in batches.items():
        previous = (root / f"fittings-{part}.txt").read_text().splitlines()
        changed = set(previous).symmetric_difference(lines)
        if changed:
            keys = ", ".join(sorted({line.split()[0] for line in changed}))
            raise ValueError(f"review with tools/qualify.py sweep: {keys}")
