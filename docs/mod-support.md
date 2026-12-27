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
- **`ignored N times, allowed M`** means that the differential test now
  leaves out more calls than before. Take back the exception or restore
  the call. See the recording instructions below.
- **`restore ... in imports or layer_imports`** means to restore the
  DLL name and exact name or ordinal. If a reader doesn't understand a
  new pattern, add an example to [examples.py](../crates/nvinspect/tests/mod_support/examples.py).

## Check a move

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
Review the two files together. Validate the plan first, then the commits.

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

Only the engine test checks startup and the compiled tables, including
families off by default.

The joint check also runs the differential tests. For each input and
control word, the harness counts calls left out by `ignore_calls` or
`compares_calls_to_stand_ins` that the translation made more often than
the hand-written code. It sums those differences per test program, caller
and callee. A plain Rust call on the translation side leaves no event to
count. The [list](../research/mod-support/in-place.tsv) currently covers
only the programs named on its first line.

To record those programs, use a fresh folder and run each program once
without a filter. Recording leaves the usual comparisons on and replaces
only the count check. Run again without the variable to check the list.

```sh
out=$(mktemp -d)
MCI_RECORD_IN_PLACE="$out" cargo test --locked -p engine --test typed_env --test typed_interface --test typed_explored
python3 research/mod-support/permissions.py "$out" --partial
```

Review the changes. Give each new or increased count a fresh reason of at
least three words. After full coverage, record every differential program
and omit `--partial`. A partial run must never replace a complete list.

For a [route recording](../research/nv-trace/README.md), set
`NV_TYPED=all` on both runs. Tracing otherwise disables the hand-written
families. Check that your family is enabled and the address is on the
recorded route. These checks cannot establish that a plugin works in play.
