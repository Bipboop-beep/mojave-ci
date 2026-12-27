"""Record all differential programs from successful cargo test --no-run logs."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import sys


def executables(logs):
    found = {}
    for log in logs:
        for line in log.read_text(encoding="utf-8").splitlines():
            match = re.search(r"Executable (?:unittests |tests/).*? \((.+)\)$", line)
            if not match:
                continue
            binary = Path(match[1]).resolve(strict=True)
            name = binary.stem.split("-")[0]
            if name in found and found[name] != binary:
                raise ValueError(f"Two executables for {name}. Supply only the current build.")
            found[name] = binary
    return found


def programs():
    # Keep the owning crate so relative fixture paths work as under cargo test.
    owners = {p.stem: Path("crates/engine") for p in Path("crates/engine/tests").glob("*.rs")
              if p.stem != "mod_support"}
    owners["typed_seam"] = Path("crates/engine-core")
    for package in ("engine-fallout-forms", "engine-fallout-magic"):
        owners[package.replace("-", "_")] = Path("crates") / package
    return owners


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("logs", nargs="+", type=Path)
    parser.add_argument("--runner", type=Path, help="Optional wrapper taking program name and command")
    parser.add_argument("--initial-reason", default="")
    args = parser.parse_args()
    binaries = executables(args.logs)
    owners = programs()
    missing = owners.keys() - binaries.keys()
    if missing:
        parser.error(f"Missing test executables: {sorted(missing)}")
    output = args.folder.resolve()
    output.mkdir()
    for name, owner in sorted(owners.items()):
        print(f"Recording {name}", flush=True)
        cmd = [binaries[name]]
        if args.runner:
            cmd = [args.runner.resolve(), name, *cmd]
        with (output / (name + ".log")).open("wb") as log:
            subprocess.run(cmd, check=True, cwd=owner, stdout=log, stderr=subprocess.STDOUT,
                           env=dict(os.environ, MCI_RECORD_IN_PLACE=str(output)))
        # Programs without any Diff cases still completed successfully.
        (output / (name + ".tsv")).touch(exist_ok=True)
    subprocess.run([sys.executable, "-B", Path(__file__).with_name("permissions.py"), output,
                    "--complete", "--initial-reason", args.initial_reason], check=True)


if __name__ == "__main__":
    main()
