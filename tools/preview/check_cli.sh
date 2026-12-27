#!/usr/bin/env bash
# Exercise the built example's offline command boundary without Cargo.
set -euo pipefail

binary=${1:?Supply the built tenement example}
scratch=${2:?Supply an existing scratch directory}
[[ -x $binary && -d $scratch ]] || { echo 'Binary or scratch directory missing' >&2; exit 2; }
out=$(mktemp -d -- "$scratch/cli-check.XXXXXXXX")
printf 'CLI evidence in %s\n' "$out"

check_png() {
    local actual
    actual=$(identify -format '%wx%h' "$1")
    [[ $actual == "$2" ]] || { printf '%s: expected %s, got %s\n' "$1" "$2" "$actual" >&2; return 1; }
}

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

timeout --kill-after=5s 45s "$binary" self-play 2 0 > "$out/match.txt"
grep -Eq '^mission=2 seed=0 status=Won round=2 replay=verified work=Work ' "$out/match.txt"

timeout --kill-after=5s 45s "$binary" replay-check > "$out/replay.stdout"
test ! -s "$out/replay.stdout"

timeout --kill-after=5s 45s "$binary" voxels 2 101 > "$out/voxels.txt"
printf '%s  %s\n' c138f82fc8b2af4ef783118697cee91b916e4caa0c82b187a4d92ae6fc413b1f "$out/voxels.txt" | sha256sum --check --status

timeout --kill-after=5s 2m "$binary" play 2 101 "$out/play.png" 0
check_png "$out/play.png" 1440x980

timeout --kill-after=5s 5m "$binary" frames tenement | wc -c > "$out/frames.bytes"
[[ $(< "$out/frames.bytes") == 466560000 ]] || { echo 'Unexpected frame byte count' >&2; exit 1; }

timeout --kill-after=5s 2m "$binary" sheet "$out/sheet.png"
check_png "$out/sheet.png" 2160x2025

printf '@district\nscope 0 0 0\n' > "$out/map.txt"
timeout --kill-after=5s 45s "$binary" - "$out/stdin.png" 0 < "$out/map.txt"
check_png "$out/stdin.png" 1440x810

reject unknown-name 'unknown location' no-such-location
reject frames-args 'frames needs a district name' frames
reject sheet-args 'sheet needs an output PNG path' sheet
head -c 65537 /dev/zero | tr '\0' x > "$out/oversize.map"
reject oversize 'map exceeds 64 KiB' - "$out/oversize.png" < "$out/oversize.map"
[[ ! -e $out/oversize.png ]] || { echo 'Oversize map emitted an image' >&2; exit 1; }
printf 'Offline CLI checks passed\n'
