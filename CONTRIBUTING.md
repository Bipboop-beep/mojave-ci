# Contributing

Browse [open issues](https://github.com/phase-1ne/mojave-ci/issues).
Check the replies and comment on the issue to claim work. For a new idea,
open an issue or discuss it on [Discord](https://discord.gg/c4G6PZBrdK).

Players and mod authors can help with a short reproduction. Include what
you expected, what happened, your build, platform and relevant mods.
Keep game files, private saves, credentials and personal data out of reports,
tests and commits.

## Where to start

If you play or make mods, a comparison with the original game is useful
even if you’ve never built MCI. Tell us how to get to the same point in
the game and what to look for. For a mod, include its version, dependencies
and load order. Say which build you tried if you also ran MCI or the
nv-rs playtest.

For code, start with the [roadmap](README.md#roadmap) and
[target architecture](ARCHITECTURE.md). Here are a few places to look.

- The [game folders crate](crates/game-folders/src/lib.rs) finds installations on
  Linux and macOS. [Mod installation](crates/mod-install/src/lib.rs)
  handles the order in which mod files override each other.
- [The viewer](viewer/src/main.rs) starts the game. The
  [platform layer](crates/engine-platform/src/lib.rs) handles the window,
  graphics, audio and input.
- [Save output](crates/host/src/save_out.rs) writes saves and companion
  files to disk. Test changes with disposable copies.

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

## Build MCI

From the repository root, build the game program with Rust and Cargo.

```sh
cargo build --locked --profile play -p nv-viewer
```

With the default Cargo output directory, run
`target/play/nv-viewer --help` for options. On Windows the program is
`target\play\nv-viewer.exe`. Pass the path to your own Fallout: New Vegas
installation or its `Data` folder, followed by `--check`, to check the
installation without starting a game.

### Run a source build on Linux or macOS

Back up any nv-rs saves and settings first. The [launcher script](distribution/unix/play.sh)
uses the same profile as the nv-rs playtest. On x86-64 Linux or an Apple
silicon Mac, point it at the program you just built and the folder that
contains the game’s `Data` directory.

```sh
NV_RS_PROGRAM="$PWD/target/play/nv-viewer" NV_RS_GAME="/path/to/Fallout New Vegas" sh distribution/unix/play.sh --check
```

If the check passes, repeat the command without `--check` to play.
The script sets up graphics, sound and the folder used to save and load
games. Running `nv-viewer` directly skips that setup. Setting `NV_SAVE_OUT`
alone writes saves to disk but doesn’t change where the game looks for them.

## Checks

```sh
scripts/check
cargo fmt --all -- --check
cargo clippy --locked -p game-folders -p mod-archive -p mod-install --all-targets -- -D warnings
cargo test --locked -p game-folders -p mod-archive -p mod-install
cargo test --locked -p nvinspect
sh scripts/test-package-licences.sh
```

CI does not build or test the engine crates yet. For engine changes,
describe what you built and tested in the pull request.
