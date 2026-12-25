#!/usr/bin/python3 -I
"""Writes rangers.json, the data behind the website's page about the people who work on MCI.

    GITHUB_TOKEN=... python3 -I scripts/site-data.py OUT CREDITS [PREVIOUS]

.github/workflows/site-data.yml runs it on main and publishes OUT on the `site-data` branch, which
the page reads (https://mojaveconservationinitiative.org/rangers). CREDITS is credits.json from that
branch: what a person has confirmed, and the only source of names from outside GitHub.
docs/site-data.md describes both files. PREVIOUS is the rangers.json published last. When nothing
has changed since, OUT is not written.

OUT holds facts about issues and pull requests and never their text: a body is read once, for the
issues it names, and dropped. What is published goes through `check`, which knows every field, and
every identity has to be an account that acted here or a name in CREDITS. Anything else stops the
run, and so does an answer that looks incomplete: an old page is better than a wrong one.

Comments and logs that look like help are printed as candidates for CREDITS, as a login and
a link. They earn nothing by themselves.
"""

import hashlib
import json
import os
import re
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from datetime import date, datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
API = "https://api.github.com/repos/phase-1ne/mojave-ci/"
CHECK = "research/original-check"
LISTS = ("pure-default.tsv", "pure-default-24bit.tsv")
# Accounts of programs. GitHub marks apps as bots, but not the accounts that agents commit with.
NOT_PEOPLE = {"ampagent", "claude", "github-actions", "dependabot", "web-flow"}
# The labels that the page reads. Only maintainers can set one.
LABELS = {"bug", "help wanted", "good first issue", "playtest", "waiting"}
# The account that lands pull requests. It is a maintainer, and maintainers wear no patches.
LANDS = "5omeOtherGuy"
# What a person did, and the patches that only a line in CREDITS gives. The page has the other rules.
WHAT = {"found", "wrote", "played", "checked", "helped"}
PATCHES = {"field-boots", "owl-eyes", "clear-tracks", "trail-guide", "uncharted-ground", "safe-camp", "echo-canyon", "over-the-pass"}
# These stand for a change that is in MCI.
LANDED = {"safe-camp", "echo-canyon", "over-the-pass"}

EMAIL = re.compile(r"[^\s@<>()]+@[^\s@<>()]+\.[^\s@<>()]+")
# rangers-read.js in the website reads these two the same way.
CLOSES = re.compile(r"(?i)\b(?:close[sd]?|fix(?:e[sd])?|resolve[sd]?):?\s+#(\d+)\b")
PART_OF = re.compile(r"(?i)\bpart of\s+#(\d+)\b")
ADDRESS = re.compile(r"(?<![0-9a-fA-F])00[0-9a-f]{6}(?![0-9a-fA-F])")
LOG = re.compile(r"(?i)\S\.log\b|\bcrash log\b")
OTHERS = re.compile(r"(?i)\b(?:reported|found|written) by\b|\breported .{0,60}\bon discord\b|github\.com/\S+/nv-rs/(?:pull|issues)/\d|\bslaterain/nv-rs#\d")


class Refused(Exception):
    """Why nothing is published."""


def need(ok, why):
    if not ok:
        raise Refused(why)


# --- reading GitHub ---------------------------------------------------------------------------------


def fetch(url, accept="application/vnd.github+json"):
    """The text of an answer and the address of the next page."""
    headers = {"Accept": accept, "User-Agent": "mci-site-data", "Authorization": f"Bearer {os.environ['GITHUB_TOKEN']}"}
    with urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=30) as response:
        following = re.search(r'<([^>]+)>;\s*rel="next"', response.headers.get("Link") or "")
        return response.read().decode(), following and following[1]


def every(path, *fields):
    """A whole list. GitHub says itself whether a page follows, so a short page is not taken for the last."""
    url, found, seen = f"{API}{path}{'&' if '?' in path else '?'}per_page=100", [], set()
    while url:
        need(url.startswith("https://api.github.com/") and url not in seen, f"{path}: the pages don't end")
        seen.add(url)
        text, url = fetch(url)
        part = json.loads(text)
        need(isinstance(part, list), f"{path}: the answer is not a list")
        need(part or (len(seen) == 1 and not url), f"{path}: a page that GitHub announced is empty")
        for entry in part:
            need(isinstance(entry, dict) and all(f in entry for f in fields), f"{path}: an entry has no {' or '.join(fields)}")
        found += part
    return found


def shown(login, left_out):
    small = login.lower()
    return small not in NOT_PEOPLE and hashlib.sha256(small.encode()).hexdigest() not in left_out


def title(text):
    return EMAIL.sub("[address removed]", " ".join(text.split()))[:300] or "Untitled"


def numbers(pattern, text):
    return {int(n) for n in pattern.findall(text)}


def functions(text):
    """The functions named in one of the comparison's lists of differences."""
    return {line[:8] for line in text.splitlines() if ADDRESS.match(line)}


def differed(number, body):
    """The functions that a landed change to the engine names and that differed from the original right before it."""
    named = set(ADDRESS.findall(body))
    if not named or not any(f["filename"].startswith("crates/engine") for f in every(f"pulls/{number}/files", "filename")):
        return []
    landed = json.loads(fetch(f"{API}pulls/{number}")[0])["merge_commit_sha"]
    before = json.loads(fetch(f"{API}commits/{landed}")[0])["parents"][0]["sha"]
    lists = [fetch(f"{API}contents/{CHECK}/{name}?ref={before}", "application/vnd.github.raw+json")[0] for name in LISTS]
    return sorted(named & set().union(*map(functions, lists)))


def record(text):
    """The last comparison with the original, as numbers. None if record.tsv says it in another way."""
    rows = {cells[0]: cells for cells in (line.split("\t") for line in text.splitlines()) if len(cells) > 5}
    f = re.match(r"(\d+) functions, (\d+) inputs: (\d+) equal, (\d+) differ in \d+ functions, (\d+) not compared", rows.get("pure-default", [""] * 6)[5])
    s = re.search(r": (\d+) of (\d+) compared bytes equal", rows.get("round-trip-save", [""] * 6)[5])
    if not f or not s:
        return None
    count, inputs, equal, differ, skipped = map(int, f.groups())
    same, of = map(int, s.groups())
    if equal + differ + skipped != inputs or same > of:
        return None
    return {
        "functions": {"date": rows["pure-default"][4], "count": count, "inputs": inputs, "equal": equal, "differ": differ, "skipped": skipped},
        "save": {"date": rows["round-trip-save"][4], "bytes": same, "of": of},
    }


# --- what may be published --------------------------------------------------------------------------

LOGIN = re.compile(r"[A-Za-z0-9](?:[A-Za-z0-9]|-(?=[A-Za-z0-9])){0,38}")
PROOF = re.compile(r"https://github\.com/(?:phase-1ne/(?:mojave-ci|nv-rs)|slaterain/nv-rs)/(?:issues|pull)/\d+(?:#issuecomment-\d+)?")


def text(value):
    return isinstance(value, str) and 0 < len(value) <= 300 and value == value.strip() and not EMAIL.search(value)


def matches(pattern):
    return lambda value: isinstance(value, str) and re.fullmatch(pattern, value) is not None


def one_of(*values):
    return lambda value: isinstance(value, str) and value in values


def number(value):
    return type(value) is int and value > 0


def count(value):
    return type(value) is int and value >= 0


def flag(value):
    return type(value) is bool


def some(test):
    return lambda value: isinstance(value, list) and all(map(test, value))


def maybe(test):
    return lambda value: value is None or test(value)


def day(value):
    try:
        return matches(r"\d{4}-\d\d-\d\d")(value) and bool(date.fromisoformat(value))
    except ValueError:
        return False


def time(value):
    return matches(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ")(value) and day(value[:10])


digest = matches(r"[0-9a-f]{64}")


def schema(who):
    """Every field of rangers.json with its test. `who` tests an identity."""
    login = lambda value: matches(LOGIN)(value) and who(value)
    item = {"number": number, "title": text, "by": maybe(login), "at": time, "updated": time, "end": maybe(time), "labels": some(one_of(*LABELS))}
    return {
        "version": one_of("2"), "generated": time, "maintainers": some(login), "left_out": some(digest), "gone": some(number),
        "pulls": [item | {
            "state": one_of("open", "closed", "merged"), "draft": flag, "people": some(login), "closes": some(number), "part": some(number),
            "listed": some(matches(ADDRESS)), "matched": some(matches(ADDRESS)),
        }],
        "issues": [item | {
            "state": one_of("open", "closed"), "reason": one_of("", "completed", "not_planned", "duplicate", "reopened"),
            "taken": some(login),
        }],
        "credits": [{
            "who": who, "where": one_of("GitHub", "Discord"), "on": number, "what": one_of(*WHAT), "date": day, "text": text,
            "proof": matches(PROOF), "patches": some(one_of(*PATCHES)),
        }],
        "thanks": [{"who": who, "text": text}],
        "record": {
            "functions": {"date": day, "count": count, "inputs": count, "equal": count, "differ": count, "skipped": count},
            "save": {"date": day, "bytes": count, "of": count},
        },
    }  # fmt: skip


def check(value, rule, path="rangers.json"):
    """Refuses what the rule doesn't name. It says where and never what, since a run's log is public."""
    if callable(rule):
        need(rule(value), f"{path} is not what may be published")
    elif isinstance(rule, list):
        need(isinstance(value, list), f"{path} is not a list")
        for i, entry in enumerate(value):
            check(entry, rule[0], f"{path}[{i}]")
    else:
        need(isinstance(value, dict) and value.keys() == rule.keys(), f"{path} has a field too many or too few")
        for key in rule:
            check(value[key], rule[key], f"{path}.{key}")


def twice(values):
    return len(set(values)) < len(values)


def read_credits(raw, today):
    """credits.json, checked by itself: a mistake in it should be easy to find.

    Whether a name or a claim is right only the person who reviews the change to it can say.
    """
    fields = {"maintainers", "left_out", "gone", "thanks", "credits"}
    need(isinstance(raw, dict) and raw.keys() == fields, f"credits.json needs exactly these fields: {', '.join(sorted(fields))}")
    rules = schema(text)
    for name in ("maintainers", "left_out", "credits", "thanks"):
        check(raw[name], rules[name], f"credits.json.{name}")
    check(raw["gone"], some(number), "credits.json.gone")
    for i, c in enumerate(raw["credits"]):
        need(c["where"] != "GitHub" or LOGIN.fullmatch(c["who"]), f"credits.json.credits[{i}].who is not a GitHub login")
        need(c["date"] <= today, f"credits.json.credits[{i}].date is in the future")
    for name, who in [("maintainers", m) for m in raw["maintainers"]] + [("credits", c["who"]) for c in raw["credits"]]:
        need("-".join(who.lower().removesuffix("[bot]").split()) not in NOT_PEOPLE, f"credits.json.{name} names a program")
    need(LANDS in raw["maintainers"], f"credits.json.maintainers has to name {LANDS}, the account that lands pull requests")
    need(not twice([(c["who"].lower(), c["on"], c["what"]) for c in raw["credits"]]), "credits.json.credits says the same about a person twice")
    need(not twice([(c["who"].lower(), p) for c in raw["credits"] for p in c["patches"]]), "credits.json.credits gives a person the same patch twice")
    need(not twice([t["who"].lower() for t in raw["thanks"]]), "credits.json.thanks has two lines for a person")
    for name in ("maintainers", "left_out", "gone"):
        need(not twice(raw[name]), f"credits.json.{name} names something twice")
    names = {c["who"] for c in raw["credits"]}
    for i, t in enumerate(raw["thanks"]):
        need(t["who"] in names, f"credits.json.thanks[{i}].who has no line under credits")
    return raw


# --- putting it together ----------------------------------------------------------------------------


def build(credits, previous, lists_now, record_text, now):
    accounts = set()

    def person(user):
        """The login behind an account, or None for programs, deleted accounts and people left out."""
        if not user or user.get("type") != "User" or not shown(user["login"], credits["left_out"]):
            return None
        accounts.add(user["login"])
        return user["login"]

    items = every("issues?state=all&sort=created&direction=asc", "number", "title", "user", "state", "labels", "created_at", "updated_at", "body")
    items.sort(key=lambda item: item["number"])
    listed = {item["number"] for item in items}
    need(any("pull_request" in item for item in items) and any("pull_request" not in item for item in items), "GitHub lists no issues or no pull requests")
    known = {entry["number"]: entry for entry in previous["pulls"] + previous["issues"]} if previous else {}
    lost = sorted(known.keys() - listed - set(credits["gone"]))
    need(not lost, f"GitHub no longer lists {', '.join(f'#{n}' for n in lost)}. If they were deleted or moved, add them to `gone` in credits.json")
    need(not (stray := sorted({c["on"] for c in credits["credits"]} - listed)), f"credits.json names {', '.join(f'#{n}' for n in stray)}, which GitHub doesn't list")
    pulls = {item["number"] for item in items if "pull_request" in item}
    for i, c in enumerate(credits["credits"]):
        if here := re.match(r"https://github\.com/phase-1ne/mojave-ci/(issues|pull)/(\d+)", c["proof"]):
            need(int(here[2]) in (pulls if here[1] == "pull" else listed), f"credits.json.credits[{i}].proof links to something that doesn't exist")
    reuse = previous is not None and previous["left_out"] == credits["left_out"]

    def facts(item):
        n, body = item["number"], item["body"] or ""
        own = {"number": n, "title": title(item["title"]), "by": person(item["user"]), "at": item["created_at"], "updated": item["updated_at"]}
        own["labels"] = sorted(LABELS & {label["name"] for label in item["labels"]})
        if "pull_request" not in item:
            taken = [who for who in map(person, item.get("assignees") or []) if who]
            return own | {"end": item["closed_at"], "state": item["state"], "reason": item.get("state_reason") or "", "taken": taken}
        if reuse and known.get(n, {}).get("updated") == item["updated_at"] and "people" in known[n]:
            found = known[n] | own
            accounts.update(found["people"])
        else:
            merged = item["pull_request"]["merged_at"]
            commits = every(f"pulls/{n}/commits", "author")
            authors = [person(c["author"]) for c in commits]
            need(commits or n in credits["gone"], f"#{n} has no commits")
            if n in known and n not in credits["gone"]:
                before = {who for who in known[n]["people"] if shown(who, credits["left_out"])}
                need(before <= {own["by"], *authors}, f"#{n} has lost an author. docs/site-data.md says what to do if that is right")
            closes = numbers(CLOSES, body)
            found = own | {
                "end": merged or item["closed_at"], "state": "merged" if merged else item["state"], "draft": bool(item.get("draft")),
                "people": sorted({p for p in [own["by"], *authors] if p}, key=str.lower),
                "closes": sorted(closes), "part": sorted(numbers(PART_OF, body) - closes), "listed": differed(n, body) if merged else [],
            }  # fmt: skip
        return found | {"matched": [f for f in found["listed"] if f not in lists_now]}

    # Most of the time goes into waiting for GitHub. An error in one ends the run.
    with ThreadPoolExecutor(8) as pool:
        found = list(pool.map(facts, items))
    merged = {f["number"] for f in found if f["state"] == "merged"}
    for i, c in enumerate(credits["credits"]):
        need(not LANDED & set(c["patches"]) or (c["what"] == "wrote" and c["on"] in merged), f"credits.json.credits[{i}] gives a patch for a landed change, and none has landed")
    kept = [c for c in credits["credits"] if c["where"] != "GitHub" or shown(c["who"], credits["left_out"])]
    names = {c["who"] for c in kept} | set(credits["maintainers"])
    compared = record(record_text)
    if not compared:
        print(f"::warning::{CHECK}/record.tsv reads differently now, so the page keeps the numbers it has")
    data = {
        "version": "2", "generated": now, "maintainers": credits["maintainers"], "left_out": credits["left_out"], "gone": credits["gone"],
        "pulls": [f for f in found if "people" in f], "issues": [f for f in found if "people" not in f],
        "credits": kept, "thanks": [t for t in credits["thanks"] if t["who"] in names], "record": compared,
    }  # fmt: skip
    rules = schema(lambda who: isinstance(who, str) and (who in accounts or who in names))
    check(data, rules if compared else rules | {"record": maybe(flag)})
    return data, items


def candidates(credits, items):
    """What a maintainer could look at for credits.json: a login and a link, never a text."""
    done = {(c["who"].lower(), c["on"]) for c in credits["credits"]}
    skip = {m.lower() for m in credits["maintainers"]}
    by = {item["number"]: (item["user"] or {}).get("login", "") for item in items}
    found = {}

    def add(user, n, why, link):
        login = (user or {}).get("login", "")
        if (user or {}).get("type") == "User" and shown(login, credits["left_out"]) and login.lower() not in skip and (login.lower(), n) not in done:
            found.setdefault((login, n, why), link)

    for c in every("issues/comments", "user", "body", "issue_url", "html_url"):
        n = int(c["issue_url"].rsplit("/", 1)[1])
        if (c["user"] or {}).get("login") != by.get(n) and len((c["body"] or "").split()) >= 40:
            add(c["user"], n, "a longer reply", c["html_url"])
    for item in items:
        if LOG.search(item["body"] or ""):
            add(item["user"], item["number"], "names a log", item["html_url"])
    lines = [f"  {login}: {why}, {link}" for (login, _, why), link in found.items()]
    named = {c["on"] for c in credits["credits"]}
    return lines + [f"  names other people or their work, {i['html_url']}" for i in items if i["number"] not in named and OTHERS.search(i["body"] or "")]


def load(path, what):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        raise Refused(f"{what} can't be read") from None


def main(arguments):
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    out, credits = Path(arguments[0]), read_credits(load(arguments[1], "credits.json"), now[:10])
    previous = None
    if len(arguments) > 2 and Path(arguments[2]).exists():
        previous = load(arguments[2], "the rangers.json published last")
        need(isinstance(previous, dict) and previous.get("version") == "2", "the rangers.json published last has another version")
    lists_now = set().union(*(functions((ROOT / CHECK / name).read_text()) for name in LISTS))
    data, items = build(credits, previous, lists_now, (ROOT / CHECK / "record.tsv").read_text(), now)
    print(f"{len(data['pulls'])} pull requests, {len(data['issues'])} issues, {len(data['credits'])} credits")
    print("Candidates for credits.json:", *(candidates(credits, items) or ["  none"]), sep="\n")
    if previous and data | {"generated": ""} == previous | {"generated": ""}:
        print("Nothing has changed.")
        return
    out.write_text(json.dumps(data, ensure_ascii=False, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except Refused as why:
        sys.exit(f"Nothing is published: {why}")
