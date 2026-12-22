# New Vegas Conservation Initiative (NVCI)

*Preserve the game. Modernize the engine. Empower the community.*

Our goal is one community-maintained Rust engine for people who already own
Fallout: New Vegas. Load an old save, walk out of Goodsprings and pick up a
quest where you left off. The dialogue, timing and consequences should still
feel familiar. Mod authors should be free to take the game in a completely
different direction.

## Getting started

This repository contains the project foundations. There is no playable build
or installer here yet. Future builds will use your own PC installation.
Verified packages and installation instructions belong in [Releases](https://github.com/phase-1ne/nvci/releases).
See [Contributing](CONTRIBUTING.md) to report a problem or propose a change.

## What stays vanilla

Our reference is the original PC game, version 1.4.0.525. Compare the same
data, save, inputs and conditions. Preserve the rules, probabilities, quest
outcomes and quirks players rely on. A faster machine should never change
who wins a fight.

Fix crashes, save corruption and technical barriers. A change to observable
gameplay needs a reproducible defect, evidence of the intended outcome and
the [exception review](ARCHITECTURE.md#vanilla-deviations). Popularity alone
cannot justify a change. When evidence is inconclusive, keep the original
behavior. Balance changes, new content and creative overhauls belong in mods.
No external mod or modpack is required for the default experience.

## Eleven principles

| Principle | What it means in practice |
| --- | --- |
| 01 · Vanilla fidelity | Apply the reference and exception rule above. |
| 02 · Preservation | Protect existing installations, saves and companion files across upgrades. |
| 03 · Native 64-bit | Let live game data grow beyond the original address space. |
| 04 · Performance | Measure frame times, input response and loading. Use multiple cores where they help. |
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
projects' contributors. The fork has its own handover and development history.
This project is independent of New Vegas Forever.

We retain the fork's [GNU GPL v3 license text](LICENSE). Preserve authorship
and applicable notices for any material brought over. Game files are excluded.
