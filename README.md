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

We're building a native 64-bit Rust engine for **Fallout: New Vegas**.
The goal is to play the original PC game with your own files, saves and
mods, without a required modpack.

**MCI has no playable release yet.** Our first priorities are reviewing the
converted code, cleaning up dependencies and separating the engine into modules.

[Website](https://mojaveconservationinitiative.org/) · [Open issues](https://github.com/phase-1ne/mojave-ci/issues) · [Contributing](CONTRIBUTING.md)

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

MCI continues [slaterain's nv-rs](https://github.com/slaterain/nv-rs)
from [the community fork](https://github.com/phase-1ne/nv-rs/commit/873bbf78be0ca809b4dc6e2b32ce72c8ae92e050)
with its development history.

[Target architecture](ARCHITECTURE.md) · [GPLv3 or later for original code](LICENSE) · [Code origins and third-party notices](LEGAL.md)
