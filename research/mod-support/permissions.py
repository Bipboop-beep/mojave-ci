"""Merge one fresh recording directory. Run from the repository root."""
import argparse
from collections import Counter
from pathlib import Path
import re

TABLE = Path("research/mod-support/in-place.tsv")
HEADER = "program\tcaller\tcallee\tcount\tcaller_name\tcallee_name\treason"


def names():
    marker = re.compile(r"^\s*// (?:Typed from|Platform: replaces|Translated from) ([\da-fA-F]{8})\b", re.M)
    function = re.compile(r"\bfn (\w+)\s*\(")
    # Import slots have no function marker at the slot address.
    slots = Path("crates/engine-core/src/sync_direct.rs").read_text(encoding="utf-8")
    found = {addr.replace("_", ""): name for name, addr in re.findall(
        r"/// `(\w+)` \(import slot\)\.\s+pub const \w+: u32 = 0x([0-9a-f_]+);", slots)}
    for folder in Path("crates").glob("engine*/src"):
        for path in folder.rglob("*.rs"):
            code = path.read_text(encoding="utf-8")
            for mark in marker.finditer(code):
                fn = function.search(code, mark.end())
                if fn and (mark[1] not in found or "Typed from" in mark[0]):
                    found[mark[1]] = fn[1]
    return found


def merge(folder, known, old, partial, initial_reason):
    rows = Counter()
    programs = []
    for path in sorted(folder.glob("*.tsv")):
        programs.append(path.stem)
        for line in path.read_text(encoding="utf-8").splitlines():
            caller, callee, count = line.split("\t")
            if not all(re.fullmatch("[0-9a-f]{8}", addr) for addr in (caller, callee)) or int(count) <= 0:
                raise ValueError(f"{path.as_posix()}: invalid observation {line}")
            rows[path.stem, caller, callee] += int(count)
    if not programs:
        raise ValueError("No differential test recordings found")
    if partial:
        yield "# partial " + " ".join(programs)
    yield HEADER
    for key, count in sorted(rows.items()):
        program, caller, callee = key
        previous, reason = old.get(key, (0, ""))
        if count > previous:
            reason = initial_reason
        yield "\t".join((*key, str(count), known.get(caller, "-"), known.get(callee, "-"), reason))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    parser.add_argument("--partial", action="store_true")
    parser.add_argument("--initial-reason", default="", help="Only for the first joint recording")
    args = parser.parse_args()
    old = {}
    for line in TABLE.read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or line == HEADER:
            continue
        program, caller, callee, count, _, _, reason = line.split("\t")
        old[program, caller, callee] = int(count), reason
    result = list(merge(args.folder, names(), old, args.partial, args.initial_reason))
    TABLE.write_text("\n".join(result) + "\n", encoding="utf-8")
    print(f"{len(result)-1-int(args.partial)} observed pairs. Explain any empty reason before committing.")


if __name__ == "__main__":
    main()
