# Keep the boots on the board

Start with `cargo run --release --example tenement -- city 1 0`. Follow the
courtyard runner up the left staircase. Watch the white rim under the boots as
the next floor comes into view. The map, foot and rim should agree throughout
the climb. Then try the service ladder on the right. The body stays on the
front of the ladder on both journeys.

Accepted squad routes carry a sight snapshot for each arrival tile. Playback
uses those snapshots during the stride, so a newly observed guard appears at
the crossing and a guard lost behind cover disappears there. A translucent
glass pane retains its ink and depth during the architectural bake: actors
behind the pane are tinted by it, while actors in front cover it. Check both
sides when adding a transparent foreground material. See
[The Missing Shot](../self-play.md#rebuild-the-missing-shot) for an edit that
aligns the same attack on two different branches.

## Choose a pose before animating

Use the [sprite workshop](sprites.md) to make one clean, full-height figure.
Keep an unbroken silhouette around the ears, tail, rifle and boots. Place it on
a transparent 160 by 160 canvas. Leave the bottom eighteen rows for weight
shifts. Keep more room on the muzzle side for a thrust.

1. Use PixelLab's `generate-8-rotations-v3` for the turn. Inspect a contact
   sheet alongside the same handed prop before ordering animation. Look at the
   backpack, sling and muzzle as well as the face.
2. Register the directions clockwise from screen east. Positive map X is
   south-east and positive map Y is south-west. The camera halves the vertical
   component on screen. Choose the bearing **before** that foreshortening or
   the soldier sights across a diagonal step.
3. Use `animate-with-text-v3` for a stride, flinch or change of stance. Give
   the model the first pose. For a loop, also use it as the last pose. Count
   the returned images including the boundary pose. Exclude the duplicate
   endpoint from the game sheet. Keep the final pose for a collapse.
4. For an action with a fixed contact, supply key poses. Use
   `edit-images-v2` to sling the weapon first. Use `estimate-skeleton` to
   locate the original joints. Correct the wrist and ankle positions, then send
   a short cycle to `animate-with-skeleton-v3`. Put the hand on a rung before
   the opposite leg extends. Keep the torso and pack clear of the rails. A
   reversed cycle works for the descent of a ladder. Stairs need their own
   downward-facing take.
5. Watch the first, middle and last poses beside their neighbours. A beautiful
   action with a second muzzle flash on a reload is a bad cue. Check the mask
   on a mid-tone background as well as over the dark game board.

Pilot the most demanding angle on the smallest and largest cast members. Check
the response and save the job identifier immediately. A request with no
acknowledgement may already have consumed credit. See the
[recovery notes](../pixellab-field-notes.md).

## Pack a take

The game embeds the finished sheets. Rebuilding or recording a match never
contacts a generation service. To repack from a local archive, give
[the packer](../../tools/choreograph.py) directories named for each actor and
take, such as `copper-pace1/0.png`, `copper-pace1/1.png` and so on. Read
`resolve` for the pilot and mirrored take names, and `PAGES` for column counts.
The original generation archive is local to the artist.

```sh
git scratch create active motion-review --purpose "Review new motion sheets"
out=../ghostnyan.scratch/active/motion-review
takes=/path/to/local/pixellab-takes
test -d "$takes/copper-pace1"
uv run tools/choreograph.py "$takes" --output "$out" --only pace
uv run tools/test_choreograph.py
```

The test checks the installed pages. Compare the candidate in the scratch
folder against them before replacing any. Every cell must retain a transparent
border on all four sides. A single scale covers the whole take. Shrinking a
crouch to the standing height of the previous image pumps the head up and down.
Restoring the foot to exactly the same scanline every frame has the same
problem when a boot swings towards the camera. Use a six-pixel allowance for
travel and three pixels for stationary actions.

Each 128-pixel square has a pivot at (64, 111). The toes can project a little
below the pivot. Each ordinary page has eight rows and one action per page. The
link page has three rows for ascent, descent and rungs. Compare the last rung
with the next stride. An isolated ladder loop cannot reveal a boot passing
through a gallery edge.

## Cross a threshold

![Indigo approaches, opens, crosses and closes the flat door](threshold.jpg)

*Indigo enters the flat. The silhouette behind the wall gives way to the
ordinary sprite where the opening reveals the corridor.*

To see both directions, use the following trace from the project root. The
first confirmation includes three approach steps. The return is a single 8
action point step. These are absolute world coordinates.

```sh
cargo run --release --example tenement -- city-check 1 0 <<'ORDERS'
30 4 z
10 8,5,0 click
75 ok
10 7,5,0 click
66 ok
ORDERS
```

Run the same trace with `city-film` to inspect the frames. Check the reach,
turn of the leaf, planted boot and latch in that order. A 30 Hz take uses 12
ticks to open, eight to cross and 12 to close. Keep a copy of the colour and
depth behind each displaced column. Restore both before drawing another pose or
changing the floor. A skip must close the leaf too.

Use short, dry contacts. The two Audiogen door recordings have a separate
channel so the next heel does not cut off the latch. The quieter catch opens
the door. The heavier clunk closes it. Trim the leading silence, filter low
rumble and fade the release before exporting 24 kHz mono waveforms. Alternate
two slightly different pitches of the stair tread nine ticks apart. Ladder
rungs use a separate metallic contact every eleven ticks. Listen on descent as
well as ascent and compare with the eight-tick street gait.

## Loop the score

For *Rent Strike*, the original Audiogen take was a 96-second instrumental,
with a muted bass and electric piano at 84 beats per minute. Ask for a steady
pulse and room for the radio. Listen for a repeatable hit before choosing a
loop length. Count 32 bars of four beats at 48 kHz, rounding once at the end to
4,388,571 stereo frames. Crossfade the two matching snare releases between 2.83
and 3.25 seconds and the same interval one lap later. Use a raised cosine for
one take and its complement for the other. Put the join at the end of the loop
and start immediately after the overlap.

Export a stereo MP3 at 192 kbit/s with a Xing header. Check the decoded sample
count using the actual game decoder. A player that adds encoder padding can
sound fine on the first lap. Run the test below, then listen across the join.

```sh
cargo test --locked --lib music_returns_to_the_first_sample_after_32_bars
```

Deploy with **Voice** and **Music** enabled. The score fades in over 400 ms at
a gain of 0.16. Listen to the first radio line against the beat. Pause and
resume, mute with **M**, then turn just the music off in **Options**. Give a
cover order to check the voice channel. Confirm that the footfalls remain
audible. This loop has no tactical triggers. The film editor supplies its own
score to the silent frame stream.

## Film an actual order

The first expanded operation has a
[winning input sequence](../../tools/preview/night/tenement.inputs). The first
number on each line is the number of 30 Hz ticks to show after the inputs. A
coordinate sets the pointer, `click` previews, `ok` confirms or explicitly
skips active playback, and `end` ends a phase. Use `home`, `up`, `down` or the
corresponding letter and number keys for the camera and orders. `off` clears
the pointer. Use `t` to open the compass, `left` or `right` to preview,
`cancel` to dismiss or `ok` to commit. Use `aim` for a right-click and `u` at a
landing to preview the crossing.

```sh
cargo build --release --locked --example tenement
game=target/release/examples/tenement
input=tools/preview/night/tenement.inputs
out=../ghostnyan.scratch/active/motion-review
"$game" city-check 1 0 < "$input"
set -o pipefail
"$game" city-film 1 0 < "$input" 2>"$out/timing.log" |
  ffmpeg -f rawvideo -pix_fmt rgba -s 1440x980 -r 30 -i - \
    -pix_fmt yuv420p -c:v libx264 "$out/tenement.mp4"
```

The dry run executes the same simulation and camera clock without encoding
images. Check for 2,634 frames, 25 decisions and a win. Keep the log separate
from raw frames. Both modes reject invalid squares, premature orders, empty
clips and clips longer than 5,400 ticks or 16 KiB of input. They replay the
decisions before reporting success. Discard partial output if either programme
fails. Footfalls and impacts are recorded against the frame on which they
occur, including turns spent lining up a shot.

Try these shorter checks before filming a whole operation. The first cancels
one turn, commits two opposite steps and changes aim. Onyx ends facing east
with 98 AP. The second sends Indigo up and down the hospital stairs.

```sh
"$game" city-check 1 0 <<'ORDERS'
10 t left cancel
22 t right ok
18 t left ok
30 4 home aim
ORDERS
"$game" city-check 10 0 <<'ORDERS'
10 4 home
135 6,0,1 click ok
95 6,5,0 click ok
ORDERS
```

Run the hospital take through `city-film` as well. In this 240-frame cut,
inspect zero-based frames 100 and 101 going up, then 159 and 160 coming down.
The ten-tick dissolve belongs at the top of the flight. Watch the silhouette
against the near rail and the bed behind the landing. Moving the bed two
squares cleared the actor's head. The
[crossing test](../../examples/tenement/play/motion/crossing_tests.rs) counts
opaque body pixels separately from the translucent outline. A successful
navigation replay alone would have missed the obstruction.

## Edit Still Here

Build the release example as above. From the main checkout, run the following
commands to make a 56-second film at 1,920 by 1,080 with stereo audio and
optional English subtitles. The tests use the built game and the same encoder.

```sh
git scratch create active rushes --purpose "Inspect operation footage"
out=../ghostnyan.scratch/active/rushes
uv run tools/preview/test_dispatch.py
uv run tools/preview/dispatch.py "$out"
```

Open `still-here.mp4`. The directory also contains an English subtitle file
(`.srt`), a still for the cover (`.jpg`) and the stereo mix (`.wav`). Allow a
gigabyte of free space. The script uses local takes, including nine original
Fish Audio radio lines and the earlier sign-off. It neither synthesizes new
speech nor publishes the result.

The squad in the tenement plays one continuous winning game. The edit cuts
between that game, a separate look at the floors and the opening positions of
other operations. The closing sheet uses all 29 opening cameras. The ink
panels, portraits and close-ups belong to the edit. The command costs, routes,
health bars, interrupts, hit flashes and outcome come from the game.

1. Inspect the clock in the recording directory under `camera/`. A change to
   the executable, input bytes, seed or operation selects a fresh recording.
   Each new take must finish the replay before it can enter the cache. If a
   digest changes, move that take aside and inspect it before recording again.
2. In [the edit](../../tools/preview/night/edit.py), choose the first frame to
   include and the first to leave out. The camera and output clocks both run at
   30 Hz. A longer output interval repeats source frames. Put the cue on the
   **first** presentation of the event. A shot can otherwise be heard after the
   target has already flinched.
3. Check the first, middle and last frame of each crop. During a descent the
   ground moves as well as the figure. Leave room for the last boot below a
   railing and keep the corner caption away from the feet.
4. Listen to the beginning, middle and end. Renumber the audio samples after
   loudness normalization and before adding the radio delay. An earlier cut
   lost the voice and music together while the independently mixed effects kept
   playing. The audio test isolates the voice and checks every line.
