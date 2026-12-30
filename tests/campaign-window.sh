#!/usr/bin/env bash
# Prove that the executable, native directories and window agree on the next
# operation. Keep the two input traces fixed independently of the simulator.
set -euo pipefail

if [[ $# -eq 0 ]]; then
    : "${CAMPAIGN_EVIDENCE:?Set CAMPAIGN_EVIDENCE to an existing scratch directory}"
    # Relative XDG directories fall back to the user's real profile.
    base=$(realpath -e -- "$CAMPAIGN_EVIDENCE")
    run=$(mktemp -d -- "$base/window.XXXXXXXX")
    printf 'Window test evidence in %s\n' "$run"
    export HOME="$run" TMPDIR="$run" XDG_RUNTIME_DIR="$run"
    export XDG_DATA_HOME="$run/data" XDG_CONFIG_HOME="$run/config" XDG_CACHE_HOME="$run/cache"
    export ALSA_CONFIG_PATH="$run/alsa.conf"
    printf 'pcm.!default { type null }\n' > "$ALSA_CONFIG_PATH"
    unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY WSL_DISTRO_NAME WSL_INTEROP GHOSTNYAN_NATIVE_WAYLAND
    unset PULSE_SERVER PULSE_RUNTIME_PATH PULSE_COOKIE PIPEWIRE_RUNTIME_DIR PIPEWIRE_REMOTE
    exec timeout --kill-after=5s 120s xvfb-run -a -s '-screen 0 1800x1250x24 -nolisten tcp' \
        bash "$0" --isolated
fi

# Never send keys to a developer's desktop, including on direct invocation.
if [[ $1 != --isolated || ${TMPDIR-} != /* || $HOME != "$TMPDIR" ||
      ${XAUTHORITY-} != "$TMPDIR"/xvfb-run.*/Xauthority* ]]; then
    echo "The window driver needs its own Xvfb session." >&2
    exit 2
fi

progress="$XDG_DATA_HOME/ghostnyan/progress.json"
options="$XDG_CONFIG_HOME/ghostnyan/options.json"
operation=1

function stop_game() {
    if [[ -n ${pid-} ]]; then
        kill "$pid" 2>/dev/null || true
        wait "$pid" 2>/dev/null || true
    fi
}
trap stop_game EXIT

function keys() {
    xdotool key --delay 55 "$@"
}

# Visibility comes before winit has painted the first frame. Probe a solid
# ink strip, with some latitude for colour conversion.
function wait_for_page() {
    local page=$1 x=$2 y=$3 ink=${4:-gold} sample red green blue
    for ((i=0; i<100; i++)); do
        sample=$(magick import -silent -window "$window" -crop "4x4+$x+$y" \
            -depth 8 rgb:- | od -An -tu1 -N3)
        read -r red green blue <<< "$sample"
        if [[ $ink == gold ]] && ((red > 230 && green > 170 && green < 224 && blue < 40)); then
            return
        fi
        if [[ $ink == mint ]] && ((red >= 95 && red <= 110 && green > 244 && blue > 211)); then
            return
        fi
        kill -0 "$pid"
        sleep 0.05
    done
    magick import -silent -window "$window" "$TMPDIR/missing-$page.png"
    printf 'Expected %s in operation %s\n' "$page" "$operation" >&2
    exit 1
}

function launch_game() {
    # Both sessions use only the private X server; the first also holds audio.
    local -a session=()
    if [[ $operation == 1 ]]; then
        mkfifo "$TMPDIR/held.conf"
        session=(WSL_DISTRO_NAME=Test ALSA_CONFIG_PATH="$TMPDIR/held.conf")
    fi
    env "${session[@]}" target/debug/ghostnyan > "$TMPDIR/operation-$operation.log" 2>&1 &
    pid=$!
    window=$(timeout 25s xdotool search --sync --all --onlyvisible --pid "$pid" --name '^Ghost Nyan$')
    xdotool windowfocus --sync "$window" windowsize --sync "$window" 1440 980 \
        mousemove --window "$window" 947 180
    if [[ $operation == 1 ]]; then
        # Disable flashes, then enable reduced motion to remove timing from orders.
        wait_for_page warning 108 110
        keys Down Return
    fi
    wait_for_page title 398 549
    if [[ $operation == 1 ]]; then
        jq -e '.value.flashes == false' "$options" >/dev/null
        check_guide_playback
        keys Down Down Return Down Down Right Escape
    fi
    keys Home
    xdotool mousemove --window "$window" 170 570 click 1
    wait_for_page briefing 335 668
    xdotool mousemove --window "$window" 170 685 click 1
    wait_for_page deployment 7 14
    keys z
    if [[ $operation == 1 ]]; then
        check_map_controls
        check_local_orders
        # Only answer the sound device after map input works. The write
        # also proves there is a real reader waiting for the configuration.
        timeout 5s tee "$TMPDIR/held.conf" < "$ALSA_CONFIG_PATH" > /dev/null
    fi
}

# Compare stable strips of the real window, excluding weather and subtitles.
function strip_signature() {
    magick import -silent -window "$window" -crop "$1" -depth 8 rgb:- | sha256sum
}

# A route can still be drawing when the keyboard has accepted Home. Capture
# the door baseline only after the moving actor and camera have both settled.
function settled_strip() {
    local strip=$1 previous current stable=0
    previous=$(strip_signature "$strip")
    for ((i=0; i<100; i++)); do
        sleep 0.05
        current=$(strip_signature "$strip")
        if [[ $current == "$previous" ]]; then
            ((stable += 1))
            if ((stable >= 10)); then
                printf '%s\n' "$current"
                return
            fi
        else
            stable=0
        fi
        previous=$current
        kill -0 "$pid"
    done
    magick import -silent -window "$window" "$TMPDIR/unsettled-strip.png"
    printf 'Expected %s to settle before comparing door states\n' "$strip" >&2
    exit 1
}

function wait_for_strip() {
    local strip=$1 expected=$2 relation=$3 now
    for ((i=0; i<100; i++)); do
        now=$(strip_signature "$strip")
        if [[ $relation == same && $now == "$expected" ]] ||
           [[ $relation == different && $now != "$expected" ]]; then
            return
        fi
        kill -0 "$pid"
        sleep 0.05
    done
    magick import -silent -window "$window" "$TMPDIR/unexpected-strip.png"
    printf 'Expected %s to be %s after mouse input\n' "$strip" "$relation" >&2
    exit 1
}

function click_control() {
    xdotool mousemove --window "$window" "$1" "$2" click 1
}

# Check the moving figure separately from the gold Stop button.
function check_guide_playback() {
    local button=260x45+1092+835 figure=170x166+1116+341 playing stopped pose
    keys End Up Return
    wait_for_page autoplay 1230 838
    playing=$(strip_signature "$button")
    keys Down
    wait_for_page second-entry 100 298
    pose=$(strip_signature "$figure")
    wait_for_strip "$figure" "$pose" different
    click_control 1210 860
    wait_for_strip "$button" "$playing" different
    stopped=$(strip_signature "$button")
    xdotool click 5
    wait_for_page third-entry 100 402
    wait_for_strip "$button" "$stopped" same
    keys space
    wait_for_strip "$button" "$playing" same
    keys Escape Home
    wait_for_page title 398 549
}

function check_floor_and_weapon() {
    local weapon=300x30+568+842 floor=156x32+560+38 street next standard surge
    street=$(strip_signature "$floor")
    standard=$(strip_signature "$weapon")
    xdotool click 5
    wait_for_strip "$weapon" "$standard" different
    surge=$(strip_signature "$weapon")
    xdotool click 4
    wait_for_strip "$weapon" "$standard" same
    keys p
    wait_for_strip "$weapon" "$surge" same
    xdotool click 4
    wait_for_strip "$weapon" "$standard" same
    xdotool click --repeat 3 --delay 1 5 click --repeat 2 --delay 1 4
    wait_for_strip "$weapon" "$surge" same
    xdotool click 4
    wait_for_strip "$weapon" "$standard" same
    xdotool click 9
    wait_for_strip "$floor" "$street" different
    next=$(strip_signature "$floor")
    xdotool click 8
    wait_for_strip "$floor" "$street" same
    click_control 877 38
    wait_for_strip "$floor" "$next" same
    click_control 785 38
    wait_for_strip "$floor" "$street" same
}

function choose_local_order() {
    local order=$1
    keys Home
    click_control 736 361
    wait_for_page orders 452 870
    click_control 1160 825
    wait_for_page "$order" 938 870 mint
    magick import -silent -window "$window" -sampling-factor 4:4:4 -quality 93 "$TMPDIR/$order.jpg"
    click_control 1160 888
}

function check_local_orders() {
    local floor=156x32+560+38 threshold=88x95+728+258 street closed
    street=$(strip_signature "$floor")
    click_control 512 178
    click_control 512 178
    choose_local_order ascend
    wait_for_strip "$floor" "$street" different
    choose_local_order descend
    wait_for_strip "$floor" "$street" same
    keys 4 Home
    click_control 904 486
    click_control 904 486
    keys Home
    closed=$(settled_strip "$threshold")
    choose_local_order open
    wait_for_strip "$threshold" "$closed" different
    choose_local_order close
    wait_for_strip "$threshold" "$closed" same
    keys r Down Return
    wait_for_page redeploy 7 14
    keys z
}

function check_map_controls() {
    check_floor_and_weapon
    keys Home
    xdotool mousemove --window "$window" 736 362 click 1
    wait_for_page compass 452 870
    keys Left Right Right
    xdotool mousemove --window "$window" 608 882
    wait_for_page cancel 656 872
    xdotool click 1 mousemove --window "$window" 810 456 click 3 click 3 \
        mousedown 2 mousemove --window "$window" 1020 536 mouseup 2
    keys Home
}

function move_squad() {
    local x=$1 y=$2
    shift 2
    keys "$@"
    xdotool mousemove --window "$window" "$x" "$y" mousedown 1 mouseup 1 key Return
}

function verify_win() {
    local count=$1
    for ((i=0; i<150; i++)); do
        if [[ -f $progress ]] && jq -e --argjson n "$count" \
            '.version == 1 and .value == $n' "$progress" >/dev/null; then
            jq -e '.value.reduced and .value.flashes == false and .value.music' "$options" >/dev/null
            printf 'Saved operation %s\n' "$count"
            keys Escape Escape
            wait "$pid"
            unset pid
            return
        fi
        kill -0 "$pid"
        sleep 0.1
    done
    printf 'Operation %s failed to save\n' "$count" >&2
    exit 1
}

# Every move contains the destination on the 1440 by 980 canvas, an operative
# number and camera keys. Only the first launch should see a flash warning.
while read -r command args; do
    read -ra fields <<< "$args"
    case "$command" in
        launch)
            [[ -z ${pid-} && $operation == "$args" ]]
            launch_game
            ;;
        keys) keys "${fields[@]}" ;;
        move) move_squad "${fields[@]}" ;;
        verify)
            [[ $operation == "$args" ]]
            verify_win "$operation"
            ((operation += 1))
            ;;
        *) echo "Unknown order: $command" >&2; exit 1 ;;
    esac
done < tests/campaign.orders
[[ $operation == 3 && -z ${pid-} ]]
jq -e '.value == 2' "$progress" >/dev/null
