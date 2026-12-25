# Mojave Conservation Initiative

Continue the nv-rs conversion under the principles in README.md.
Work independently: decide, resolve blockers, take the next task.

## Rules

| Rule | Enforced by |
| --- | --- |
| MCI 1.0 behaves like the original, bugs included. Repair what MCI gets wrong. A fix for a problem the original has too, or an addition to the game, stays out. | `the_fixes_table_only_shrinks`, `the_options_keep_their_defaults` and `the_sections_file_follows_the_table` in `crates/nvinspect/tests/repo_hygiene.rs` for switches and defaults, the comparison in `CONTRIBUTING.md` for compared code, review for the rest |
| Call a build ready only after someone played what ships: outdoors, with sound, with frame times measured. | Nothing yet |
| The README's comparison numbers come from `research/original-check/`. | `the_readme_gives_the_records_numbers`, same file, and review |

When the owner corrects you, fix the mistake at the highest level that works (design, type, check, test) and add its rule here.
