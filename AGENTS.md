# Mojave Conservation Initiative

Continue the nv-rs conversion under the principles in README.md.
Work independently: decide, resolve blockers, take the next task.

## Rules

| Rule | Enforced by |
| --- | --- |
| MCI 1.0 behaves like the original, bugs included. Repair what MCI gets wrong. A fix for a problem the original has too, or an addition to the game, stays out. | `the_fixes_table_only_shrinks`, `the_options_keep_their_defaults` and `the_sections_file_follows_the_table` in `crates/nvinspect/tests/repo_hygiene.rs` for switches and defaults, the comparison in `CONTRIBUTING.md` for compared code, review for the rest |
| Call a build ready only after someone played what ships: outdoors, with sound, with frame times measured. | Nothing yet |
| The README's comparison numbers come from `research/original-check/`. | `the_readme_gives_the_records_numbers`, same file, and review |
| The project team keeps the roadmap current. Each piece of work is recorded there before it starts, is marked in progress the day of its first commit, and is marked done only when it is on `main` with green checks and its ticket names the commit and the evidence. Outside contributors don't need the tracker: `CONTRIBUTING.md` says what to link. | The lead makes sure the tickets are updated the same day, before a landing is finished. The hourly update of the README's roadmap table stops on a missing or unknown milestone. No automatic check ties commits to tickets |
| Whoever finds a hang, a crash, a failed start or a test that cannot run investigates it at once until the cause is named with evidence. If time or access runs out, report what was ruled out, the next step and who is taking it now. A ticket alone is not enough. Repair broken tools and setups instead of working around them or skipping the test. | Nothing yet |

When the owner corrects you, fix the mistake at the highest level that works (design, type, check, test) and add its rule here.
