#!/usr/bin/python3 -I
"""Writes docs/data/progress.json, the data of the progress page (docs/index.html), from git history.

    python3 -I scripts/progress-page.py [REF]     (REF defaults to origin/main)

Run it from the repository's top folder with the `upstream` remote (slaterain/nv-rs) fetched. The
site-data workflow (.github/workflows/site-data.yml) runs it whenever main, upstream's main or the
newest release moves, and publishes the result on the `site-data` branch, which the page reads
first; the copy committed on main is only the page's fallback. It reads only the Rust sources'
markers in git history, never the game's files.

The counts approximate `native-batches summary` (crates/nvinspect/src/native_batches.rs): a translated
function is a `// Translated from <address>` comment in `crates/*/src` (not nvinspect, not in a
`tests` folder), and it is native when some file there has `// Typed from <address>` or, under
`crates/engine-typed/src`, an `entry!(0x..`. This history scan recognizes only parentheses
and skips entries after // on the same line. Unlike the Rust reader it can count entries in
block comments, strings, attributes and test or disabled items. Each function's system is the
crate that holds it at REF, so the per-system history stays continuous across the split of the
old `engine` crate.

The landings expected next come from the open fork pull requests into main. Hand-written inputs
live in docs/config.json: links, milestones, and which commit names belong to one person. The file is published with the page, so a name someone
does not want shown is keyed by its hash (`sha256:` and the hex digest of the lowercased name):
the page then shows only the name it maps to, and commit subjects get that name in its place.
"""

import hashlib
import json
import os
import re
import subprocess
import sys
import time
from collections import Counter, defaultdict
from datetime import datetime, timedelta, timezone
from pathlib import Path

ROOT = Path.cwd()
OUT = ROOT / "docs/data/progress.json"
CONFIG = ROOT / "docs/config.json"
BATCHES = ROOT / "NATIVE-BATCHES.md"
# Markers of each blob, keyed by blob id: a blob's text never changes, so a refresh reads only new ones.
CACHE_VERSION = 1

HEX = r"(?:0[xX])?([0-9a-fA-F][0-9a-fA-F_]*)(?![^\W_])"
TRANSLATED = re.compile(r"(?m)^[^\S\n]*///?[^\S\n]*Translated from " + HEX)
TYPED = re.compile(r"(?m)^[^\S\n]*///?[^\S\n]*Typed from " + HEX)
ENTRY = re.compile(r"(?<!\w)entry!\(\s*0x([0-9a-fA-F][0-9a-fA-F_]*)(?![^\W_])")
AGENTS = {"amp@ampcode.com", "noreply@anthropic.com"}


def git(*args, text=True):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=text).stdout


def address(digits):
    digits = digits.replace("_", "")
    return int(digits, 16) if 6 <= len(digits) <= 8 else None


def addresses(pattern, text):
    return sorted({a for a in (address(m.group(1)) for m in pattern.finditer(text)) if a is not None})


def entries(text):
    found = set()
    for m in ENTRY.finditer(text):
        line_start = text.rfind("\n", 0, m.start()) + 1
        if "//" in text[line_start:m.start()]:
            continue
        a = address(m.group(1))
        if a is not None:
            found.add(a)
    return sorted(found)


def counted(path):
    """The crate whose functions `path` may hold, as native_batches.rs's translated_crate decides."""
    parts = path.split("/")
    if len(parts) < 4 or parts[0] != "crates" or parts[2] != "src" or not path.endswith(".rs"):
        return None
    if parts[1] == "nvinspect" or "tests" in parts[3:]:
        return None
    return parts[1]


class Blobs:
    """Each blob's (translated, typed, entry) addresses, read with one `git cat-file --batch`."""

    def __init__(self, cache_path):
        self.path = cache_path
        self.facts = {}
        if cache_path.exists():
            saved = json.loads(cache_path.read_text())
            if saved.get("version") == CACHE_VERSION:
                self.facts = saved["blobs"]
        self.proc = None
        self.read = 0

    def get(self, blob):
        found = self.facts.get(blob)
        if found is None:
            if self.proc is None:
                self.proc = subprocess.Popen(["git", "cat-file", "--batch"], stdin=subprocess.PIPE,
                                             stdout=subprocess.PIPE)
            self.proc.stdin.write(blob.encode() + b"\n")
            self.proc.stdin.flush()
            header = self.proc.stdout.readline().split()
            size = int(header[2])
            data = self.proc.stdout.read(size + 1)[:size]
            text = data.decode("utf-8", "replace")
            found = [addresses(TRANSLATED, text), addresses(TYPED, text), entries(text)]
            self.facts[blob] = found
            self.read += 1
        return found

    def save(self):
        if self.proc:
            self.proc.stdin.close()
            self.proc.wait()
        self.path.write_text(json.dumps({"version": CACHE_VERSION, "blobs": self.facts}))


class State:
    """The marked addresses of one tree, kept up to date file by file."""

    def __init__(self, blobs, system_of=lambda a: None):
        self.blobs = blobs
        self.system_of = system_of
        self.by_system = Counter()  # (system, "n" or "t") -> functions
        self.files = {}  # path -> (translated, native) address lists
        self.trans = Counter()  # address -> files that mark it
        self.native = Counter()  # address -> files that make it native
        self.translated_total = 0
        self.native_total = 0

    def _set(self, path, blob):
        old = self.files.pop(path, ([], []))
        new = ([], [])
        if blob is not None:
            t, ty, en = self.blobs.get(blob)
            new = (t, sorted(set(ty) | set(en)) if path.startswith("crates/engine-typed/src/") else ty)
            self.files[path] = new
        touched = set(old[0]) | set(old[1]) | set(new[0]) | set(new[1])
        before = [(a, self.trans[a] > 0, self.native[a] > 0) for a in touched]
        for a in old[0]:
            self.trans[a] -= 1
        for a in old[1]:
            self.native[a] -= 1
        for a in new[0]:
            self.trans[a] += 1
        for a in new[1]:
            self.native[a] += 1
        for a, was_t, was_n in before:
            is_t, is_n = self.trans[a] > 0, self.native[a] > 0
            if is_t != was_t or (is_t and is_n) != (was_t and was_n):
                system = self.system_of(a)
                self.translated_total += is_t - was_t
                self.native_total += (is_t and is_n) - (was_t and was_n)
                self.by_system[system, "t"] += is_t - was_t
                self.by_system[system, "n"] += (is_t and is_n) - (was_t and was_n)

    def apply(self, path, blob):
        if counted(path):
            self._set(path, blob)

    def native_set(self):
        return {a for a, n in self.native.items() if n > 0 and self.trans[a] > 0}

    def translated_set(self):
        return {a for a, n in self.trans.items() if n > 0}


def tree_files(ref):
    out = git("ls-tree", "-r", "--full-tree", ref, "--", "crates")
    for line in out.splitlines():
        meta, path = line.split("\t", 1)
        kind, blob = meta.split()[1:3]
        if kind == "blob":
            yield path, blob


def scan_tree(blobs, ref):
    state = State(blobs)
    for path, blob in tree_files(ref):
        state.apply(path, blob)
    return state


def first_parent_log(blobs, ref, system_of):
    """Walks REF's first-parent history; yields (commit, committer time, subject, state) per commit."""
    fmt = "\x01%H\x02%ct\x02%s"
    proc = subprocess.Popen(["git", "log", "--reverse", "--first-parent", "--diff-merges=first-parent",
                             "--raw", "--no-abbrev", "--no-renames", "--format=" + fmt, ref, "--", "crates"],
                            stdout=subprocess.PIPE, text=True, errors="replace")
    state = State(blobs, system_of)
    current = None
    for line in proc.stdout:
        line = line.rstrip("\n")
        if line.startswith("\x01"):
            if current:
                yield (*current, state)
            commit, ts, subject = line[1:].split("\x02", 2)
            current = (commit, int(ts), subject)
        elif line.startswith(":"):
            meta, path = line.split("\t", 1)
            fields = meta.split()
            new_blob, status = fields[3], fields[4]
            state.apply(path, None if status.startswith("D") else new_blob)
    if current:
        yield (*current, state)
    proc.wait()


CLAUDE_MODEL = re.compile(r"^Claude(?: (Opus|Sonnet|Haiku|Fable|Mythos)(?: ([\d.]+))?)?")
CRASH_FIX = re.compile(r"(?i)\b(crash|hang|freeze|deadlock|abort)")


def claude_model(name):
    """The model a Claude Code co-author line names, such as "Claude Opus 5.5"."""
    m = CLAUDE_MODEL.match(name)
    if not m or not m.group(1):
        return "Claude (model not named)"
    return f"Claude {m.group(1)} {m.group(2)}" if m.group(2) else f"Claude {m.group(1)} (version not named)"


def week(ts):
    d = datetime.fromtimestamp(ts, timezone.utc)
    return (d.date() - timedelta(days=d.weekday())).isoformat()


def per_commit_credit(blobs, ref, aliases, system_of, threads, model_names, upstream):
    """What each person and each AI agent added, from every non-merge commit's own diff.

    A commit adds the addresses whose markers appear in the files it changed and not in those files
    before it, so a function moved from one file to another counts for nobody. A commit counts in
    full for its author and each person in its Co-authored-by lines, AI agents left out: the fork's
    integration commits combine several people's batches and name them as co-authors.

    Agents come from the commit's own record: Claude Code's co-author lines name their model and
    Claude-Session lines link its sessions; Amp commits carry Amp-Thread-ID lines, whose thread's
    model and reasoning effort docs/data/amp-threads.json records. A commit counts in full for each
    model and harness it names. Upstream's squash merges drop AI co-author lines, so these are floors."""
    fmt = ("\x01%H\x02%an\x02%ae\x02%ct\x02%(trailers:key=Co-authored-by,valueonly,separator=%x03)"
           "\x02%(trailers:key=Amp-Thread-ID,valueonly,separator=%x03)"
           "\x02%(trailers:key=Claude-Session,valueonly,separator=%x03)\x02%ad\x02%s")
    proc = subprocess.Popen(["git", "log", "--no-merges", "--raw", "--no-abbrev", "--no-renames", "--date=format:%H",
                             "--format=" + fmt, ref, "--", "crates"],
                            stdout=subprocess.PIPE, text=True, errors="replace")
    people = defaultdict(lambda: {"native": 0, "translated": 0, "commits": 0, "first": None, "last": None,
                                  "names": set(), "days": Counter(), "active": set(), "systems": Counter(),
                                  "biggest": 0, "crash_fixes": 0, "night": 0, "fork": 0})
    agent = lambda: {"commits": 0, "native": 0, "translated": 0, "first": None, "last": None, "biggest": 0,
                     "harness": Counter(), "effort": Counter(), "threads": set(), "roles": Counter(),
                     "sessions": set(), "models": Counter(), "systems": Counter()}
    models, harnesses, efforts = defaultdict(agent), defaultdict(agent), defaultdict(agent)
    weekly = defaultdict(Counter)
    untraced = {"commits": 0, "native": 0}
    traced = {"commits": 0, "native": 0}
    pending = None
    hidden = {}

    def close(entry):
        if not entry:
            return
        names, ts, changes, tags = entry
        added = {"native": set(), "translated": set()}
        removed = {"native": set(), "translated": set()}
        for path, old, new in changes:
            if not counted(path):
                continue
            typed_dir = path.startswith("crates/engine-typed/src/")
            for blob, into in ((old, removed), (new, added)):
                if set(blob) == {"0"}:
                    continue
                t, ty, en = blobs.get(blob)
                into["translated"].update(t)
                into["native"].update(ty)
                if typed_dir:
                    into["native"].update(en)
        gained_native = added["native"] - removed["native"]
        gained = {"native": len(gained_native), "translated": len(added["translated"] - removed["translated"])}
        by_system = Counter(map(system_of, gained_native))
        for name in names:
            p = people[name]
            p["native"] += gained["native"]
            p["translated"] += gained["translated"]
            p["systems"].update(by_system)
            p["biggest"] = max(p["biggest"], gained["native"])
        records = ([models[m] for m in tags["models"]] + [harnesses[h] for h in tags["harnesses"]]
                   + [efforts[e] for e in tags["efforts"]])
        for r in records:
            r["commits"] += 1
            r["native"] += gained["native"]
            r["translated"] += gained["translated"]
            r["first"] = ts if r["first"] is None else min(r["first"], ts)
            r["last"] = ts if r["last"] is None else max(r["last"], ts)
            r["biggest"] = max(r["biggest"], gained["native"])
            r["systems"].update(by_system)
        for m in tags["models"]:
            models[m]["harness"].update(tags["harnesses"])
            models[m]["effort"].update(tags["efforts"] or ["not recorded"])
        for h in tags["harnesses"]:
            harnesses[h]["models"].update(tags["models"])
        for e in tags["efforts"]:
            efforts[e]["models"].update(tags["models"])
        for h in tags["harnesses"] or ["No agent named"]:
            weekly[week(ts)][h] += 1
        tally = traced if tags["harnesses"] else untraced
        tally["commits"] += 1
        tally["native"] += gained["native"]

    for line in proc.stdout:
        line = line.rstrip("\n")
        if line.startswith("\x01"):
            close(pending)
            commit, an, ae, ts, trailers, amp_threads, sessions, hour, subject = line[1:].split("\x02", 8)
            raw = [] if ae.lower() in AGENTS else [an]
            tags = {"models": set(), "harnesses": set(), "efforts": set()}
            for part in trailers.split("\x03"):
                m = re.match(r"\s*(.+?)\s*<([^>]+)>", part)
                if not m:
                    continue
                email = m.group(2).lower()
                if "anthropic" in email:
                    tags["models"].add(claude_model(m.group(1)))
                    tags["harnesses"].add("Claude Code")
                elif email in AGENTS:
                    tags["harnesses"].add("Amp")
                else:
                    raw.append(m.group(1))
            if ae.lower() == "noreply@anthropic.com" or sessions.strip():
                tags["harnesses"].add("Claude Code")
            if ae.lower() == "amp@ampcode.com":
                tags["harnesses"].add("Amp")
            thread_ids = re.findall(r"T-[0-9a-f-]{36}", amp_threads)
            for tid in thread_ids:
                tags["harnesses"].add("Amp")
                info = threads.get(tid)
                if info:
                    tags["models"].add(model_names.get(info["model"], info["model"]))
                    tags["efforts"].add(info["effort"])
                    if info.get("via"):
                        tags["harnesses"].add(info["via"])
            if "Amp" in tags["harnesses"] and not any(threads.get(t) for t in thread_ids):
                tags["models"].add("Amp (model not recorded)")
            if "Claude Code" in tags["harnesses"] and not any(m.startswith("Claude") for m in tags["models"]):
                tags["models"].add("Claude (model not named)")
            ts = int(ts)
            for tid in thread_ids:
                info = threads.get(tid)
                if info:
                    name = model_names.get(info["model"], info["model"])
                    models[name]["threads"].add(tid)
                    harnesses["Amp"]["threads"].add(tid)
                    efforts[info["effort"]]["threads"].add(tid)
                    if info.get("via"):
                        harnesses[info["via"]]["threads"].add(tid)
            for url in sessions.split("\x03"):
                if url.strip():
                    harnesses["Claude Code"]["sessions"].add(url.strip())
            for name in raw:
                if is_hidden(aliases, name):
                    hidden[name] = person(aliases, name)
                else:
                    people[person(aliases, name)]["names"].add(name)
            names = sorted({person(aliases, name) for name in raw})
            for name in names:
                p = people[name]
                p["commits"] += 1
                p["first"] = ts if p["first"] is None else min(p["first"], ts)
                p["last"] = ts if p["last"] is None else max(p["last"], ts)
                p["active"].add(day(ts))
                p["crash_fixes"] += bool(CRASH_FIX.search(subject))
                p["fork"] += commit not in upstream
            if ae.lower() not in AGENTS:
                author = people[person(aliases, an)]
                author["days"][day(ts)] += 1
                author["night"] += hour.isdigit() and int(hour) < 5
            pending = (names, ts, [], tags)
        elif line.startswith(":"):
            meta, path = line.split("\t", 1)
            fields = meta.split()
            pending[2].append((path, fields[2], fields[3]))
    close(pending)
    proc.wait()
    # Each thread's role counts once per model.
    for tid, info in threads.items():
        name = model_names.get(info["model"], info["model"])
        if tid in models[name]["threads"]:
            models[name]["roles"][info["role"]] += 1

    def plain(r):
        return {**{k: v for k, v in r.items() if not isinstance(v, (set, Counter))},
                **{k: dict(v.most_common()) for k, v in r.items() if isinstance(v, Counter)},
                **{k: len(v) for k, v in r.items() if isinstance(v, set)}}

    agents = {
        "models": {k: plain(v) for k, v in sorted(models.items(), key=lambda kv: -kv[1]["commits"])},
        "harnesses": {k: plain(v) for k, v in sorted(harnesses.items(), key=lambda kv: -kv[1]["commits"])},
        "efforts": {k: plain(v) for k, v in efforts.items()},
        "weekly": [{"w": w, **dict(c)} for w, c in sorted(weekly.items())],
        "untraced": untraced,
        "traced": traced,
        "threads_recorded": len(threads),
    }
    return people, hidden, agents


def streak(days):
    """The most consecutive days in `days` (ISO dates)."""
    dates = sorted(datetime.fromisoformat(d).date() for d in days)
    best = run = 0
    for i, d in enumerate(dates):
        run = run + 1 if i and (d - dates[i - 1]).days == 1 else 1
        best = max(best, run)
    return best


def hidden_key(name):
    return "sha256:" + hashlib.sha256(name.lower().encode()).hexdigest()


def person(aliases, name):
    return aliases.get(name.lower()) or aliases.get(hidden_key(name)) or name


def is_hidden(aliases, name):
    return hidden_key(name) in aliases


def day(ts):
    return datetime.fromtimestamp(ts, timezone.utc).strftime("%Y-%m-%d")


def batch_table():
    """The per-crate batch counts and the "Start here" list from NATIVE-BATCHES.md, as last refreshed."""
    text = BATCHES.read_text()
    batches = {}
    for m in re.finditer(r"(?m)^\| \[`([\w-]+)`\]\(#[\w-]+\) \| [\d,]+ \| [\d,]+ \| [\d,]+ \| ([\d,]+) \| ([\d,]+) \|$", text):
        batches[m.group(1)] = {"batches": int(m.group(2).replace(",", "")), "done": int(m.group(3).replace(",", ""))}
    start = re.search(r"<!-- start-here -->(.*?)<!-- /start-here -->", text, re.S)
    picks = [{"id": i, "what": w} for i, w in re.findall(r"\*\*([a-z-]+-\d+)\*\* \(([^)]+)\)", start.group(1))] if start else []
    return batches, picks


def code_size(ref):
    """Lines and files of Rust, crates and `#[test]` functions at REF."""
    def per_file(pattern):
        out = subprocess.run(["git", "grep", "-c", pattern, ref, "--", "*.rs"], capture_output=True, text=True).stdout
        return [int(line.rsplit(":", 1)[1]) for line in out.splitlines()]
    lines = per_file("")
    return {"rust_lines": sum(lines), "rust_files": len(lines), "tests": sum(per_file(r"#\[test\]")),
            "crates": len(git("ls-tree", "-d", "--name-only", ref, "crates/").split())}


def github(repo_url, path):
    import urllib.request
    repo = repo_url.removeprefix("https://github.com/")
    headers = {"Accept": "application/vnd.github+json"}
    # A runner shares its address with other jobs, so it asks with the workflow's token.
    if os.environ.get("GITHUB_TOKEN"):
        headers["Authorization"] = "Bearer " + os.environ["GITHUB_TOKEN"]
    request = urllib.request.Request(f"https://api.github.com/repos/{repo}/{path}", headers=headers)
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)


def upcoming(repo_url, blobs, head_state, system_of, names):
    """What each open fork pull request into main would add: the functions native at its head that
    are translated and not native at REF. Bundles carrying the `landing` label come first. Also returns
    the heads it read, so the site-data workflow knows when to read them again."""
    found, heads = [], []
    for p in github(repo_url, "pulls?state=open&per_page=50"):
        if p["draft"] or p["base"]["ref"] != "main":
            continue
        heads.append(p["head"]["sha"][:9])
        subprocess.run(["git", "fetch", "--quiet", "origin", f"refs/pull/{p['number']}/head"], check=True)
        adds = scan_tree(blobs, p["head"]["sha"]).native_set() & head_state.translated_set()
        adds -= head_state.native_set()
        if not adds:
            continue
        what = re.sub(r"\s*\([\d,]+ functions\)$", "", re.sub(r"(?i)^native:\s*", "", p["title"]))
        landing = any(l["name"] == "landing" for l in p["labels"])
        found.append({"what": f"{what} (#{p['number']})", "who": names.get(p["user"]["login"], p["user"]["login"]),
                      "adds": len(adds), "system": Counter(map(system_of, adds)).most_common(1)[0][0],
                      "status": "Landing" if landing else "In review", "url": p["html_url"],
                      "head": p["head"]["sha"][:9]})
    found.sort(key=lambda u: (u["status"] != "Landing", int(u["url"].rsplit("/", 1)[1])))
    return found, sorted(heads)


def latest_release(repo_url, blobs):
    """The fork's newest playtest release on GitHub: its tag, name, date, assets, and the commit it
    was built from with that commit's native count. None when the fork has published none."""
    get = lambda path: github(repo_url, path)
    # Not releases/latest: GitHub leaves pre-releases out of it, and playtest builds are pre-releases.
    release = next((r for r in get("releases?per_page=20") if not r["draft"]), None)
    if release is None:
        return None
    commit = get(f"commits/{release['tag_name']}")["sha"]
    subprocess.run(["git", "fetch", "--quiet", "origin", commit], check=True)
    state = scan_tree(blobs, commit)
    return {"tag": release["tag_name"], "name": release["name"], "url": release["html_url"],
            "published": release["published_at"], "commit": commit[:9], "native": state.native_total,
            "translated": state.translated_total,
            "assets": [{"name": a["name"], "url": a["browser_download_url"], "bytes": a["size"]}
                       for a in release["assets"] if not a["name"].endswith(".sha256")]}


def main():
    ref = sys.argv[1] if len(sys.argv) > 1 else "origin/main"
    config = json.loads(CONFIG.read_text())
    aliases = {k.lower(): v for k, v in config.get("aliases", {}).items()}
    systems = config["systems"]
    crate_system = {crate: key for key, s in systems.items() for crate in s["crates"]}
    started = time.time()
    blobs = Blobs(Path(git("rev-parse", "--git-common-dir").strip()) / "progress-page-cache.json")

    head = git("rev-parse", ref).strip()
    upstream_ref = config.get("upstream_ref", "upstream/main")
    head_state = scan_tree(blobs, head)
    # Each address's crate at REF, by native_batches.rs's rule: of the files that mark it, the
    # first in path order that is in an `engine-` crate.
    home = {}
    for path in sorted(head_state.files):
        crate = counted(path)
        for a in head_state.files[path][0]:
            if a not in home or (not home[a].startswith("engine-") and crate.startswith("engine-")):
                home[a] = crate
    head_native = head_state.native_set()

    def system_of(a):
        return crate_system.get(home.get(a), "other")

    # Every first-parent commit that changed a count, and one row per day with the counts per
    # system at that day's last first-parent commit.
    points = []
    daily = {}
    for commit, ts, subject, state in first_parent_log(blobs, head, system_of):
        if not points or (points[-1]["n"], points[-1]["tr"]) != (state.native_total, state.translated_total):
            points.append({"t": ts, "c": commit[:9], "n": state.native_total, "tr": state.translated_total,
                           "s": subject})
        daily[day(ts)] = {kind: {k: state.by_system[k, kind] for k in systems} for kind in ("n", "t")}
    days = [{"d": d, **counts} for d, counts in sorted(daily.items())]

    # Where upstream stands, when its native count last moved, and where the fork left it.
    upstream_head = git("rev-parse", upstream_ref).strip()
    upstream_state = scan_tree(blobs, upstream_head)
    last_move = None
    previous = None
    for commit, ts, subject, state in first_parent_log(blobs, upstream_head, system_of):
        if state.native_total != previous:
            last_move = {"t": ts, "c": commit[:9], "s": subject, "n": state.native_total}
        previous = state.native_total
    upstream_info = {"ref": upstream_ref, "commit": upstream_head[:9], "native": upstream_state.native_total,
                     "translated": upstream_state.translated_total,
                     "commit_time": int(git("log", "-1", "--format=%ct", upstream_head)), "last_native_change": last_move}
    fork_only = git("rev-list", "--first-parent", "--reverse", head, "^" + upstream_head).split()
    fork_info = None
    if fork_only:
        first = fork_only[0]
        parent = git("rev-parse", first + "^1").strip()
        fork_info = {"commit": first[:9], "t": int(git("log", "-1", "--format=%ct", first)),
                     "native_at_start": scan_tree(blobs, parent).native_total}

    crates = {}
    for a in head_state.translated_set():
        c = crates.setdefault(home[a], {"translated": 0, "native": 0})
        c["translated"] += 1
        c["native"] += a in head_native
    batches, picks = batch_table()
    for crate, c in crates.items():
        c.update(batches.get(crate, {}))

    # Where the functions still to convert are: per crate, per top folder under src/units or src.
    left = defaultdict(Counter)
    first_file = {}
    for path in sorted(head_state.files):
        for a in head_state.files[path][0]:
            if counted(path) == home[a]:
                first_file.setdefault(a, path)
    for a, path in first_file.items():
        if a not in head_native:
            parts = path.split("/")
            folder = (parts[4] if parts[3] == "units" else parts[3]).removesuffix(".rs")
            left[home[a]][folder] += 1

    threads_file = ROOT / "docs/data/amp-threads.json"
    threads = json.loads(threads_file.read_text()) if threads_file.exists() else {}
    model_names = {k: v["name"] for k, v in config.get("models", {}).items()}
    upstream_commits = set(git("rev-list", upstream_ref).split())
    credit, hidden, agents = per_commit_credit(blobs, head, aliases, system_of, threads, model_names,
                                               upstream_commits)
    for p in points:
        for name, shown in hidden.items():
            p["s"] = re.sub(re.escape(name), shown, p["s"], flags=re.I)
    creator = config.get("creator", {}).get("name")
    creator_days = dict(sorted(credit[creator]["days"].items())) if creator in credit else {}
    contributors = sorted(({"name": k, **{f: x for f, x in v.items() if f not in ("days", "active", "names", "systems")},
                            "names": sorted(v["names"] - {k}), "systems": dict(v["systems"].most_common()),
                            "streak": streak(v["active"]), "active_days": len(v["active"])}
                           for k, v in credit.items()),
                          key=lambda p: (-p["native"], -p["translated"], -p["commits"]))

    data = {
        "generated": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "ref": ref,
        "commit": head[:9],
        "commit_time": int(git("log", "-1", "--format=%ct", head)),
        "native": head_state.native_total,
        "translated": head_state.translated_total,
        "points": points,
        "days": days,
        "crates": dict(sorted(crates.items())),
        "left": {c: dict(f.most_common()) for c, f in sorted(left.items())},
        "start_here": picks,
        "contributors": contributors,
        "creator_days": creator_days,
        "upstream": upstream_info,
        "fork": fork_info,
        "agents": agents,
        "code": code_size(head),
        "upstream_code": code_size(upstream_head),
        "release": latest_release(config["links"]["repo"], blobs),
    }
    data["upcoming"], data["pull_heads"] = upcoming(config["links"]["repo"], blobs, head_state, system_of,
                                                    config.get("github_names", {}))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(data, separators=(",", ":")) + "\n")
    blobs.save()
    print(f"{OUT.relative_to(ROOT)}: {data['native']:,} of {data['translated']:,} native at {head[:9]} "
          f"({len(points)} points, {len(days)} days; read {blobs.read} blobs in {time.time() - started:.0f}s)")


if __name__ == "__main__":
    main()
