<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/mci-logo-dark.svg">
    <img src="docs/mci-logo.svg" alt="Mojave Conservation Initiative (MCI)" width="420">
  </picture>
</h1>

[![Download source ZIP](https://img.shields.io/badge/Download-source-brightgreen)](https://github.com/phase-1ne/mojave-ci/archive/refs/heads/main.zip)
[![Rust 2021 edition](https://img.shields.io/badge/Rust-2021%20edition-orange)](Cargo.toml)
[![Original code license: GPLv3 or later](https://img.shields.io/badge/License-GPLv3%2B-blue)](LEGAL.md#licence)
[![Target platforms: Windows, Linux and macOS](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-purple)](.github/workflows/rust.yml "Target platforms")
[![Join Discord](https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/c4G6PZBrdK)

Our goal is **vanilla Fallout: New Vegas** as if its engine were written
in Rust today. We’re building a native 64-bit engine that the community
can maintain, mod and use for projects of its own.

[Website](https://mojaveconservationinitiative.org/) · [Roadmap](#roadmap) · [Open issues](https://github.com/phase-1ne/mojave-ci/issues) · [Contributing](CONTRIBUTING.md)

## Why we’re doing this

You should be able to point MCI at a clean install of New Vegas and play
the original game without first putting together a mod list to keep it
running. We want to fix crashes, get past the 32-bit memory limit and
make better use of modern CPUs while keeping your old saves and mods usable.

**Vanilla by default** also gives mod authors a common starting point.
If we think a weapon needs rebalancing, we can make a mod like everyone
else. Our job is to give you a solid base for anything from that one
change to a total conversion. If your project needs a different engine,
we want you to be able to fork MCI and take it in your own direction.

MCI is independent of New Vegas Forever. We’re building on
[slaterain’s nv-rs](https://github.com/slaterain/nv-rs) conversion of the
original game’s program to Rust. We started from
[the community fork](https://github.com/phase-1ne/nv-rs/commit/873bbf78be0ca809b4dc6e2b32ce72c8ae92e050)
and kept its development history.

## Try it

You’ll need your own PC copy of Fallout: New Vegas, version `1.4.0.525`.
MCI is available as source code. The ready-to-run packages are from
the nv-rs community fork. Neither project includes the game or its add-ons.

- **[Download the nv-rs playtest](https://github.com/phase-1ne/nv-rs/releases/tag/playtest-2026-12-23.1)**
  for Windows, Linux or an Apple silicon Mac. See the release notes
  for setup and known problems.
- **[Build MCI from source](CONTRIBUTING.md#build-mci)** to work on the
  engine. The guide covers installation checks and how to launch the
  game on Linux and macOS. Back up your saves before testing.

## Roadmap

Updated 2026-12-23

| Milestone | Status | Tasks done | What we’re working toward |
| --- | --- | --- | --- |
| Foundations | Complete | 1 of 1 | Agree on what to preserve, how the engine fits together and how people can contribute. |
| Baseline | In progress | 10 of 12 | Bring in the nv-rs code, map its limits and dependencies, and set up repeatable comparisons with the original game. |
| Engine review | In progress | 5 of 28 | Check the converted code, remove unnecessary dependencies and move game data beyond the original memory limit. |
| Game testing | Planned | 0 of 28 | Play through the game, load old saves, try real mod lists and check for stutter on the same hardware. |
| Release | Planned | 0 of 7 | Test installation and recovery, check credits and licenses, then verify the downloads against the build we tested. |

Work can overlap. The counts track completed tasks, which vary in size
and can change as we find problems. They don’t predict a release date.
[See the roadmap on the website](https://mojaveconservationinitiative.org/#roadmap)
or [follow recent changes](https://github.com/phase-1ne/mojave-ci/commits/main/).

## What’s left to do?

**Memory.** The program runs in 64 bits, but much of the game still uses
[the original 32-bit address space](crates/engine-core/src/mem.rs).
Some data [already lives outside that limit](crates/engine-core/src/typed/moved.rs).
The goal is to give the game more room in memory while keeping the file
formats that saves and mods expect.

**Performance.** A frame rate average can hide a long pause when you
cross into a new area. We want to compare the time each frame takes
along the same route on the same machine. Faster rendering should leave
movement, combat and script timing alone.

**Mods.** Full compatibility is a goal. MCI includes parts of xNVSE,
JIP LN NVSE and UI Organizer. The engine can’t load external 32-bit
plugin DLLs directly. We need to check which mods work unchanged,
including what happens when you save, quit and come back.

**Maintenance.** Our [target architecture](ARCHITECTURE.md) keeps the
engine in one application. We want to be able to change how the engine
draws a scene without touching the rules that decide who’s in it.

## Project principles

- **Continuity.** Improve the existing nv-rs conversion in small, tested steps.
- **Preserve gameplay.** Match PC version 1.4.0.525, down to quest outcomes,
  odds and quirks. Fix crashes, save corruption and technical limits. If a
  fix affects gameplay, explain the problem and compare outcomes. When in
  doubt, keep the original behavior. Leave balance changes and new content to optional mods.
- **Protect saves and mods.** Keep installations, saves and companion files
  safe across upgrades. Aim for full mod compatibility. Report which
  versions actually work together.
- **Go 64-bit and measure performance.** Move live game data beyond 32-bit limits. Match
  or improve frame times on the same hardware in the same scene. Use
  multiple cores where they help without changing simulation timing.
- **Keep modules small.** Give each subsystem a clear owner, a narrow
  interface and its own tests. Write idiomatic Rust, remove duplication,
  surface failures and justify each dependency. Keep documentation brief.
- **Make comparisons repeatable.** For example, load the same save, take
  the same dialogue option and compare the quest stage in both engines.

## Get involved

**Players and mod authors** can [share a repeatable example](https://github.com/phase-1ne/mojave-ci/issues/new)
from the original PC game. Include the steps, what happened, your game version,
platform and relevant mods. Keep game files, private saves and personal data out of reports.

**Developers** can [find a task](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22help%20wanted%22),
check the replies and comment to claim it. Read the [contributor guide](CONTRIBUTING.md)
before opening a pull request, including the rules for AI-generated code.

## Origins

MCI is an independent fan project. See the [license](LICENSE) for
original contributions (GPLv3 or later) and the [legal notices](LEGAL.md)
for inherited code, translations and third-party material.
