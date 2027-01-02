"""Share the painter's exceptional fitting pivots with the comparison boards."""

# Signed vertical offsets from the pivot to the lowest row of the cutout.
# The near wheel contact of a vehicle is 35 px along the projected x axis.
BOTTOM = {
    "loom": 48,
    "bellmetal": -28,
    "carving": 18,
    "packets": -47,
    "slag": -47,
    "scrapcan": -47,
    "scrapframe": -47,
    "drum": -100,
    "hook": -67,
    "suspension": -614,
    "home": 107,
    "away": 107,
    "ferryboat": 252,
    "railmast": 84,
    "crossbeam": 84,
    "pergola": -84,
    "chandel": -122,
    "pagodaroof": -270,
    "skeleton": -128,
    "theatre": -110,
    "alabaster": 12,
    "iron": 12,
    "concrete": 12,
    "caststone": 12,
    "sarcophagus": 23,
    "lookout": 41,
    "tile": 12,
    "torrent": 70,
    "tram": 200,
    "coupler": 50,
    "railtrolley": 40,
    "carriage": 154,
    "depot": 138,
}
SIXTH = {"chopper", "rotor", "crane", "drawarm"}
FIXED = {"portico": (-142, -329), "cauldron": (-59, -633), "beam": (33, -516)}


def pivot(key, size):
    """Return the position of the upper left relative to the datum, e.g. a sill."""
    w, h = size
    if key in FIXED:
        return FIXED[key]
    if key == "cables":
        return -int(w / 2), -371
    bottom = BOTTOM.get(key, w // 6 if key in SIXTH else min(w // 4, h // 3))
    return -(w // 2), bottom - h


def export(stock, destination):
    """Emit a Rust match expression for the reviewed exceptions only."""
    groups = {}
    for key in sorted(BOTTOM.keys() | SIXTH | FIXED.keys() | {"cables"}):
        if key == "torrent":
            continue
        spec = stock[key]
        left, top = pivot(key, (spec.width, spec.height))
        groups.setdefault((left, top), []).append(f'"p.{key}"')
    entries = [
        f"    {' | '.join(keys)} => ({left}, {top}),"
        for (left, top), keys in groups.items()
    ]
    destination.write_text(
        "\n".join(["match name {", *entries, "    _ => (-half, bottom - h),", "}", ""])
    )
