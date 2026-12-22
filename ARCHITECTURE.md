# Target architecture

This is the intended structure. Introduce a module when it has real work and
tests. Split out a crate only when a concrete dependency or testing boundary
justifies it.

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
identifiers. Keep legacy widths and file layouts at the compatibility
boundary. Test memory growth with live data above 4 GiB before claiming
the old limit is gone.

Workers can prepare independent work such as asset decoding. Apply results
in a defined order. Presentation reads snapshots. Vary worker counts and
display rates in comparisons. Check simulation timing, script order and
quest outcomes against the reference. Measure frame-time distributions,
long stalls, input latency, loading and memory on the same workload.

## Compatibility

Keep extension support separate from default gameplay. Treat data and load
order, scripts, saves and companion files, tools and native plugins as
distinct test cases. For each tested version, distinguish an unchanged
plugin from an equivalent replacement. Record failures and untested cases
explicitly. Loading alone is insufficient. Verify behavior after saving,
exiting and reloading.

Native xNVSE integration, individual community fixes and a compatibility
layer for legacy 32-bit plugins remain open questions. None is required
for an unmodded session. A compatibility feature must leave the default
rules intact unless an exception is approved.

## Architecture decisions

Reserve a row for an approved decision that constrains future work across
subsystems or would be costly to reverse. Link the approving PR when
available. Keep routine implementation choices in code and review.

| ID | Decision | Reason |
| --- | --- | --- |
| 001 | Modular monolith | Test clear boundaries while shipping one integrated application. |
| 002 | Native 64-bit runtime | Separate live memory ownership from legacy data formats. |
| 003 | One default experience | Keep a single reference for players, contributors and compatibility tests. |

## Vanilla deviations

Apply the [vanilla rule](README.md#what-stays-vanilla). Reproduce the issue,
compare the smallest correction with the original, test affected saves and
mods, and obtain technical lead approval. Review the combined effect before
each release. Record only approved changes to observable behavior.

| Original behavior | Change | Reason | Evidence and approval |
| --- | --- | --- | --- |
