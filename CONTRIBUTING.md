# Contributing

Read the [project principles](README.md#project-principles) and the
[target architecture](ARCHITECTURE.md). You can contribute entirely through
GitHub. Linear is internal to maintainers. `HANDOVER.md` and
`NATIVE-BATCHES.md` come from the fork. Where they differ from this file, this
file applies.

## Start with the problem

Use [GitHub Issues](https://github.com/phase-1ne/mojave-ci/issues) for reports and proposals. Include a short
reproduction, expected and actual behavior, the build, platform and relevant
mods. Remove personal data. Keep game files, private saves and credentials
out of reports, tests and commits.

Maintainers track accepted work, priority, blockers and milestones in Linear.
Link the GitHub discussion there. Publish installation and version notes in
GitHub Releases. Avoid parallel roadmaps and session logs.

## AI-assisted contributions

**We explicitly welcome AI-assisted and fully AI-generated contributions.**
MCI is built around the use of AI agents throughout the entire development
process, including implementation, testing and code review.

For AI-generated code, we currently accept the following frontier model
families: Fable, Opus, Astra, Sol and Neon.

Additional models, including lower-cost alternatives, may be approved for
clearly defined tasks following evaluation by the project team. Approval
applies only to the evaluated model and its specified scope.

Contributors must disclose the models and versions used, verify their changes
and take responsibility for the submitted work.

## Respect maintainers' time

**Respect the time of maintainers and reviewers.**

Review your own work thoroughly before submitting it. We strongly encourage
independent cross-model reviews to identify mistakes, challenge assumptions
and uncover overlooked edge cases.

Submit a contribution when you genuinely believe it is ready to merge. Resolve
known issues, run the relevant checks and provide evidence that your changes
work.

Maintainers should be able to focus on correctness, architectural fit and
integration. Contributors are responsible for debugging, completing and
refining their own work before submission.

If you are uncertain about an approach, discuss it in an issue before
investing significant implementation effort.

Repeatedly submitting incomplete or insufficiently verified work may result in
contributions being closed without further review.

## Build and checks

You need Git, Python 3 and [rustup](https://rustup.rs). The tested toolchain is
pinned in [rust-toolchain.toml](rust-toolchain.toml). Check the changes you
intend to submit.

```sh
scripts/check
cargo fmt --all -- --check
cargo clippy --locked -p game-folders -p mod-archive -p mod-install --all-targets -- -D warnings
cargo test --locked -p game-folders -p mod-archive -p mod-install
cargo test --locked -p nvinspect
sh scripts/test-package-licences.sh
```

Compile for Windows and macOS as well. This needs no linker for those systems.

```sh
rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin
cargo check --locked -p game-folders -p mod-archive -p mod-install --all-targets --target x86_64-pc-windows-msvc
cargo check --locked -p game-folders -p mod-archive -p mod-install --all-targets --target aarch64-apple-darwin
```

`scripts/check` finds whitespace errors in uncommitted changes and in commits
that are not on `origin/main` yet, and broken relative links and heading
anchors in tracked Markdown files. Of a merge it checks only the files that
differ from every parent. When a merge joins an unrelated history, it skips the
commits brought in. CI runs the same script on pushes to `main` and on pull
requests. Open changed external links and check headings and tables yourself.

`nvinspect` holds the repository's own rules: no game files, package scripts
that copy every listed notice, well-formed markers. CI runs it on every push
to `main` and every pull request, together with the licence check for the
Linux programs' crates ([check.yml](.github/workflows/check.yml) shows how).

CI runs the other cargo commands on Linux when a push to `main` or a pull request
changes a path listed in [rust.yml](.github/workflows/rust.yml). Maintainers
start the tests on Windows and macOS by hand. Use locked dependencies and run the same
checks locally and in CI.

CI builds and tests these three crates. The engine crates taken over from nv-rs
are not built or tested by this repository's CI yet, because that needs more
memory and time than its runners have. Until that exists, say in the commit
message what you built and tested and where.

## Engineering rules

- Respect module boundaries. Explain surprising constraints beside the code
  and capture behavior in tests.
- Prefer safe Rust. Justify each unsafe operation with its safety conditions.
  Remove obsolete code, unexplained fallbacks and redundant dependencies.
- Carry the nv-rs conversion forward. Before importing material from outside
  it, check origin, permission, license, attribution and alternatives, and
  leave uncertain material out. Preserve contributor history and notices in
  every import. Use generated fixtures for tests.
- Compare against a known build. Use copies of saves and companion files in
  isolated profiles. Record results for the same route, inputs and load order.
  Protect originals throughout.

## Integrating changes

Keep changes small, tested and revertible. The project's agents commit them
directly to `main` and keep no long-lived branches. For anyone, a pull request
is a very rare, justified exception for a critical change. For routine changes
the project prescribes no independent review; reviewing your own work still
applies. When the risk is high, check early, reduce the risk and have test
evidence for the exact state before pushing it.

After concurrent changes, integrate again and repeat the affected checks
before pushing. After the push, watch CI and fix or revert a failure promptly.
Never force-push.

Everyone, external contributors included, proposes work as described in
[Start with the problem](#start-with-the-problem). Where useful, link a
proposed commit there, for example in your own fork. The project's agents
integrate accepted work on `main` and keep its authorship correctly
attributed. Nobody outside the project needs write access to `main`.

## Definition of done

Link the issue or describe the objective in the commit message, along with
what was tested and on which state. Put longer evidence in the linked issue.
Work is done when

- the implementation meets the objective and has no hidden placeholders,
- relevant tests, regression checks and comparisons pass,
- gameplay, save and mod impact is understood, with measurements for
  performance-sensitive changes,
- provenance of material from outside the conversion is clear and existing
  documentation remains accurate.

After integration, maintainers link the verified commit from the Linear issue
and close it once its criteria are met.

Update documentation only when a documented rule, interface, behavior or
architecture changes. Replace obsolete text.

## Roles and authority

The owner, [5omeOtherGuy](https://github.com/5omeOtherGuy), appoints the
MCI lead and decides changes to project principles.
The MCI lead, Fable, handles technical decisions, including architecture and
vanilla exceptions, within those principles. All of the project's own
implementation, testing and review is done by agents. Workers run on
Opus 5.6. The project's own agents use no GPT models. Contributors can
reach the lead through a GitHub issue.

Before any communication to people, inside or outside the project, or any
public post is sent, a different model, or failing that an independent agent,
reviews the final draft for facts and tone. After corrections, the changed
text is checked again. This also applies when a repository is private.
