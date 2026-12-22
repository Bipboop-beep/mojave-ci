//! The memory manager's "free one level" handler (`00866a90`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// Counter of the "free more memory" rounds in progress (`011de70c`);
/// level 0 clears it and level 7/8 count it up to `MAX_ROUNDS`.
const ROUNDS: u32 = 0x011d_e70c;
/// A round counter at or above this ends the rounds.
const MAX_ROUNDS: u32 = 0x3a98;
/// The object `0044edb0` is called on (a global pointer).
const COMPARE_OBJECT: u32 = 0x011d_ea0c;
/// The object most level handlers call methods on (a global pointer).
const LEVEL_OBJECT: u32 = 0x011d_ea10;
/// The global pointer whose object `00866da0`/`00866dc0`/`00866de0` are
/// called on in levels 7 and 8.
const ARRAY_OWNER: u32 = 0x0120_2d98;
/// The object level 4 and level 5 test with `0078d200`.
const QUERY_OBJECT: u32 = 0x011f_11a0;
/// The memory manager's word at `+0x134` that level 7/8 sets to 6.
const MANAGER_STATE: u32 = 0x134;

/// The first call every level handler makes, then compared with
/// `0044edb0` on the object at `011dea0c`: whether the two agree.
fn same_as_compare_object(e: &mut Engine) -> bool {
    let first = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    )
    .into_ret()
    .u32();
    let compare_object = e.global::<u32>(COMPARE_OBJECT);
    let second = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(compare_object))
    )
    .into_ret()
    .u32();
    first == second
}

/// Calls `00866da0` on the owner's element, then when it equals the result
/// of `0040fc90` clears it with `00866dc0` and `00866de0`: the body of one
/// of the two blocks of levels 7 and 8. Each of the three calls loads the
/// owner from `01202d98` again (`00866c49`, `00866c61`, `00866c6e` for
/// element 0; `00866c7b`, `00866c93`, `00866ca0` for element 1).
fn reset_array_element(e: &mut Engine, index: u32) {
    let owner = e.global::<u32>(ARRAY_OWNER);
    let current = typed_call!(
        crate::main_unit::FAMILY,
        0x0086_6da0,
        crate::main_unit::components::appmemory_get(
            e,
            crate::word_as(Ptr::<()>::new(owner)),
            crate::word_as(index)
        )
    )
    .into_ret()
    .u32();
    let expected = typed_call!(
        crate::dispatch::FAMILY,
        0x0040_fc90,
        crate::dispatch::refs::current_thread(e)
    )
    .into_ret()
    .u32();
    if current == expected {
        let owner = e.global::<u32>(ARRAY_OWNER);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_6dc0,
            crate::main_unit::components::appmemory_query(
                e,
                crate::word_as(Ptr::<()>::new(owner)),
                crate::word_as(index)
            )
        );
        let owner = e.global::<u32>(ARRAY_OWNER);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_6de0,
            crate::main_unit::components::appmemory_query_2(
                e,
                crate::word_as(Ptr::<()>::new(owner)),
                crate::word_as(index)
            )
        );
    }
}

/// The part of levels 7 and 8 that runs when `0040fc90` and `0044edb0` do
/// not agree: sets the manager's state word to 6 and, until `MAX_ROUNDS`
/// rounds have run, resets both array elements and takes one round
/// (returning the decremented level); afterwards it sets the flag.
fn unsynchronized_round(e: &mut Engine, this: Ptr, level: u32, flag: Ptr) -> u32 {
    e.mem.set_u32(this.addr().wrapping_add(MANAGER_STATE), 6);
    if e.global::<u32>(ROUNDS) < MAX_ROUNDS {
        reset_array_element(e, 0);
        reset_array_element(e, 1);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fca0,
            crate::dispatch::forward::forward_sleep_import(e, crate::word_as(1u32))
        );
        let rounds = e.global::<u32>(ROUNDS);
        e.set_global(ROUNDS, rounds.wrapping_add(1));
        level.wrapping_sub(1)
    } else {
        if e.mem.u8(flag.addr()) == 0 {
            e.mem.set_u8(flag.addr(), 1);
        }
        level
    }
}

/// The end of levels 4 and 5 (`with_query`) and all of level 3: when asked,
/// first the `0078d200` test on the object at `011f11a0`; then `00c459d0(1)`.
fn level_four_tail(e: &mut Engine, with_query: bool) {
    if with_query {
        let query = typed_call!(
            crate::interface::FAMILY,
            0x0078_d200,
            crate::interface::methods::loadingmenu_test_current_thread_id(
                e,
                crate::word_as(QUERY_OBJECT)
            )
        )
        .into_ret()
        .u8();
        if query != 0 {
            typed_call!(
                crate::garbage::FAMILY,
                0x0086_8d70,
                crate::garbage::collect::garbage_collector_clear_all(e, crate::word_as(1u32))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fba0,
                crate::dispatch::refs::unlock(e, crate::word_as(QUERY_OBJECT))
            );
        }
    }
    typed_call!(
        crate::garbage::FAMILY,
        0x00c4_59d0,
        crate::garbage::deferred::flush(e, crate::word_as(1u32))
    );
}

// Typed from 00866a90
/// Frees memory, level by level (0 to 8), and answers the next level; 5, 7 and 8 can ask for the
/// same again. Sets the byte at `flag`; the first stack word is never read.
pub fn fn_00866a90(e: &mut Engine, this: Ptr, _unused_0: u32, mut level: u32, flag: Ptr) -> u32 {
    e.mem.set_u8(flag.addr(), 1);
    let same = same_as_compare_object(e);
    match level {
        0 => {
            e.set_global(ROUNDS, 0u32);
            if same {
                let object = e.global::<u32>(LEVEL_OBJECT);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2490,
                    crate::game_update::tes_cells::clean_up_unused_textures(
                        e,
                        crate::word_as(object),
                        crate::word_as(0u32)
                    )
                );
            }
        }
        1 => {
            let scrap_heap = e.call(0x0086_6d10, &args![]).u32();
            e.call(0x00aa_5c80, &args![scrap_heap]);
        }
        2 => {
            let object = typed_call!(
                crate::facegen::FAMILY,
                0x0065_2110,
                crate::facegen::manager::get_model_cache(e)
            )
            .into_ret()
            .u32();
            if object != 0 {
                let object = typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_2110,
                    crate::facegen::manager::get_model_cache(e)
                )
                .into_ret()
                .u32();
                let ready = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0052_9ea0,
                    crate::cell_refs::fields::imagespacemodifierinstance_read_u8_at_20(
                        e,
                        crate::word_as(object)
                    )
                )
                .into_ret()
                .u8();
                if ready != 0 {
                    let pair_begin = typed_call!(
                        crate::facegen::FAMILY,
                        0x0065_2160,
                        crate::facegen::manager::try_lock(e)
                    )
                    .into_ret()
                    .u8();
                    if pair_begin != 0 {
                        let state = typed_call!(
                            crate::facegen::FAMILY,
                            0x0065_2130,
                            crate::facegen::manager::lock_depth(e)
                        )
                        .into_ret()
                        .u32();
                        if state == 1 {
                            let object = typed_call!(
                                crate::facegen::FAMILY,
                                0x0065_2110,
                                crate::facegen::manager::get_model_cache(e)
                            )
                            .into_ret()
                            .u32();
                            typed_call!(
                                crate::facegen::FAMILY,
                                0x0065_0a30,
                                crate::facegen::unplaced_a_009::model_map_cleanup(
                                    e,
                                    crate::word_as(object),
                                    crate::word_as(0u32)
                                )
                            );
                        }
                        typed_call!(
                            crate::facegen::FAMILY,
                            0x0065_2190,
                            crate::facegen::manager::unlock(e)
                        );
                    }
                }
            }
        }
        3 => level_four_tail(e, false),
        4 => level_four_tail(e, true),
        5 => {
            if same {
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_9190,
                    crate::garbage::collector::fn_00869190(e, crate::word_as(0u32))
                );
                // 00866b67, 00866b88, 00866b95: each call loads the object
                // from `011dea10` again.
                let object = e.global::<u32>(LEVEL_OBJECT);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_3a80,
                    crate::game_update::tes_buffers::unload_one(e, crate::word_as(object))
                )
                .into_ret()
                .u8()
                    != 0
                {
                    level = level.wrapping_sub(1);
                } else {
                    let object = e.global::<u32>(LEVEL_OBJECT);
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_39a0,
                        crate::game_update::tes_helpers::reset(
                            e,
                            crate::word_as(object),
                            crate::word_as(1u32),
                            crate::word_as(0u32)
                        )
                    );
                }
                let object = e.global::<u32>(LEVEL_OBJECT);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_2490,
                    crate::game_update::tes_cells::clean_up_unused_textures(
                        e,
                        crate::word_as(object),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_9190,
                    crate::garbage::collector::fn_00869190(e, crate::word_as(1u32))
                );
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8d70,
                    crate::garbage::collect::garbage_collector_clear_all(e, crate::word_as(1u32))
                );
                level_four_tail(e, true);
            }
        }
        6 => {
            if same {
                e.call(0x00aa_7030, &[]);
            }
        }
        7 => {
            if e.mem.u8(flag.addr()) == 0 && same {
                e.mem.set_u8(flag.addr(), 1);
            } else if !same {
                level = unsynchronized_round(e, this, level, flag);
            }
        }
        8 if !same => {
            level = unsynchronized_round(e, this, level, flag);
        }
        _ => {}
    }
    level.wrapping_add(1)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0086_6a90, fn_00866a90(Ptr, u32, u32, Ptr) -> u32)]
}
