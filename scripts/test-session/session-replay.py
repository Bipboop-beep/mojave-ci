#!/usr/bin/env python3
"""The recordings of a test session.
  session-replay.py pack SESSION            gives each recording its script, and closes one that a crash left open
  session-replay.py plan RECORDING          the replay's switches, one NAME=VALUE a line
  session-replay.py compare RECORDING       what the replays of a recording have in common, and with the recorded run
Only loading-screen picture differences are reported without failing an otherwise equal replay.
"""
import hashlib
import os
import re
import shutil
import sys

PICTURES = 8


def read(path):
    try:
        with open(path, errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def frames_of(folder):
    """(from, to) of a recording."""
    d = dict(l.split(": ", 1) for l in read(os.path.join(folder, "recording.txt")).splitlines() if ": " in l)
    return int(d["from"]), int(d["to"])


def track(path, end):
    """Frame number -> the frame's line without what only names it; the last line may be cut short."""
    rows = {}
    for line in read(path).split("\n")[1:-1]:
        f = line.split("\t")
        if len(f) != 11 or f[0] != str(len(rows)) or not all(f):
            raise ValueError(f"incomplete track at frame {len(rows)}")
        rows[len(rows)] = f[1:]
    if not rows:
        raise ValueError("incomplete track: no frames")
    if end <= 0 or len(rows) < end:
        raise ValueError(f"incomplete track: {len(rows)} frames, expected {end}")
    return rows


def pack(session):
    root = os.path.join(session, "recordings")
    text = read(os.path.join(session, "input.tsv"))
    frame, open_at, last = 0, {}, 0
    for line in text.split("\n")[1:-1]:
        if line.startswith("f "):
            frame += 1
        elif line.startswith("r "):
            _, n, on = line.split(" ")
            if on == "1":
                open_at[int(n)] = frame
            else:
                open_at.pop(int(n), None)
    for n, start in open_at.items():
        folder = os.path.join(root, f"{n:02d}")
        if not os.path.exists(os.path.join(folder, "recording.txt")):
            os.makedirs(folder, exist_ok=True)
            shutil.copy(os.path.join(session, "input.tsv"), folder)
            with open(os.path.join(folder, "recording.txt"), "w") as f:
                f.write(f"from: {start}\nto: {frame}\n")
            print(f"Recording {n:02d} was still running when the game ended: it goes to the last frame.")
    if not os.path.isdir(root):
        return
    for name in sorted(os.listdir(root)):
        folder = os.path.join(root, name)
        start, end = frames_of(folder)
        if start >= end:
            print(f"Recording {name} has no frames. Skipping replay.")
            continue
        for part in ("track.tsv", "times.tsv"):
            lines = read(os.path.join(session, part)).split("\n")
            with open(os.path.join(folder, part), "w") as f:
                f.write("\n".join(lines[:1] + [l for l in lines[1:-1] if int(l.split("\t")[0]) < end]) + "\n")
        script = os.path.join(folder, "replay.sh")
        with open(script, "w") as f:
            f.write(
                "#!/bin/bash\n# Plays this recording again, without a person. A number after it repeats it that often.\n"
                'cd "$(dirname "$(readlink -f "$0")")" && exec bash ../../../../test.sh replay "$PWD" "$@"\n'
            )
        print(f"Recording {name}: frames {start} to {end}. Again: bash {script}")


def replay_frames(folder):
    start, end = frames_of(folder)
    if start >= end:
        sys.exit("Recording has no frames.")
    return start, end


def plan(folder):
    start, end = replay_frames(folder)
    rows = track(os.path.join(folder, "track.tsv"), end)
    span = end - start
    marks = sorted({start + span * i // PICTURES for i in range(PICTURES)} | {end - 1})
    shots = sorted({int(rows[m][3]) for m in marks if m in rows and int(rows[m][3]) > 0})
    print(f"NV_TEST_REPLAY={folder}/input.tsv")
    print(f"NV_TEST_REPLAY_TO={end}")
    print("NV_TEST_REPLAY_SAVE=replayend")
    print("NV_SHOT_LIST=" + ",".join(map(str, shots)))


def digest(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def pixels(path):
    """The picture's bytes: a BMP as it is, else through ffmpeg."""
    import subprocess

    return subprocess.run(
        ["ffmpeg", "-v", "error", "-i", path, "-f", "rawvideo", "-pix_fmt", "rgb24", "-"], stdout=subprocess.PIPE, check=True
    ).stdout


def difference(a, b):
    """How many of a picture's colour values differ (of 1000), and by how much at most."""
    x, y = pixels(a), pixels(b)
    if len(x) != len(y):
        return "another size"
    d = [abs(p - q) for p, q in zip(x, y) if p != q]
    return f"{1000 * len(d) / len(x):.1f} of 1000 values differ, by {max(d, default=0)} of 255 at most"


COLUMNS = "clock,game calls,clock calls,pictures drawn,screen,cell,x,y,z,heading".split(",")


def compare_tracks(a, b):
    both = [n for n in sorted(a) if n in b]
    for n in both:
        if a[n] != b[n]:
            what = [c for c, p, q in zip(COLUMNS, a[n], b[n]) if p != q]
            same_place = sum(a[m][4:] == b[m][4:] for m in both)
            return f"equal up to frame {n} of {len(both)}, then different ({', '.join(what)}); place and screen equal in {same_place} frames"
    return f"equal in all {len(both)} frames"


def files(folder, ending):
    try:
        return {f: os.path.join(folder, f) for f in sorted(os.listdir(folder)) if f.lower().endswith(ending)}
    except OSError:
        return {}


def compare(folder):
    root = os.path.join(folder, "replays")
    runs = sorted(os.listdir(root)) if os.path.isdir(root) else []
    out = [f"Replays of {folder}: {len(runs)}"]
    _, end = replay_frames(folder)
    if len(runs) == 1:
        out.append("Only one replay. A second replay is needed to compare saves, pictures and sound.")
    recorded = track(os.path.join(folder, "track.tsv"), end)
    first = None
    failed = not runs
    for run in runs:
        at = os.path.join(root, run)
        try:
            with open(os.path.join(at, "start.log"), errors="replace") as log:
                for line in log:
                    if "test session: query mismatch" in line or "invalid query in frame" in line:
                        out.append(f"{run}: {line.strip()}")
                        failed = True
                        break
        except FileNotFoundError:
            out.append(f"{run}: no start.log: the GPU's answers were not checked")
        try:
            mine = track(os.path.join(at, "track.tsv"), end)
        except ValueError as error:
            out.append(f"{run}: {error}")
            failed = True
            continue
        out.append(f"{run}: {len(mine)} frames")
        mine = {i: mine[i] for i in range(end)}
        out.append(f"  the run itself against the recorded one: {compare_tracks(recorded, mine)}")
        failed |= mine != recorded
        saves = files(os.path.join(at, "state/after/Saves"), ".fos")
        if not any(n.lower() == "replayend.fos" and os.path.getsize(path) for n, path in saves.items()):
            out.append("  NO SAVE AT THE END: replayend.fos missing or empty")
            failed = True
        if first is None:
            first = (at, mine)
            continue
        out.append(f"  against the first replay: {compare_tracks(first[1], mine)}")
        for what, sub, ending in (
            ("saves", "state/after/Saves", ".fos"),
            ("script extender saves", "state/after/Saves", ".nvse"),
            ("pictures", "pictures", (".bmp", ".png")),
            ("sound", ".", (".wav", ".flac")),
        ):
            a, b = files(os.path.join(first[0], sub), ending), files(os.path.join(at, sub), ending)
            names = sorted(set(a) | set(b))
            bad = [n for n in names if n not in a or n not in b or digest(a[n]) != digest(b[n])]
            if not names:
                out.append(f"  {what}: none")
            elif not bad:
                out.append(f"  {what}: all {len(names)} equal, byte for byte")
            else:
                if what != "pictures" or any(not re.fullmatch(r"wgpu-loading-[0-9]+\.bmp", n) for n in bad):
                    failed = True
                more = ""
                if what == "pictures":
                    more = "; ".join(f"{n}: {difference(a[n], b[n])}" for n in bad if n in a and n in b)
                out.append(f"  {what}: {len(names) - len(bad)} of {len(names)} equal; different: {', '.join(bad)} {more}".rstrip())
    text = "\n".join(out) + "\n"
    with open(os.path.join(folder, "replays.txt"), "w") as f:
        f.write(text)
    print(text, end="")
    return int(failed)


if __name__ == "__main__":
    if len(sys.argv) != 3 or sys.argv[1] not in ("pack", "plan", "compare"):
        sys.exit(__doc__)
    sys.exit({"pack": pack, "plan": plan, "compare": compare}[sys.argv[1]](os.path.abspath(sys.argv[2])))
