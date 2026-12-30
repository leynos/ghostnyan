# Debugging plan for a frozen deployment on WSLg

Prepared on 28 December 2026 at 18:09 UTC for the deployment failure reported
against the preview. This blocks play and may close other desktop windows. The
planning agent records the evidence and delegates each falsification test to an
`alchemist` agent. The agents run independently of the planner.

## Problem and evidence

In a Linux development build on Windows Subsystem for Linux (WSL), run
`cargo run`, choose **Start Campaign** and click **Deploy**. The game freezes
and exits instead of showing the playable squad. The user saw the following
messages.

```plaintext
WARNING: dzn is not a conformant Vulkan implementation, testing use only.
Io error: Broken pipe (os error 32)
Io error: Broken pipe (os error 32)
Error: ExitFailure(1)
```

At 18:07:23 and 18:07:49 the WSLg display service recorded Weston terminating
with signal 11. Both sessions included the game. The second opened the remote
audio channel about nine seconds before the failure. The preview at e774ce8
passed an isolated X11 window test with a software Vulkan device and a silent
audio device. The active renderer, first failing component and precise timing
of the clicks on the affected desktop remain uncertain.

## Test boundaries

Use the unmodified `target/debug/ghostnyan` from e774ce8. Keep evidence in
`../ghostnyan.scratch/evidence/deploy-crash/` in per-test subdirectories. Use
disposable player directories, a private X virtual framebuffer (Xvfb) or an
isolated Wayland display and private sound devices. Never send input to the
user's desktop, restart WSL or try to crash the shared compositor. Do not
change system settings. Bound all processes and keep the logs free of private
desktop data. See `tests/campaign-window.sh` for window isolation.

## Hypotheses and execution order

### H1. A lost Wayland connection explains the game's error

High plausibility. Weston stopped at the same time. If the connection fails,
the window loop should return the reported error. Trace the message and
termination path through the locked winit and Wayland crates. Where possible,
close only an isolated test compositor while the game is running. A different
error on a confirmed Wayland disconnect, or evidence that this path cannot emit
the observed error, would weaken the diagnosis. Distinguish the failure the
client observes from the cause of the display server crash.

### H2. The Vulkan driver alone fails during the first animated frames

Medium plausibility. Deploy starts regular redraws. The driver named in the
warning may only have been enumerated. Compare the actual development game on
an isolated Xvfb display with Mesa's D3D12 Vulkan driver (dzn) and the software
Vulkan driver (lavapipe). Use a null audio device, a fresh profile and mouse
clicks at both buttons. Check a responsive map after at least 15 seconds, a
changed screen and a second input. A working dzn run rules out an unconditional
driver failure. An unsupported Xvfb surface is inconclusive. Record driver and
display selection and distinguish a warning from failure.

### H3. Starting the sound stream terminates the compositor

Medium plausibility. `Game::deploy` opens the audio stream and plays the score
and first voice line. Compare both recorded sessions with WSLg's audio and
Weston diagnostics. Check upstream reports for the installed version,
differentiating a failed send after display loss from an earlier failure. A
crash with no active audio stream would contradict a necessary audio trigger.
Isolated successful audio alone cannot exclude a fault in the remote sound
service. Do not use the shared sound server as a test.

### H4. Opening the default sound device blocks the window thread

High plausibility after the authorized test on XWayland. A live session with an
empty PipeWire sink list spent about 20 seconds on the briefing before the map
appeared with audio off. The silent test device did not exhibit this wait. Test
the patched game on a private Xvfb display with an isolated PipeWire daemon
without an output and then an ALSA null device. Measure elapsed time from
Deploy to a real tactical frame. A thread trace stuck in the device open call
identifies the boundary. A responsive device open throughout the freeze would
contradict this explanation. Use only private sound servers and keep the live
desktop untouched.

## Stopping conditions

Report the strongest surviving explanation, evidence against it, missing
controls and the smallest safe remedy. A successful isolated run establishes a
viable alternate path only. If evidence cannot identify Weston's internal
fault, preserve that distinction. Verify the remedy on isolated displays and
retain an explicit choice of desktop backend.

## Results and decisions

### Connection loss and the display workaround

Closing the isolated Weston server reproduced both broken pipe messages and the
same exit status. Both desktop crashes faulted at the same offset in Pixman.
This matches [WSLg issue 1386](https://github.com/microsoft/wslg/issues/1386).
It explains how the game exits. The evidence does not establish which operation
inside Weston triggered the fault.

Both the default driver selection and the software driver kept a clickable X11
map open for 15 seconds on the virtual display. The default run also printed
the dzn warning. Forcing dzn alone failed to find an adapter on that display,
so the test cannot establish which device drew the live game. The timing of the
audio channel provides no evidence of a causal link to the compositor crash.

Select X11 for the standard WSLg pair of displays. Preserve custom sockets and
normal Linux behaviour.
[Issue 28](https://github.com/leynos/ghostnyan/issues/28) tracks removal.
Before the change the dual-display test failed to find a Wayland compositor.
Afterwards the game completed both missions in the window test.

With separate permission, a single patched game on the real WSLg desktop used a
disposable profile. It stayed open for 90 seconds after deployment, changed
operative, paused, returned to the title and exited normally. The compositor
recorded no further crash. No desktop settings changed.

### The separate wait for sound

The real game spent about 20 seconds in the briefing and entered play with
sound off. On a private display, switching only the sound device changed the
result. With an ALSA null device the first tactical frame arrived in 0.196
seconds. With a private PipeWire server without an output, the game never
reached that frame within 75 seconds. Two traces taken about 50 seconds apart
showed the window thread waiting in `snd_pcm_pipewire_prepare` under Rodio's
`OutputStream::try_default` inside `Campaign::deploy`. Device startup must
leave the event loop free to render and deliver input, even if the audio
service never responds.
