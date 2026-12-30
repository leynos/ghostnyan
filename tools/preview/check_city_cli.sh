#!/usr/bin/env bash
# Exercise clip validation and raw frame export with the prebuilt game.
set -euo pipefail
game=${1:?Supply the compiled tenement example}
scratch=${2:?Supply an existing scratch directory}
[[ -x "$game" && -d "$scratch" ]] || { echo "Missing binary or scratch" >&2; exit 2; }
dir=$(mktemp -d -- "$scratch/city-cli.XXXXXXXX")
printf 'City capture evidence in %s\n' "$dir"
inputs="$(dirname "$0")/night/tenement.inputs"
timeout --kill-after=5s 180s "$game" city-check 1 0 < "$inputs" > "$dir/check" 2> "$dir/timing"
test ! -s "$dir/check"
grep -Fxq '2634 verified 25 decisions Won' "$dir/timing"

# Editorial cutaways may end before extraction. Check a single RGBA frame.
printf '1 z\n' | timeout --kill-after=5s 60s "$game" city-film 1 0 > "$dir/clip" 2> "$dir/clip-log"
[[ $(wc -c < "$dir/clip") -eq $((1440 * 980 * 4)) ]]
grep -Fxq '1 verified 0 decisions Live' "$dir/clip-log"

if printf '1 click\n' | timeout --kill-after=5s 60s "$game" city-check 1 0 > "$dir/bad" 2> "$dir/error"; then
    echo 'Untargeted click was accepted' >&2
    exit 1
else
    status=$?
    [[ $status -ne 124 && $status -ne 137 ]]
fi
test ! -s "$dir/bad"
grep -Fq 'click requires a target' "$dir/error"
echo 'City CLI checks passed'
