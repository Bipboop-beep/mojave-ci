# Mojave Conservation Initiative (MCI)

The Mojave Conservation Initiative aims to keep Fallout: New Vegas
playable on current and future systems while preserving the original experience.

The project is developing a modular, native 64-bit Rust engine. Its goals
are stability, performance, maintainability and compatibility with existing
mods and saves. The engine can also serve as a basis for independent
community projects.

## Getting started

This repository contains the project foundations and the engine source taken
over from the community fork. There is no playable build or installer here yet.
Future builds will use your own PC installation.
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

## Eleven principles

| Principle | What it means in practice |
| --- | --- |
| 01 · Vanilla fidelity | Apply the reference and exception rule above. |
| 02 · Preservation | Protect existing installations, saves and companion files across upgrades. |
| 03 · Native 64-bit | Let live game data grow beyond the original address space. |
| 04 · Performance | Aim for play at least as smooth as the original under comparable conditions. Use multiple cores where they help. |
| 05 · Modularity | Give each subsystem a clear owner, a small interface and independent tests. |
| 06 · Compatibility | Aim for full mod compatibility. Report what actually works for each tested version. |
| 07 · Code quality | Favor readable, idiomatic Rust. Remove duplication and make failures visible. |
| 08 · Independence | Remove unnecessary third-party code and account for every retained dependency. |
| 09 · Verification | Support claims with repeatable comparisons against a stated baseline. |
| 10 · Community | Welcome contributions through GitHub and make ambitious extensions possible. |
| 11 · Minimal documentation | Keep one authoritative home for each fact. Link to it everywhere else. |

## Origins

This independent project grew out of work on [the community fork](https://github.com/phase-1ne/nv-rs)
of [slaterain's nv-rs](https://github.com/slaterain/nv-rs). We thank both
projects' contributors. This repository carries the fork's source and its
complete history up to the handover.
MCI is independent of New Vegas Forever. Our default experience follows
the original game's rules and content.

We retain the fork's [GNU GPL v3 license text](LICENSE). The fork documents
[several sources](LEGAL.md#how-the-games-behaviour-is-learned)
with different origins. Check the source and permissions for each import
and preserve authorship and notices. Game files are excluded.
