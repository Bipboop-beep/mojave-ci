# Check functions against the original

For [#40](https://github.com/phase-1ne/mojave-ci/issues/40), compare one batch
of hand-written functions with your own PC copy of `FalloutNV.exe` 1.4.0.525.
You need a disassembler such as Ghidra and experience reading x86. If you prefer
to play, [share a repeatable example](https://github.com/phase-1ne/mojave-ci/issues/new?template=reproduction.yml)
instead.

## Claim a batch

1. Pick a topic [below](#batches). Click its ID to check **open and closed**
   issues. Skip completed batches. For an active claim, coordinate on its issue.
2. If free, click **Claim** and submit the prefilled issue. Keep its title,
   for example `Check: menus-01`. The short opening message is your claim.
   The first claim wins. Keep **one active batch** until the issue closes
   or you hand it back.
3. Keep working notes in your local report. Post **one result comment**
   when you finish and edit it if anything changes. Each new comment sends
   another notification to everyone following the issue.
4. After 30 days without a comment from the claimant, you can take over by
   commenting exactly `Claiming this` on the existing issue. Use that issue
   number in your PR. Editing a comment does not reset the 30 days. If you
   stop early, leave your partial report as your result and tell us you
   are handing the batch back.

Work from current `main`. Maintainers may change these functions while you work.

## Work through the list

From the repository root, start a report **once** and keep it outside the repo.

```sh
python3 -I scripts/contributions.py report menus-01 > ../menus-01.md
```

[functions.tsv](functions.tsv) gives each address and file under
`crates/engine-typed/src`. Compare each function from entry to return. Check
the reads and their order, calls and arguments, writes and return value.
Before each repair, check the original instructions. A difference between
the translation and the hand-written function doesn't tell you which is
wrong, and both can share a mistake. Keep game files and disassembly private.

Leave deliberate differences in place, including documented thread guards
and measured speed-ups that keep the same results. Report them on the claim
issue for review. Keep the address, registration and family of each function
so xNVSE plugins can replace it. If the callee lives in a higher crate or
its address appears in [overridable.tsv](../../crates/engine-core/data/overridable.tsv),
call it by address with `e.call`. For other calls between typed functions,
use `typed_call!` with the callee's family and address. Don't inline a
callee's work or add `ignore_calls` exceptions.

Change the first word of each report row as you go.

- `match` means the behavior agrees, including quirks in the original.
- `fixed` means you corrected an MCI difference. Make one commit per fix with
  a test that fails without it. Include rounding and NaN fixes in this PR.
  After the file path on each `fixed` row, append the first and last
  instruction addresses checked (eight hex digits each, joined by a hyphen),
  how you checked them and what they showed. Use your own values in this format.

  ```text
  fixed ADDRESS PATH START-END METHOD AND FINDING
  ```
- `unchecked` means work remains. Explain what you couldn't verify or fix,
  with the address and any difference you observed. Use this for deliberate
  differences awaiting review too. Never count them as matches.

Reviewers must check each cited range in the original and record what they
found before approving. The submission check only reads the report.

## Send one result

With fixes, open **one PR for the entire batch**. Put the ID in the title,
write `Closes #123` on its own line with your claim number and paste the
report, including its `Batch:` line, into the description. Leave #40 open.
Follow the [comparison rules](../../CONTRIBUTING.md#changes-to-the-games-behavior)
and say what you couldn't run. Update that PR with any corrections.

Link the PR in your result comment. With no fixes, put the report in
that comment instead. A maintainer checks the
report and closes the issue when complete. Leave the catalog out of your PR.

Include any `unchecked` addresses and reasons in the same comment. Before merging
or closing the claim, a maintainer links a follow-up issue there for these
addresses. To pick up remaining work, use that follow-up issue instead of
claiming the whole batch again.

## Batches

The issue history tracks progress. Maintainers update topics and membership in
`functions.tsv` and run `python3 -I scripts/contributions.py index` to refresh
the table. Preserve published IDs and assignments.

<!-- Generated from functions.tsv by python3 -I scripts/contributions.py index -->

| Batch | Topic | Functions | Claim |
| --- | --- | ---: | --- |
| [menus-01](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-01%22) | Trade, repairs and inventory | 154 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-01) |
| [menus-02](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-02%22) | Conversations, V.A.T.S. and interaction menus | 136 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-02) |
| [menus-03](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-03%22) | Casino games, stats, skills and traits | 220 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-03) |
| [menus-04](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-04%22) | Map | 161 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-04) |
| [menus-05](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-05%22) | HUD, messages, startup and character menus | 199 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-05) |
| [menus-06](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-06%22) | Lists, selection and navigation | 243 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-06) |
| [menus-07](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22menus-07%22) | Menu and interface managers | 192 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+menus-07) |
| [combat-01](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22combat-01%22) | Projectiles and explosions | 164 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+combat-01) |
| [combat-02](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22combat-02%22) | Hits, ammunition, detection and factions | 194 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+combat-02) |
| [combat-03](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22combat-03%22) | Decisions, actions and procedures | 201 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+combat-03) |
| [combat-04](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22combat-04%22) | Combat behavior | 127 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+combat-04) |
| [combat-05](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22combat-05%22) | Groups, strategy and coordination | 239 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+combat-05) |
| [quests-01](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-01%22) | Quests, objectives and dialogue | 211 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-01) |
| [quests-02](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-02%22) | Conditions | 243 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-02) |
| [quests-03](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-03%22) | Condition commands | 163 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-03) |
| [quests-04](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-04%22) | Script execution and compilation | 120 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-04) |
| [quests-05](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-05%22) | Gameplay, reference and query commands | 181 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-05) |
| [quests-06](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-06%22) | Other script commands | 255 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-06) |
| [quests-07](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue+in%3Atitle+%22quests-07%22) | Perks | 109 | [Claim](https://github.com/phase-1ne/mojave-ci/issues/new?template=function-check.md&title=Check%3A+quests-07) |
