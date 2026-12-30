#!/usr/bin/env -S uv run --script
# /// script
# requires-python = "==3.14.*"
# dependencies = ["hypothesis==6.179.0"]
# ///
"""Mutate complete pilot reports at the publication boundary."""

import csv
import json
import subprocess
import sys
import unittest
from itertools import product

import scorebook as book
from hypothesis import given, settings
from hypothesis import strategies as st


def sample(index, key):
    """One complete example. The two tenants appear in the first stage only."""
    stage, seed, plan, pack = key
    return {
        "schema": 1,
        "protocol": book.PROTOCOL,
        "stage": stage,
        "seed": seed,
        "plan": plan,
        "pack": pack,
        "power": book.POWER[pack],
        "trace": f"{index:064x}",
        "result": {
            "status": "Won",
            "round": 4,
            "survivors": 4,
            "health": 216,
            "disarmed": 0,
            "offline": False,
            "decisions": 39,
            "events": {
                "squad_shots": 1,
                "responses": 5,
                "hostile_shots": 7,
                "blocked": 0,
                "recovered": 1,
                "drops": 0,
                "rescues": 2 if stage == 1 else 0,
            },
        },
        "work": {
            "candidates": 56,
            "input_changes": 275,
            "generated": 2913,
            "routes": 1,
            "expanded": 12,
            "pruned": 10,
            "omitted": 0,
            "regret": 0,
        },
    }


def pilot():
    keys = product(
        range(1, 30),
        (0, 1, 2),
        ("rush", "cover", "blackout"),
        ("live-v1", "line-v1", "heavy-v1"),
    )
    return {
        "protocol": book.PROTOCOL,
        "split": "pilot",
        "rows": [sample(i, k) for i, k in enumerate(keys)],
    }


class Scorebook(unittest.TestCase):
    """Every expected key must appear exactly once with a usable outcome."""

    def test_stage_results_keep_the_original_pairs(self):
        packet = pilot()
        rows = packet["rows"]
        for row in rows:
            if (row["stage"], row["pack"], row["seed"]) == (9, "heavy-v1", 1):
                row["result"].update(survivors=3)
        rows.reverse()
        report = book.table(json.dumps(packet), by_stage=True)
        scores = list(csv.DictReader(report.splitlines()))
        self.assertEqual(len(scores), 29 * 9)
        for score in scores:
            changed = score["stage"] == "9" and score["pack"] == "heavy-v1"
            self.assertEqual(score["games"], "3")
            self.assertEqual(score["intact_by_four"], "2" if changed else "3")
            self.assertEqual(score["worse"], "1" if changed else "0")
            self.assertEqual(score["better"], "0")
        rows.pop()
        with self.assertRaisesRegex(ValueError, "missing"):
            book.table(json.dumps(packet), by_stage=True)

    def test_paired_directions(self):
        packet = pilot()
        rows = packet["rows"]
        rows[1]["result"].update(status="Lost", round=10)
        rows[9]["result"].update(survivors=3)
        before = book.table(json.dumps(packet))
        self.assertIn("pilot,rush,line-v1,87,86,86,0,1,1,4", before)
        rows.reverse()
        self.assertEqual(book.table(json.dumps(packet)), before)

    def test_openings_compare_against_cover_in_the_same_patrol(self):
        seeds = (997, 1009, 1103, 1213, 1301, 1409, 1511, 1601)
        keys = product(range(1, 30), seeds, book.PLANS, book.POWER)
        rows = [dict(sample(i, k), protocol="opening-v1") for i, k in enumerate(keys)]
        packet = {"split": "openings", "protocol": "opening-v1", "rows": rows}
        # Only Cover with heavy guns and seed 997 loses an operative on stage 1.
        self.assertEqual((rows[5]["plan"], rows[5]["pack"]), ("cover", "heavy-v1"))
        rows[5]["result"].update(survivors=3)
        summary = book.table(json.dumps(packet))
        self.assertIn("openings,rush,heavy-v1,232,232,232,0,0,1,", summary)
        self.assertIn("openings,cover,heavy-v1,232,232,231,1,0,0,", summary)
        self.assertIn("openings,rush,live-v1,232,232,232,0,0,0,", summary)
        with self.assertRaisesRegex(ValueError, "expected holdout"):
            book.decode(json.dumps(packet), "holdout")
        rows[0]["protocol"] = book.PROTOCOL
        with self.assertRaisesRegex(ValueError, "mixed"):
            book.table(json.dumps(packet))
        packet["protocol"] = book.PROTOCOL
        with self.assertRaisesRegex(ValueError, "unknown experiment"):
            book.table(json.dumps(packet))

    def test_truncated_or_mixed(self):
        packet = pilot()
        rows = packet["rows"]
        self.assertEqual(len(rows), 783)
        with self.assertRaisesRegex(ValueError, "expected holdout"):
            book.decode(json.dumps(packet), "holdout")
        rows.pop()
        with self.assertRaisesRegex(ValueError, "missing"):
            book.table(json.dumps(packet))
        rows.append(rows[0])
        with self.assertRaisesRegex(ValueError, "duplicate"):
            book.table(json.dumps(packet))

    def test_round_four_includes_casualties_but_never_defeats(self):
        rows = [r["result"] for r in pilot()["rows"][:4]]
        rows[1].update(survivors=3)
        rows[2].update(round=5, offline=True)
        rows[3].update(status="Lost", round=3, survivors=0)
        stats = book.summarize(rows, rows)
        self.assertEqual(stats["wins"], 3)
        self.assertEqual(stats["intact"], 2)
        self.assertEqual(stats["won_by_four"], 2)
        self.assertEqual(stats["intact_by_four"], 1)
        self.assertEqual(stats["decisions"], 156)
        self.assertEqual(stats["offline"], 1)

    def test_bad_score_invalidates_all_results(self):
        for field, change in [
            ("result", {"status": "Live"}),
            ("result", {"status": "Timeout"}),
            ("result", {"status": "Lost", "round": 4}),
            ("result", {"status": "Lost", "survivors": 0, "health": 0}),
            ("result", {"survivors": True}),
            ("result", {"decisions": 0}),
            ("work", {"regret": 1}),
            ("work", {"omitted": 3}),
            ("work", {"pruned": -1}),
            ("events", {"rescues": 0}),
            ("events", {"rescues": 3}),
            ("events", {"drops": 1}),
            ("row", {"power": 45}),
            ("row", {"seed": True}),
            ("row", {"protocol": "expired"}),
            ("row", {"trace": f"{2:064x}"}),
        ]:
            with self.subTest(change=change):
                packet = pilot()
                first = packet["rows"][0]
                section = {"row": first, "events": first["result"]["events"], **first}
                section[field].update(change)
                with self.assertRaises(ValueError):
                    book.table(json.dumps(packet))

    def test_bad_json(self):
        for data in [
            b'{"split":"pilot","split":"pilot"}',
            b"{",
            b" " * (book.MAX_BYTES + 1),
        ]:
            with self.assertRaises(ValueError):
                book.table(data)

    @settings(max_examples=60, deadline=None)
    @given(
        survivors=st.integers(min_value=0, max_value=6),
        health=st.integers(min_value=0, max_value=400),
        round_number=st.integers(min_value=0, max_value=12),
    )
    def test_winning_outcome_needs_possible_health_and_round(
        self, survivors, health, round_number
    ):
        row = sample(0, (1, 0, "rush", "live-v1"))
        row["result"].update(survivors=survivors, health=health, round=round_number)
        possible = (
            1 <= survivors <= 4
            and survivors <= health <= survivors * 80
            and 1 <= round_number <= 10
        )
        if possible:
            book.check_result(row)
        else:
            with self.assertRaises(ValueError):
                book.check_result(row)

    @settings(max_examples=40, deadline=None)
    @given(
        recovered=st.integers(min_value=0, max_value=4),
        drops=st.integers(min_value=0, max_value=4),
    )
    def test_package_cannot_appear_or_disappear(self, recovered, drops):
        row = sample(0, (1, 0, "rush", "live-v1"))
        row["result"].update(status="Lost", round=10)
        row["result"]["events"].update(recovered=recovered, drops=drops)
        if recovered - drops in (0, 1):
            book.check_result(row)
        else:
            with self.assertRaises(ValueError):
                book.check_result(row)

    @settings(max_examples=50, deadline=None)
    @given(
        field=st.sampled_from(sorted(book.EVENTS | book.WORK)),
        invalid=st.one_of(st.booleans(), st.integers(max_value=-1)),
    )
    def test_invalid_work_or_event_counter_rejects_a_result(self, field, invalid):
        row = sample(0, (1, 0, "rush", "live-v1"))
        section = row["work"] if field in book.WORK else row["result"]["events"]
        section[field] = invalid
        with self.assertRaises(ValueError):
            book.check_result(row)


def check_producer(binary):
    """Validate a bounded matrix from the prebuilt Rust trial producer."""
    result = subprocess.run(
        [binary, "trial-set", "1", "0"],
        check=True,
        stdout=subprocess.PIPE,
        timeout=60,
    )
    rows = [json.loads(line) for line in result.stdout.splitlines()]
    expected = set(product(book.POWER, book.PLANS))
    if (
        len(rows) != len(expected)
        or {(row["pack"], row["plan"]) for row in rows} != expected
    ):
        raise ValueError("expected nine distinct plan and patrol pairs")
    for row in rows:
        book.check_result(row)


if __name__ == "__main__":
    if sys.argv[1:2] == ["--producer"]:
        check_producer(sys.argv[2])
        del sys.argv[1:3]
    unittest.main()
