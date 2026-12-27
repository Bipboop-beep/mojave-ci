"""Record all differential programs from successful cargo test --no-run logs."""
import argparse
from concurrent.futures import ThreadPoolExecutor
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
    parser.add_argument("--jobs", type=int, default=1, help="Programs at a time")
    args = parser.parse_args()
    binaries = executables(args.logs)
    owners = programs()
    missing = owners.keys() - binaries.keys()
    if missing:
        parser.error(f"Missing test executables: {sorted(missing)}")
    output = args.folder.resolve()
    output.mkdir(exist_ok=True)

    def record(name):
        """Whether the program passed. One that passed with this very binary is not run again."""
        rows, passed = output / (name + ".tsv"), output / (name + ".passed")
        stat = binaries[name].stat()
        build = f"{binaries[name]} {stat.st_size} {stat.st_mtime_ns}"
        if passed.exists() and passed.read_text(encoding="utf-8") == build:
            return True
        passed.unlink(missing_ok=True)
        rows.unlink(missing_ok=True)
        print(f"Recording {name}", flush=True)
        cmd = [binaries[name]]
        if args.runner:
            cmd = [args.runner.resolve(), name, *cmd]
        with (output / (name + ".log")).open("wb") as log:
            status = subprocess.run(cmd, cwd=owners[name], stdout=log, stderr=subprocess.STDOUT,
                                    env=dict(os.environ, MCI_RECORD_IN_PLACE=str(output))).returncode
        if status:
            # Half a recording must never be merged.
            rows.unlink(missing_ok=True)
            print(f"{name} ended with {status}: {output / (name + '.log')}", flush=True)
            return False
        # Programs without any Diff cases still completed successfully.
        rows.touch(exist_ok=True)
        passed.write_text(build, encoding="utf-8")
        return True

    with ThreadPoolExecutor(args.jobs) as pool:
        names = sorted(owners)
        failed = [name for name, ok in zip(names, pool.map(record, names)) if not ok]
    if failed:
        sys.exit(f"Nothing merged. Repair {failed} and run the same command again: "
                 "programs that passed are kept.")
    subprocess.run([sys.executable, "-B", Path(__file__).with_name("permissions.py"), output,
                    "--complete", "--initial-reason", args.initial_reason], check=True)


if __name__ == "__main__":
    main()
