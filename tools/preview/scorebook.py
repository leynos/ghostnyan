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
WORK = {
    "candidates",
    "routes",
    "expanded",
    "pruned",
    "omitted",
    "regret",
    "generated",
    "input_changes",
}


def counts(obj, fields):
    """Reject missing counters and booleans masquerading as integers."""
    if not _valid_counts(obj, fields):
        raise ValueError(f"invalid counters, expected {sorted(fields)}")


def _valid_counts(obj, fields):
    """A counter record has exactly the named non-negative integer fields."""
    return set(obj) == fields and all(type(n) is int and n >= 0 for n in obj.values())


def _check_search(work, events):
    """Require complete, non-regretted searches and valid event counters."""
    counts(work, WORK)
    counts(events, EVENTS)
    if work["omitted"] or work["regret"]:
        raise ValueError("incomplete or inferior search")


def _check_resources(result):
    """Bound the round, people and remaining health of one match."""
    if result["status"] not in {"Won", "Lost"} or type(result["offline"]) is not bool:
        raise ValueError("unresolved trial")
    fields = {"round", "survivors", "health", "disarmed", "decisions"}
    counts({key: result[key] for key in fields}, fields)
    _check_resource_bounds(result)


def _check_resource_bounds(result):
    """Reject impossible rounds, survivor health and unit counts."""
    alive = result["survivors"]
    valid_round = 1 <= result["round"] <= 10
    valid_health = 0 <= alive <= 4 and alive <= result["health"] <= alive * 80
    if not valid_round or not valid_health:
        raise ValueError("impossible final position")
    if not result["decisions"] or result["disarmed"] > 3:
        raise ValueError("impossible decision or unit count")


def _check_package(row, events):
    """One package and the mission's residents cannot multiply."""
    held = events["recovered"] - events["drops"]
    if held not in (0, 1):
        raise ValueError("package is not conserved")
    expected_rescues = 2 if row["stage"] == 1 else 0
    if events["rescues"] > expected_rescues:
        raise ValueError("more rescues than residents")


def _check_ending(row, result, events):
    """Victory requires extraction; a loss must have an end condition."""
    held = events["recovered"] - events["drops"]
    expected_rescues = 2 if row["stage"] == 1 else 0
    alive = result["survivors"]
    if result["status"] == "Won":
        if not _won_with_extraction(alive, held, events["rescues"], expected_rescues):
            raise ValueError("invalid extraction")
    elif _lost_without_end(alive, held, result["round"]):
        raise ValueError("impossible defeat")


def _won_with_extraction(alive, held, rescued, expected):
    """Victory requires a carrier and all mission residents."""
    return bool(alive and held and rescued == expected)


def _lost_without_end(alive, held, round_number):
    """Loss needs a deadline or exhausted squad with no carrier."""
    return (alive and round_number < 10) or (not alive and held)


def check_result(row):
    """Only terminal, fully searched runs can enter a comparison."""
    result = row["result"]
    events = result["events"]
    _check_search(row["work"], events)
    _check_resources(result)
    _check_package(row, events)
    _check_ending(row, result, events)


def _unique(items):
    """A later duplicate must not supersede earlier evidence."""
    result = dict(items)
    if len(items) != len(result):
        raise ValueError("repeated JSON key")
    return result


def _match_name(row, pending):
    """Reject a missing, duplicated or out-of-matrix match key."""
    name = (row["stage"], row["seed"], row["plan"], row["pack"])
    if any(type(n) is not int for n in name[:2]) or name not in pending:
        raise ValueError(f"duplicate or unexpected match {name}")
    return name


def _check_identity(row, split, name):
    """Reject rows produced under a different protocol or weapon pack."""
    valid_schema = type(row["schema"]) is int and row["schema"] == 1
    valid_protocol = row["protocol"] == PROTOCOLS[split]
    valid_power = type(row["power"]) is int and row["power"] == POWER[name[-1]]
    if not all((valid_schema, valid_protocol, valid_power)):
        raise ValueError(f"mixed rules in {name}")


def _check_trace(row, name, traces):
    """Require a unique lowercase digest for every played game."""
    trace = row["trace"]
    if not re.fullmatch(r"[0-9a-f]{64}", trace) or trace in traces:
        raise ValueError(f"invalid or reused trace for {name}")
    traces.add(trace)


def decode(data, required=None):
    """Validate every pairing before returning an index, e.g. all 2,088 holdout rows."""
    split, packet = _packet(data, required)
    return split, _index_rows(split, packet["rows"])


def _packet(data, required):
    """Check a complete experiment envelope before indexing rows."""
    if len(data) > MAX_BYTES:
        raise ValueError("oversized report")
    packet = json.loads(data, object_pairs_hook=_unique)
    split = _check_experiment(packet, required)
    return split, packet


def _check_experiment(packet, required):
    """Check the declared population and requested experiment."""
    split = packet["split"]
    if split not in SEEDS or packet["protocol"] != PROTOCOLS[split]:
        raise ValueError("unknown experiment")
    if required is not None and split != required:
        raise ValueError(f"expected {required} results")
    return split


def _index_rows(split, rows):
    """Require every matrix key and distinct evidence digest exactly once."""
    pending = set(product(STAGES, SEEDS[split], PLANS, POWER))
    traces = set()
    index = {}
    for row in rows:
        name = _match_name(row, pending)
        _check_identity(row, split, name)
        _check_trace(row, name, traces)
        check_result(row)
        index[name] = row
        pending.remove(name)
    if pending:
        raise ValueError(f"missing {len(pending)} matches, including {min(pending)}")
    return index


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
    wins = [r for r in rows if r["status"] == "Won"]
    return {
        **_survival(rows, controls, wins),
        **_health(rows, wins),
        **_activity(rows, wins),
    }


def _survival(rows, controls, wins):
    """Keep paired reversals beside survival totals."""
    changes = Counter(
        (intact(a), intact(b)) for a, b in zip(controls, rows, strict=True)
    )
    return {
        "games": len(rows),
        "wins": len(wins),
        "intact": sum(map(intact, rows)),
        "losses": sum(4 - r["survivors"] for r in rows),
        "worse": changes[True, False],
        "better": changes[False, True],
    }


def _health(rows, wins):
    """Summarize round and health only after preserving every outcome."""
    return {
        "round": median(r["round"] for r in wins) if wins else None,
        "remaining": round(fmean(r["health"] for r in rows), 1),
    }


def _activity(rows, wins):
    """Keep event and early-extraction counts in their report columns."""
    return {
        **_event_totals(rows),
        **_pace_totals(rows, wins),
    }


def _event_totals(rows):
    """Count combat events and command decisions."""
    return {
        "blocked": sum(r["events"]["blocked"] for r in rows),
        "drops": sum(r["events"]["drops"] for r in rows),
        "hostile": sum(r["events"]["hostile_shots"] for r in rows),
        "decisions": sum(r["decisions"] for r in rows),
    }


def _pace_totals(rows, wins):
    """Count early wins, intact early wins and offline outcomes."""
    return {
        "won_by_four": sum(r["round"] <= 4 for r in wins),
        "intact_by_four": sum(r["round"] <= 4 and intact(r) for r in wins),
        "offline": sum(r["offline"] for r in rows),
    }


def _stage_rows(split, index, stage):
    """Yield validated report rows for one scope in stable protocol order."""
    scope = STAGES if stage is None else (stage,)
    for plan, pack, rows, control in groups(split, index, stages=scope):
        row = {"split": split, "plan": plan, "pack": pack}
        if stage is not None:
            row["stage"] = stage
        row.update(summarize(rows, control))
        yield row


def table(data, *, by_stage=False):
    """Validate the whole series before grouping, even for individual stages."""
    split, index = decode(data)
    stages = STAGES if by_stage else (None,)
    rows = [row for stage in stages for row in _stage_rows(split, index, stage)]
    return "\n".join(
        [",".join(rows[0]), *(",".join(map(str, row.values())) for row in rows)]
    )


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
