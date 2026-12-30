"""Present the held-out games separately from the overlapping tree histories."""

from film import GOLD, INK, MINT, PAPER, TypeStyle, label, ramp
from PIL import ImageDraw
from scorebook import PLANS, POWER, SEEDS

from .choices import PLAN_COLOUR
from .evidence import PACK
from .plates import IRON, bar, paper
from .printwork import SLATE, STEEL, headline, portrait


def population(images, scores, i):
    """Cover all twenty-nine stages, then expose the factors behind the sample."""
    im = paper().copy()
    for n, tile in enumerate(images):
        x = 709 + 235 * (n % 5)
        y = 115 + 155 * (n // 5)
        offset = round(1070 * (1 - ramp((i - n * 1.19) / 16)))
        im.paste(tile, (x, y + offset))
    p = ImageDraw.Draw(im, "RGBA")
    p.rectangle((708, 113, 1919, 1079), (6, 8, 18, 38))
    headline(im, (48, 155), "HOLDOUT", TypeStyle(109, GOLD, mono=False, limit=594))
    label(
        im,
        (76, 298),
        "PAIRED BY MAP AND SEED",
        TypeStyle(28, PAPER, mono=True, limit=1320),
    )
    factors = [
        ("MAPS", len(images)),
        ("FRESH SEEDS", len(SEEDS["holdout"])),
        ("SQUAD PLANS", len(PLANS)),
        ("PATROLS", len(POWER)),
    ]
    for n, (name, total) in enumerate(factors):
        y = 380 + n * 123
        t = ramp((i - [12, 62, 106, 136][n]) / 18)
        x = 64 - round(665 * (1 - t))
        bar(im, (x, y), (552, 94), SLATE)
        label(im, (x + 40, y + 13), f"{total:02}", TypeStyle(72, GOLD))
        label(im, (x + 185, y + 30), name, TypeStyle(33, PAPER, mono=True, limit=1320))
    if i >= 159:
        wins = sum(r["wins"] for r in scores.values())
        total = sum(r["games"] for r in scores.values())
        x = round(664 + 1340 * (1 - ramp((i - 159) / 16)))
        p.polygon(
            [(x + 109, 343), (x + 1307, 292), (x + 1192, 774), (x, 832)],
            (6, 11, 20, 244),
        )
        p.line((x + 109, 343, x + 1307, 292), GOLD, 9)
        headline(
            im,
            (x + 177, 398),
            f"{total:,}",
            TypeStyle(225, GOLD, mono=False, limit=878),
        )
        label(
            im,
            (x + 215, 654),
            "VERIFIED GAMES",
            TypeStyle(45, PAPER, mono=True, limit=836),
        )
        if i >= 225:
            label(
                im,
                (84, 893),
                f"{wins:,} OBJECTIVES COMPLETE",
                TypeStyle(31, MINT, mono=True, limit=584),
            )
    return im


def _measure(im, name, n, state):
    """Morph one axis between endpoint survival and cumulative wins in four rounds."""
    score, i = state
    ink = PLAN_COLOUR[name]
    x = 641
    y = 348 + n * 179
    label(im, (x, y), name.upper(), TypeStyle(61, ink))
    pre = score["intact"] * ramp((i - 9 - 13 * n) / 38)
    swap = ramp((i - 286) / 26)
    count = round(pre + (score["won_by_four"] - pre) * swap)
    length = round(896 * count / score["games"])
    bar(im, (x, y + 79), (895, 46), IRON)
    if length > 0:
        bar(im, (x, y + 79), (length, 46), ink)
    label(
        im, (x + 952, y + 47), f"{count:03}", TypeStyle(68, ink, mono=True, limit=1320)
    )
    for j in range(1, 8):
        v = x + round(j * 895 / 8)
        ImageDraw.Draw(im).line((v + 10, y + 80, v, y + 124), INK, 3)


def trade(scores, i):
    """Keep all three strategies plotted in the same order and on one scale."""
    im = paper().copy()
    left = portrait("INDIGO", 576, 1005)
    right = portrait("COPPER", 576, 1005)
    im.paste(left, (0, 98))
    w = round(576 * ramp((i - 276) / 26))
    if w:
        im.paste(right.crop((0, 0, w, 1005)), (0, 98))
    p = ImageDraw.Draw(im, "RGBA")
    p.polygon([(0, 775), (576, 719), (576, 1080), (0, 1080)], (5, 10, 21, 231))
    p.line((0, 775, 576, 719), GOLD, 7)
    fast = i >= 299
    label_text = "WINS BY ROUND FOUR" if fast else "ALL FOUR ALIVE"
    headline(im, (610, 145), label_text, TypeStyle(104, PAPER, mono=False, limit=1216))
    size = scores["cover", PACK]["games"]
    label(
        im,
        (645, 271),
        f"HEAVY PATROLS    /    {size} GAMES PER PLAN",
        TypeStyle(32, STEEL, mono=True, limit=1320),
    )
    for n, plan in enumerate(("cover", "rush", "blackout")):
        _measure(im, plan, n, (scores[plan, PACK], i))
    if i >= 65 and not 270 <= i < 310:
        winner, loser = ("rush", "cover") if fast else ("cover", "rush")
        metric = "won_by_four" if fast else "intact"
        lead = scores[winner, PACK][metric] - scores[loser, PACK][metric]
        headline(im, (34, 787), f"+{lead}", TypeStyle(124, GOLD, mono=False, limit=440))
        label(
            im,
            (61, 938),
            f"{winner.upper()} VS {loser.upper()}",
            TypeStyle(31, PAPER, mono=True, limit=1320),
        )
    label(
        im,
        (648, 929),
        "CUMULATIVE WINS    /    DEADLINE UNCHANGED"
        if fast
        else "SURVIVORS AT MISSION END    /    10 ROUND LIMIT",
        TypeStyle(27, STEEL, mono=True, limit=1320),
    )
    return im
