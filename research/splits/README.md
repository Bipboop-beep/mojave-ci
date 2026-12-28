# Plans for splitting files

Each plan has two files. The table lists every item of the source file with its
destination. The text lists the marked functions by module.

| File in `crates/engine-typed/src` | Plan |
| --- | --- |
| `magic/geometry_decal.rs` | [table](geometry_decal.tsv), [text](geometry_decal.md) |
| `ai/detailed_paths.rs` | [table](detailed_paths.tsv), [text](detailed_paths.md) |
| `ai/active_process.rs` | [table](active_process.tsv), [text](active_process.md) |

Check the issue to see whether the team has approved the plan. The team approves
it in the issue for that split and then marks the issue `help wanted`. The plan
check doesn’t build or test the split.

Check that a plan still fits the file:

```sh
scripts/check-move origin/main crates/engine-typed/src/magic/geometry_decal.rs --plan research/splits/geometry_decal.tsv
```

If the file has changed, ask in the issue for a new plan.
[Check a move](../../docs/mod-support.md#check-a-move) explains the format, and
[Split a file into modules](../../CONTRIBUTING.md#split-a-file-into-modules) the rules.
