//! Combat action allocation and the global lists indexed by action precondition.
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const ACTIONS: u32 = 0x011f_1420;
const LISTS: u32 = 0x011f_13d0;
const KIND_COUNT: u32 = 27;
const LIST_COUNT: u32 = 20;

// Typed from 00979f90
/// Each valid kind has a distinct constructor but uses the same allocation size.
/// An unknown kind only reports the failed creation.
pub fn create_action(e: &mut Engine, kind: u32) -> Ptr {
    if kind >= KIND_COUNT {
        e.call(0x005b_5e40, &args![0x0108_caccu32, kind]);
        return Ptr::NULL;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x2cu32)
    );
    if block.addr() == 0 {
        return Ptr::NULL;
    }
    match kind {
        0 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b0b0,
            crate::ai::lifecycle::combatactions_construct_2(e, block, kind)
        ),
        1 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b280,
            crate::ai::lifecycle::combatactions_construct_3(e, block, kind)
        ),
        2 => typed_call!(
            crate::ai::FAMILY,
            0x0097_ad10,
            crate::ai::operations::combat_action_attack_ranged_construct(e, block, kind)
        ),
        3 => typed_call!(
            crate::ai::FAMILY,
            0x0097_aeb0,
            crate::ai::lifecycle::combatactions_construct(e, block, kind)
        ),
        4 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b620,
            crate::ai::lifecycle::combatactions_construct_6(e, block, kind)
        ),
        5 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b7a0,
            crate::ai::lifecycle::combatactions_construct_7(e, block, kind)
        ),
        6 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b9e0,
            crate::ai::lifecycle::combatactions_construct_8(e, block, kind)
        ),
        7 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b350,
            crate::ai::lifecycle::combatactions_construct_4(e, block, kind)
        ),
        8 => typed_call!(
            crate::ai::FAMILY,
            0x0097_b4e0,
            crate::ai::lifecycle::combatactions_construct_5(e, block, kind)
        ),
        9 => typed_call!(
            crate::ai::FAMILY,
            0x0097_bbd0,
            crate::ai::operations::combatactions_construct(e, block, kind)
        ),
        10 => typed_call!(
            crate::ai::FAMILY,
            0x0097_bfe0,
            crate::ai::operations::combatactions_construct_2(e, block, kind)
        ),
        11 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c170,
            crate::ai::operations::combatactions_construct_3(e, block, kind)
        ),
        12 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c3a0,
            crate::ai::operations::combatactions_construct_4(e, block, kind)
        ),
        13 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c560,
            crate::ai::operations::combatactions_construct_5(e, block, kind)
        ),
        14 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c700,
            crate::ai::lifecycle::combatactions_construct_9(e, block, kind)
        ),
        15 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c850,
            crate::ai::lifecycle::combatactions_construct_10(e, block, kind)
        ),
        16 => typed_call!(
            crate::ai::FAMILY,
            0x0097_c9d0,
            crate::ai::lifecycle::combatactions_construct_11(e, block, kind)
        ),
        17 => typed_call!(
            crate::ai::FAMILY,
            0x0097_ca60,
            crate::ai::lifecycle::combatactions_construct_12(e, block, kind)
        ),
        18 => typed_call!(
            crate::ai::FAMILY,
            0x0097_cb70,
            crate::ai::lifecycle::combatactions_construct_13(e, block, kind)
        ),
        19 => typed_call!(
            crate::ai::FAMILY,
            0x0097_cc00,
            crate::ai::lifecycle::combatactions_construct_14(e, block, kind)
        ),
        20 => typed_call!(
            crate::ai::FAMILY,
            0x0097_cc80,
            crate::ai::lifecycle::combatactions_construct_15(e, block, kind)
        ),
        21 => typed_call!(
            crate::ai::FAMILY,
            0x0097_cd30,
            crate::ai::lifecycle::combatactions_construct_16(e, block, kind)
        ),
        22 => typed_call!(
            crate::dispatch::FAMILY,
            0x0097_ce90,
            crate::dispatch::lifecycle::combat_action_activate_combat_item_construct(
                e, block, kind
            )
        ),
        23 => typed_call!(
            crate::ai::FAMILY,
            0x0097_cfe0,
            crate::ai::lifecycle::combatactions_construct_17(e, block, kind)
        ),
        24 => typed_call!(
            crate::ai::FAMILY,
            0x0097_d1c0,
            crate::ai::lifecycle::combatactions_construct_19(e, block, kind)
        ),
        25 => typed_call!(
            crate::ai::FAMILY,
            0x0097_d250,
            crate::ai::lifecycle::combatactions_construct_20(e, block, kind)
        ),
        26 => typed_call!(
            crate::ai::FAMILY,
            0x0097_d130,
            crate::ai::lifecycle::combatactions_construct_18(e, block, kind)
        ),

        _ => unreachable!(),
    }
}

// Typed from 0097a990
/// Publish each action before walking its preconditions. Empty slots remain null.
pub fn initialize_actions(e: &mut Engine) {
    let lists = Ptr::new(LISTS);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, lists, 0i32, LIST_COUNT * 4)
    );
    for kind in 0..KIND_COUNT {
        let action = typed_call!(super::FAMILY, 0x0097_9f90, create_action(e, kind));
        let address = action.addr();
        e.set_global(ACTIONS + kind * 4, address);
        if address == 0 {
            continue;
        }
        let mut node = typed_call!(
            crate::scene::FAMILY,
            0x007d_6bb0,
            crate::scene::frame::member_at_14(e, action)
        )
        .addr();
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let entry = e.mem.u32(slot);
            let index = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
            typed_call!(
                super::FAMILY,
                0x0097_ab30,
                super::actor_state::combataction_update_operator_new(e, index, address)
            );
            node = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_d990,
                crate::env::trap::next_trigger(e, crate::word_as(node))
            );
        }
    }
}

// Typed from 0097aa40
/// Destroy the actions before their index lists. Clearing a list can detach it.
pub fn release_actions(e: &mut Engine) {
    for i in 0..KIND_COUNT {
        let action: u32 = e.global(ACTIONS + i * 4);
        if action != 0 {
            let ptr = Ptr::new(action);
            typed_call!(
                super::FAMILY,
                0x0097_ab00,
                super::destroy::combataction_scalar_deleting_destructor(e, ptr, 1u32)
            );
        }
    }
    for i in 0..LIST_COUNT {
        let slot = LISTS + i * 4;
        let list: u32 = e.global(slot);
        if list == 0 {
            continue;
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, Ptr::new(list))
        );
        let remaining: u32 = e.global(slot);
        if remaining != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, Ptr::new(remaining), 1u32)
            );
        }
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0097_9f90,create_action(u32)->Ptr),
        entry!(0x0097_a990, initialize_actions()),
        entry!(0x0097_aa40, release_actions()),
    ]
}
