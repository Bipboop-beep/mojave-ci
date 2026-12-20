//! Allocate combat goals and procedures and dispatch to their concrete constructors.
use super::{lifecycle, FAMILY};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

fn allocate(e: &mut Engine, size: u32) -> Ptr {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, size)
    )
}

// Typed from 00984470
/// Read a value in the world state's indexed table. The index is a guest word
/// and the byte offset wraps, including for negative indices.
pub fn indexed_state(e: &mut Engine, state: Ptr, index: u32) -> u32 {
    let base = state.addr().wrapping_add(0x3fff8);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00984490
/// All goal subclasses share the same allocation size. Reject an unknown
/// kind before allocating and propagate the constructor's returned pointer.
pub fn create_goal(e: &mut Engine, kind: u32) -> Ptr {
    if kind >= 16 {
        e.call(0x005b_5e40, &args![0x0108_d448u32, kind]);
        return Ptr::NULL;
    }
    let object = allocate(e, 0x1c);
    if object.is_null() {
        return object;
    }
    match kind {
        0 => typed_call!(
            FAMILY,
            0x0098_5390,
            lifecycle::combatgoal_construct_16(e, object, kind)
        ), // StayInCombatArea
        1 => typed_call!(
            FAMILY,
            0x0098_4e60,
            lifecycle::combatgoal_construct_6(e, object, kind)
        ), // UseCombatItem
        2 => typed_call!(
            FAMILY,
            0x0098_4d40,
            lifecycle::combatgoal_construct_4(e, object, kind)
        ), // Flee
        3 => typed_call!(
            FAMILY,
            0x0098_4cb0,
            lifecycle::combatgoal_construct_3(e, object, kind)
        ), // AvoidThreats
        4 => typed_call!(
            FAMILY,
            0x0098_4dd0,
            lifecycle::combatgoal_construct_5(e, object, kind)
        ), // ActivateCombatItem
        5 => typed_call!(
            FAMILY,
            0x0098_5080,
            lifecycle::combatgoal_construct_10(e, object, kind)
        ), // ReachDestination
        6 => typed_call!(
            FAMILY,
            0x0098_5180,
            lifecycle::combatgoal_construct_12(e, object, kind)
        ), // Guard
        7 => typed_call!(
            FAMILY,
            0x0098_5200,
            lifecycle::combatgoal_construct_13(e, object, kind)
        ), // Cluster
        8 => typed_call!(
            FAMILY,
            0x0098_5100,
            lifecycle::combatgoal_construct_11(e, object, kind)
        ), // Advance
        9 => typed_call!(
            FAMILY,
            0x0098_5000,
            lifecycle::combatgoal_construct_9(e, object, kind)
        ), // Ambush
        10 => typed_call!(
            FAMILY,
            0x0098_4f80,
            lifecycle::combatgoal_construct_8(e, object, kind)
        ), // FallBack
        11 => typed_call!(
            FAMILY,
            0x0098_4ee0,
            lifecycle::combatgoal_construct_7(e, object, kind)
        ), // Flank
        12 => typed_call!(
            FAMILY,
            0x0098_4c20,
            lifecycle::combatgoal_construct_2(e, object, kind)
        ), // FindTarget
        13 => typed_call!(
            FAMILY,
            0x0098_5300,
            lifecycle::combatgoal_construct_15(e, object, kind)
        ), // FlushTarget
        14 => typed_call!(
            FAMILY,
            0x0098_4b20,
            lifecycle::combatgoal_construct(e, object, kind)
        ), // KillTarget
        15 => typed_call!(
            FAMILY,
            0x0098_5280,
            lifecycle::combatgoal_construct_14(e, object, kind)
        ), // HideFromTarget
        _ => unreachable!(),
    }
}

// Typed from 00996f10
/// Allocate the concrete procedure and supply its type-specific defaults.
pub fn create_procedure(e: &mut Engine, kind: u32) -> u32 {
    const SIZES: [u32; 13] = [
        0x48, 0x88, 0x3c, 0x20, 0x18, 0x18, 0x7c, 0x6c, 0x1c, 0x40, 0x40, 0x18, 0x64,
    ];
    let Some(&size) = SIZES.get(kind as usize) else {
        e.call(0x005b_5e40, &args![1u32, 0x0108_ddacu32, kind]);
        return 0;
    };
    let object = allocate(e, size);
    if object.is_null() {
        return 0;
    }
    let procedure = match kind {
        0 => typed_call!(
            FAMILY,
            0x009d_0890,
            super::run_009d0890::construct(e, object)
        ),
        1 => typed_call!(
            FAMILY,
            0x009c_c0c0,
            super::run_009cc0c0::construct(e, object)
        ),
        2 => typed_call!(
            FAMILY,
            0x009c_adf0,
            super::combat_behavior::combat_procedure_attack_grenade_construct(e, object)
        ),
        3 => typed_call!(
            FAMILY,
            0x009c_bad0,
            super::run_009cbad0::construct(e, object)
        ),
        4 => typed_call!(FAMILY, 0x009d_5ad0, lifecycle::construct_6(e, object, 0u32)),
        5 => typed_call!(
            FAMILY,
            0x009d_a720,
            lifecycle::combat_procedure_switch_weapon_construct(e, object, 0u32)
        ),
        6 => e
            .call(0x009d_69f0, &args![object, 0u32, 0.0f32, 0u32])
            .ptr(),
        7 => typed_call!(
            FAMILY,
            0x009d_2440,
            super::combat_groups::construct_4(e, object, 0u32)
        ),
        8 => typed_call!(
            FAMILY,
            0x009c_a5f0,
            super::operations::combat_procedure_activate_object_construct(
                e,
                object,
                Ptr::NULL,
                0u32
            )
        ),
        9 => typed_call!(
            FAMILY,
            0x009d_6030,
            super::methods::construct_4(e, object, 0u32, 0f32, 0u8, 0u8)
        ),
        10 => typed_call!(
            FAMILY,
            0x009d_8b60,
            lifecycle::combat_procedure_search_construct(e, object)
        ),
        11 => typed_call!(
            FAMILY,
            0x009d_aa10,
            lifecycle::combat_procedure_use_combat_item_construct(e, object, 0u32)
        ),
        12 => typed_call!(
            FAMILY,
            0x009d_3a00,
            super::combat_behavior::construct(e, object)
        ),
        _ => unreachable!(),
    };
    procedure.addr()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0098_4470,indexed_state(Ptr,u32)->u32),
        entry!(0x0098_4490,create_goal(u32)->Ptr),
        entry!(0x0099_6f10,create_procedure(u32)->u32),
    ]
}
