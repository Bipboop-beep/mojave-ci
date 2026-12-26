# Mojave Conservation Initiative

Continue the nv-rs conversion under the principles in README.md.
Work independently: decide, resolve blockers, take the next task.

## Rules

| Rule | Enforced by |
| --- | --- |
| Preserve original behavior, bugs included. Repair MCI differences only. | `the_fixes_table_only_shrinks`, `the_options_keep_their_defaults`, `the_sections_file_follows_the_table`, original comparisons and review |
| Call builds ready only after outdoor play with sound and measured frame times. | Manual playtest |
| Derive README comparison numbers from `research/original-check/`. | `the_readme_gives_the_records_numbers` and review |
| Check issue links, generator families and versions before review. | `submission_errors` in `scripts/contributions.py`, manual disclosure checks |
| One PR per batch. Three claims and three eligible PRs each. | `queue_errors` in `intake` and maintainer review |

When the owner corrects you, fix the mistake at the highest level that works (design, type, check, test) and add its rule here.
