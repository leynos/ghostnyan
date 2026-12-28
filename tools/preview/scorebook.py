#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = []
# ///
"""Read one complete trial-series document and report matched outcomes by squad plan."""

import json
import re
import sys
from argparse import ArgumentParser
from collections import Counter
from itertools import product
from statistics import fmean, median

PROTOCOL = "district-v1"
PROTOCOLS = {"pilot": PROTOCOL, "holdout": PROTOCOL, "openings": "opening-v1"}
SEEDS = {
    "pilot": (0, 1, 2),
    "holdout": (101, 211, 307, 401, 503, 601, 701, 809),
    "openings": (997, 1009, 1103, 1213, 1301, 1409, 1511, 1601),
}
POWER = {"live-v1": 24, "line-v1": 32, "heavy-v1": 45}
PLANS = ("rush", "cover", "blackout")
STAGES = tuple(range(1, 30))
MAX_BYTES = 2_000_000
EVENTS = {
    "squad_shots",
    "responses",
    "hostile_shots",
    "blocked",
    "recovered",
    "drops",
    "rescues",
}
WORK = {"candidates", "routes", "expanded", "pruned", "omitted", "regret"}


def counts(obj, fields):
    """Reject missing counters and booleans masquerading as integers."""
    if set(obj) != fields or any(type(n) is not int or n < 0 for n in obj.values()):
        raise ValueError(f"invalid counters, expected {sorted(fields)}")


def check_result(row):
    """Only terminal, fully searched runs can enter a comparison."""
    result = row["result"]
    work = row["work"]
    events = result["events"]
    counts(work, WORK)
    counts(events, EVENTS)
    if work["omitted"] or work["regret"]:
        raise ValueError("incomplete or inferior search")
    if result["status"] not in {"Won", "Lost"} or type(result["offline"]) is not bool:
        raise ValueError("unresolved trial")
    fields = {"round", "survivors", "health", "disarmed", "decisions"}
    counts({key: result[key] for key in fields}, fields)
    alive = result["survivors"]
    if not (
        1 <= result["round"] <= 10
        and 0 <= alive <= 4
        and alive <= result["health"] <= alive * 80
    ):
        raise ValueError("impossible final position")
    if not result["decisions"] or result["disarmed"] > 3:
        raise ValueError("impossible decision or unit count")
    held = events["recovered"] - events["drops"]
    if held not in (0, 1):
        raise ValueError("package is not conserved")
    expected_rescues = 2 if row["stage"] == 1 else 0
    if events["rescues"] > expected_rescues:
        raise ValueError("more rescues than residents")
    if result["status"] == "Won":
        if not (alive and held and events["rescues"] == expected_rescues):
            raise ValueError("invalid extraction")
    elif (alive and result["round"] < 10) or (not alive and held):
        raise ValueError("impossible defeat")


def _unique(items):
    """A later duplicate must not supersede earlier evidence."""
    result = dict(items)
    if len(items) != len(result):
        raise ValueError("repeated JSON key")
    return result


def decode(data, required=None):
    """Validate every pairing before returning an index, e.g. all 2,088 holdout rows."""
    if len(data) > MAX_BYTES:
        raise ValueError("oversized report")
    packet = json.loads(data, object_pairs_hook=_unique)
    split = packet["split"]
    if split not in SEEDS or packet["protocol"] != PROTOCOLS[split]:
        raise ValueError("unknown experiment")
    if required is not None and split != required:
        raise ValueError(f"expected {required} results")
    pending = set(product(STAGES, SEEDS[split], PLANS, POWER))
    traces = set()
    index = {}
    for row in packet["rows"]:
        name = (row["stage"], row["seed"], row["plan"], row["pack"])
        if any(type(n) is not int for n in name[:2]) or name not in pending:
            raise ValueError(f"duplicate or unexpected match {name}")
        if (
            type(row["schema"]) is not int
            or row["schema"] != 1
            or row["protocol"] != PROTOCOLS[split]
            or type(row["power"]) is not int
            or row["power"] != POWER[name[-1]]
        ):
            raise ValueError(f"mixed rules in {name}")
        trace = row["trace"]
        if not re.fullmatch(r"[0-9a-f]{64}", trace) or trace in traces:
            raise ValueError(f"invalid or reused trace for {name}")
        check_result(row)
        traces.add(trace)
        index[name] = row
        pending.remove(name)
    if pending:
        raise ValueError(f"missing {len(pending)} matches, including {min(pending)}")
    return split, index


def groups(split, index, *, stages=STAGES):
    """Return each sample beside its control, including all defeats."""

    def rows(plan, variant):
        return [
            index[stage, seed, plan, variant]["result"]
            for stage, seed in product(stages, SEEDS[split])
        ]

    for plan, pack in product(PLANS, POWER):
        control = ("cover", pack) if split == "openings" else (plan, "live-v1")
        yield plan, pack, rows(plan, pack), rows(*control)


def intact(result):
    """This measures survival, not the positions of all four operatives."""
    return result["status"] == "Won" and result["survivors"] == 4


def summarize(rows, controls):
    """Expose paired directions separately so gains cannot conceal regressions."""
    changes = Counter(
        (intact(a), intact(b)) for a, b in zip(controls, rows, strict=True)
    )
    wins = [r for r in rows if r["status"] == "Won"]
    return {
        "games": len(rows),
        "wins": len(wins),
        "intact": sum(map(intact, rows)),
        "losses": sum(4 - r["survivors"] for r in rows),
        "worse": changes[True, False],
        "better": changes[False, True],
        "round": median(r["round"] for r in wins) if wins else None,
        "remaining": round(fmean(r["health"] for r in rows), 1),
        "blocked": sum(r["events"]["blocked"] for r in rows),
        "drops": sum(r["events"]["drops"] for r in rows),
        "hostile": sum(r["events"]["hostile_shots"] for r in rows),
        "decisions": sum(r["decisions"] for r in rows),
        "won_by_four": sum(r["round"] <= 4 for r in wins),
        "intact_by_four": sum(r["round"] <= 4 and intact(r) for r in wins),
        "offline": sum(r["offline"] for r in rows),
    }


def table(data, *, by_stage=False):
    """Validate the whole series before grouping, even for individual stages."""
    split, index = decode(data)
    lines = []
    for stage in STAGES if by_stage else (None,):
        scope = STAGES if stage is None else (stage,)
        for plan, pack, rows, control in groups(split, index, stages=scope):
            row = {"split": split, "plan": plan, "pack": pack}
            if stage is not None:
                row["stage"] = stage
            row.update(summarize(rows, control))
            if not lines:
                lines.append(",".join(row))
            lines.append(",".join(map(str, row.values())))
    return "\n".join(lines)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    parser.add_argument(
        "--by-stage", action="store_true", help="separate the 29 locations"
    )
    args = parser.parse_args()
    try:
        print(table(sys.stdin.buffer.read(MAX_BYTES + 1), by_stage=args.by_stage))
    except (KeyError, ValueError, TypeError, AttributeError) as failure:
        raise SystemExit(f"Rejected experiment: {failure}") from failure
