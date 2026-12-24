# Target architecture

A modular monolith. Boundaries follow the code: prefer modules, use separate
crates where useful.

```text
                  Platform and application
                  startup, input, scheduling
                             |
             +---------------+---------------+
             |               |               |
        Simulation      Presentation     Compatibility
        world, rules    render, audio    formats, mods
             |               |               |
             +---------------+---------------+
                             |
                    Shared contracts
              IDs, events, snapshots, time
```

- The application wires the modules together. Each module depends only on
  the contracts it uses. Contracts depend on no subsystem.
- Simulation owns authoritative state. Legacy data widths stay at format and
  compatibility boundaries.
- Parallel work preserves simulation timing, script order and quest outcomes.
- Extension support stays separate from default gameplay.

## Decisions

| ID | Decision | Reason |
| --- | --- | --- |
| 001 | Modular monolith | Test clear boundaries while shipping one integrated application. The first release is the game alone, without the script extender. |
| 002 | Native 64-bit runtime | Separate live memory ownership from legacy data formats. |
| 003 | One default experience | Keep a single reference for players, contributors and compatibility tests. |
| 004 | Continue the nv-rs conversion | Build on existing code, as the [Continuity principle](README.md#project-principles) requires. |
