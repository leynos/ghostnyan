"""Mix the existing radio takes against the stage input clock."""

import sys, subprocess
from pathlib import Path

d = Path(sys.argv[1])
ff = sys.argv[2]
media = Path("tools/preview/media")
s = Path("examples/tenement/play/sounds")
sources = [(media / "score.opus", 0, 0.42, 56), (media / "rain.opus", 0, 0.4, 7)]


def t(i):
    return 2.8 + i * 0.08


for name, start in [("ready", 2.5), ("guard", t(135)), ("pickup", t(463)), ("clear", t(592) + 0.25)]:
    sources.append((s / (name + ".mp3"), start, 2.35, 4))
for i in [30, 45, 55, 65, 75, 170, 185, 253, 331, 348, 417, 436, 535, 579]:
    sources.append((s / "select.wav", t(i), 0.74, 0.42))
for i in (108, 517):
    sources.append((s / "shot.wav", t(i), 2.3, 1.4))
for i in (211, 280, 376):
    sources.append((s / "metal.wav", t(i), 1.25, 1.35))
sources.append((media / "bell.opus", 52.8, 0.68, 3.2))


def mix(name, duration):
    args = [ff, "-v", "error", "-y"]
    filters = []
    for i, (path, start, vol, length) in enumerate(sources):
        args += ["-i", str(path)]
        filters.append(
            f"[{i}:a]atrim=duration={length},aresample=48000,aformat=channel_layouts=stereo,volume={vol},afade=t=out:st={length - 0.13}:d=.13,adelay={round(start * 1000)}:all=1[a{i}]".replace(
                "d=.13", "d=0.13"
            )
        )
    filters.append(
        "".join(f"[a{i}]" for i in range(len(sources)))
        + f"amix=inputs={len(sources)}:normalize=0,alimiter=limit=0.89:level=0:latency=1,afade=t=out:st={duration - 1.2}:d=1.2[out]"
    )
    subprocess.run(
        args + ["-filter_complex", ";".join(filters), "-map", "[out]", str(d / f"{name}.wav")], check=True
    )


mix("mix", 56)

sources = [(media / "score.opus", 0, 0.53, 43.2), (media / "rain.opus", 0, 0.45, 8)]
for n in [1, 2, 4, 5, 6, 12, 13, 14, 17, 18]:
    sources.append((s / "select.wav", n * 2.16, 0.65, 0.42))
for n in [8, 8.17, 10, 16, 16.17]:
    sources.append((s / "shot.wav", n * 2.16, 1.6, 1.2))
sources.extend([(s / "pickup.mp3", 6.48, 2.1, 3), (s / "clear.mp3", 41.04, 2.0, 2.1)])
mix("inference", 43.2)
