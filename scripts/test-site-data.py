#!/usr/bin/python3 -I
"""Tests of site-data.py without the network: python3 -I scripts/test-site-data.py"""

import contextlib
import copy
import hashlib
import importlib.util
import io
import json
import os
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("site_data", HERE / "site-data.py")
site = importlib.util.module_from_spec(spec)
spec.loader.exec_module(site)

NAME, ADDRESS = "Some Realname", "real.name@example.org"
NOW, REPO = "2026-12-25T12:00:00Z", "https://github.com/phase-1ne/mojave-ci/"
RECORD = (
    "pure-default\ta\tb\tc\t2026-12-25\t10 functions, 100 inputs: 90 equal, 6 differ in 2 functions, 4 not compared\n"
    f"round-trip-save\ta\tb\tc\t2026-12-23\tsave by {NAME}: 99 of 100 compared bytes equal\n"
)


def user(login, type="User"):
    return login and {"login": login, "type": type, "email": ADDRESS, "name": NAME}


def item(n, login="ann", pull=None, **more):
    return {
        "number": n, "title": f"Item {n}", "user": user(login), "state": "open", "state_reason": None, "labels": [], "assignees": [], "body": "", "draft": False,
        "created_at": "2026-12-24T10:00:00Z", "updated_at": "2026-12-24T11:00:00Z", "closed_at": None, "html_url": f"{REPO}issues/{n}",
        **({"pull_request": {"merged_at": pull if pull != "open" else None}} if pull else {}), **more,
    }  # fmt: skip


def commit(login, sha="c1"):
    return {"sha": sha, "author": user(login), "commit": {"author": {"name": NAME, "email": ADDRESS}, "message": f"Co-authored-by: {NAME} <{ADDRESS}>"}}


def credit(**more):
    return {"who": "Lucky Dog", "where": "Discord", "on": 1, "what": "found", "date": "2026-12-24", "text": "Saw it.", "proof": REPO + "issues/1", "patches": [], **more}


def credits(**more):
    return {"maintainers": ["5omeOtherGuy"], "left_out": [], "gone": [], "thanks": [], "credits": [], **more}


class SiteData(unittest.TestCase):
    def setUp(self):
        self.answers = {"issues?": [item(1), item(2, pull="open")], "issues/comments?": [], "pulls/2/commits": [commit("ann")]}
        self.asked, self.next = [], {}
        self.real, site.fetch = site.fetch, self.fetch

    def tearDown(self):
        site.fetch = self.real

    def fetch(self, url, accept=""):
        path = url.removeprefix(site.API)
        self.asked.append(path)
        key = max((k for k in self.answers if path.startswith(k)), key=len, default=None)
        if key is None:
            raise AssertionError(f"nobody expected {path}")
        answer = self.answers[key]
        return answer if isinstance(answer, str) else json.dumps(answer), self.next.get(key)

    def build(self, given=None, previous=None, lists=frozenset(), record=RECORD):
        return site.build(site.read_credits(given or credits(), NOW[:10]), previous, lists, record, NOW)[0]

    def refuses(self, pattern, *arguments, **more):
        with self.assertRaisesRegex(site.Refused, pattern):
            self.build(*arguments, **more)

    def test_no_names_addresses_or_bodies(self):
        self.answers["issues?"] = [
            item(1, title=f"Mail {ADDRESS} please", body=f"SECRET by {NAME} <{ADDRESS}>", assignees=[user("bob")], labels=[{"name": NAME}, {"name": "bug"}]),
            item(2, pull="open", body=f"SECRET {ADDRESS}. Fixes #1"),
        ]
        self.answers["pulls/2/commits"] = [commit("ann"), commit(None), commit("bob")]
        self.answers["issues/comments?"] = [
            {"user": user("cat"), "body": f"SECRET {ADDRESS} " * 40, "issue_url": site.API + "issues/1", "html_url": REPO + "issues/1#issuecomment-1"}
        ]
        data = self.build()
        lines = site.candidates(credits(), self.answers["issues?"])
        for text in (json.dumps(data), "\n".join(lines)):
            for private in (NAME, ADDRESS, "SECRET", "example.org"):
                self.assertNotIn(private, text)
        self.assertEqual(data["issues"][0]["title"], "Mail [address removed] please")
        self.assertEqual((data["issues"][0]["labels"], data["issues"][0]["taken"]), (["bug"], ["bob"]))
        self.assertEqual((data["pulls"][0]["people"], data["pulls"][0]["closes"]), (["ann", "bob"], [1]))
        self.assertEqual(lines, [f"  cat: a longer reply, {REPO}issues/1#issuecomment-1"])

    def test_the_schema_stops_what_it_does_not_know(self):
        good = self.build(credits(credits=[credit()], thanks=[{"who": "Lucky Dog", "text": "Thank you."}]))
        rules = site.schema(lambda who: who in {"ann", "5omeOtherGuy", "Lucky Dog"})
        site.check(good, rules)
        changes = {
            "field": lambda d: d["pulls"][0].update(body="text"),
            "field ": lambda d: d.update(author=NAME),
            "pulls.0..people.0.|people is not": lambda d: d["pulls"][0].update(people=["stranger"]),
            "issues.0..by": lambda d: d["issues"][0].update(by="stranger"),
            "issues.0..title": lambda d: d["issues"][0].update(title=ADDRESS),
            "issues.0..labels": lambda d: d["issues"][0].update(labels=[NAME]),
            "credits.0..who": lambda d: d["credits"][0].update(who=NAME),
            "credits.0..proof": lambda d: d["credits"][0].update(proof="https://example.org/"),
            "thanks.0..text": lambda d: d["thanks"][0].update(text=ADDRESS),
            "record.save.bytes": lambda d: d["record"]["save"].update(bytes="99"),
        }
        for pattern, change in changes.items():
            data = copy.deepcopy(good)
            change(data)
            with self.subTest(pattern), self.assertRaisesRegex(site.Refused, pattern) as caught:
                site.check(data, rules)
            self.assertNotIn(NAME, str(caught.exception))

    def test_programs_and_people_left_out_do_not_appear(self):
        self.answers["issues?"] = [item(1, "Ann"), item(2, "claude", pull="open"), item(3, "leaver"), item(4, None)]
        self.answers["pulls/2/commits"] = [{**commit("x"), "author": user("helper[bot]", "Bot")}, commit("ampagent"), commit("bob"), commit("LEAVER")]
        data = self.build(credits(left_out=[hashlib.sha256(b"leaver").hexdigest()], credits=[credit(who="Leaver", where="GitHub")]))
        self.assertEqual([i["by"] for i in data["issues"]], ["Ann", None, None])
        self.assertEqual((data["pulls"][0]["by"], data["pulls"][0]["people"], data["credits"]), (None, ["bob"], []))
        self.assertNotIn("leaver", json.dumps(data).lower())

    def test_credits_are_checked(self):
        def broken(**more):
            return credits(credits=[credit(**more)])

        for pattern, given in {
            "exactly these fields": {**credits(), "note": "x"},
            r"credits\[0\]\.what": broken(what="liked"),
            r"credits\[0\]\.patches": broken(patches=["first-trail"]),
            r"credits\[0\]\.date": broken(date="soon"),
            r"credits\[0\]\.date is not": broken(date="2026-02-31"),
            r"credits\[0\]\.date is in the future": broken(date="2026-12-26"),
            "credits names a program": broken(who="Claude"),
            "credits names a program$": broken(who="github-actions[bot]"),
            "maintainers names a program": credits(maintainers=["5omeOtherGuy", "claude"]),
            "maintainers has to name 5omeOtherGuy": credits(maintainers=[]),
            "maintainers has to name 5omeOtherGuy,": credits(maintainers=["ann"]),
            "the same about a person twice": credits(credits=[credit(), credit(who="lucky dog", text="Saw it too.")]),
            "the same patch twice": credits(credits=[credit(patches=["field-boots"]), credit(what="played", patches=["field-boots"])]),
            "two lines for a person": credits(credits=[credit()], thanks=[{"who": "Lucky Dog", "text": "Thank you."}] * 2),
            "gone names something twice": credits(gone=[9, 9]),
            r"credits\[0\]\.proof links to something that doesn't exist": broken(proof=REPO + "issues/9#issuecomment-1"),
            r"credits\[0\]\.proof links to something that doesn't": broken(proof=REPO + "pull/1"),
            r"credits\[0\] gives a patch for a landed": broken(patches=["safe-camp"]),
            r"credits\[0\] gives a patch for a landed change": broken(on=2, what="wrote", patches=["over-the-pass"]),
            r"credits\[0\]\.text": broken(text=f"Ask {ADDRESS}"),
            r"credits\[0\]\.proof": broken(proof="http://github.com/phase-1ne/mojave-ci/issues/1"),
            r"credits\[0\] has a field": credits(credits=[{"who": "x"}]),
            "not a GitHub login": broken(where="GitHub"),
            "no line under credits": credits(thanks=[{"who": "Nobody", "text": "Thank you."}]),
            "left_out": credits(left_out=["ann"]),
            "names #9, which GitHub doesn't list": broken(on=9),
        }.items():
            with self.subTest(pattern):
                self.refuses(pattern, given)

    def test_the_example_is_valid(self):
        site.read_credits(json.loads((HERE.parent / "docs/credits.example.json").read_text()), NOW[:10])

    def test_a_patch_for_a_landed_change(self):
        self.answers["issues?"][1] = item(2, pull="2026-12-24T12:00:00Z", state="closed")
        given = credit(on=2, what="wrote", patches=["over-the-pass"], proof="https://github.com/slaterain/nv-rs/pull/9999")
        # Links elsewhere are not looked up.
        self.assertEqual(self.build(credits(credits=[given]))["credits"], [given])
        self.refuses("none has landed", credits(credits=[given | {"what": "helped"}]))

    def test_known_authors_may_not_disappear(self):
        self.answers["pulls/2/commits"] = [commit("ann"), commit("bob")]
        previous = self.build()
        self.answers["issues?"][1] = item(2, pull="open", updated_at="2026-12-24T12:00:00Z")
        for commits, pattern in (([], "#2 has no commits"), ([commit("ann")], "#2 has lost an author"), ([commit("ann"), commit(None)], "#2 has lost an author")):
            self.answers["pulls/2/commits"] = commits
            with self.subTest(pattern):
                self.refuses(pattern, previous=previous)
        # Someone has looked and says that it's right, or the person asked to be left out.
        for given in (credits(gone=[2]), credits(left_out=[hashlib.sha256(b"bob").hexdigest()])):
            self.assertEqual(self.build(given, previous)["pulls"][0]["people"], ["ann"])

    def test_a_new_pull_request_needs_commits(self):
        self.answers["pulls/2/commits"] = []
        self.refuses("#2 has no commits")
        self.assertEqual(self.build(credits(gone=[2]))["pulls"][0]["people"], ["ann"])

    def test_waiting_work_shows_at_once(self):
        previous = self.build()
        self.answers["issues?"] = [item(1, labels=[{"name": "waiting"}]), item(2, pull="open", labels=[{"name": "waiting"}, {"name": NAME}])]
        data = self.build(previous=previous)
        self.assertEqual((data["issues"][0]["labels"], data["pulls"][0]["labels"]), (["waiting"], ["waiting"]))

    def test_known_entries_may_not_disappear(self):
        previous = self.build()
        for listed, pattern in (([], "no issues or no pull"), ([item(1)], "no issues or no pull"), ([item(1), item(3, pull="open")], "no longer lists #2\\."), ([item(3), item(2, pull="open")], "no longer lists #1\\.")):
            self.answers["issues?"] = listed
            with self.subTest(pattern):
                self.refuses(pattern, previous=previous)
        # Someone has looked and says that it's really gone.
        data = self.build(credits(gone=[1]), previous)
        self.assertEqual(([i["number"] for i in data["issues"]], data["gone"]), ([3], [1]))

    def test_incomplete_or_odd_answers_stop_the_run(self):
        whole = self.answers["issues?"]
        for answer, pattern in (({"message": "odd"}, "not a list"), ([None], "an entry has no"), ([{"number": 1}], "an entry has no")):
            self.answers["issues?"] = answer
            with self.subTest(pattern):
                self.refuses(pattern)
        self.answers["issues?"] = whole
        self.next["issues?"] = site.API + "issues?page=2"
        self.answers["issues?page=2"] = []
        self.refuses("announced is empty")
        self.next["issues?page=2"] = site.API + "issues?page=2"
        self.answers["issues?page=2"] = [item(3)]
        self.refuses("don't end")
        self.next["issues?page=2"] = "https://example.org/"
        self.refuses("don't end")
        del self.next["issues?page=2"]
        self.assertEqual([i["number"] for i in self.build()["issues"]], [1, 3])

    def test_unchanged_pull_requests_are_not_read_again(self):
        previous = self.build()
        self.asked.clear()
        self.assertEqual(self.build(previous=previous)["pulls"], previous["pulls"])
        self.assertFalse([a for a in self.asked if a.startswith("pulls/")])
        self.answers["issues?"][1]["updated_at"] = "2026-12-24T12:00:00Z"
        self.build(previous=previous)
        self.assertTrue([a for a in self.asked if a.startswith("pulls/2/commits")])

    def test_functions_that_match_again(self):
        self.answers |= {
            "issues?": [item(1), item(2, pull="2026-12-24T12:00:00Z", state="closed", body="Fixes `00aaaaaa` and `00bbbbbb`, not `00cccccc`.")],
            "pulls/2": {"merge_commit_sha": "m"}, "commits/m": {"parents": [{"sha": "before"}]},
            "pulls/2/files": [{"filename": "crates/engine-typed/src/x.rs"}], "contents/": "00aaaaaa_1\tdiffer\n00bbbbbb_2\tdiffer\n00dddddd_1\tdiffer\n",
        }  # fmt: skip
        found = self.build(lists={"00bbbbbb"})["pulls"][0]
        self.assertEqual((found["listed"], found["matched"], found["state"]), (["00aaaaaa", "00bbbbbb"], ["00aaaaaa"], "merged"))
        # A later comparison counts for a pull request that is not read again, and leaves what was read as it is.
        before = self.build(lists={"00aaaaaa", "00bbbbbb"})
        self.assertEqual(before["pulls"][0]["matched"], [])
        self.assertEqual(self.build(previous=before)["pulls"][0]["matched"], ["00aaaaaa", "00bbbbbb"])
        self.answers["pulls/2/files"] = [{"filename": "README.md"}]
        self.assertEqual(self.build()["pulls"][0]["listed"], [])

    def test_issues_named_in_a_body(self):
        body = "Fixes #1, closes: #3 and part of #4. Not #5, prefix #6 or part of #1."
        self.assertEqual((site.numbers(site.CLOSES, body), site.numbers(site.PART_OF, body)), ({1, 3}, {4, 1}))

    def test_the_comparison_as_numbers(self):
        found = site.record(RECORD)
        self.assertEqual(found["functions"], {"date": "2026-12-25", "count": 10, "inputs": 100, "equal": 90, "differ": 6, "skipped": 4})
        self.assertEqual(found["save"], {"date": "2026-12-23", "bytes": 99, "of": 100})
        for odd in ("", RECORD.replace("90 equal", "91 equal"), RECORD.replace("99 of", "101 of"), RECORD.splitlines()[0]):
            self.assertIsNone(site.record(odd))
        with contextlib.redirect_stdout(io.StringIO()) as said:
            self.assertIsNone(self.build(record="")["record"])
        self.assertIn("::warning::", said.getvalue())

    def test_writes_only_what_changed(self):
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()) as said:
            out, given, previous = (os.path.join(folder, name) for name in ("out", "credits", "previous"))
            Path(given).write_text(json.dumps(credits()))
            site.main([out, given, previous])
            os.rename(out, previous)
            before = Path(previous).read_text()
            site.main([out, given, previous])
            self.assertFalse(os.path.exists(out))
            self.assertIn("Nothing has changed.", said.getvalue())
            Path(given).write_text(json.dumps(credits(credits=[credit()])))
            site.main([out, given, previous])
            self.assertTrue(os.path.exists(out))
            self.assertEqual(Path(previous).read_text(), before)
            for damaged, name in ((given, "credits.json"), (previous, "published last")):
                Path(damaged).write_text("{")
                with self.assertRaisesRegex(site.Refused, name):
                    site.main([out, given, previous])
                Path(given).write_text(json.dumps(credits()))


if __name__ == "__main__":
    unittest.main()
