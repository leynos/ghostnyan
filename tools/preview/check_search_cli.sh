#!/usr/bin/env bash
# Exercise search and replay CLI commands with an already-built example.
set -euo pipefail

binary=${1:?Supply the built tenement example}
scratch=${2:?Supply an existing scratch directory}
[[ -x $binary && -d $scratch ]] || { echo 'Binary or scratch directory missing' >&2; exit 2; }
out=$(mktemp -d -- "$scratch/search-cli.XXXXXXXX")
printf 'Search CLI evidence in %s\n' "$out"

reject() {
    local label=$1 message=$2 status
    shift 2
    if timeout --kill-after=5s 45s "$binary" "$@" > "$out/$label.stdout" 2> "$out/$label.stderr"; then
        printf '%s unexpectedly succeeded\n' "$label" >&2
        return 1
    else
        status=$?
    fi
    [[ $status -ne 124 && $status -ne 137 ]] || { printf '%s timed out\n' "$label" >&2; return 1; }
    grep -Fq -- "$message" "$out/$label.stderr"
}

timeout --kill-after=5s 5m "$binary" audit 1 > "$out/audit.csv"
python3 - "$out/audit.csv" <<'PY'
import csv
import sys

with open(sys.argv[1], newline='', encoding='utf-8') as stream:
    rows = list(csv.reader(stream))
assert rows[0] == [
    'mission', 'seed', 'budget', 'outcome', 'setup_us', 'play_us',
    'replay_us', 'candidates', 'routes', 'expanded', 'pruned',
    'omitted', 'regret', 'hold', 'decisions', 'policy', 'defender_policy',
    'decision_cap', 'terminal', 'input_changes', 'generated',
    'peak_candidates', 'mean_regret_milli', 'worst_regret', 'missed_decisive', 'match_routes',
], rows[0]
assert len(rows) == 175, len(rows)
assert any(int(row[25]) > int(row[8]) for row in rows[1:]), "missing squad travel"
assert all(
    len(row) == 26 and int(row[25]) >= int(row[8]) and row[2] == '1' and row[15] == 'cover-v1'
    and row[16] == 'bounded-v1' and row[17] == '4096'
    for row in rows[1:]
)
assert {(int(row[0]), int(row[1]), int(row[13])) for row in rows[1:]} == {
    (mission, seed, hold)
    for mission in range(1, 30)
    for seed in range(3)
    for hold in (0, 6)
}
PY

timeout --kill-after=5s 5m "$binary" audit-policy courier-v1 1 0 > "$out/courier.csv"
python3 - "$out/courier.csv" <<'PY'
import csv
import sys

with open(sys.argv[1], newline='', encoding='utf-8') as stream:
    rows = list(csv.reader(stream))
assert len(rows) == 175, len(rows)
assert all(
    row[15:19] == ['courier-v1', 'bounded-v1', '1', 'DecisionCap']
    and int(row[14]) <= 1
    for row in rows[1:]
), 'the named policy or strict command cap was lost'
PY

timeout --kill-after=5s 2m "$binary" review 2 0 8 "$out/decision.png" > "$out/review.txt"
grep -Eq '^decision=8 actor=5 winner=Shoot\(3\) score=[0-9]+ regret=0 choices=[1-9][0-9]* generated=[0-9]+ retained=[0-9]+ routes=[0-9]+ expanded=[0-9]+ pruned=[0-9]+ omitted=0$' "$out/review.txt"
[[ $(identify -format '%wx%h' "$out/decision.png") == 1440x980 ]]
timeout --kill-after=5s 2m "$binary" self-play 2 0 > "$out/self-play.txt"
grep -Eq '^mission=2 seed=0 status=Won round=[0-9]+ replay=verified work=Work ' "$out/self-play.txt"
timeout --kill-after=5s 2m "$binary" review 2 0 8 "$out/delayed.png" 6 9
timeout --kill-after=5s 2m "$binary" review 2 0 8 "$out/zero.png" 0 0 > "$out/zero.txt"
grep -Eq '^match expanded=0 omitted=[1-9][0-9]* regret=[1-9][0-9]*$' "$out/zero.txt"
timeout --kill-after=5s 2m "$binary" review 2 0 0 "$out/courier-cap.png" 0 1 courier-v1 0 > "$out/courier-cap.txt"
grep -Fq 'policy=courier-v1 decision_cap=0 terminal=DecisionCap' "$out/courier-cap.txt"
[[ $(identify -format '%wx%h' "$out/courier-cap.png") == 1440x980 ]]
timeout --kill-after=5s 2m "$binary" review 2 0 4 "$out/courier-decision.png" 0 1 courier-v1 4096 > "$out/courier-decision.txt"
grep -Eq '^decision=4 actor=5 winner=Shoot\(3\)' "$out/courier-decision.txt"
[[ $(identify -format '%wx%h' "$out/delayed.png") == 1440x980 ]]
if cmp -s "$out/decision.png" "$out/delayed.png"; then
    echo 'Delayed decision unexpectedly matched the immediate view' >&2
    exit 1
fi
reject invalid-hold 'hold must be 0 or 6' review 2 0 8 "$out/invalid.png" 3 0
reject invalid-prefix 'decision outside recording' review 2 0 999999 "$out/invalid.png"
reject capped-prefix 'decision outside recording' review 2 0 1 "$out/invalid.png" 0 1 courier-v1 0
reject invalid-policy 'expected cover-v1 or courier-v1' review 2 0 0 "$out/invalid.png" 0 1 unknown-v1 0
reject missing-review-arg 'missing output path' review 2 0 8
[[ ! -e $out/invalid.png ]] || { echo 'Invalid review emitted an image' >&2; exit 1; }
printf 'Search CLI checks passed\n'
