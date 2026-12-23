# Target architecture

This sketch illustrates the modular monolith. Choose boundaries as the
code takes shape. Prefer modules and use separate crates where useful.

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

The application wires the modules together. Each module depends on the
contracts it uses. Contracts depend on no subsystem. Keep implementations
private. Subsystems exchange typed data through narrow interfaces.

## Ownership and timing

Simulation owns authoritative state. Use native Rust ownership and stable
identifiers. Keep legacy data widths at format and compatibility boundaries.
Verify that legacy addressing no longer limits live game data.

Parallelize independent work where it helps. Preserve simulation timing,
script order and quest outcomes. Compare the same workload with the
original. Choose measurements and any quantitative targets from observed
behavior on representative systems.

## Compatibility

Keep extension support separate from default gameplay. Treat data and load
order, scripts, saves and companion files, tools and native plugins as
distinct test cases. For each tested version, distinguish an unchanged
plugin from an equivalent replacement. Record failures and untested cases
explicitly. Loading alone is insufficient. Verify behavior after saving,
exiting and reloading.

The conversion has xNVSE, JIP LN NVSE and UI Organizer built in, and its
"fixes" preset is the default beside a "vanilla" preset. A compatibility
layer for legacy 32-bit plugins remains an open option. Evaluate what each
integration and fix provides, its origin and its effect on existing profiles.
Providing an interface and changing default gameplay are separate decisions.

## Architecture decisions

Reserve a row for an approved decision that constrains future work across
subsystems or would be costly to reverse. Link the commit or issue that
records the approval when available. Keep routine implementation choices
in code and commit messages.

| ID | Decision | Reason |
| --- | --- | --- |
| 001 | Modular monolith | Test clear boundaries while shipping one integrated application. |
| 002 | Native 64-bit runtime | Separate live memory ownership from legacy data formats. |
| 003 | One default experience | Keep a single reference for players, contributors and compatibility tests. |
| 004 | Continue the nv-rs conversion | Build on existing code, as the [Continuity principle](README.md#project-principles) requires. |

## Vanilla deviations

Apply the [vanilla rule](README.md#what-stays-vanilla). Describe the need,
compare the proposed change with the original, test affected saves and
mods, and obtain approval from the MCI lead. Review the combined effect
before each release. Record only approved changes to observable behavior.

| Original behavior | Change | Reason | Evidence and approval |
| --- | --- | --- | --- |
