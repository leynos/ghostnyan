"""Run the tests, planner, replay and holdout behind The Missing Shot."""

import gzip
import json
from hashlib import sha256
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from itertools import product
from pathlib import Path
from subprocess import PIPE, run
from tempfile import TemporaryDirectory, TemporaryFile

from scorebook import PLANS, groups, summarize, table

from .stock import ROOT, SOURCE, Take, fingerprint, pipe

TESTS = (
    "play::battle::tests::shield_radio",
    "play::capture::tests::printed_decisions_match_the_shield_orders",
    "play::trials::tree::tests::all_pairs",
    "play::trials::tests::take_over_a_counterexample",
    "play::trials::footage::tests::camera_stays_with_the_patient",
)
FEATURE = ROOT / "examples/tenement/play/extraction.feature"
SHIELD = Take(1, (SOURCE / "shield.inputs").read_bytes(), 422, 9)
EARLY = Take(1, (SOURCE / "early.inputs").read_bytes(), 210, 5)
FIRST = ("rush",)
SECOND = (*FIRST, "blackout")
THIRD = (*SECOND, "rush")
ALTERNATE = (*SECOND, "cover")
PACK = "heavy-v1"


def contact(history, frames, orders):
    """Inspect Indigo on one branch, using the last phase of the listed history."""
    return Take(1, b"", frames, orders, contact=(PACK, ",".join(history), 4))


CLIPS = {
    FIRST: contact(FIRST, 23, 20),
    SECOND: contact(SECOND, 23, 33),
    THIRD: contact(THIRD, 36, 47),
    ALTERNATE: contact(ALTERNATE, 56, 51),
}


def require(condition, detail):
    """Stop before recording a result which no longer matches the narration."""
    if not condition:
        raise ValueError(f"revise the cut and voice track for {detail}")


def shield_scenario(feature):
    """Extract the filmed case by name, wherever it appears in the feature."""
    title = "Disarm a shield without breaking the radio"
    matches = [
        case.strip()
        for case in feature.split("Scenario:")[1:]
        if case.strip().partition("\n")[0] == title
    ]
    require(len(matches) == 1, "shield scenario")
    return matches[0]


def checks(work):
    """Require a named pass. Cargo succeeds even when no test matches a filter."""
    cmd = [
        "cargo",
        "test",
        "--offline",
        "--locked",
        "--color",
        "never",
        "--lib",
        "--",
        "--exact",
        *TESTS,
    ]
    with (work / "behaviour.log").open("wb") as report:
        run(cmd, cwd=ROOT, stdout=report, check=True, timeout=900)
    verify_checks((work / "behaviour.log").read_text())
    (work / "shield.feature").write_text(shield_scenario(FEATURE.read_text()))


def verify_checks(output):
    passed = set(output.splitlines())
    for name in TESTS:
        require(f"test {name} ... ok" in passed, name)


def _bounded(child, stream, limit):
    """Stop the producer immediately on the first excess byte."""
    data = stream.read(limit + 1)
    if len(data) > limit:
        child.kill()
        raise ValueError(f"evidence stream exceeds {limit} bytes")
    return data


def _collect(command, orders, work, seconds):
    """Drain both pipes concurrently under the existing child watchdog."""
    with TemporaryFile(dir=work) as source, ThreadPoolExecutor(max_workers=1) as reader:
        source.write(orders)
        source.seek(0)
        with pipe(command, seconds, stdin=source, stdout=PIPE, stderr=PIPE) as child:
            log = reader.submit(_bounded, child, child.stderr, 128_000)
            report = _bounded(child, child.stdout, 2_000_000)
            return report, log.result().decode()


def capture(rushes, work):
    """Generate fresh evidence using the same executable as the game camera."""
    checks(work)

    def record(name, args, orders=b"", limit=120):
        cmd = [rushes.game, *args]
        report, log = _collect(cmd, orders, work, limit)
        (work / name).write_bytes(report)
        return log

    for name, take in [("shield", SHIELD), ("early", EARLY)]:
        log = record(f"{name}.json", ["city-explain", "1", "0"], take.commands)
        take.verify(log)
        (work / f"{name}.log").write_text(log)
    for sequence in CLIPS:
        path = ",".join(sequence)
        record(f"{path}.txt", ["trial-prefix", "1", "0", PACK, path])
    record("tree.json", ["trial-tree", "1", "0", PACK, "4"])
    (work / "film-holdout.json").write_bytes(film_holdout())
    record("holdout.json", ["trial-series", "holdout"], limit=900)
    (work / "summary.csv").write_text(
        table((work / "holdout.json").read_bytes()) + "\n"
    )
    require(fingerprint(rushes.game) == rushes.binary, "binary changed while capturing")
    (work / "binary.sha256").write_text(rushes.binary + "\n")


def evidence(out, rushes):
    """Keep the previous verified logs intact if an executable or test changes."""
    with TemporaryDirectory(dir=out) as tmp:
        work = Path(tmp)
        capture(rushes, work)
        result = read(work)
        destination = out / "evidence"
        destination.mkdir(exist_ok=True)
        for path in work.iterdir():
            path.replace(destination / path.name)
        return result


@dataclass
class Case:
    """A shield's two turns and an actual negative control with the gun broken early."""

    before: dict
    after: dict
    early: dict
    steps: list


def shield(work):
    """Compare the effective choices and the changes that actually crossed the join."""
    before, after = _shield_rows(work, "shield")
    (early,) = _shield_rows(work, "early")
    _check_shield_rows(before, after, early)
    _check_shield_record(work)
    return Case(before, after, early, _shield_steps(work))


def _shield_rows(work, name):
    """Select the shield's recorded turns from one capture."""
    raw = json.loads((work / f"{name}.json").read_bytes())
    return [item for item in raw if item["slot"] == 5]


def _check_shield_rows(before, after, early):
    """Check the opening, retraction and gunless negative control."""
    armed = {"shoot": 4, "step": 8, "report": 1, "wait": 1}
    disarmed = {**armed, "shoot": 0}
    _check_opening(before, armed)
    _check_retraction(after, armed, disarmed)
    _check_early(early, disarmed)


def _check_opening(before, armed):
    """The shield initially has four effective shots."""
    require(
        before["turn"] == 1
        and before["gun"]
        and before["admitted"] == armed
        and before["chosen"] == {"Shoot": 3},
        "opening attack",
    )


def _check_retraction(after, armed, disarmed):
    """The second turn retracts shots but preserves a radio call."""
    require(
        after["turn"] == 2
        and not after["gun"]
        and after["proposed"] == armed
        and after["admitted"] == disarmed
        and after["removed"] == {"shoot": 4, "step": 1, "report": 0, "wait": 0}
        and after["added"]["step"] == 1
        and after["chosen"] == {"Report": 6},
        "report",
    )


def _check_early(early, disarmed):
    """Early disarm has no previously admitted shot to retract."""
    require(
        early["admitted"] == disarmed
        and early["removed"]["shoot"] == 0
        and early["turn"] == 1
        and not early["gun"],
        "negative control",
    )


def _check_shield_record(work):
    """Check the actual attack events behind the planner rows."""
    log = (work / "shield.log").read_text()
    require(
        "actor: 5, target: 3, aim: Snap, damage: 0, roll: 98" in log
        and "actor: 3, target: 5, aim: Rifle, damage: 43, roll: 43" in log,
        "damage events",
    )


def _shield_steps(work):
    """Return the checked Bevy scenario steps for the case plate."""
    recorded = (work / "shield.feature").read_text().strip()
    require(
        recorded == shield_scenario(FEATURE.read_text()), "recorded shield scenario"
    )
    lines = recorded.splitlines()[1:]
    steps = [line.strip().split(" ", 1) for line in lines]
    require([s[0] for s in steps] == ["Given", "When", "Then", "And"], "scenario")
    return steps


def histories(work):
    """Read the visit log and independently compare the acted branches with it."""
    report = json.loads((work / "tree.json").read_bytes())
    nodes = _check_tree(report)
    for path, take in CLIPS.items():
        _check_branch(work, nodes, path, take)
    require(
        nodes[THIRD]["survivors"] == 3 and nodes[ALTERNATE]["survivors"] == 4,
        "survival",
    )
    return nodes


def _check_tree(report):
    """Check the complete prefix tree before consulting individual traces."""
    require(
        [report[k] for k in ("stage", "seed", "pack", "phases", "states")]
        == [1, 0, PACK, 4, 121],
        "scope",
    )
    nodes = {tuple(n["history"]): n["result"] for n in report["nodes"]}
    expected = {h for depth in range(5) for h in product(PLANS, repeat=depth)}
    require(set(nodes) == expected and len(report["nodes"]) == 121, "prefixes")
    require(tuple(report["casualty"]) == THIRD, "shortest casualty")
    results = Counter(r["status"] for h, r in nodes.items() if len(h) == 4)
    require(results == {"Won": 54, "Live": 27}, "terminal states")
    return nodes


def _check_branch(work, nodes, path, take):
    """Check one filmed branch against its visit record and damage log."""
    lines = (work / (",".join(path) + ".txt")).read_text().splitlines()
    manual = json.loads(lines[-1].split(" ", 1)[1])
    require(
        nodes[path] == manual and manual["decisions"] == take.decisions,
        "recorded sequence",
    )
    hits = sum("actor: 5, target: 3, aim: Snap, damage: 39" in line for line in lines)
    require(hits == (2 if path == ALTERNATE else len(path)), "Indigo's health")
    if path == ALTERNATE:
        require(
            any("actor: 3, target: 5, aim: Rifle, damage: 43" in line for line in lines)
            and any("Use(3, Heal)" in line for line in lines),
            "cover and treatment",
        )


def film_holdout():
    """Load the 28 December measurements behind the recorded narration."""
    return gzip.decompress((SOURCE / "holdout.json.gz").read_bytes())


def balance(data):
    """Keep the explanatory numbers tied to every underlying pair."""
    require(
        sha256(data).hexdigest()
        == "6d5eacefae5548bffe0df95af9e9045fd6d7bb817c426fc7bab46a2f716cb70a",
        "historical film evidence",
    )
    # The original work counters predate generated offers and input changes.
    # Read only the recorded outcomes. Live captures use the strict scorebook.
    packet = json.loads(data)
    split = packet["split"]
    index = {
        (r["stage"], r["seed"], r["plan"], r["pack"]): r
        for r in packet["rows"]
    }
    scores = {
        (plan, pack): summarize(rows, controls)
        for plan, pack, rows, controls in groups(split, index)
    }
    require(sum(s["wins"] for s in scores.values()) == len(index) == 2088, "wins")
    rush, cover = scores["rush", PACK], scores["cover", PACK]
    require(
        rush["intact"] == 133
        and cover["intact"] == 224
        and rush["won_by_four"] - cover["won_by_four"] == 57,
        "survival and speed",
    )
    return scores


@dataclass
class Findings:
    """The three investigations use different populations and stopping rules."""

    case: Case
    nodes: dict
    scores: dict


def read(work):
    """Verify even a previously captured evidence directory before previewing a cut."""
    verify_checks((work / "behaviour.log").read_text())
    require(
        table((work / "holdout.json").read_bytes()) + "\n"
        == (work / "summary.csv").read_text(),
        "live scorebook",
    )
    return Findings(
        shield(work), histories(work), balance((work / "film-holdout.json").read_bytes())
    )
