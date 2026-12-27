# How mods reach the engine

A plugin can replace a game function at its original address. In the
experimental script extender mode, the engine registers the replacement
there. The whole family that owns that address then goes through the
dispatcher for the rest of the run. A direct Rust call can skip the
replacement even when the game plays fine without mods.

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
   a local alias has the same problem. Passing a callback as a value is fine.
3. **Keep the call.** Reading a field yourself can skip the getter a mod
   replaced. Keep the call visible in the differential test. Check shared
   fixtures too. `ignore_calls` grants permission to omit a call and
   `compare_calls` takes it back.
4. **Keep lookups stable.** Preserve family membership, table order, DLL
   names, export names, ordinals and paths used outside the crate. Keep
   the overridable table and its readers intact.

## Run the checks

From the repository root with Python 3 and the project's Rust toolchain,
run the checks GitHub runs on a pull request.

```sh
scripts/check origin/main
cargo test --locked -p nvinspect
```

- **Lost marker** or **missing from collected entries** means to restore the
  marker, table entry or collector named by the check. For a deliberate
  removal the project lead adds a row to
  [removals.tsv](../research/mod-support/removals.tsv) with the marker kind
  (`Typed from` or `Platform: replaces`), eight hex digits and a reason,
  separated by tabs. Review that decision with the code. The check cannot
  tell who approved it.
- **Plain call** means to route the call through the dispatcher. Remove
  one corresponding line from [debts.tsv](../research/mod-support/debts.tsv)
  for each old call repaired. The list can only shrink.
- **Ignored more often** means to undo a new permission or reinstate the
  comparison. [in-place.tsv](../research/mod-support/in-place.tsv) counts
  grants per caller and callee across test cases, including duplicates.
  These counts say nothing about how many times the game runs a call.
  Run `python3 research/mod-support/permissions.py --shrink` after removing
  grants. An increase needs review and a new explanation in the row's
  last column. A baseline row records an inherited allowance.
- **Restore an import** means to check the DLL name and the exact name or
  ordinal in the core or platform layer. A new helper the reader cannot
  follow needs a small test in
  [examples.py](../crates/nvinspect/tests/mod_support/examples.py).

## Check a move

Keep a split separate from behavior changes. Generate a plan outside the
repository, using the commit immediately before the move.

```sh
file=crates/engine-typed/src/magic/geometry_decal.rs
scripts/check-move origin/main "$file" > ../split.tsv
```

Keep the hash and first five columns. In the last column leave `stays`
or write the destination module name. In `../split.md` use a heading
such as `### geometry_decal` for each module, including the original.
Under it give one line like `- 00683900 fn_00683900` per marked function.
Review the two files together. Validate the plan first, then the commits.

```sh
scripts/check-move origin/main "$file" --plan ../split.tsv
scripts/check-move origin/main "$file" --plan ../split.tsv --head HEAD
```

A stale inventory needs regeneration and review. For a destination
mismatch, reconcile the plan with the module that owns the function.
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
families off by default. To compare replacement logs for a fixed input,
put one caller and callee in hex per line, once per hit, and run
`python3 research/mod-support/permissions.py --hits before.txt after.txt`.
A changed count needs investigation even if the addresses match.

For a [route recording](../research/nv-trace/README.md), set
`NV_TYPED=all` on both runs. Tracing otherwise disables the hand-written
families. Check that your family is enabled and the address is on the
recorded route. These checks cannot establish that a plugin works in play.
