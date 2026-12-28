# How mods reach the engine

Mods replace game functions by address. If your code calls such a function
directly, the mod's version doesn't run. The game can keep working until a
player tries the mod.

In experimental script extender mode, the engine registers a plugin's
replacement at the original address. The family that owns that address
then goes through the dispatcher for the rest of the run.

## What to keep

1. **Register the function.** Keep its `// Typed from` or
   `// Platform: replaces` address with the definition. Keep the matching
   entry, collect the module's table in the family and provide the family.
   A missing entry can leave a translation at that address. A differential
   test can still pass because it installs its own subject.
2. **Call by address.** Use `typed_call!` with the callee's family and
   address. For an address in
   [overridable.tsv](../crates/engine-core/data/overridable.tsv), use
   `e.call`. This applies in helpers and within a file too. Calling through
   a local alias has the same problem. The same goes for a
   function you pass on or store in a table. Whoever calls it later skips
   the replacement. Pass a closure that uses `typed_call!`.
3. **Keep the call.** Reading a field yourself can skip the getter a mod
   replaced. Keep the call visible in the differential test. Check shared
   fixtures too. `ignore_calls`, `compares_calls_to_stand_ins` and
   `translation_calls_plainly` each hide calls from the comparison.
   `compare_calls` brings back calls hidden by `ignore_calls`.
4. **Keep names and ordinals.** Preserve family membership, table order, DLL
   names, export names, ordinals and paths used outside the crate. Keep
   the overridable table and its readers intact.

Test-only code can call a subject directly. The two memory file routes in
`crates/host/src/game_file.rs` would call themselves if they dispatched
again. The second table in `pathing/navmeshrender` repeats its parent's
entries, so the parent alone collects them.

## Run the checks

Commit first, since the rules check compares commits. Run these two
commands from the repository root. GitHub runs them too. You need Python
3.9 or newer and the Rust toolchain from this repository.

```sh
scripts/check origin/main
cargo test --locked -p nvinspect
```

- **`Restore // Typed from ...`** or **`missing from collected entries`**
  means a function lost its marker, its entry or the line collecting its
  table. Put it back. If it has to go, explain why in the pull request.
  A maintainer adds a tab-separated row to
  [removals.tsv](../research/mod-support/removals.tsv) with the kind,
  address or import key shown in the message, and a reason of at least
  three words. The check cannot tell who approved it.
- **`calls ... plainly`** means to look at the caller in the original
  first. If it calls that address, use `typed_call!`, or `e.call` for an
  overridable address. If it doesn't, a replacement mustn't run there
  either. Move the shared work into an unmarked helper and use it in both
  places. Remove the repaired line from [debts.tsv](../research/mod-support/debts.tsv)
  or [shared-work.tsv](../research/mod-support/shared-work.tsv). Update
  paths and callers when moving code. Counts per callee can only shrink.
  Skip the 48 `fdiv_registers` rows marked `SKIP:`. The original jumps
  through a table with live x87 operands. An ordinary call would change
  how those operands reach the destination.
- **`ignored N times, allowed M`** means that the differential test now
  leaves out more calls than before. Take back the exception or restore
  the call. See the recording instructions below.
- **`restore ... in imports or layer_imports`** means to restore the
  DLL name and exact name or ordinal. If a reader doesn't understand a
  new pattern, add an example to [examples.py](../crates/nvinspect/tests/mod_support/examples.py).

## Check a move

The checker covers splits under `crates/engine-typed/src` only. Keep
each item's visibility unchanged, including items left in the original
file. If an item needs wider visibility, make that change in a commit
of its own before generating the plan.

Keep a split separate from behavior changes. Generate a plan outside the
repository. On a fresh branch use the merge base below. If other changes
precede the move, set `base` to the commit immediately before it.

```sh
base=$(git merge-base origin/main HEAD)
file=crates/engine-typed/src/magic/geometry_decal.rs
scripts/check-move "$base" "$file" > ../split.tsv
```

Keep the hash and first five columns. In the last column leave `stays`
or write the destination module name. In `../split.md` use a heading
such as `### geometry_decal` for each module, including the original.
Under it give one line like `- 00683900 fn_00683900` per marked function.
To move inline tests from `resort.rs` to `resort/tests.rs`, give the
`tests` row the destination `resort::tests`. Keep `#[cfg(test)] mod tests;`
in the parent and move the body, including `use super::*;`, to the new
file. Review the two plan files together. Validate the plan first, then
the commits.

```sh
scripts/check-move "$base" "$file" --plan ../split.tsv
scripts/check-move "$base" "$file" --plan ../split.tsv --head HEAD
```

A stale inventory needs regeneration and review. If the plan and the
code name different modules, find out which is right and change the other.
For a missing or changed item, move it once, together with its marker,
and undo unrelated edits. The checker handles one split within a typed
family and path updates in typed sources and engine tests. It compares
the ordered family entries. Changes outside those files need separate
review. These readers recognize the repository's Rust conventions.
Review imports, aliases, macros and conditional compilation yourself.

## Before landing

Run the joint check with the engine linked, without tracing or diagnostic
switches, and run the differential tests for the affected families.

```sh
cargo test --locked -p engine --test mod_support
cargo test --locked -p engine --test typed_interface
```

If you change `crates/engine-core`, also run its own tests. They pin the
registrations, imports, memory and threads that mods rely on. GitHub
doesn't run them.

```sh
cargo test --locked -p engine-core --features test-support
```

Only the engine test checks startup and the compiled tables, including
families off by default.

The joint check also runs the differential tests. After a successful
comparison the harness matches each translation call to the hand-written
side under the same caller, by address and argument words. For calls
hidden by `ignore_calls` or `compares_calls_to_stand_ins`, the
[list](../research/mod-support/in-place.tsv) gives the largest number
missing from **one invocation of the caller** in that test program.
If a whole call is missing, its children have no matching caller and
only the missing call counts. A plain Rust call on the translation side
leaves no event to count. If a translation reaches the callee through such
a call, the list names the outer function: `00706e10` calls `00706e20`,
which calls `004dc200`, and the row says `00706e10`, `004dc200`. Look the
call up in the original before you restore it. The harness skips generated variations. While
the list is partial, its first line names the programs covered.

Record only the program that failed. Use a fresh folder, run every test
in that program and merge only after success. For example, from the root:

```sh
out=$(mktemp -d)
MCI_RECORD_IN_PLACE="$out" cargo test --locked -p engine --test typed_env &&
  python3 research/mod-support/permissions.py "$out"
```

For another integration test replace `typed_env` with its name. For
`typed_seam` use `-p engine-core --features test-support --test typed_seam`.
For unit tests use `-p engine-fallout-forms --lib` or
`-p engine-fallout-magic --lib`. Allow about 40 minutes for
`typed_explored` alone on the build machine.

The merger keeps the other programs and prints the counts that fell or
disappeared. Explain each new or increased count in at least three words.
Run the test again without the recording variable. A full recording uses
[record.py](../research/mod-support/record.py) with a new folder and the
logs from the successful `cargo test --locked --no-run` builds of
`-p engine --tests` and the three other targets above. It removes the
partial header only after all programs pass and goes on after a
failure. Run the same command again to record only the programs that
failed or were rebuilt. `--jobs 3` runs three at a time.

For a [route recording](../research/nv-trace/README.md), set
`NV_TYPED=all` on both runs. Tracing otherwise disables the hand-written
families. Check that your family is enabled and the address is on the
recorded route. These checks cannot establish that a plugin works in play.
