# Contributing

Read the [project principles](README.md#eleven-principles) and the
[target architecture](ARCHITECTURE.md). You can contribute entirely through
GitHub. A Linear account is optional.

## Start with the problem

Use [GitHub Issues](https://github.com/phase-1ne/nvci/issues) for reports and proposals. Include a short
reproduction, expected and actual behavior, the build, platform and relevant
mods. Remove personal data. Keep game files, private saves and credentials
out of reports, tests and commits.

Maintainers track accepted work, priority, blockers and milestones in Linear.
Link the GitHub discussion there. Keep review evidence on the pull request
and publish installation and version notes in GitHub Releases. The website
points to those sources. Avoid parallel roadmaps and session logs.

## Build and checks

Git is enough for the current documentation tree. There is no Rust workspace
to build yet. Check the changes you intend to submit.

```sh
git diff --check
git diff --cached --check
git diff-tree --root --check -r HEAD
```

Open changed links and check headings and tables. When the Rust workspace
lands, add the tested toolchain and exact build commands here in the same
change. Use locked dependencies and run the same checks locally and in CI.

## Engineering rules

- Keep changes small enough to review. Respect module boundaries. Explain
  surprising constraints beside the code and capture behavior in tests.
- Prefer safe Rust. Justify each unsafe operation with its safety conditions.
  Remove obsolete code, unexplained fallbacks and redundant dependencies.
- Check origin, permission, license, attribution and alternatives before
  importing material. Preserve contributor history and notices. Leave
  uncertain material out. Use generated fixtures for tests.
- Compare against a known build. Use copies of saves and companion files in
  isolated profiles. Record results for the same route, inputs and load order.
  Protect originals throughout.

## Definition of done

For each pull request, link the issue or describe the objective and acceptance
criteria. Keep the evidence in the PR. Before merging, verify that

- the implementation meets the criteria and has no hidden placeholders,
- relevant tests, regression checks and comparisons pass,
- gameplay, save and mod impact is understood, with measurements for
  performance-sensitive changes,
- provenance is clear and existing documentation remains accurate,
- an independent reviewer has checked the final revision and all required
  checks pass on the commit to be merged.

Update documentation only when a documented rule, interface, behavior or
architecture changes. Replace obsolete text. New documents require explicit
approval and a lasting need that an existing section cannot meet.

The owner, [5omeOtherGuy](https://github.com/5omeOtherGuy), appoints the
NVCI lead and decides changes to project principles and publication.
The NVCI lead handles technical decisions, including architecture and
vanilla exceptions, within those principles. Maintainers can find the
current assignment in the NVCI project in Linear. Contributors can reach
the lead through a GitHub issue or PR. Merge or publish only with authority.
After integration, link the merged PR or verified commit from the Linear
issue and close it once its criteria are met.
