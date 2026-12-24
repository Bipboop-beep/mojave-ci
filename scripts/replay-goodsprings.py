"""Replay the route of nv-rs issues #28 and #29 with a local nvtest.fos.

A difference between two modes only shows that their pictures differ; it does not say
which one is right. That needs a comparison with the original game.

Run on Linux with Python 3.10+ and a packaged play.sh. Supply the game's installation
folder and a save in Doc Mitchell's house with the DLC prompts dismissed.
Use 1920x1080 windowed FalloutPrefs.ini settings and keep the game focused.
Each run creates a new profile below the output folder. Inspect the window BMPs
to confirm the save loaded, the console closed and the player walked outside.

Example (use a new output directory each time)
    python3 scripts/replay-goodsprings.py distribution/unix/play.sh GAME SAVE.fos FalloutPrefs.ini results
"""
import argparse
import os
from pathlib import Path
import shutil
import struct
import subprocess

FRAMES = (700, 1000, 1300, 1600, 1950, 2100, 2300)
SCAN = dict(zip("qwertyuiopasdfghjklzxcvbnm ",
                [*range(16, 26), *range(30, 39), *range(44, 51), 57]))


def console(start, command):
    yield f"{start}:29:3"
    for index, char in enumerate(command):
        yield f"{start + 10 + index * 4}:{SCAN[char]:x}:2"
    enter = start + 12 + len(command) * 4
    yield f"{enter}:1c:3"
    yield f"{enter + 12}:29:3"


def replay(args, name, mode):
    folder = args.output.resolve() / name
    docs = folder / "nv-rs/game/Documents/My Games/FalloutNV"
    saves = docs / "Saves"
    saves.mkdir(parents=True)
    shutil.copyfile(args.save, saves / "nvtest.fos")
    sidecar = args.save.with_suffix(".nvse")
    if sidecar.exists():
        shutil.copyfile(sidecar, saves / "nvtest.nvse")
    shots = folder / "shots"
    shots.mkdir()
    keys = [*console(400, "load nvtest"), "1400:11:120",
            *console(1700, "coc goodsprings"), "2000:29:3", "2090:11:150"]
    env = {k: v for k, v in os.environ.items() if not k.startswith("NV_")}
    env.update(XDG_DATA_HOME=str(folder), NV_D3D9="wgpu",
               NV_RS_GAME=str(args.game.resolve()), NV_PRESET="fixes",
               NV_REPEATABLE="2350", NV_BORDERLESS="0", NV_SHOT=str(shots),
               NV_SHOT_LIST=",".join(map(str, FRAMES)), NV_MOVE_KEYS=",".join(keys),
               NV_MOVE_MOUSE="1550:4:0:60")
    if mode:
        env["NV_TYPED"] = mode
    shutil.copyfile(args.prefs, docs / "FalloutPrefs.ini")
    with (folder / "run.log").open("w") as log:
        subprocess.run([args.launcher.resolve()], env=env, stdin=subprocess.DEVNULL,
                       stdout=log, stderr=subprocess.STDOUT, check=True)
    for frame in FRAMES:
        capture = shots / f"wgpu-window-{frame:06}.bmp"
        pixels(capture)


def pixels(path):
    data = path.read_bytes()
    if (data[:2] != b"BM" or len(data) != 54 + 1920 * 1080 * 4
            or struct.unpack_from("<I", data, 10)[0] != 54
            or struct.unpack_from("<iiHHI", data, 18) != (1920, -1080, 1, 32, 0)):
        raise ValueError(f"Expected a 1920x1080 top-down 32-bit window capture at {path}")
    return memoryview(data)[54:].cast("I")


def difference(left, right):
    if left == right:
        return 0, 0
    changed = peak = 0
    for a, b in zip(left, right, strict=True):
        if (a ^ b) & 0xffffff:
            changed += 1
            for shift in (0, 8, 16):
                peak = max(peak, abs(((a >> shift) & 255) - ((b >> shift) & 255)))
    return changed, peak


def compare(folder):
    rows = []
    for frame in FRAMES:
        capture = Path("shots") / f"wgpu-window-{frame:06}.bmp"
        default = pixels(folder / "default" / capture)
        if difference(default, pixels(folder / "repeat" / capture)) != (0, 0):
            raise RuntimeError(f"Default replay varied at present {frame}")
        translated = pixels(folder / "translated" / capture)
        rows.append((frame, "default", "translated", *difference(default, translated)))
        for name in ("no-dispatch", "no-lockfree"):
            control = pixels(folder / name / capture)
            rows.append((frame, "default", name, *difference(default, control)))
            rows.append((frame, "translated", name, *difference(translated, control)))
    print("present,reference,mode,changed_pixels,peak_channel_delta")
    for row in rows:
        print(*row, sep=",")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("launcher", "game", "save", "prefs", "output"):
        parser.add_argument(argument, type=Path)
    args = parser.parse_args()
    if not args.save.is_file() or not args.prefs.is_file():
        parser.error("Supply an existing .fos save and FalloutPrefs.ini")
    args.output.mkdir()
    for name, mode in [("default", None), ("repeat", None), ("translated", "off"),
                       ("no-dispatch", "dispatch:off"), ("no-lockfree", "lockfree:off")]:
        replay(args, name, mode)
    compare(args.output)
