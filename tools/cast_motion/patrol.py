"""Apply the patrol clock to each registered suit, weapon and linkage."""

import math
from functools import cache

import numpy as np
from PIL import Image, ImageChops, ImageEnhance, ImageFilter

from .firing import release
from .paint import Surface, point, turn
from .reference import beats
from .stride import ELEVATION, TRACKS, Camera, legs, step, supporting_height
from .wardrobe import SUITS, source

CYCLES = {"pace": 16, "rise": 18, "descend": 18, "rungs": 22}
LINKS = {"rise": 7, "descend": 3, "rungs": 7}
ACTIONS = {"fire": 8, "hurt": 8, "down": 11, "reach": 6, "radio": 6}


@cache
def armour(name):
    return SUITS[name].fabric(name)


@cache
def jacket(name, view):
    return SUITS[name].jacket(name, view)


def clean(source_image, cutout):
    """Remove an attachment without a coloured fringe on the stationary part."""
    output = source_image.copy()
    output.putalpha(ImageChops.subtract(output.getchannel("A"), cutout.getchannel("A")))
    return output


def stance(name, camera, targets, load):
    """Solve both legs together and return a surface, ready to carry the belt."""
    body = SUITS[name].body
    lowered, joints = legs(body, targets, load)
    surf = Surface()
    ends = tuple(camera.project(joints[side][0]) for side in (-1, 1))
    surf.link(ends, (body.radius * 1.1,) * 2, armour(name).thigh, 0.62)
    for chain in joints.values():
        surf.leg(body, camera, chain, armour(name))
    return surf.raster(), lowered


def lift_and_roll(name, view, action, motion):
    """Counterbalance the planted foot while keeping both hands on the grip."""
    tick, lowered = motion
    suit = SUITS[name]
    body = suit.body
    camera = Camera(view)
    phase = tick * math.pi / (3 if name == "31" else 6)
    extension = beats(suit.role).advance
    roll = math.cos(phase) * min(2.1, extension * 0.07)
    lean = {"rise": 9.0, "descend": -3.0, "rungs": 6.0}.get(action, 5.0)
    if body.reverse:
        lean *= 0.55
    angle = (
        -camera.horizontal * (lean + 1.75 * math.sin(phase * 2)) + camera.forward * roll
    )
    x = round(-camera.forward * roll * 0.84)
    y = round(lowered + camera.horizontal * math.sin(phase) * 0.83)
    return turn(jacket(name, view), (0, body.height), angle, (x, y))


def spring(samples, phase):
    """Sample the measured twelve-pose take at the continuous travel phase."""
    phase %= len(samples)
    a = math.floor(phase)
    b = (a + 1) % len(samples)
    return samples[a] + (phase - a) * (samples[b] - samples[a])


def feet(body, action, tick):
    """Place the two ankles relative to a single travelling pivot."""
    return {side: step(body, TRACKS[action], tick, side) for side in (-1, 1)}


@cache
def weight_curve(name, action):
    """Anticipate a change of support instead of snapping down on contact."""
    suit = SUITS[name]
    body = suit.body
    timing = beats(suit.role)
    count = CYCLES[action]
    drops = []
    for sample in range(count):
        tick = sample * 12 / count
        load = (
            spring(timing.spring, tick)
            if action == "pace"
            else spring(timing.climb, tick) + 2.5
        )
        reach = supporting_height(body, feet(body, action, tick), load)
        drops.append(body.height - reach * ELEVATION)

    # Both directions matter. Meet the depth required at every stance while
    # limiting the drop or rise to 2.5 pixels per tick across the loop seam.
    curves = [np.roll(drops, n) - 2.5 * min(n, count - n) for n in range(count)]
    return np.maximum.reduce(curves)


def gait(name, view, action, frame):
    """Keep the ground contact precise even between measured spring samples."""
    body = SUITS[name].body
    camera = Camera(view)
    tick = frame * 12 / CYCLES[action]
    load = weight_curve(name, action)[frame]
    ink, lowered = stance(name, camera, feet(body, action, tick), load)
    if action == "rungs" and not body.reverse:
        from .rungs import climb

        jacket_art = climb(name, tick, lowered)
    else:
        jacket_art = lift_and_roll(name, view, action, (tick, lowered))
    ink.alpha_composite(jacket_art)
    return ink


def ground_coat(kit):
    """Gather the hem against the floor without lifting the belt off the hips."""
    floor = point(0, -9)[1]
    bounds = kit.getbbox()
    if not bounds or bounds[3] <= floor:
        return kit
    crease = floor - 9
    folded = kit.crop((0, crease, kit.width, bounds[3]))
    kit.paste((0, 0, 0, 0), (0, crease, kit.width, kit.height))
    kit.paste(folded.resize((kit.width, 9), Image.Resampling.BOX), (0, crease))
    return kit


def fall(name, view, tick):
    """Drop onto one knee, fold the rear leg and pitch over the loaded side."""
    suit = SUITS[name]
    camera = Camera(view)
    body = suit.body
    timing = beats(suit.role)
    weight = timing.sink[tick]
    if weight <= 0:
        return source(name, view)
    spread = body.spread
    reach = body.length
    targets = {
        -1: np.array([reach * 0.39 * weight + 2, -spread, body.ankle]),
        1: np.array([-reach * 0.54 * weight - 2, spread, body.ankle]),
    }
    load = body.height * weight * (0.67 if body.reverse else 0.57)
    ink, lowered = stance(name, camera, targets, load)
    roll = 0 if body.reverse else 15 * camera.forward
    angle = (roll - camera.horizontal * (11 if body.reverse else 37)) * weight
    kit = turn(jacket(name, view), (0, body.height), angle, (0, round(lowered)))
    ink.alpha_composite(ground_coat(kit))
    return ImageEnhance.Brightness(ink).enhance(1 - 0.38 * weight)


def gesture(action, timing, tick):
    """Return pitch, forward offset, vertical shift and lateral roll."""
    if action == "fire":
        raise_stock = timing.lift[tick]
        kick = (0, 0, 0, 0.4, 1, 0.55, 0.23, 0)[tick]
        return (
            3 * raise_stock + 5 * kick,
            2 * raise_stock - 3 * kick,
            -2 * raise_stock,
            kick,
        )
    if action == "hurt":
        impact = timing.kick[tick]
        return (13 * impact, -2 * impact, 4 * impact, -5 * impact)
    portion = tick / 5
    if action == "reach":
        return -9 * portion, 3 * portion, 2 * portion, 2 * portion
    if action == "radio":
        return -4 * portion, 0, 2 * portion, -3 * portion
    raise ValueError(f"no gesture {action}")


@cache
def belt(name, view):
    """Leave seven pixels of dark backing along the actual belt and cloak seam."""
    return join(source(name, view), jacket(name, view))


def join(art, torso):
    """Derive the overlap from the same key so a raised pistol leaves no stub."""
    lower = clean(art, torso)
    overlap = lower.getchannel("A").filter(ImageFilter.MaxFilter(15))
    seam = ImageEnhance.Brightness(torso).enhance(0.60)
    seam.putalpha(ImageChops.multiply(torso.getchannel("A"), overlap))
    lower.alpha_composite(seam)
    return lower


def brace(name, view, tick, key):
    """A raised buttstock rests before the strongest recoil of the PixelLab take."""
    art, pitch, drop = key
    if pitch == 0:
        return art
    suit = SUITS[name]
    camera = Camera(view)
    kick = beats(suit.role).lift[tick]
    offset = (round(-3 * kick * camera.horizontal), round(drop - kick * camera.forward))
    top = suit.jacket(name, view, art)
    pivot = (0, suit.body.height + 9)
    base = join(art, top)
    pitch = pitch * 0.48 if suit.role == "shield" else pitch
    base.alpha_composite(turn(top, pivot, pitch * camera.horizontal, offset))
    return base


def act(name, view, action, tick):
    """Carry the torso and readied weapon together around the waist pivot."""
    if action == "down":
        return fall(name, view, tick)
    if action == "fire" and (key := release(name, view, tick)):
        return brace(name, view, tick, key)
    suit = SUITS[name]
    camera = Camera(view)
    angle, forward, drop, roll = gesture(action, beats(suit.role), tick)
    facing = camera.horizontal
    angle = angle * facing + roll * camera.forward
    offset = (round(forward * facing), round(drop + forward * camera.forward / 2))
    if abs(angle) < 0.01 and offset == (0, 0):
        return source(name, view)
    torso = jacket(name, view)
    legs_only = belt(name, view).copy()
    pivot = (0, suit.body.height)
    legs_only.alpha_composite(turn(torso, pivot, angle, offset))
    return legs_only


def perform(name, view, action, tick):
    if action in LINKS and view != LINKS[action]:
        raise ValueError("wrong approach to a vertical link")
    if name == "35b":
        from .rotors import hover

        phase = tick * 12 / CYCLES[action] if action in CYCLES else tick
        return hover(view, action, phase)
    if action in TRACKS:
        return gait(name, view, action, tick)
    return act(name, view, action, tick)
