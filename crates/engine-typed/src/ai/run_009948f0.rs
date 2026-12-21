use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `005bd5c0` (unnamed, `tesscriptfunctions.cpp` per the engine map): `thiscall` on the
/// node's world-state array, one word (`RET 4`): the value of state `index`.
const WORLD_STATE_VALUE: u32 = 0x005b_d5c0;
/// `009aa4e0` (`CombatWorldStateArray::Update`, Xbox PDB): `thiscall`, one word (`RET 4`).
const WORLD_STATE_UPDATE: u32 = 0x009a_a4e0;
/// `009aadc0` (`CombatWorldStateArray::IsTrue`, Xbox PDB): `thiscall`, two words
/// (`RET 8`).
const WORLD_STATE_IS_TRUE: u32 = 0x009a_adc0;
/// `0048d150` (unnamed): `thiscall`, the goal's list (its first node).
const GOAL_LIST: u32 = 0x0048_d150;
/// `0062d990` (unnamed): `thiscall`, the next list node.
const NODE_NEXT: u32 = 0x0062_d990;
/// `00994830` (unnamed, `run_009942d0`): `cdecl`, one word; whether the value needs
/// resolving.
const NEEDS_RESOLVING: u32 = 0x0099_4830;
/// `00984470` (unnamed, `combatgoal.cpp`): `thiscall`, one word (`RET 4`).
const RESOLVE_VALUE: u32 = 0x0098_4470;
/// `ScrapHeap::Allocate` (`00aa54a0`, Xbox PDB): `thiscall`, size and alignment
/// (`RET 8`).
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
/// The alignment word `fn_00994bd0` passes to `ScrapHeap::Allocate` (read from
/// `0x010a2720`).
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
/// `006e6da0` (unnamed): `cdecl`, size and block; returns the block (placement).
const PLACE_BLOCK: u32 = 0x006e_6da0;
/// `004b0680` (unnamed, `bsanimnotereceiver.cpp` per the engine map): `thiscall`, two
/// words (`RET 8`); constructs the 8-byte unsatisfied state.
const CONSTRUCT_STATE: u32 = 0x004b_0680;
/// `006a7c40` (unnamed, `navmeshsearch.cpp`): `thiscall`, no stack words; resets the
/// search.
const RESET_SEARCH: u32 = 0x006a_7c40;
/// `006b8ec0` (unnamed, `navmeshinfosearch.cpp`): `thiscall`, three words (`RET 0xc`):
/// the start key, the start node pointer's address and a `float`.
const START_SEARCH: u32 = 0x006b_8ec0;
/// `009964c0` / `00996560` (unnamed, `combatplanner.cpp`): constructor and destructor of
/// the 0x14-byte node array (`ECX` only).
const NODE_ARRAY_CONSTRUCT: u32 = 0x0099_64c0;
const NODE_ARRAY_DESTRUCT: u32 = 0x0099_6560;
/// `009965c0` / `00996660` (unnamed, `combatplanner.cpp`): constructor and destructor of
/// the 0x14-byte link array (`ECX` only).
const LINK_ARRAY_CONSTRUCT: u32 = 0x0099_65c0;
const LINK_ARRAY_DESTRUCT: u32 = 0x0099_6660;
/// `00996420` (unnamed, `combatplanner.cpp`): `thiscall`, three words (`RET 0xc`): fills
/// the node and link arrays.
const RUN_SEARCH: u32 = 0x0099_6420;
/// `operator new` (`00401000`, `cdecl`, one word: the size).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `00993db0` (unnamed, `run_00993d60`): the plan constructor (`thiscall`, `RET 0x14`).
const PLAN_CONSTRUCT: u32 = 0x0099_3db0;
/// `009959f0` (unnamed, `combatplanner.cpp`): the planner debug window's constructor
/// (`thiscall`, `RET 0xc`).
const DEBUG_WINDOW_CONSTRUCT: u32 = 0x0099_59f0;

/// Whether a list node exists and holds an item (`node != 0 && *006815c0(node) != 0`).
fn has_item(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item_slot) != 0
}

// Typed from 00994a90
/// Unnamed in the engine map (`ECX` only): the node's key (`+0xe0`), computed once when it
/// is -1: from `0x811c9dc5`, mixed (`fn_00994bb0`) with each of the 20 world-state values
/// (`005bd5c0`), the unsatisfied-state count (`+0xdc`), and each unsatisfied state's first
/// word (`00559450`) and value (`00726070`).
pub fn fn_00994a90(e: &mut Engine, this: Ptr) -> u32 {
    let p = this.addr();
    if e.mem.u32(p + 0xe0) != 0xffff_ffff {
        return e.mem.u32(p + 0xe0);
    }
    e.mem.set_u32(p + 0xe0, 0x811c_9dc5);
    let mut index = 0u32;
    while index < 0x14 {
        let key = e.mem.u32(p + 0xe0);
        let value = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5c0,
            crate::scripts::components::tesscriptfunctions_get_stride(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u32();
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_4bb0,
            crate::ai::methods::get_stride(e, crate::word_as(value), crate::word_as(key))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0xe0, key);
        index = index.wrapping_add(1);
    }
    let key = e.mem.u32(p + 0xe0);
    let count = e.mem.u32(p + 0xdc);
    let key = typed_call!(
        crate::ai::FAMILY,
        0x0099_4bb0,
        crate::ai::methods::get_stride(e, crate::word_as(count), crate::word_as(key))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(p + 0xe0, key);
    let mut index = 0u32;
    while index < e.mem.u32(p + 0xdc) {
        let state = e.mem.u32(p.wrapping_add(index.wrapping_mul(8)) + 0x5c);
        let key = e.mem.u32(p + 0xe0);
        let word = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, state));
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_4bb0,
            crate::ai::methods::get_stride(e, crate::word_as(word), crate::word_as(key))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0xe0, key);
        let key = e.mem.u32(p + 0xe0);
        let value = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, state));
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_4bb0,
            crate::ai::methods::get_stride(e, crate::word_as(value), crate::word_as(key))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(p + 0xe0, key);
        index = index.wrapping_add(1);
    }
    e.mem.u32(p + 0xe0)
}

// Typed from 00994bd0
/// Unnamed in the engine map (`thiscall`, `RET 8`): plans for `controller`. Stores it at
/// `+0x2058`, gives it `+0x20c8` (`00994ef0`) and updates the initial world state
/// (`+0x205c`, `009aa4e0`). Then for each of the 16 goals (`fn_00994a80`) whose slot `+0`
/// accepts the world state: a start node (a 0xe4-byte stack local, `fn_00994e60`) gets an
/// unsatisfied state (8 bytes from the planner's scrap heap at `+0x20b8`, `006e6da0`,
/// `004b0680`; null when the placement gives null) for each item of the goal's list
/// (`0048d150`) whose state (`00559450`) and value (`00726070`, resolved by `00984470`
/// on the node when `00994830` says so) the node's world state does not hold
/// (`009aadc0`); `fn_00994f10` searches from it with `make_debug_window`. The first plan
/// found is returned; otherwise the goal's slot `+4` is called with `controller` and the
/// world state. Returns 0 when no goal gives a plan.
pub fn fn_00994bd0(e: &mut Engine, this: Ptr, controller: u32, make_debug_window: u8) -> u32 {
    let p = this.addr();
    e.mem.set_u32(p + 0x2058, controller);
    let data = p + 0x20c8;
    let stored = e.mem.u32(p + 0x2058);
    typed_call!(
        crate::ai::FAMILY,
        0x0099_4ef0,
        crate::ai::fields::write_u32_at_a4(
            e,
            crate::word_as(Ptr::<()>::new(stored)),
            crate::word_as(data)
        )
    );
    typed_call!(
        crate::ai::FAMILY,
        0x009a_a4e0,
        crate::ai::combatworldstate::combat_world_state_array_update(
            e,
            crate::word_as(p + 0x205c),
            crate::word_as(controller)
        )
    );
    let mut index = 0u32;
    while index < 0x10 {
        let goal = e
            .inline_helper()
            .call(0x0099_4a80, &engine_core::args![index])
            .u32();
        let accepts = e.vcall(goal, 0x0, &args![p + 0x205c]).u8() != 0;
        if accepts {
            let plan = e.with_stack(0xe4, |e, node| {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_4e60,
                    crate::ai::lifecycle::initialize(
                        e,
                        crate::word_as(node),
                        crate::word_as(p + 0x205c)
                    )
                );
                let mut list = typed_call!(
                    crate::animation::FAMILY,
                    0x0048_d150,
                    crate::animation::transform::rotate_of(e, crate::word_as(goal))
                )
                .addr();
                while has_item(e, list) {
                    let item_slot =
                        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                    let item = e.mem.u32(item_slot);
                    let mut value =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, item));
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x0099_4830,
                        crate::ai::run_009942d0::fn_00994830(e, crate::word_as(value))
                    )
                    .into_ret()
                    .u8()
                        != 0
                    {
                        value = engine_core::typed_call!(
                            crate::ai::FAMILY,
                            0x0098_4470,
                            crate::ai::factories::indexed_state(
                                e,
                                crate::word_as(node),
                                crate::word_as(value)
                            )
                        );
                    }
                    let state = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                    if typed_call!(
                        crate::ai::FAMILY,
                        0x009a_adc0,
                        crate::ai::combatworldstate::combat_world_state_array_is_true(
                            e,
                            crate::word_as(node),
                            crate::word_as(state),
                            crate::word_as(value)
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0
                    {
                        let alignment = e.mem.u32(SCRAP_ALIGNMENT);
                        let block = e
                            .call(SCRAP_HEAP_ALLOCATE, &args![p + 0x20b8, 8u32, alignment])
                            .u32();
                        let placed = typed_call!(
                            crate::pathing::FAMILY,
                            0x006e_6da0,
                            crate::pathing::placement_new::placement_new(
                                e,
                                crate::word_as(8u32),
                                crate::word_as(block)
                            )
                        )
                        .into_ret()
                        .u32();
                        let unsatisfied = if placed == 0 {
                            0
                        } else {
                            let state =
                                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item));
                            typed_call!(
                                crate::animation::FAMILY,
                                0x004b_0680,
                                crate::animation::anim_note_receiver::construct_type(
                                    e,
                                    crate::word_as(placed),
                                    crate::word_as(state),
                                    crate::word_as(value)
                                )
                            )
                            .addr()
                        };
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0099_4ea0,
                            crate::ai::components::initialize_offset(
                                e,
                                crate::word_as(node),
                                crate::word_as(unsatisfied),
                                crate::word_as(node.addr())
                            )
                        );
                    }
                    list = engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_d990,
                        crate::env::trap::next_trigger(e, crate::word_as(list))
                    );
                }
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_4f10,
                    crate::ai::run_009948f0::fn_00994f10(
                        e,
                        crate::word_as(this),
                        crate::word_as(controller),
                        crate::word_as(goal),
                        crate::word_as(node.addr()),
                        crate::word_as(make_debug_window)
                    )
                )
                .into_ret()
                .u32()
            });
            if plan != 0 {
                return plan;
            }
            e.vcall(goal, 0x4, &args![controller, p + 0x205c]);
        }
        index = index.wrapping_add(1);
    }
    0
}

// Typed from 00994f10
/// Unnamed in the engine map (`thiscall`, `RET 0x10`): searches a plan for `goal` from the
/// node `start`; 0 at once when the node has no unsatisfied state. Resets the search
/// (`006a7c40`), starts it from the node's key (`fn_009950a0`) with the address of the
/// `start` argument and 0.0 (`006b8ec0`), and runs it (`00996420`) into a node array and
/// a link array (0x14-byte stack locals, `009964c0`/`009965c0`). When links were found a
/// plan is made (`operator new(0x18)`, `00993db0` with `controller`, `goal`, both arrays
/// and the world state at `+0x205c`; null when the allocation fails). With
/// `make_debug_window` a debug window is made too (`operator new(0x3c)`, `009959f0`; the
/// pointer is not kept). The search is reset again and the arrays destroyed
/// (`00996660`, `00996560`). Returns the plan.
pub fn fn_00994f10(
    e: &mut Engine,
    this: Ptr,
    controller: u32,
    goal: u32,
    start: u32,
    make_debug_window: u8,
) -> u32 {
    if e.mem.u32(start + 0xdc) == 0 {
        return 0;
    }
    let p = this.addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7c40,
        crate::pathing::navmesh_search::search_reset(e, crate::word_as(this))
    );
    // The `start` argument's own stack slot, whose address the search is given.
    e.with_stack(0x2c, |e, frame| {
        let start_slot = frame.addr();
        let nodes = frame.addr() + 0x4;
        let links = frame.addr() + 0x18;
        e.mem.set_u32(start_slot, start);
        let key = typed_call!(
            crate::ai::FAMILY,
            0x0099_50a0,
            crate::ai::operations::query(e, crate::word_as(this), crate::word_as(start_slot))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_8ec0,
            crate::pathing::info_search::add_start_node(
                e,
                crate::word_as(this),
                crate::word_as(key),
                crate::word_as(start_slot),
                crate::word_as(0.0f32.to_bits())
            )
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_64c0,
            crate::ai::components::combatplanner_construct(e, crate::word_as(nodes))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_65c0,
            crate::ai::components::combatplanner_construct_2(e, crate::word_as(links))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_6420,
            crate::ai::combat_coordination::build_action_plan(
                e,
                crate::word_as(this),
                crate::word_as(nodes),
                crate::word_as(links),
                crate::word_as(0u32)
            )
        );
        let mut plan = 0u32;
        if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, links)) != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x18u32))
            )
            .into_ret()
            .u32();
            plan = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_3db0,
                    crate::ai::run_00993d60::fn_00993db0(
                        e,
                        crate::word_as(block),
                        crate::word_as(controller),
                        crate::word_as(goal),
                        crate::word_as(nodes),
                        crate::word_as(links),
                        crate::word_as(p + 0x205c)
                    )
                )
                .addr()
            };
        }
        if make_debug_window != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(0x3cu32))
            )
            .into_ret()
            .u32();
            if block != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0099_59f0,
                    crate::ai::operations::combatplanner_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(this),
                        crate::word_as(plan),
                        crate::word_as(nodes)
                    )
                );
            }
        }
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_7c40,
            crate::pathing::navmesh_search::search_reset(e, crate::word_as(this))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_6660,
            crate::ai::components::bs_simple_array_destruct_2(e, crate::word_as(links))
        );
        typed_call!(
            crate::ai::FAMILY,
            0x0099_6560,
            crate::ai::components::bs_simple_array_destruct(e, crate::word_as(nodes))
        );
        plan
    })
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0099_4a90, fn_00994a90(Ptr) -> u32),
        entry!(0x0099_4bd0, fn_00994bd0(Ptr, u32, u8) -> u32),
        entry!(0x0099_4f10, fn_00994f10(Ptr, u32, u32, u32, u8) -> u32),
    ]
}
