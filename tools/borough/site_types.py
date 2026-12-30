"""Value types for Site geometry and decoration authoring."""

from typing import NamedTuple


class PropStyle(NamedTuple):
    """Size, height and light for one fitting; e.g. PropStyle(size=(3, 2))."""

    size: tuple[int, int] = (1, 1)
    height: int = 2
    light: str | None = None


class WallRun(NamedTuple):
    """Three-cell bay count and direction; e.g. WallRun(4, side=True)."""

    count: int = 1
    side: bool = False


class FenceRun(NamedTuple):
    """Fence length and finish; e.g. FenceRun(7, style="mesh")."""

    count: int
    side: bool = False
    style: str = "mesh"
