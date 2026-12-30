# Contributing to MCI

MCI 1.0 aims to reproduce the original PC game, including its quirks.
We welcome reports of differences, even if you don't have a fix.
Cleanups that make modules easier to read are welcome too. NVSE and
plugin features come after MCI 1.0.
[Project Purity](README.md#roadmap) covers the work toward 1.0.

## Where to start

| I want to… | Start here | What to send |
| --- | --- | --- |
| Report a problem in MCI or the nv-rs playtest | [Search reports](https://github.com/phase-1ne/mojave-ci/issues) or [file a bug](https://github.com/phase-1ne/mojave-ci/issues/new?template=bug_report.yml) | Steps, build, platform, mods, expected and actual behavior |
| Show what the original does | [Share a repeatable example](https://github.com/phase-1ne/mojave-ci/issues/new?template=reproduction.yml) | A route, what to look for and your setup. No MCI build needed |
| Compare hand-written functions with the original | [Choose a batch](research/function-checks/README.md#batches) | One claim issue, then one report and at most one PR for the entire batch |
| Work on an existing task | [Find help wanted](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+is%3Aopen+label%3A%22help+wanted%22) | Check [its mark](#who-does-what) and read the replies |
| Suggest work | [Propose a task](https://github.com/phase-1ne/mojave-ci/issues/new?template=task.yml) or [discuss it](https://discord.gg/c4G6PZBrdK) | What would change and how to check it |

### Who does what

The team marks each open issue. If there's no mark yet, wait. On a pull
request, `team` means the next step is ours.

| Mark | What it means |
| --- | --- |
| `help wanted` | Open to you. Comment to claim it, then start. |
| `needs team review` | Not open yet, or in review. The team has to agree to the plan or check the work first. |
| `team` | The project team does this. Test results and comments help, but please don't send a pull request. |

- **You can start** on an issue marked `help wanted` without waiting for an
  answer. Read the replies and comment that you're taking it. A function batch
  has [its own claim](research/function-checks/README.md#claim-a-batch).
- **Everything else starts with an issue** or the original nv-rs submission.
  Say what you plan to do and how you'll show that it's right. If there's
  already an issue, use it. If you're bringing over an nv-rs submission, link it
  and wait for the team to agree. Otherwise, wait for `help wanted`.
- **The team keeps** everything under `script-extender/` for now.

For work marked `needs team review`, wait for the team to agree to the plan or
check the work. For game changes, follow
[the comparison rules](#changes-to-the-games-behavior). For a split, follow
[the steps below](#split-a-file-into-modules).

`waiting` can stand beside a mark. We'll come back to it later, and the
thread says why.

For security problems follow [SECURITY.md](SECURITY.md). Keep game files,
private saves and recordings, raw decompiler output, credentials and personal
data out of reports, tests and commits. Check logs for private paths.
For a mod, include its version, dependencies and load order.

Already submitted work to nv-rs? You don't need to submit it again.
We review ports in MCI pull requests and preserve the original authorship.

For a first code change, see how [game folders](crates/game-folders/src/lib.rs)
finds installations or how [mod installation](crates/mod-install/src/lib.rs)
orders files. The [viewer](viewer/src/main.rs) starts the game and the
[platform layer](crates/engine-platform/src/lib.rs) handles the window,
graphics, audio and input. Test [save output](crates/host/src/save_out.rs)
with disposable copies.

Some source comments cite files that are no longer here: documents in
`docs/` (`ADR-0014` is `docs/adr/0014-*.md`) and tools such as
`research/ghidra`, `research/initgen` and `scripts/ledger`. Commit
`8d4ae250e` removed them. In a full clone,
`git ls-tree -r --name-only 8d4ae250e^ docs scripts research` lists what
was there and `git show 8d4ae250e^:docs/ENGINE_CRATE.md` prints one.
Files under `measure/` and `build43-scratch/` were never in the repository.

## Submit a change

1. **Agree on the work.** [The marks](#who-does-what) say what needs a claim.
   Link the issue or original nv-rs submission. For
   [function checks](research/function-checks/README.md), use a batch claim,
   even if you expect only one fix. Work on **one batch at a time**.
   Leave a short claim and one result comment when you finish. Edit that
   comment for corrections. Wait for the claim to close or hand it back
   before you take another batch.
2. **Fork and branch from current `main`.** Bundle related fixes, one
   commit per fix. Keep unrelated work separate. The [architecture](ARCHITECTURE.md)
   explains where code belongs. [Build MCI](#build-mci) if you need to run it.
3. **Prove each fix.** Check that its test fails without the fix and passes
   with it. Run the [relevant checks](#checks). For game code, follow
   [the comparison rules](#changes-to-the-games-behavior). Record what you
   ran, the results and any gaps. Review the whole diff and resolve known
   problems before submitting.
4. **Open a PR against `main`.** Fill in the [template](.github/pull_request_template.md)
   including the [AI disclosure](#ai-assisted-contributions). For a port, keep
   the original author on the commits and link the source. Keep at most
   **three PRs open**. PRs marked `waiting` by maintainers don't count.
   Update the same PR when a reviewer asks for changes.

### Before review

To check a draft description before submitting, save it in a text file.
Use your actual title and path.

```sh
python3 -I scripts/contributions.py check ../pr.md --title "Fix menus-01 barter totals"
```

The `intake` job also checks current GitHub claims and the PR limit. Run
`python3 -I scripts/contributions.py queue 123` with your PR number to repeat
it locally. After a slot opens or you update your claim, edit the PR
description to refresh the check. Each contributor's three oldest eligible PRs
have priority.
PRs opened before [the limit took effect](https://github.com/phase-1ne/mojave-ci/pull/124)
don't use a slot.

A passing check covers the submission format. Maintainers still verify the
evidence and the scope of each change. We can test compatible PRs together,
including a shared comparison with the original where required. Repeated
incomplete or unverified submissions may be closed without review.

## AI-assisted contributions

We welcome AI-assisted and fully AI-generated contributions. For generated
code we accept the frontier model families Fable, Opus, Astra, Sol and Neon,
and other models only after the project team has evaluated them for a
defined task. Disclose the models and versions used, verify your changes and
take responsibility for the submitted work.

Fill in the template's `Generated by:` line with the models that generated
code, for example `Generated by: GPT-6.3 Astra, Claude Opus 5.6`. Use
`Generated by: None` if no code was generated. Below that, describe each
model's role and include any review or other assistance with versions.
Only the generators are subject to the family restriction. If the team has
already evaluated another model for your task, name it and link the decision.
The check fails for models outside the listed families even with that link.
A maintainer must verify the decision and its scope manually.

We apply this rule strictly. We don't review a pull request with AI-generated
code until its description names each model and version. A tool such as Codex,
OpenCode or Claude Code isn't a model. We close pull requests with code from
any other model unless we've evaluated it for that task beforehand.

For splits, use the current generation or the previous one where the family
existed. The oldest versions we accept for splits are Astra 6, Sol 5, Fable 5,
Opus 4 and Neon 4. This applies only to pull requests that
[split a file or move code between files](#split-a-file-into-modules). For
every other contribution, any version of the families above is fine.

## Your entry on the website

[The rangers' page](https://mojaveconservationinitiative.org/rangers) shows what
each contributor did, from public activity on GitHub and by GitHub login. Did we
miss something you did, here, in nv-rs or on Discord? Tell us in an issue or on
Discord, and we'll add it. Tell us too if you don't want to be on the page.
[How the page gets its data](docs/site-data.md) says what we keep.

## Keep game functions reachable by mods

Before moving or rewriting a game function, read [How mods reach the
engine](docs/mod-support.md). It explains the address markers, how to call
a function a mod can replace, and how to check a move against its plan.

### Split a file into modules

A split moves code between files and changes nothing else. The team approves
the plan in the issue before work starts. The issue is marked
`needs team review` until then and `help wanted` after. Plans we have prepared
are in [`research/splits`](research/splits/README.md). Split one file per
pull request and put these lines in the description, with your own values:

```text
Kind: split
Plan: #123
Plan matches crates/engine-typed/src/magic/geometry_decal.rs, 65 rows
Move only: 65 items checked
```

`Plan:` names the approved plan: an issue of this repository, the link of a
comment on it, or the path of a file in your branch. The last two lines are what
[`scripts/check-move`](docs/mod-support.md#check-a-move) prints when it passes
with `--plan` and `--head`. `Generated by:` names the model that made the move,
in a [version we accept for splits](#ai-assisted-contributions).

Declare every split, whatever its size. Intake also flags a diff when Rust files
shrink by at least 100 lines in total and others grow by at least 100. It can't
find every move, so a maintainer checks whether code actually moved.

If you moved the code by hand, if `scripts/check-move` doesn't cover the file,
or if intake flagged a diff that isn't a split, ask a maintainer. They can set
the label `split reviewed`. It waives the output of `scripts/check-move` and
accepts `Generated by: None`. A model you name still has to be in a version we
accept for splits. Always declare a real split and link the approved plan, even
with this label. A maintainer checks the issue and the diff and reruns the move
check where it applies. Omit the declaration only if this isn't a split.

Until the engine tests run in CI, a split inside an engine crate is merged only
after the team has built and tested it.

## Changes to the game's behavior

The original game is the reference. A change to game code has to show
that the game still behaves the same, as far as the original lets us
show it. Game code is every file the game program is built from.

MCI 1.0 is the base version. It behaves like the original, bugs
included, so that mods find the game they were made for. We repair
what MCI gets wrong: where it differs from the original, crashes and
damaged saves included. That includes a fault the original's code has
but practically never shows, when MCI's threads, timing or memory bring
it out. A fix for a problem the original has too, a convenience or an
addition to the game doesn't go into MCI 1.0, even as an option that is
off by default. Many mods fix those problems, and a fix of ours could
get in their way. We keep pull requests that fix the original's crashes
open. A later version can take them only if we can test that they
don't collide with mods. Work on memory, 64 bits and speed is welcome
when the game computes the same with the same timing. So is a tool that
only shows or records what the game does, such as a frame rate display
or a log, when it is off by default and changes nothing while it's off.
If your change touches the game, say in the pull request what the
original does and how you know.

### Before repairing game code

- **Check the original instructions first.** For each repair, give the
  instruction address range in the PC version of `FalloutNV.exe` 1.4.0.525,
  how you checked it and what you saw. Describe the difference in your own
  words. Keep game files and disassembly private. A disagreement between
  the hand-written code and the translation can't tell us which is wrong.
  Both can share a mistake. Reviewers must check the cited instructions
  themselves and record their finding before approving the repair.
- **Leave deliberate differences in place.** Look for a comment explaining
  why the code differs. Examples include a guard against a race that MCI's
  timing exposes and a measured speed-up that computes the same result.
  Report the address and reason on the issue or PR. If in doubt, ask there
  before changing it.
- **Keep calls that plugins can replace.** xNVSE plugins hook functions by
  address. Preserve each function's original address, registration and
  family. If the callee lives in a higher crate or its address appears in
  [overridable.tsv](crates/engine-core/data/overridable.tsv), call it by
  address with `e.call`. For other calls between typed functions, use
  `typed_call!` with the callee's family and address. Never put the
  callee's work in the caller or add an `ignore_calls` exception to
  the differential test.

Reviewers check the reason for any deliberate difference and trace the
changed calls. The [repository tests](crates/nvinspect/tests/repo_hygiene.rs)
check registration, differential test coverage and calls to listed addresses.
For [batch reports](research/function-checks/README.md#work-through-the-list),
`intake` checks the format of the evidence for each fix. It can't verify
what the instructions do.

### Comparing the results

How much you have to show depends on the original itself:

- **Exactly equal** where the original always gives the same result:
  functions that only compute a result, the parts of a save that two
  saves of the original agree on, the state after a run with the same
  keys and random numbers.
- **Within the original's own spread** where two runs of the original
  differ, as in a long fight, in pictures and in timing. MCI has to be
  as close to the original as those two runs are to each other, so
  measure both.
- **Named as unchecked** where nothing can test it yet. Say so in the
  pull request and don't call it equal. A maintainer decides whether
  the change can land that way, and the README then
  [names it](README.md#whats-compared-with-the-original).

MCI doesn't meet all of this yet, and the README
[says where](README.md#whats-compared-with-the-original). Where it
misses the standard today, your change must not take it further from
the original. Run the same comparison before and after your change and
show both results. If a picture changes, say why.

CI has no copy of the game, so it can't run the original. A person runs
the comparisons and commits a record of the run, and `scripts/check`
checks that the record names the code it's given. Maintainers rerun the
comparisons before merging a pull request from outside.

- **Rerun the comparisons when you change the engine.** The engine is
  the `engine` crate with everything it's built from, and the
  comparison's own tools and lists.
  [`research/original-check/run.py`](research/original-check/run.py)
  runs the 5,637 functions that only compute a result from their inputs
  in the original program and in MCI, and compares the results bit for
  bit. It needs your own copy of the game. On Linux it runs the original
  under Proton. It fails when an input comes out differently from the
  lists beside it, apart from up to 10 where the original itself varies.
  When it passes, it writes the
  [record](research/original-check/record.tsv). Merge the current `main`
  into your branch first. `scripts/check` fails when the engine changes
  and the record doesn't name the engine's new files. The script says
  what belongs to the engine: a new crate does until the script lists
  it among the crates around the engine. A change to the script itself
  needs a record that names the current files. Rust files count by their
  code: a change of only comments, of line breaks between words or of test
  code under `#[cfg(test)]`, such as a test module, usually needs no new
  comparison. `scripts/check` says when one is needed.
- **Cover what they don't reach.** Those functions are about one in
  eight. The comparisons run none of the crates around the engine, such
  as the viewer and the host. Most game logic depends on the game's
  state, and nothing checks it automatically yet. Record the same route
  before and after your change with
  [`nv-trace`](research/nv-trace/README.md) and compare the two call for
  call, or compare with a recording of the original. Set `NV_TYPED=all`
  for both MCI recordings. Otherwise tracing turns off the hand-written
  families. Check that the route reaches your function. Say in the pull
  request what you ran and what it showed.
- **Nothing reaches your change? Add that first.** Put the function on
  nv-pure's list, which `run.py --accept` then takes into its lists, or
  record a route that runs it, and show the result before your change.
  A change to game logic waits for that wherever something can test
  it. Where nothing can yet, it's unchecked: say why in the pull
  request.
- **Don't add to the lists.** They hold the inputs where MCI still
  differs from the original or can't be compared. When your change fixes
  one, run `run.py --accept`, check that the diff of the lists shows
  only your fix, commit it and bring the README's numbers along. A new
  line needs an issue and a maintainer's decision.

If you can't run the original, say so in the pull request, and a
maintainer runs the comparisons. We don't merge a change to the engine
without them.

## Build MCI

From the repository root, build the game program with Rust and Cargo.

```sh
cargo build --locked --profile play -p nv-viewer
```

With the default Cargo output directory, run
`target/play/nv-viewer --help` for options. On Windows the program is
`target\play\nv-viewer.exe`. Pass the path to your own Fallout: New Vegas
installation or its `Data` folder, followed by `--check`, to check the
installation without starting a game.

### Run a source build on Linux or macOS

The [launcher script](distribution/unix/play.sh) keeps MCI's saves and
settings in a `mojave-ci` folder of its own. It takes nothing over from
an nv-rs playtest and leaves the playtest's folder as it is. On x86-64
Linux or an Apple silicon Mac, point it at the program you just built and
the folder that contains the game’s `Data` directory.

```sh
MOJAVE_CI_PROGRAM="$PWD/target/play/nv-viewer" MOJAVE_CI_GAME="/path/to/Fallout New Vegas" sh distribution/unix/play.sh --check
```

If the check passes, repeat the command without `--check` to play.
The script sets up graphics, sound and the folder used to save and load
games. Running `nv-viewer` directly skips that setup. Setting `NV_SAVE_OUT`
alone writes saves to disk but doesn’t change where the game looks for them.

## Checks

The [test suite](test-suite/README.md) has its own workspace. Run its
formatting check and tests from the repository root with the other checks.

```sh
scripts/check
scripts/check-format   # cargo fmt --all -- --check, on every core
cargo clippy --locked -p game-folders -p mod-archive -p mod-install --all-targets -- -D warnings
cargo test --locked -p game-folders -p mod-archive -p mod-install
cargo test --locked -p nvinspect
cargo fmt --manifest-path test-suite/Cargo.toml -- --check
cargo test --locked --manifest-path test-suite/Cargo.toml
sh scripts/test-package-licences.sh
sh scripts/test-check.sh
sh scripts/test-check-format.sh
python3 -I scripts/test-site-data.py
python3 -I scripts/test-contributions.py
```

CI does not test the engine crates yet, and builds them only in the two
package workflows, which are started by hand. For engine changes,
describe what you built and tested in the pull request, and see
[Changes to the game's behavior](#changes-to-the-games-behavior).

Plugins look up our Windows and Direct3D functions by name or address
while the game runs. If you change `crates/engine-platform`,
`crates/engine-core/src/units/platform*` or `script-extender`, also run
the tests that say when one of them is gone:

```sh
cargo test --locked --manifest-path script-extender/Cargo.toml
```

They need x86-64 Linux and MinGW's 32-bit C compiler
(`i686-w64-mingw32-gcc`), and they build the whole engine. None of the
commands above runs them, and neither do the checks on GitHub. They
don't notice two functions that were exchanged: if you move one, also
test what it does.
