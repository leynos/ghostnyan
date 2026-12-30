"""Turn a measured set of DBSP changes and a passing Bevy scenario into diagrams."""

from film import GOLD, INK, MINT, PAPER, RED, TypeStyle, label, ramp
from PIL import ImageDraw

from .plates import IRON, VIOLET, bar, isolate, paper, still
from .printwork import (
    BANDS,
    CREW,
    SLATE,
    STEEL,
    bars,
    headline,
    portrait,
)


def _crosshair(p, x, y, colour):
    """Draw the small four-way targeting icon beside a valid shot."""
    p.ellipse((x - 18, y - 18, x + 18, y + 18), outline=colour, width=4)
    for dx, dy in [(1, 0), (0, 1)]:
        p.line((x - dx * 28, y - dy * 28, x + dx * 28, y + dy * 28), colour, 3)


def _row(im, n, i, active):
    """Keep the four sightings fixed when the weapon input disappears."""
    p = ImageDraw.Draw(im)
    y = 338 + n * 139
    colour = BANDS[n]
    t = ramp((i - 9 - 13 * n) / 15)
    x = 79 - round(570 * (1 - t))
    p.rectangle((x, y, x + 489, y + 117), SLATE)
    im.paste(portrait(CREW[n], 148, 118), (x, y))
    p.rectangle((x, y, x + 9, y + 117), colour)
    headline(
        im, (x + 178, y + 26), CREW[n], TypeStyle(69, PAPER, mono=False, limit=254)
    )
    if i < 74:
        return
    v = y + 59
    p.line((567, v, 672, v), IRON, 5)
    if i < 117:
        return
    ink = MINT if active else IRON
    p.line((1168, v, 1372, v), ink, 6)
    if active:
        dx = (i * 5 + 30 * n) % 186
        p.line((1171 + dx, v, 1187 + dx, v), PAPER, 7)
    x = 1371 + round(600 * (1 - ramp((i - 130 - n * 7) / 18)))
    if not active:
        x += round(600 * ramp((i - 248 - n * 7) / 21))
    _crosshair(p, x + 38, v, MINT if active else RED)
    label(
        im,
        (x + 91, v - 19),
        "FIRE ON " + CREW[n],
        TypeStyle(35, PAPER, mono=True, limit=368),
    )
    if not active:
        p.line((x + 2, v + 30, x + 429, v - 30), RED, 6)


def join(case, i):
    """Replay the net shield delta from one completed arbitration to the next."""
    im = paper().copy()
    active = i < 238
    report = case.before if active else case.after
    headline(
        im, (51, 144), "FOUR SIGHTINGS", TypeStyle(105, PAPER, mono=False, limit=972)
    )
    label(im, (85, 276), "PROPOSED SHOTS", TypeStyle(29, STEEL, mono=True, limit=1320))
    for n in range(report["proposed"]["shoot"]):
        _row(im, n, i, active)
    _join_weapon(im, i, active)
    _join_result(im, i, report, active)
    label(
        im,
        (81, 933),
        "JOIN KEYS    /    DEFENDER + REQUIRED ABILITY",
        TypeStyle(26, STEEL, mono=True, limit=1320),
    )
    return im


def _join_weapon(im, i, active):
    """Reveal the shield and its required rifle fact."""
    p = ImageDraw.Draw(im)
    if i >= 68:
        label(
            im,
            (703, 276),
            "DBSP   /   MATCH",
            TypeStyle(29, GOLD, mono=True, limit=1320),
        )
        p.rectangle((672, 338, 1169, 872), "#192737", outline=IRON, width=4)
        bar(im, (699, 368), (415, 69), GOLD)
        label(
            im, (739, 387), "UNIT   SHIELD", TypeStyle(32, INK, mono=True, limit=1320)
        )
        still(im, "shield", (1, 3), (916, 783))
    if i >= 113:
        colour = MINT if active else RED
        p.line((698, 754, 1146, 754), colour, 3)
        label(
            im,
            (722, 790),
            "RIFLE    READY" if active else "RIFLE    LOST",
            TypeStyle(39, colour, mono=True, limit=394),
        )
        if not active:
            bar(im, (1191, 574), (145, 56), RED)
            label(im, (1206, 591), "GUN -1", TypeStyle(27, INK, mono=True, limit=1320))


def _join_result(im, i, report, active):
    """Reveal the admitted count and remaining options."""
    colour = MINT if active else RED
    if i >= 130:
        label(
            im,
            (1387, 276),
            "ALLOWED SHOTS",
            TypeStyle(29, STEEL, mono=True, limit=1320),
        )
        label(
            im, (1444, 138), f"{report['admitted']['shoot']:02}", TypeStyle(116, colour)
        )
        label(im, (1638, 179), "/ 04", TypeStyle(35, STEEL, mono=True, limit=1320))
    if i >= 292:
        removed = report["removed"]["shoot"]
        headline(
            im, (1402, 377), f"-{removed}", TypeStyle(230, RED, mono=False, limit=1280)
        )
        label(
            im,
            (1418, 610),
            "SHOTS REMOVED",
            TypeStyle(36, PAPER, mono=True, limit=1320),
        )
        if i >= 324:
            _remaining_options(im, i, report["admitted"])


def _remaining_options(im, i, options):
    """Print admitted non-shot alternatives after the retraction."""
    for n, (key, name) in enumerate(
        [("step", "MOVES"), ("report", "CALL"), ("wait", "WAIT")]
    ):
        if i > 325 + 17 * n:
            label(
                im,
                (1423, 697 + 56 * n),
                f"{options[key]:02}    {name}",
                TypeStyle(33, MINT, mono=True, limit=1320),
            )


def radio(frame, case, i):
    """Distinguish the NPC's reasoning trace from a contact in the player's HUD."""
    im = paper().copy()
    p = ImageDraw.Draw(im)
    headline(
        im,
        (57, 151),
        "THE RADIO STILL WORKS",
        TypeStyle(104, PAPER, mono=False, limit=1320),
    )
    label(
        im,
        (80, 292),
        "RUST PLANNER   /   RANK THE LEGAL ORDERS",
        TypeStyle(30, GOLD, mono=True, limit=1320),
    )
    options = case.after["admitted"]
    for n, (key, name) in enumerate(
        [("step", "MOVE"), ("wait", "WAIT"), ("report", "REPORT")]
    ):
        y = 397 + n * 132
        chosen = n == 2 and i >= 53
        bar(im, (73, y), (465, 109), GOLD if chosen else SLATE)
        label(
            im, (106, y + 21), name, TypeStyle(75, INK if chosen else PAPER, limit=287)
        )
        label(
            im,
            (425, y + 37),
            f"{options[key]:02}",
            TypeStyle(38, INK if chosen else STEEL, mono=True, limit=1320),
        )
    # The recipient is visible in the privileged trace alone.
    source = isolate(frame, (903, 264), (454, 458), 168)
    im.paste(source, (635, 345))
    p.line((635, 805, 1089, 805), GOLD, 5)
    label(
        im, (678, 852), "SHIELD  /  GAME", TypeStyle(31, PAPER, mono=True, limit=1320)
    )
    if i >= 49:
        still(im, "walker", (3, 4), (1608, 811))
        label(
            im,
            (1412, 852),
            "LOADER  /  TRACE",
            TypeStyle(31, PAPER, mono=True, limit=1320),
        )
        x = 1104
        for ring in range(3):
            size = 75 + ((i - 49 + ring * 21) % 66) * 3
            p.arc((x - size, 545 - size, x + size, 545 + size), 326, 394, MINT, 7)
    if i >= 110:
        bar(im, (1344, 246), (474, 70), MINT)
        label(
            im, (1385, 266), "ORDER ACCEPTED", TypeStyle(34, INK, mono=True, limit=1320)
        )
    if i >= 150:
        p.line((1088, 677, 1350, 677), MINT, 4)
        p.polygon([(1351, 677), (1324, 663), (1324, 691)], MINT)
        label(im, (1125, 717), "CONTACT", TypeStyle(28, MINT, mono=True, limit=1320))
    return im


def _scenario_row(im, step, n, state):
    """Make each contract legible before showing the outcome."""
    t, rejected = state
    x = 75 - round(1190 * (1 - ramp(t / 12)))
    y = 337 + n * 136
    key, claim = step
    colour = RED if rejected else GOLD
    p = ImageDraw.Draw(im)
    p.rectangle((x, y, x + 1090, y + 112), SLATE)
    bar(im, (x, y), (203, 112), colour)
    label(im, (x + 33, y + 28), key.upper(), TypeStyle(56, INK, limit=150))
    label(im, (x + 251, y + 36), claim, TypeStyle(37, PAPER, mono=True, limit=730))
    if t >= 24:
        cx, cy = x + 1031, y + 55
        if rejected:
            p.line((cx - 17, cy + 17, cx + 17, cy - 17), RED, 10)
            p.line((cx - 17, cy - 17, cx + 17, cy + 17), RED, 10)
        else:
            p.line((cx - 22, cy, cx - 7, cy + 15, cx + 21, cy - 19), MINT, 9)


def scenario(frame, case, i, control):
    """Show the exact feature clauses followed by an early-disarm counterexample."""
    im = paper().copy()
    tile = isolate(frame, (826, 290), (627, 645), 330)
    im.paste(tile, (1237, 231))
    p = ImageDraw.Draw(im)
    p.line((1237, 876, 1864, 876), VIOLET, 6)
    headline(
        im,
        (52, 137),
        "CHECK THE START" if control else "TEST THE EXCHANGE",
        TypeStyle(109, PAPER, mono=False, limit=1090),
    )
    label(
        im,
        (78, 267),
        "CONTROL    /    BREAK THE RIFLE FIRST"
        if control
        else "EXTRACTION.FEATURE    /    SHIELD RADIO",
        TypeStyle(28, VIOLET, mono=True, limit=1320),
    )
    if control:
        _control_rows(im, case, i)
    else:
        _feature_rows(im, case, i)
    if not control and i >= 261:
        bar(im, (1237, 151), (592, 80), MINT)
        label(
            im,
            (1273, 177),
            "4 STEPS   /   PASS",
            TypeStyle(34, INK, mono=True, limit=1320),
        )
    bars(im, (1746, 937), (5, 10, 26), GOLD)
    label(
        im,
        (82, 934),
        "RSTEST-BDD    /    BEVY    /    REPLAY VERIFIED",
        TypeStyle(26, STEEL, mono=True, limit=1320),
    )
    return im


def _control_rows(im, case, i):
    """Reveal the failed opening condition of the negative control."""
    _scenario_row(im, case.steps[0], 0, (i - 53, True))
    if i > 77:
        options = case.early["admitted"]["shoot"]
        removed = case.early["removed"]["shoot"]
        label(
            im,
            (88, 526),
            f"OPENING SHOTS    {options:02}",
            TypeStyle(45, PAPER, mono=True, limit=1320),
        )
        label(
            im,
            (88, 618),
            f"SHOTS REMOVED    {removed:02}",
            TypeStyle(45, STEEL, mono=True, limit=1320),
        )
        headline(
            im,
            (67, 747),
            "GIVEN WOULD FAIL",
            TypeStyle(104, RED, mono=False, limit=1083),
        )


def _feature_rows(im, case, i):
    """Reveal each clause of the passing behavioural scenario."""
    for n, (step, at) in enumerate(zip(case.steps, (55, 119, 180, 233), strict=True)):
        _scenario_row(im, step, n, (i - at, False))
