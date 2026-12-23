# Mojave Conservation Initiative (MCI)

The Mojave Conservation Initiative aims to keep Fallout: New Vegas
playable on current and future systems while preserving the original experience.

The project continues the nv-rs conversion into a modular, native 64-bit
Rust engine. Its goals are stability, performance, maintainability and
compatibility with existing mods and saves. The engine can also serve as a
basis for independent community projects.

## Getting started

This repository contains the engine source of the nv-rs conversion. There is
no playable build or installer here yet. Future builds will use your own PC
installation.
Verified packages and installation instructions belong in [Releases](https://github.com/phase-1ne/mojave-ci/releases).
See [Contributing](CONTRIBUTING.md) to report a problem or propose a change.

## What stays vanilla

Our reference is the original PC game, version 1.4.0.525. Compare the same
data, save, inputs and conditions. Preserve the rules, probabilities, quest
outcomes and quirks players rely on. A faster machine should never change
who wins a fight.

Address crashes, save corruption and technical limitations. Evaluate
community fixes and integrations on their merits. If a change affects
gameplay, explain the problem and compare outcomes through the
[exception review](ARCHITECTURE.md#vanilla-deviations). When evidence is
inconclusive, keep the original behavior. Players should be able to start
without installing a modpack. Balance changes, new content and creative
overhauls belong in community extensions.

## Project principles

| Principle | What it means in practice |
| --- | --- |
| 01 · Continuity | MCI continues the existing nv-rs conversion as its technical foundation. Development proceeds through incremental, verified improvements to the existing codebase. |
| 02 · Vanilla fidelity | Apply the reference and exception rule above. |
| 03 · Preservation | Protect existing installations, saves and companion files across upgrades. |
| 04 · Native 64-bit | Let live game data grow beyond the original address space. |
| 05 · Performance | Aim for play at least as smooth as the original under comparable conditions. Use multiple cores where they help. |
| 06 · Modularity | Give each subsystem a clear owner, a small interface and independent tests. |
| 07 · Compatibility | Aim for full mod compatibility. Report what actually works for each tested version. |
| 08 · Code quality | Favor readable, idiomatic Rust. Remove duplication and make failures visible. |
| 09 · Independence | Remove unnecessary third-party code and account for every retained dependency. |
| 10 · Verification | Support claims with repeatable comparisons against a stated baseline. |
| 11 · Community | Welcome contributions through GitHub and make ambitious extensions possible. |
| 12 · Minimal documentation | Keep one authoritative home for each fact. Link to it everywhere else. |

## Origins

MCI continues the conversion from [the community fork](https://github.com/phase-1ne/nv-rs)
of [slaterain's nv-rs](https://github.com/slaterain/nv-rs). This repository
carries the fork's source with its complete history and authorship. We thank
both projects' contributors.
MCI is independent of New Vegas Forever. Our default experience follows
the original game's rules and content.

We retain the fork's [GNU GPL v3 license text](LICENSE).
[LEGAL.md](LEGAL.md#how-the-games-behaviour-is-learned) documents how the
game's behavior is learned. Game files are excluded.
