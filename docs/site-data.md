# The website's data about contributors

[The rangers' page](https://mojaveconservationinitiative.org/rangers) shows who did
what for MCI. Its data is on the `site-data` branch, in two files:

- `credits.json` is written by hand. It holds what no program can know: who found
  a problem that someone else wrote down, who played, who checked a change.
- `rangers.json` is written by [`scripts/site-data.py`](../scripts/site-data.py). The
  [workflow](../.github/workflows/site-data.yml) runs it on each push to `main`, twice
  an hour and by hand. It never changes `credits.json`.

## Add a credit

Only people with write access to this repository edit `credits.json`, by hand, and
**someone else reviews every change before it is committed**: is this the name the person
uses in public, did they do it, does the link show it, and has the patch been earned? No
program can answer that, and whatever is committed is public at once, even if the next run
refuses it.

1. Edit `credits.json` on the `site-data` branch, have the change reviewed and commit it there.
2. Start the workflow "Site data" on `main` by hand, or wait for its next run.

While the page is open and visible, it checks for new credits every 15 minutes. Each run prints candidates: longer
replies, reports that name a log and issues that mention other people's work. They earn
nothing until a maintainer has looked and added a line.

To set this up, create the `site-data` branch with a reviewed `credits.json` in it. Without
that file the workflow stops.

## What `credits.json` holds

[`credits.example.json`](credits.example.json) is an example. All five fields have to be there.

- **`credits`**: one line for each thing a person did.
  - `who` and `where`: a login and `GitHub`, or the name someone uses in public on Discord and `Discord`.
  - `on`: the number of the issue or pull request here that it belongs to.
  - `what`: `found` (the problem, whoever wrote it down here), `wrote` (code or text),
    `played`, `checked` (someone's change) or `helped` (with an issue).
  - `date`: the day the person did it. The patches for a landed change carry the day it landed here.
  - `text`: one sentence that says what it was.
  - `proof`: a link to an issue, pull request or comment in this repository, `phase-1ne/nv-rs`
    or `slaterain/nv-rs` that shows it. With a link to nv-rs, the page says that the work was done there.
  - `patches`: the patches it earned, or `[]`.
- **`thanks`**: a sentence of thanks for a person who has a line in `credits`.
- **`maintainers`**: accounts that look after MCI, with `5omeOtherGuy`, which lands the pull
  requests. They wear no patches.
- **`left_out`**: GitHub logins that should no longer appear, each as
  `printf %s login-in-small-letters | sha256sum`, so that this list doesn't name them either.
  To remove someone credited on Discord, remove their credits and thanks too. After any
  removal, renew the website's saved copy as well.
- **`gone`**: numbers of issues and pull requests that were deleted or moved away, or that
  rightly lost an author. See below.

A run checks what a program can: real dates that aren't in the future, no accounts of
agents or other programs, nothing said twice, links into this repository that lead
somewhere, and a landed change behind each patch that needs one. It doesn't look up links to nv-rs.

## Patches given by hand

| Patch | Give it for |
|---|---|
| `field-boots` | playing the game and telling us what happened there |
| `clear-tracks` | a log or findings that led to the cause |
| `trail-guide` | helping with someone else's issue: numbers, a possible cause, a way to reproduce it |
| `owl-eyes` | checking someone else's change and saying what was tried or noticed |
| `uncharted-ground` | testing on a system that the rest of us don't have |
| `safe-camp` | a landed fix that keeps a save from being lost, damaged or not found |
| `echo-canyon` | a landed fix for a mistake that our translation had too |
| `over-the-pass` | work done for nv-rs that is part of MCI now |

The page gives five more by itself, from what maintainers do anyway: merging a pull
request, setting `bug` or `help wanted` on an issue and closing it with a merged fix. To
show that someone is working on an issue, assign it to them.

## Work that has to wait

An open pull request is "In review" on the page. If we'll only get to it later, set the
label `waiting` on it, and on its issue, and say why in the thread. The page then says "Waiting".

## When a run refuses

A run publishes nothing when an answer from GitHub is incomplete, when something would be
published that the script doesn't know, or when an issue or pull request is missing that was
there before. The page then keeps the last file, and the run says why. If an issue was really
deleted or transferred, add its number to `gone` and start the workflow again. Do the same when
a pull request rightly lost an author or its commits, such as after a rebase. If the person's
work is still in it, add a `wrote` line for them too.

When `credits.json` changes while a run is working, that run stops and the next one publishes.
