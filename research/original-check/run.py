#!/usr/bin/env python3
"""Run the comparisons with the original program that gate changes of the engine.

Usage: research/original-check/run.py [--only ADDRESS,...] [--accept]

Each comparison is `nv-pure check` (research/nv-oracle/nv-pure): every listed pure function runs
on the real CPU inside the original program and in the engine with the same inputs, and the
results are compared bit for bit.

  pure-translated        the translated code alone (NV_TYPED=off)
  pure-default           the default mix of translated and hand-written code (NV_TYPED=all)
  pure-translated-24bit  as pure-translated, both sides under the x87 control word of the game's
  pure-default-24bit     main thread (--fpcw 0x007F: 24-bit precision); as pure-default

Beside this script each comparison has a list: how many functions and inputs it ran, and every
input that did not come out equal, with how it came out (nv-pure's kinds: a difference such as
Mismatch, or no comparison, such as ExeImport) and a hash of the engine's whole outcome.
functions.tsv names the functions of the run that the lists are from, each with the number of its
inputs and a hash of them. A run passes when it ran every function of nv-pure's list and skipped
none, ran the functions and inputs of functions.tsv, and every input came out as listed, with the
same outcome of the engine, every other input equal.

The original program itself varies a little from run to run, so up to 10 inputs of a comparison
may come out otherwise, in two ways that the engine has no part in:

  - between not finished in time (ExeTimeout, ExeSlow, and DataFlowMiss without an outcome of
    the engine) and what is no difference when the original does finish (equal, BothFailed,
    OutOfImageRead), which depends on the machine and its load, and
  - between BothFailed and OutOfImageRead with the same outcome of the engine: the original read
    memory outside the program, which is there or not with the layout of its process.

An input that the original did not finish in time is not compared in that run: when one of yours
moved there from equal, run its function again with --only.

Otherwise the run fails and names the inputs. --accept writes the lists and functions.tsv from
the run instead, after naming every input that changes: for a fixed difference, a change of
nv-pure or of its function list, or a difference a maintainer decided to keep for now. Up to 10
inputs that came out otherwise by the original alone keep their line, so that a list changes
only with the engine; more than 10 are taken from the run, as on another machine. It needs a run
of every function, and it refuses a run in which the original finished clearly fewer inputs in
time. A function that is new or has other inputs is taken from the run as it came out, and the
lines of one that is no longer run go: neither has an earlier run to be held to. Of such inputs
the original has to finish all but one in a hundred of the comparison's inputs in time.

After a pass, each comparison's line in record.tsv gets the name of the files it ran on (the
engine's name of scripts/check --game-code), which scripts/check requires of a change to them.
With --only the record is left alone.

Needs your own copy of the game:
  NV_ORACLE_EXE  an unpacked FalloutNV.exe 1.4.0.525: the run reads the version from the file and
                 refuses another, and the record gets a hash of the file
  NV_CALL        what runs nv-call.exe (research/nv-oracle). Where the game is installed on Linux,
                 research/proton/nv-call.sh with its variables; unset, nv-pure looks for
                 nv-call.exe itself. This script builds only nv-pure: build nv-call.exe from
                 this checkout first (research/nv-oracle/README.md, "Building").
  OUT            a folder for the outputs: inputs, results of the original program and logs. Keep
                 it outside the repository.
  CARGO          the cargo that builds nv-pure (default cargo)
  JOBS           how many comparisons run at a time (default 1; more load means more inputs the
                 original does not finish in time). With more than one, each comparison under
                 Proton gets a prefix of its own, PROTON_PREFIX-<comparison>: make each once as
                 nv-pure's README says of the one. The run does not start while the folder of one is
                 missing.
"""

import concurrent.futures
import datetime
import hashlib
import json
import os
import re
import struct
import subprocess
import sys

HERE = os.path.dirname(os.path.realpath(__file__))
PURE = os.path.join(HERE, "..", "nv-oracle", "nv-pure")
CHECK = os.path.join(HERE, "..", "..", "scripts", "check")
RECORD = os.path.join(HERE, "record.tsv")
FUNCTIONS = os.path.join(HERE, "functions.tsv")
VERSION = "1.4.0.525"
JOBS = int(os.environ.get("JOBS", "1"))
# Name, NV_TYPED, further arguments of `nv-pure check`.
COMPARISONS = [
    ("pure-translated", "off", []),
    ("pure-default", "all", []),
    ("pure-translated-24bit", "off", ["--fpcw", "0x007F"]),
    ("pure-default-24bit", "all", ["--fpcw", "0x007F"]),
]
# nv-pure's kinds that are no difference from the original.
NO_DIFFERENCE = {"BothFailed", "OutOfImageRead", "ExeImport", "ExeTimeout", "ExeSlow", "ExeCrash"}
# How an input can come out otherwise in another run with the engine doing the same, and how
# many inputs of a comparison may: the original did not finish in time, or it read memory
# outside the program.
NOT_IN_TIME = {"ExeTimeout", "ExeSlow"}
OUTSIDE_READ = {"BothFailed", "OutOfImageRead"}
LIMIT = 10
# The share of its inputs that a comparison may not finish in time where no earlier run holds
# them: without a list yet, and in functions that are new or have other inputs.
FIRST_LIST_LIMIT = 0.01
# The outcome of an input that no list holds: equal, and so no outcome of the engine is kept.
EQUAL = ("Match", "-")


def not_in_time(outcome):
    return outcome[0] in NOT_IN_TIME or outcome == ("DataFlowMiss", "-")


def by_the_original(was, now):
    """Whether an input's outcome can move from `was` to `now` by the original program alone."""
    if not_in_time(was) or not_in_time(now):
        # The other time the original finished: with no difference, or as slowly once more.
        return all(not_in_time(one) or one == EQUAL or one[0] in OUTSIDE_READ for one in (was, now))
    return was[0] in OUTSIDE_READ and now[0] in OUTSIDE_READ and was[1] == now[1]


def rows(path):
    with open(path, encoding="utf-8") as file:
        return [line.rstrip("\n").split("\t") for line in file if line.strip() and not line.startswith("#")]


def original():
    """A hash of the original program's file, which must say that it is VERSION."""
    path = os.environ.get("NV_ORACLE_EXE") or sys.exit(f"NV_ORACLE_EXE: an unpacked FalloutNV.exe {VERSION}")
    try:
        with open(path, "rb") as file:
            data = file.read()
    except OSError as error:
        sys.exit(f"NV_ORACLE_EXE: {error}")
    # The file's version is in its resources: after the mark of a VS_FIXEDFILEINFO and the
    # structure's own version come minor, major, revision and build as 16-bit numbers.
    at = data.find(b"\xbd\x04\xef\xfe")
    words = struct.unpack_from("<4H", data, at + 8) if 0 <= at <= len(data) - 16 else None
    version = "{1}.{0}.{3}.{2}".format(*words) if words else "of no version"
    if version != VERSION:
        sys.exit(f"NV_ORACLE_EXE: {path} is {version}, the comparisons are with FalloutNV.exe {VERSION}")
    return hashlib.sha256(data).hexdigest()[:16]


def check(*arguments):
    """What scripts/check --game-code prints for the files as they are in the working tree."""
    ran = subprocess.run([sys.executable, CHECK, "--game-code", *arguments], cwd=HERE, capture_output=True, text=True)
    if ran.returncode:
        sys.exit(f"scripts/check --game-code: {ran.stderr.strip() or ran.stdout.strip()}")
    return ran.stdout.splitlines()


def engine_name():
    """The name of the files the comparisons run on."""
    return dict(line.split() for line in check())["engine"]


def build():
    """Builds nv-pure against the engine crates of this checkout; returns the program."""
    cargo = os.environ.get("CARGO", "cargo")
    built = subprocess.run(
        [cargo, "build", "--release", "--locked", "--message-format=json"],
        cwd=PURE, stdout=subprocess.PIPE, text=True,
    )  # fmt: skip
    programs = []
    for line in built.stdout.splitlines():
        if line.startswith("{"):
            message = json.loads(line)
            if message.get("reason") == "compiler-artifact" and message.get("executable"):
                programs.append(message["executable"])
    if built.returncode or len(programs) != 1:
        sys.exit("nv-pure did not build")
    return programs[0]


def unnamed_sources(program):
    """The files of the repository that cargo built nv-pure from and the engine's name leaves out."""
    top = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=HERE, capture_output=True, text=True)
    top = os.path.realpath(top.stdout.strip())
    # cargo's record beside the program: "<program>: <file> <file> ...", a space inside a file
    # name after a backslash.
    with open(os.path.splitext(program)[0] + ".d", encoding="utf-8") as file:
        sources = re.split(r"(?<!\\) ", file.readline().split(": ", 1)[1].strip())
    used = set()
    for source in sources:
        source = os.path.realpath(os.path.join(PURE, source.replace("\\ ", " ")))
        if os.path.isfile(source) and source.startswith(top + os.sep):
            used.add(os.path.relpath(source, top).replace(os.sep, "/"))
    # The build's own output lies in the folder cargo builds in, <folder>/<profile>/nv-pure, and
    # git ignores it. Any other file counts: one that git ignores elsewhere, and one in that
    # folder that git does not ignore.
    output = os.path.dirname(os.path.dirname(os.path.realpath(program))) + os.sep
    unnamed = used - set(check("engine"))
    built = sorted(source for source in unnamed if os.path.join(top, source).startswith(output))
    ignored = subprocess.run(
        ["git", "check-ignore", "-z", "--stdin"], cwd=top, input="\0".join(built), capture_output=True, text=True
    )
    return sorted(unnamed - set(ignored.stdout.split("\0")))


def inputs_of(folder):
    """The inputs that nv-pure gave a comparison: {function: (how many, a hash of them)}."""
    counts, hashes = {}, {}
    if os.path.exists(os.path.join(folder, "vectors.jsonl")):
        with open(os.path.join(folder, "vectors.jsonl"), "rb") as file:
            for line in file:
                function = json.loads(line)["id"].split("_")[0]
                counts[function] = counts.get(function, 0) + 1
                hashes.setdefault(function, hashlib.sha256()).update(line)
    return {function: (counts[function], hashes[function].hexdigest()[:8]) for function in counts}


def prefix(name):
    """The Proton prefix a comparison runs in, as a full path (nv-call.sh starts in another
    folder): its own, PROTON_PREFIX-<comparison>, where comparisons run at a time, else the one
    of PROTON_PREFIX. None without PROTON_PREFIX (not under Proton). Under Proton in the Steam
    Linux Runtime the Wine server of a prefix ended with the program that started it, even while
    another program of the prefix used it: comparisons that run at a time must not share one."""
    given = os.environ.get("PROTON_PREFIX")
    if not given:
        return None
    given = os.path.abspath(given)
    return given + "-" + name if JOBS > 1 else given


def compare(program, name, typed, arguments, out, only):
    """Runs one comparison. Returns its numbers (functions run and skipped, inputs), every
    input that did not come out equal: {input: (kind, hash of the engine's outcome)}, and the
    inputs of each function it ran."""
    folder = os.path.join(out, name)
    os.makedirs(folder, exist_ok=True)
    for old in ("outcomes.tsv", "failures.tsv", "vectors.jsonl"):
        if os.path.exists(os.path.join(folder, old)):
            os.remove(os.path.join(folder, old))
    # Under Proton the original program may write only the folders named here.
    writable = ":".join(filter(None, [out, os.environ.get("PROTON_RW")]))
    env = {**os.environ, "NV_TYPED": typed, "NV_ORACLE_OUT": folder, "PROTON_RW": writable}
    if prefix(name):
        env["PROTON_PREFIX"] = prefix(name)
    command = [program, "check", *arguments, *(["--only", only] if only else [])]
    log = os.path.join(folder, "check.log")
    with open(log, "w", encoding="utf-8") as file:
        status = subprocess.run(command, cwd=PURE, env=env, stdout=file, stderr=subprocess.STDOUT).returncode
    with open(log, encoding="utf-8", errors="replace") as file:
        text = file.read()
    again = text.count("starting it again")
    if again:
        print(f"{name}: starts of nv-call that ended before its header and were tried again: {again}, see {log}")
    totals = re.search(r"^functions run (\d+), skipped (\d+), vectors (\d+)$", text, re.M)
    outcomes = os.path.join(folder, "outcomes.tsv")
    if status not in (0, 1) or not totals or not os.path.exists(outcomes):
        sys.exit(f"{name}: nv-pure did not finish (status {status}), see {log}")
    # vector, kind, the engine's outcome; below a heading.
    found = {}
    for row in rows(outcomes)[1:]:
        engine = row[2] if len(row) > 2 else ""
        found[row[0]] = (row[1], hashlib.sha256(engine.encode()).hexdigest()[:12] if engine else "-")
    functions, skipped, inputs = map(int, totals.groups())
    differ = sum(kind not in NO_DIFFERENCE for kind, _ in found.values())
    equal = re.search(r"^  Match: (\d+)$", text, re.M)
    if (status == 1) != (differ > 0) or inputs - len(found) != int(equal[1] if equal else 0):
        sys.exit(f"{name}: {outcomes} does not fit what nv-pure printed, see {log}")
    ran = inputs_of(folder)
    if (len(ran), sum(count for count, _ in ran.values())) != (functions, inputs) or any(
        item.split("_")[0] not in ran for item in found
    ):
        sys.exit(f"{name}: {folder}/vectors.jsonl does not fit what nv-pure printed, see {log}")
    return (functions, skipped, inputs), found, ran


def read_list(path):
    """A comparison's list: the numbers of functions and inputs of the run it is from, and
    {input: (kind, hash of the engine's outcome)}. None without a list."""
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as file:
        numbers = re.search(r"^# (\d+) functions, (\d+) inputs$", file.read(), re.M)
    if not numbers:
        sys.exit(f"{path}: no line with its numbers of functions and inputs")
    listed = {}
    for row in rows(path):
        if len(row) != 3 or row[0] in listed:
            sys.exit(f"{path}: not a line of input, kind and outcome, or a second line of the input: {row[0]}")
        listed[row[0]] = (row[1], row[2])
    return (int(numbers[1]), int(numbers[2])), listed


def read_functions(lists):
    """The functions of the run that the lists are from: {function: (inputs, a hash of them)}.
    Empty without a list."""
    if not any(lists):
        return {}
    if not os.path.exists(FUNCTIONS):
        sys.exit(
            f"{FUNCTIONS}: missing, so the lists do not say which inputs they are of. Bring it back, or remove "
            "the lists and write them anew with --accept"
        )
    functions = {}
    for row in rows(FUNCTIONS):
        if len(row) != 3 or not row[1].isdigit() or row[0] in functions:
            sys.exit(f"{FUNCTIONS}: not a line of function, inputs and hash, or a second line of it: {row[0]}")
        functions[row[0]] = (int(row[1]), row[2])
    numbers = (len(functions), sum(count for count, _ in functions.values()))
    for had in filter(None, lists):
        if had[0] != numbers or any(item.split("_")[0] not in functions for item in had[1]):
            sys.exit(
                f"{FUNCTIONS}: is not of the run that the lists are from. Bring back the files of one run, or "
                "remove the lists and write them anew with --accept"
            )
    return functions


def write_list(path, name, functions, inputs, found):
    with open(path, "w", encoding="utf-8") as file:
        file.write(
            f"# {name}, as research/original-check/run.py --accept wrote it: the inputs that did not come out\n"
            "# equal to the original's, how they came out and a hash of the engine's whole outcome.\n"
            f"# {functions} functions, {inputs} inputs\n"
        )
        file.writelines(f"{item}\t{kind}\t{engine}\n" for item, (kind, engine) in sorted(found.items()))


def write_functions(ran):
    with open(FUNCTIONS, "w", encoding="utf-8") as file:
        file.write(
            "# The functions of the run that the lists beside this file are from, as\n"
            "# research/original-check/run.py --accept wrote them: each with the number of its inputs and a\n"
            "# hash of them.\n"
        )
        file.writelines(f"{function}\t{count}\t{inputs}\n" for function, (count, inputs) in sorted(ran.items()))


def main():
    arguments = sys.argv[1:]
    accept = "--accept" in arguments
    only = None
    if accept:
        arguments.remove("--accept")
    if arguments[:1] == ["--only"] and len(arguments) == 2:
        only = arguments[1].lower()
    elif arguments:
        sys.exit(__doc__)
    if accept and only is not None:
        sys.exit("--accept needs a run of every function: leave out --only")
    named = {address.strip().removeprefix("0x") for address in only.split(",")} if only is not None else set()
    if not all(re.fullmatch(r"[0-9a-f]{1,8}", address) for address in named):
        sys.exit("--only: addresses of functions, as in 00404010,0x00404020")
    named = {address.zfill(8) for address in named}
    out = os.path.abspath(os.environ.get("OUT") or sys.exit("OUT: a folder for the outputs"))
    # Wine would make a missing prefix while nv-call starts, and four made at a time are untried.
    own = [prefix(name) for name, *_ in COMPARISONS] if JOBS > 1 else []
    missing = [folder for folder in own if folder and not os.path.isdir(folder)]
    if missing:
        sys.exit(
            "no Proton prefix " + ", ".join(missing) + ": make each once as nv-pure's README says of the one, "
            "or run one comparison at a time (JOBS=1)"
        )
    original_program = original()
    # Read before the run, which takes an hour: a list that cannot be read fails at once.
    had_lists = [read_list(os.path.join(HERE, f"{name}.tsv")) for name, *_ in COMPARISONS]
    had_functions = read_functions(had_lists)

    ran_on = engine_name()
    program = build()
    unnamed = unnamed_sources(program)
    if unnamed:
        sys.exit("nv-pure is built from files that the engine's name leaves out (scripts/check): " + ", ".join(unnamed))
    listed_functions = len(rows(os.path.join(PURE, "pure.tsv"))) - 1

    def run(comparison):
        return compare(program, *comparison, out, only)

    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        results = list(pool.map(run, COMPARISONS))
    if engine_name() != ran_on:
        sys.exit("the files the comparisons run on changed during the run: run it again")

    ran = results[0][2]
    if any(other != ran for *_, other in results):
        sys.exit(f"the comparisons did not run the same inputs: see {out}/*/vectors.jsonl")
    # Functions that the lists' run did not hold with these inputs, and those it held and this
    # run does not: no earlier outcome of theirs is one of the same input.
    new = {function for function in ran if had_functions.get(function) != ran[function]}
    gone = set() if only else had_functions.keys() - ran.keys()
    passed, lines, lists = True, [], []
    if any(had_lists) and (new or gone):
        some = ", ".join(sorted(new | gone)[:8]) + (" ..." if len(new | gone) > 8 else "")
        print(
            f"{len(new)} functions are new or have other inputs than in the run of the lists, "
            f"{len(gone)} are no longer run: {some}"
        )
        if not accept:
            print("  --accept takes them into the lists")
            passed = False
    for (name, *_), ((functions, skipped, inputs), found, _), had in zip(COMPARISONS, results, had_lists):
        differ = {item for item, (kind, _) in found.items() if kind not in NO_DIFFERENCE}
        result = (
            f"{functions} functions, {inputs} inputs: {inputs - len(found)} equal, {len(differ)} differ in "
            f"{len({item.split('_')[0] for item in differ})} functions, {len(found) - len(differ)} not compared"
        )
        print(f"{name}: {result}")
        lines.append((name, result))
        if only and functions != len(named):
            print(f"  ran {functions} of the {len(named)} functions named")
            passed = False
        if not only and (skipped or functions != listed_functions):
            print(f"  ran {functions} of the {listed_functions} listed functions and skipped {skipped}")
            passed = False
        listed = had[1] if had else {}
        if not had and not accept:
            print("  has no list yet: --accept writes it")
            passed = False
        if only:
            of_named = tuple(f"{address}_" for address in named)
            listed = {item: outcome for item, outcome in listed.items() if item.startswith(of_named)}
        moved = sorted(item for item in listed.keys() | found.keys() if listed.get(item) != found.get(item))
        varies = unfinished = 0
        # Inputs of functions that are new or have other inputs, which the original did not
        # finish in time.
        of_new = sum(not_in_time(now) for item, now in found.items() if had and item.split("_")[0] in new)
        # What --accept writes: the run's outcomes, a few that the original alone moved as listed.
        written = dict(found)
        for item in moved:
            was, now = listed.get(item, EQUAL), found.get(item, EQUAL)
            if had and item.split("_")[0] in gone:
                print(f"  no longer run: {item} was {was[0]}")
                continue
            if had and item.split("_")[0] in new:
                print(f"  of a new function or of new inputs: {item} is {now[0]}")
                continue
            unfinished += not_in_time(now) and not not_in_time(was)
            if by_the_original(was, now):
                varies += 1
                print(f"  the original varies: {item} was {was[0]}, is {now[0]}")
                written.pop(item, None)
                if was != EQUAL:
                    written[item] = was
            elif was[0] == now[0]:
                print(f"  another outcome of the engine: {item} ({now[0]})")
            else:
                print(f"  not as listed: {item} was {was[0]}, is {now[0]}")
        if not accept:
            if varies > LIMIT:
                print(f"  {varies} inputs came out otherwise by the original alone, more than {LIMIT}")
            passed = passed and len(moved) == varies <= LIMIT
        elif unfinished > (LIMIT if had else FIRST_LIST_LIMIT * inputs):
            print(f"  the original did not finish {unfinished} more inputs in time: not accepted")
            passed = False
        elif of_new > FIRST_LIST_LIMIT * inputs:
            print(f"  the original did not finish {of_new} inputs of new functions in time: not accepted")
            passed = False
        elif had and varies > LIMIT:
            print(f"  {varies} inputs came out otherwise by the original alone, more than {LIMIT}: taken from this run")
        lists.append(written if had and varies <= LIMIT else found)

    if not passed:
        sys.exit(f"failed: see the lines above and {out}/*/outcomes.tsv")
    if only:
        print("passed; the record is left alone")
        return
    if accept:
        for (name, *_), ((functions, _, inputs), *_), written in zip(COMPARISONS, results, lists):
            write_list(os.path.join(HERE, f"{name}.tsv"), name, functions, inputs, written)
        write_functions(ran)
        # The lists are among the files the comparisons run on.
        ran_on = engine_name()
    kept, before = [], set()
    if os.path.exists(RECORD):
        with open(RECORD, encoding="utf-8") as file:
            for line in file:
                if line.split("\t")[0] in {name for name, *_ in COMPARISONS}:
                    before.update(re.findall(r"the original's file: sha256 ([0-9a-f]{16})$", line.strip()))
                else:
                    kept.append(line if line.endswith("\n") else line + "\n")
    if before - {original_program}:
        print(
            f"note: the original's file is another than in the record before (sha256 {original_program}, "
            f"was {', '.join(sorted(before))}): say in your change which copy of the game it is"
        )
    today = datetime.date.today().isoformat()
    with open(RECORD, "w", encoding="utf-8") as file:
        file.writelines(
            kept
            + [
                f"{name}\tengine\tgate\t{ran_on}\t{today}\t{result}; the original's file: sha256 {original_program}\n"
                for name, result in lines
            ]
        )
    print(f"passed; wrote {os.path.relpath(RECORD)} for the engine {ran_on}")


if __name__ == "__main__":
    main()
