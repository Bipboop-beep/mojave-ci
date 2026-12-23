#!/usr/bin/python3 -I
"""Writes live.json, the snapshot behind the progress page's live board, from the GitHub API.

    GITHUB_TOKEN=... python3 -I scripts/live-status.py OUT

The site-data workflow (.github/workflows/site-data.yml) runs it and publishes OUT on the
`site-data` branch, never on main. The page reads that file, then refreshes the open pull requests
and the Actions runs from the API in the visitor's browser; both arrive in the API's own shape, so
the page sorts them into lanes the same way. The snapshot also keeps what a browser cannot afford to
ask for: upstream claims, branches, each pull request's last comment, and the jobs of recent runs.
"""

import json
import os
import re
import statistics
import sys
import urllib.request
from datetime import datetime, timedelta, timezone

FORK = "phase-1ne/nv-rs"
UPSTREAM = "slaterain/nv-rs"
# The workflows that check the code; the page's JavaScript keeps the same list.
CHECKS = {".github/workflows/ci.yml", ".github/workflows/other-systems.yml", ".github/workflows/play-sh.yml"}
# Branches that hold no one's work in progress.
NOT_WORK = re.compile(r"^(main|site-data|ci/|coderabbit-config$)")
RECENT = timedelta(days=21)
TOKEN = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")


def api(path, data=None):
    url = path if path.startswith("https://") else f"https://api.github.com/{path}"
    headers = {"Accept": "application/vnd.github+json", "User-Agent": "nv-rs-progress-page"}
    if TOKEN:
        headers["Authorization"] = f"Bearer {TOKEN}"
    body = json.dumps(data).encode() if data is not None else None
    with urllib.request.urlopen(urllib.request.Request(url, body, headers), timeout=30) as response:
        return json.load(response)


def when(iso):
    return datetime.fromisoformat(iso.replace("Z", "+00:00"))


def user(u):
    return {"login": u["login"], "avatar_url": u["avatar_url"]} if u else None


def pick(d, keys):
    return {k: d.get(k) for k in keys}


def claims():
    """Open `Native: <batch>` claims on upstream and on the fork, with the branch each names."""
    found = []
    for i in api(f"repos/{UPSTREAM}/issues?state=open&per_page=100") + api(f"repos/{FORK}/issues?state=open&per_page=100"):
        if "pull_request" in i or not re.match(r"(?i)native:", i["title"]):
            continue
        branch = re.search(r"(?i)(?:claiming this on\s+|branch(?:es)?:?\s+)`([^`<>]+)`", i.get("body") or "")
        found.append({**pick(i, ["number", "title", "html_url", "created_at", "updated_at"]),
                      "user": user(i["user"]), "branch": branch.group(1) if branch else None})
    return found


def branches(now):
    """Fork branches with commits main lacks, newest first, committed in the last RECENT. A squash
    merge leaves its branch's commits off main, so a branch whose head a merged pull request had
    counts as landed."""
    merged = {p["head"]["sha"] for p in api(f"repos/{FORK}/pulls?state=closed&per_page=100") if p.get("merged_at")}
    query = """query { repository(owner: "phase-1ne", name: "nv-rs") {
      refs(refPrefix: "refs/heads/", first: 100, orderBy: {field: TAG_COMMIT_DATE, direction: DESC}) {
        nodes { name compare(headRef: "main") { behindBy }
          target { ... on Commit { oid committedDate messageHeadline
            author { name user { login avatarUrl } } } } } } } }"""
    found = []
    for r in api("graphql", {"query": query})["data"]["repository"]["refs"]["nodes"]:
        c = r["target"]
        # compare(headRef: main) from the branch: behindBy counts the branch's commits main lacks.
        unmerged = (r.get("compare") or {}).get("behindBy", 0)
        if NOT_WORK.match(r["name"]) or not unmerged or c["oid"] in merged or now - when(c["committedDate"]) > RECENT:
            continue
        a = c["author"]
        found.append({"name": r["name"], "sha": c["oid"], "t": c["committedDate"], "subject": c["messageHeadline"],
                      "unmerged": unmerged,
                      "user": {"login": a["user"]["login"], "avatar_url": a["user"]["avatarUrl"]} if a["user"]
                      else {"login": a["name"], "avatar_url": None}})
    return found


def pulls():
    """Open fork pull requests, and per pull request when its head was committed, its last comment,
    and since when it has carried the `landing` label."""
    keep = ["number", "title", "html_url", "draft", "created_at", "updated_at"]
    found, notes = [], {}
    for p in api(f"repos/{FORK}/pulls?state=open&per_page=50"):
        found.append({**pick(p, keep), "user": user(p["user"]), "labels": [{"name": l["name"]} for l in p["labels"]],
                      "head": {"ref": p["head"]["ref"], "sha": p["head"]["sha"]}, "base": {"ref": p["base"]["ref"]}})
        n = p["number"]
        note = {"head_sha": p["head"]["sha"], "head_t": api(f"repos/{FORK}/commits/{p['head']['sha']}")["commit"]["committer"]["date"]}
        comments = api(f"repos/{FORK}/issues/{n}/comments?per_page=100")
        reviews = [r for r in api(f"repos/{FORK}/pulls/{n}/reviews?per_page=100") if r.get("submitted_at")]
        said = [(c["created_at"], c["user"]["login"]) for c in comments] + \
               [(r["submitted_at"], r["user"]["login"]) for r in reviews]
        if said:
            t, login = max(said)
            note["last_comment"] = {"t": t, "login": login}
        if any(l["name"] == "landing" for l in p["labels"]):
            labelled = [e["created_at"] for e in api(f"repos/{FORK}/issues/{n}/events?per_page=100")
                        if e["event"] == "labeled" and e.get("label", {}).get("name") == "landing"]
            note["landing_since"] = max(labelled) if labelled else None
        notes[str(n)] = note
    return found, notes


def runs():
    """The latest Actions runs that check code, the jobs of those still going and of main's
    newest run per workflow, and each workflow's typical length."""
    keep = ["id", "name", "path", "event", "head_branch", "head_sha", "status", "conclusion", "run_started_at",
            "updated_at", "html_url"]
    found = []
    for r in api(f"repos/{FORK}/actions/runs?per_page=50")["workflow_runs"]:
        if r["path"] not in CHECKS:
            continue
        hc = r.get("head_commit") or {}
        found.append({**pick(r, keep), "pull_requests": [{"number": p["number"]} for p in r.get("pull_requests", [])],
                      "head_commit": {"message": (hc.get("message") or "").split("\n", 1)[0],
                                      "timestamp": hc.get("timestamp")}})
    wanted, seen_main = [], set()
    for r in found:
        latest_on_main = r["head_branch"] == "main" and r["event"] == "push" and r["name"] not in seen_main
        if r["status"] != "completed" or latest_on_main:
            wanted.append(r["id"])
        if r["head_branch"] == "main" and r["event"] == "push":
            seen_main.add(r["name"])
    jobs = {}
    for run_id in wanted[:10]:
        jobs[str(run_id)] = [pick(j, ["name", "status", "conclusion", "started_at", "completed_at"])
                             for j in api(f"repos/{FORK}/actions/runs/{run_id}/jobs?per_page=50")["jobs"]]
    lengths = {}
    for r in api(f"repos/{FORK}/actions/runs?status=success&per_page=100")["workflow_runs"]:
        if r["path"] in CHECKS and r.get("run_started_at"):
            lengths.setdefault(r["name"], []).append((when(r["updated_at"]) - when(r["run_started_at"])).total_seconds())
    typical = {name: round(statistics.median(s)) for name, s in lengths.items()}
    return found, jobs, typical


def landed():
    """The newest pushes to main, newest first, each with the first-parent commits it added.

    A landing fast-forwards main over many commits at once, and every push to main starts one CI
    run, so CI's push runs on main mark where each landing ends."""
    heads = []
    for r in api(f"repos/{FORK}/actions/workflows/ci.yml/runs?branch=main&event=push&per_page=12")["workflow_runs"]:
        if r["head_sha"] not in (h["sha"] for h in heads):
            heads.append({"sha": r["head_sha"], "t": r["created_at"]})
    by_sha = {}
    for page in (1, 2):
        by_sha.update((c["sha"], c) for c in api(f"repos/{FORK}/commits?sha=main&per_page=100&page={page}"))
    out = []
    for head, older in zip(heads, heads[1:] + [None]):
        commits, c = [], by_sha.get(head["sha"])
        while c and (older is None or c["sha"] != older["sha"]) and len(commits) < 200:
            commits.append(c)
            c = by_sha.get(c["parents"][0]["sha"]) if c["parents"] else None
        if not commits or (c is None and older is not None):
            break  # the push reaches past the commits fetched
        top = commits[0]
        out.append({"sha": head["sha"], "t": head["t"], "subject": top["commit"]["message"].split("\n", 1)[0],
                    "user": user(top.get("author")),
                    "commits": [{"sha": x["sha"][:9], "subject": x["commit"]["message"].split("\n", 1)[0]}
                                for x in commits]})
    return out


def main():
    out = sys.argv[1]
    now = datetime.now(timezone.utc)
    open_pulls, notes = pulls()
    all_runs, jobs, typical = runs()
    data = {
        "generated": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
        "repo": FORK,
        "claims": claims(),
        "branches": branches(now),
        "pulls": open_pulls,
        "pull_notes": notes,
        "runs": all_runs,
        "jobs": jobs,
        "typical": typical,
        "landed": landed(),
    }
    with open(out, "w") as f:
        json.dump(data, f, separators=(",", ":"))
        f.write("\n")
    print(f"{out}: {len(data['claims'])} claims, {len(data['branches'])} branches, {len(open_pulls)} pull requests, "
          f"{len(all_runs)} runs ({len(jobs)} with jobs), {len(data['landed'])} landed")


if __name__ == "__main__":
    main()
