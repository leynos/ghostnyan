"""Solve a supporting foot and a free knee in world space before projection."""

import math
from dataclasses import dataclass

import numpy as np

# The MakeHuman default skeleton splits both thigh and calf for twist. Measure
# the joint centres across both bones, independent of body height.
THIGH = 0.49352
TOE = 0.1936
ELEVATION = math.sqrt(0.75)
TILE = math.sqrt(2.0) * 56.0


@dataclass(frozen=True)
class Camera:
    """An orthographic view with the same ground slope as a 112 × 56 tile."""

    bearing: int

    @property
    def horizontal(self):
        return math.cos(math.pi * self.bearing / 4)

    @property
    def forward(self):
        return math.sin(math.pi * self.bearing / 4)

    def project(self, point):
        """Return screen X, height above baseline and depth towards the camera."""
        x, y, z = point
        across = x * self.horizontal - y * self.forward
        along = x * self.forward + y * self.horizontal
        return np.array([across, z * ELEVATION - along / 2, along * ELEVATION + z / 2])


@dataclass(frozen=True)
class Body:
    """Length and breadth in world pixels. A reversed linkage has a rear knee."""

    height: float
    radius: float
    spread: float
    reverse: bool = False

    @property
    def ankle(self):
        return self.radius * 1.05

    @property
    def length(self):
        return self.height / ELEVATION - self.ankle + (5.0 if self.reverse else 3.0)

    def hip(self, side, load):
        return np.array([0.0, side * self.spread, (self.height - load) / ELEVATION])


def solve(hip, ankle, length, backwards=False):
    """Intersect the two joint spheres and choose the forward or rear pole."""
    axis = ankle - hip
    reach = np.linalg.norm(axis)
    first = length * THIGH
    second = length - first
    if reach < abs(second - first) or reach > length + 0.001:
        raise ValueError(f"ankle unreachable at {reach:.2f} with leg {length:.2f}")
    axis /= reach
    pole = np.array([-1.0 if backwards else 1.0, 0.0, 0.0])
    normal = pole - np.dot(pole, axis) * axis
    tangent = normal / np.linalg.norm(normal)
    at = (first**2 - second**2 + reach**2) / (2 * reach)
    bend = math.sqrt(max(0, first**2 - at**2))
    return hip + axis * at + tangent * bend


@dataclass(frozen=True)
class Track:
    """Change in ground and elevation per complete two-foot gait."""

    run: float
    rise: float
    span: float


TRACKS = {
    "pace": Track(2 * TILE, 0, 1.5),
    "rise": Track(4 * TILE / 3, 64 / ELEVATION, 1.8),
    "descend": Track(4 * TILE / 3, -64 / ELEVATION, 1.8),
    "rungs": Track(0, 64 / ELEVATION, 2.6),
}


def arc(t, span):
    """Keep world contact fixed during support and roll into a swing."""
    if t < span:
        return -t / 12, 0.0
    if t > 12 - span:
        return 1 - t / 12, 0.0
    progress = (t - span) / (12 - 2 * span)
    advance = progress**2 * (3 - 2 * progress)
    lift = math.sin(math.pi * progress) ** 2
    return advance - t / 12, lift


def step(body, track, frame, side):
    """Place the shoe relative to the travelling root and lift it over the tread."""
    # Small survey machines take two strides over the distance of one patrol step.
    cadence = 2 if body.height < 30 else 1
    t = (cadence * frame + (6 if side < 0 else 0)) % 12
    progress, lift = arc(t, track.span)
    forward = track.run * progress / cadence
    high = track.rise * progress / cadence
    clearance = min(14, body.height * 0.32)
    if track.run == 0:
        forward = 10 - 8 * lift
        clearance = 5
    if track.rise:
        high += min(body.height * 0.21, 10) * math.sin(t * math.pi / 6) ** 2 * lift
    high += body.ankle + clearance * lift
    return np.array([forward, side * body.spread, high])


def supporting_height(body, targets, load):
    """Set one pelvis height that both legs can reach without extending a bone."""
    heights = [(body.height - load) / ELEVATION]
    for side, ankle in targets.items():
        hip = body.hip(side, 0)
        lateral = sum((hip[:2] - ankle[:2]) ** 2)
        if lateral >= body.length**2:
            raise ValueError("stride exceeds horizontal reach")
        heights.append(ankle[2] + math.sqrt(body.length**2 - lateral) - 0.02)
    return min(heights)


def legs(body, targets, load):
    """Return the pelvis drop and the two full three-dimensional linkages."""
    altitude = supporting_height(body, targets, load)
    lowered = body.height - altitude * ELEVATION
    joints = {}
    for side, ankle in targets.items():
        hip = body.hip(side, lowered)
        knee = solve(hip, ankle, body.length, body.reverse)
        joints[side] = (hip, knee, ankle)
    return lowered, joints
