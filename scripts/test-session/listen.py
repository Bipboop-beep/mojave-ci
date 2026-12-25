"""Play the newest part of a growing float WAV without changing the game's clock."""
import os
import struct
import subprocess
import sys
import time


def latest(wav, frame_size, rate):
    # A long load can deliver seconds of sound at once. Stay near the picture.
    end = os.fstat(wav.fileno()).st_size
    end -= (end - 44) % frame_size
    start = max(wav.tell(), end - frame_size * (rate // 4))
    wav.seek(start)
    return wav.read(end - start)


def listen(path):
    parent = os.getppid()
    while not os.path.exists(path) or os.path.getsize(path) < 44:
        if os.getppid() != parent:
            return
        time.sleep(0.05)
    with open(path, "rb", buffering=0) as wav:
        header = wav.read(44)
        kind, channels, rate, _, size, bits = struct.unpack_from("<HHIIHH", header, 20)
        if not channels or not rate or kind != 3 or bits != 32 or size != channels * 4 or header[36:40] != b"data":
            sys.exit("Cannot play this WAV format")
        command = [
            "pacat", "--playback", "--raw", "--format=float32le",
            f"--rate={rate}", f"--channels={channels}", "--latency-msec=70",
            "--stream-name=MCI test session",
        ]
        with subprocess.Popen(command, stdin=subprocess.PIPE) as player:
            print(f"Playing {rate} Hz, {channels} channels", flush=True)
            while os.getppid() == parent and player.poll() is None:
                block = latest(wav, size, rate)
                if block:
                    player.stdin.write(block)
                    player.stdin.flush()
                else:
                    time.sleep(0.01)


if __name__ == "__main__":
    listen(sys.argv[1])
