<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/mci-logo-dark.svg">
    <img src="docs/mci-logo.svg" alt="Mojave Conservation Initiative (MCI)" width="420">
  </picture>
</h1>

MCI aims to keep Fallout: New Vegas playable on current and future systems
while preserving the original experience. It continues the nv-rs conversion into a
modular, native 64-bit Rust engine.

[Website](https://mojaveconservationinitiative.org/) · [Discord](https://discord.gg/c4G6PZBrdK) ·
[Open issues](https://github.com/phase-1ne/mojave-ci/issues) · [Contributing](CONTRIBUTING.md)

**Open for contributions.** There is no playable MCI release yet. Players
and mod authors can share reproducible examples from the original PC game.
Developers can pick an issue, comment to claim it and open a pull request.

## Project principles

| Principle | What it means in practice |
| --- | --- |
| 01 · Continuity | MCI continues the existing nv-rs conversion as its technical foundation. Development proceeds through incremental, verified improvements to the existing codebase. |
| 02 · Vanilla fidelity | The reference is the original PC game, version 1.4.0.525. Preserve the rules, probabilities, quest outcomes and quirks players rely on. Fix crashes, save corruption and technical limits, and judge community fixes and integrations on their merits. A change that affects gameplay must explain the problem and compare outcomes. When evidence is inconclusive, keep the original behavior. Players should be able to start without a modpack. Balance changes and new content belong in community extensions. |
| 03 · Preservation | Protect existing installations, saves and companion files across upgrades. |
| 04 · Native 64-bit | Let live game data grow beyond the original address space. |
| 05 · Performance | Aim for play at least as smooth as the original under comparable conditions. Use multiple cores where they help. |
| 06 · Modularity | Give each subsystem a clear owner, a small interface and independent tests. |
| 07 · Compatibility | Aim for full mod compatibility. Report what actually works for each tested version. |
| 08 · Code quality | Favor readable, idiomatic Rust. Remove duplication and make failures visible. |
| 09 · Independence | Remove unnecessary third-party code and account for every retained dependency. |
| 10 · Verification | Support claims with repeatable comparisons against a stated baseline. |
| 11 · Community | Welcome contributions through GitHub and make ambitious extensions possible. |
| 12 · Minimal documentation | Document only what future contributors need to understand, use or maintain the project. |

## Status

MCI continues [slaterain's nv-rs](https://github.com/slaterain/nv-rs)
from [the community fork at `873bbf78b`](https://github.com/phase-1ne/nv-rs/commit/873bbf78be0ca809b4dc6e2b32ce72c8ae92e050)
with its history. Our focus is reviewing and refactoring the converted code,
removing unnecessary dependencies and testing against the original game.
Original code is under the GNU GPL, version 3 or later ([LICENSE](LICENSE)).
[LEGAL.md](LEGAL.md) records origins and notices.
