use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00853130(this, key, &out)` (unit `bgssaveloadreferencesmap`): the map
/// lookup; returns success in `AL` and writes the value to `out` only on
/// success.
const MAP_LOOKUP: u32 = 0x0085_3130;

/// `CombatTargetMap`'s vtable (`0108e1e8`, named by its RTTI locator).
const COMBAT_TARGET_MAP_VTABLE: u32 = 0x0108_e1e8;
/// `NiTMapBase::RemoveAll` of this instance (`00438af0`, `thiscall`).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
/// `GetFirstPos` (`004b9ba0`, `thiscall`) and `GetNext` (`006b7f20`,
/// `thiscall(position pointer, key pointer, value pointer)`).
const MAP_FIRST_POSITION: u32 = 0x004b_9ba0;
const MAP_GET_NEXT: u32 = 0x006b_7f20;
/// The scalar deleting destructor of a target's data (`009a3fb0`,
/// `thiscall(flags)`).
const TARGET_DATA_DELETE: u32 = 0x009a_3fb0;

// Typed from 009a3ef0
/// `CombatTargetMap` destructor body (by its vtable, `0108e1e8`): deletes
/// every target's data the map holds (`GetFirstPos`/`GetNext`, `009a3fb0(1)`
/// on each non-null value), empties the map (`00438af0`) and destroys the
/// `NiTMap` base ([`fn_009a4420`]).
pub fn fn_009a3ef0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), COMBAT_TARGET_MAP_VTABLE);
    // The game's locals: value at EBP-0x18, key at EBP-0x14, position at
    // EBP-0x10.
    e.with_stack(0xc, |e, locals| {
        let value = locals.addr();
        let key = value + 4;
        let position = value + 8;
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(this),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let data = e.mem.u32(value);
            if data != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x009a_3fb0,
                    crate::ai::destroy::combat_target_data_scalar_deleting_destructor(
                        e,
                        crate::word_as(data),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009a_4420,
        crate::ai::lifecycle::ni_t_map_base_destruct(e, crate::word_as(this))
    );
}
/// `NiTMapBase::RemoveAt` of this instance (`00405430`, `thiscall(key)`).
const MAP_REMOVE_AT: u32 = 0x0040_5430;

// Typed from 009a4120
/// Unnamed in the engine map (`thiscall`, `RET 8`): removes `attacker` from `target`'s
/// attackers (`00853130`, then each entry through `006a7ad0`): as the last one, the data is
/// deleted (`009a3fb0` with 1) and the target removed (`00405430`); otherwise the entry is
/// removed (`009a4320` with 1).
pub fn fn_009a4120(e: &mut Engine, this: Ptr, target: u32, attacker: u32) {
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this),
                crate::word_as(target),
                crate::word_as(found)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        let mut index = 0u32;
        loop {
            let data = e.mem.u32(found.addr());
            if index >= typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data)) {
                return;
            }
            let data = e.mem.u32(found.addr());
            let entry = typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(data), crate::word_as(index))
            )
            .into_ret()
            .u32();
            if e.mem.u32(entry) == attacker {
                let data = e.mem.u32(found.addr());
                if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, data)) == 1 {
                    let data = e.mem.u32(found.addr());
                    if data != 0 {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x009a_3fb0,
                            crate::ai::destroy::combat_target_data_scalar_deleting_destructor(
                                e,
                                crate::word_as(Ptr::<()>::new(data)),
                                crate::word_as(1u32)
                            )
                        );
                    }
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0040_5430,
                        crate::ai::combat_threat_map::remove_at(
                            e,
                            crate::word_as(this),
                            crate::word_as(target)
                        )
                    );
                } else {
                    let data = e.mem.u32(found.addr());
                    typed_call!(
                        crate::ai::FAMILY,
                        0x009a_4320,
                        crate::ai::methods::bs_simple_array_body_part_move_items(
                            e,
                            crate::word_as(data),
                            crate::word_as(index),
                            crate::word_as(1u32)
                        )
                    );
                }
                return;
            }
            index += 1;
        }
    });
}

// Typed from 009a41e0
/// Unnamed in the engine map (`thiscall`, `RET 4`): removes `target` (`00853130`, then
/// `00405430`) and deletes its data (`009a3fb0` with 1) when there was any.
pub fn fn_009a41e0(e: &mut Engine, this: Ptr, target: u32) {
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this),
                crate::word_as(target),
                crate::word_as(found)
            )
        )
        .into_ret()
        .bool()
        {
            return;
        }
        typed_call!(
            crate::ai::FAMILY,
            0x0040_5430,
            crate::ai::combat_threat_map::remove_at(
                e,
                crate::word_as(this),
                crate::word_as(target)
            )
        );
        let data = e.mem.u32(found.addr());
        if data != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x009a_3fb0,
                crate::ai::destroy::combat_target_data_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(data)),
                    crate::word_as(1u32)
                )
            );
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009a_3ef0, fn_009a3ef0(Ptr)),
        entry!(0x009a_4120, fn_009a4120(Ptr, u32, u32)),
        entry!(0x009a_41e0, fn_009a41e0(Ptr, u32)),
    ]
}
