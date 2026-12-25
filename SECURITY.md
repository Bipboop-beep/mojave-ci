# Security

Please don’t open a public issue for a security problem.

[Report it privately on GitHub](https://github.com/phase-1ne/mojave-ci/security/advisories/new).
If that page isn’t available to you, send a direct message to the maintainer,
phaseone (`@phase.1.big`), on [Discord](https://discord.gg/c4G6PZBrdK).
Don’t post the details in a channel.

Include the commit or build, your platform, the steps and what an attacker
could do. If a file triggers it, describe how to make one. Don’t send game
files, private saves or someone else’s mod.

## What counts

MCI opens mods, archives and saves that come from other people. Tell us
privately if one of them could:

- run code outside the game’s own scripts
- read, change or delete files it shouldn’t reach
- expose passwords, tokens or other private data

A crash, a broken save or a mod that doesn’t load is usually an ordinary bug.
[Open an issue](https://github.com/phase-1ne/mojave-ci/issues/new/choose) for those.

## Versions

Fixes go into `main`. A package that is already out isn’t changed, so a fix
reaches players with the next one. If you found the problem in a package, say
which one: its BUILD.txt names the source commit. If it is also in an nv-rs
playtest, say which one.
