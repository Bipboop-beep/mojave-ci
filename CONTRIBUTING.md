# Contributing

Browse [open issues](https://github.com/phase-1ne/mojave-ci/issues).
Check the replies and comment on the issue to claim work. For a new idea,
open an issue or discuss it on [Discord](https://discord.gg/c4G6PZBrdK).

Players and mod authors can help with a short reproduction. Include what
you expected, what happened, your build, platform and relevant mods.
Keep game files, private saves, credentials and personal data out of reports,
tests and commits.

## Submit a change

Fork this repository and open a focused pull request against `main`. Link
the issue, explain the change and include your test results. If you already
submitted work to nv-rs, you don't need to submit it again. We review
changes brought over from nv-rs in pull requests and preserve authorship.

## AI-assisted contributions

We welcome AI-assisted and fully AI-generated contributions. For generated
code we accept the frontier model families Fable, Opus, Astra, Sol and Neon,
and other models only after the project team has evaluated them for a
defined task. Disclose the models and versions used, verify your changes and
take responsibility for the submitted work.

## Respect maintainers' time

Submit work you believe is ready to merge. Review it thoroughly first,
ideally also with another model. Resolve known issues, run the checks and
provide evidence that it works. Discuss an uncertain approach in an issue
before building it. Repeated incomplete or unverified submissions may be
closed without review.

## Checks

```sh
scripts/check
cargo fmt --all -- --check
cargo clippy --locked -p game-folders -p mod-archive -p mod-install --all-targets -- -D warnings
cargo test --locked -p game-folders -p mod-archive -p mod-install
cargo test --locked -p nvinspect
sh scripts/test-package-licences.sh
```

Build the game program with `cargo build --locked --profile play -p nv-viewer`.
CI does not build or test the engine crates yet. For engine changes,
describe what you built and tested in the pull request.
