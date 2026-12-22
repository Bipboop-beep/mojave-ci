use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The global pointer of the object whose +0x34 is the interior cell and
/// whose +8 is the grid of exterior cells (`011dea10`).
const CELL_OWNER: u32 = 0x011d_ea10;
/// The object whose +4 word is the grid size (`011c63cc`); the report covers
/// the cells within half of it, at most two cells around the centre.
const GRID_SETTING: u32 = 0x011c_63cc;
/// The global map whose entries the walk callback counts (`011c5c40`).
const WALKED_TABLE: u32 = 0x011c_5c40;
/// Start of the 16-entry table of five words, and its stride.
const COUNTER_TABLE: u32 = 0x0118_8694;
const COUNTER_ENTRY_SIZE: u32 = 0x14;
const COUNTER_ENTRY_COUNT: i32 = 16;
/// Offsets inside a table entry.
const ENTRY_FIRST_WORD: u32 = 0;
const ENTRY_SECOND_WORD: u32 = 4;
const ENTRY_SKIP_FLAG: u32 = 0xc;

/// The counter index whose value is added to the second total.
const TOTAL_COUNTER: u32 = 9;
/// Size of a `BGSSceneInfo`, of a `BGSTextureUseMap` and of a list head.
const SCENE_INFO_SIZE: u32 = 0x48;
const TEXTURE_USE_MAP_SIZE: u32 = 0x14;
const LIST_HEAD_SIZE: u32 = 8;
/// Virtual slot that the table's first two words are passed to.
const SLOT_TABLE_WORD_RECEIVER: u32 = 0x14;

// Typed from 004a8b40
/// The callback `CollectSceneDataRecursive` calls for an object `key`.
pub fn fn_004a8b40(e: &mut Engine, key: u32, delta: u32, counter_slot: Ptr) {
    let (found, flag) = e.with_stack(1, |e, flag| {
        let found = typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c850,
            crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
                e,
                crate::word_as(WALKED_TABLE),
                crate::word_as(key),
                crate::word_as(flag)
            )
        )
        .into_ret()
        .bool();
        (found, e.mem.u8(flag.addr()))
    });
    if found && flag != 0 {
        return;
    }
    let counter = e.mem.u32(counter_slot.addr());
    let total = e.mem.u32(counter).wrapping_add(delta);
    e.mem.set_u32(counter, total);
    typed_call!(
        crate::save::FAMILY,
        0x0084_d310,
        crate::save::global_data::fn_0084d310(
            e,
            crate::word_as(WALKED_TABLE),
            crate::word_as(key),
            crate::word_as(1)
        )
    );
}

// Typed from 004a8fe0
/// For each of the sixteen table entries calls the virtual function at slot `0x14` of the object
/// `0044f560` returns, first with the entry's first word and then with its second word.
pub fn fn_004a8fe0(e: &mut Engine) {
    for index in 0..COUNTER_ENTRY_COUNT as u32 {
        let entry = COUNTER_TABLE + index * COUNTER_ENTRY_SIZE;
        let receiver = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_f560,
            crate::cell_refs::operations::modelloader_read_global_5(e)
        )
        .addr();
        let word = e.mem.u32(entry + ENTRY_FIRST_WORD);
        e.vcall(receiver, SLOT_TABLE_WORD_RECEIVER, &args![word]);
        let receiver = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_f560,
            crate::cell_refs::operations::modelloader_read_global_5(e)
        )
        .addr();
        let word = e.mem.u32(entry + ENTRY_SECOND_WORD);
        e.vcall(receiver, SLOT_TABLE_WORD_RECEIVER, &args![word]);
    }
}

/// Builds the scene info of one cell and queues it: a new `BGSSceneInfo`
/// (null when the allocation fails), its associated form, the scene data
/// collected from the cell's 3D node, the finish step and the texture use of
/// the node, and the pointer put at the head of `list`. The interior path finishes
/// the scene info before the texture use, the exterior path after
/// (`finish_first`).
fn queue_cell(
    e: &mut Engine,
    texture_map: Ptr,
    list: Ptr,
    cell: u32,
    with_addons: u8,
    finish_first: bool,
) {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(SCENE_INFO_SIZE))
    )
    .into_ret()
    .u32();
    let scene_info = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x004a_7c40,
            crate::forms::lifecycle::bgs_scene_info_construct(e, crate::word_as(block))
        )
        .addr()
    };
    typed_call!(
        crate::ai::FAMILY,
        0x008d_8040,
        crate::ai::records::low_process_set_generic_location(
            e,
            crate::word_as(scene_info),
            crate::word_as(cell)
        )
    );
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, crate::word_as(cell))
    )
    .into_ret()
    .u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8230,
        crate::forms::scene_info::collect_from_node(
            e,
            crate::word_as(scene_info),
            crate::word_as(node),
            crate::word_as(with_addons as u32),
            crate::word_as(0)
        )
    );
    if finish_first {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_7d20,
            crate::forms::scene_info::count_cell(
                e,
                crate::word_as(scene_info),
                crate::word_as(cell)
            )
        );
    }
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, crate::word_as(cell))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::forms::FAMILY,
        0x004a_a3a0,
        crate::forms::operations::update(
            e,
            crate::word_as(texture_map),
            crate::word_as(node),
            crate::word_as(cell),
            crate::word_as(0)
        )
    );
    if !finish_first {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_7d20,
            crate::forms::scene_info::count_cell(
                e,
                crate::word_as(scene_info),
                crate::word_as(cell)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), scene_info);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

/// The report's call of `004a8fe0` at `0x4A8BE6`.
fn report_reads_budgets(e: &mut Engine) {
    typed_call!(
        crate::forms::FAMILY,
        0x004a_8fe0,
        crate::forms::run_004a8b00::fn_004a8fe0(e)
    );
}

// Typed from 004a8bb0
/// Builds the scene-data report of the cells around the player.
pub fn fn_004a8bb0(
    e: &mut Engine,
    total_size: Ptr,
    total_count: Ptr,
    add_textures: u8,
    with_addons: u8,
) {
    e.mem.set_f32(total_size.addr(), 0.0);
    e.mem.set_f32(total_count.addr(), 0.0);
    report_reads_budgets(e);
    let texture_map = Ptr::new(e.mem.alloc(TEXTURE_USE_MAP_SIZE));
    typed_call!(
        crate::forms::FAMILY,
        0x004a_8f50,
        crate::forms::lifecycle::ni_t_map_construct(e, crate::word_as(texture_map))
    );
    e.with_stack(LIST_HEAD_SIZE, |e, list| {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
        );
        let owner = e.global::<u32>(CELL_OWNER);
        if typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(owner))
        )
        .into_ret()
        .u32()
            != 0
        {
            let owner = e.global::<u32>(CELL_OWNER);
            let cell = typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            queue_cell(e, texture_map, list, cell, with_addons, true);
        } else {
            let grid = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(GRID_SETTING))
            )
            .into_ret()
            .u32();
            let half = e.mem.u32(grid) >> 1;
            let reach = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(half as i32),
                    crate::word_as(2i32)
                )
            )
            .into_ret()
            .i32();
            let first = half.wrapping_sub(reach as u32);
            let reach = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(half as i32),
                    crate::word_as(2i32)
                )
            )
            .into_ret()
            .i32();
            let last = (reach as u32).wrapping_add(half);
            let mut outer = first;
            while outer <= last {
                let mut inner = first;
                while inner <= last {
                    let owner = e.global::<u32>(CELL_OWNER);
                    let slot = typed_call!(
                        crate::game_update::FAMILY,
                        0x0045_7050,
                        crate::game_update::tes_helpers::grid_cell(
                            e,
                            crate::word_as(owner),
                            crate::word_as(outer),
                            crate::word_as(inner)
                        )
                    )
                    .into_ret()
                    .u32();
                    let cell = e.mem.u32(slot);
                    if cell != 0 {
                        queue_cell(e, texture_map, list, cell, with_addons, false);
                    }
                    inner = inner.wrapping_add(1);
                }
                outer = outer.wrapping_add(1);
            }
        }
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let scene_info = e.mem.u32(slot);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(list))
            );
            let count = typed_call!(
                crate::forms::FAMILY,
                0x004a_7cf0,
                crate::forms::component_queries::bgssceneinfo_get_limit(
                    e,
                    crate::word_as(scene_info),
                    crate::word_as(TOTAL_COUNTER)
                )
            )
            .into_ret()
            .u32();
            let sum = (x87_step(count as f64) + e.mem.f32(total_count.addr()) as f64).value();
            e.mem.set_f32(total_count.addr(), to_float(sum));
            for index in 0..COUNTER_ENTRY_COUNT {
                let skip = e
                    .mem
                    .u8(COUNTER_TABLE + index as u32 * COUNTER_ENTRY_SIZE + ENTRY_SKIP_FLAG);
                if skip == 0 {
                    let part = e
                        .inline_helper()
                        .call(0x004a_8f70, &args![scene_info, index])
                        .f32();
                    let sum = (x87_step(part as f64) + e.mem.f32(total_size.addr()) as f64).value();
                    e.mem.set_f32(total_size.addr(), to_float(sum));
                }
            }
            if scene_info != 0 {
                e.vcall(scene_info, 0, &args![1]);
            }
        }
        if add_textures != 0 {
            let size = typed_call!(
                crate::forms::FAMILY,
                0x004a_a890,
                crate::forms::run_004aa340::fn_004aa890(e, crate::word_as(texture_map))
            )
            .into_ret()
            .u32();
            let sum = (x87_step(size as f64) + e.mem.f32(total_count.addr()) as f64).value();
            e.mem.set_f32(total_count.addr(), to_float(sum));
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(e, crate::word_as(WALKED_TABLE))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
    });
    typed_call!(
        crate::forms::FAMILY,
        0x004a_a340,
        crate::forms::operations::tex_user_data_destruct(e, crate::word_as(texture_map))
    );
    e.mem.free(texture_map.addr());
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_8b40, fn_004a8b40(u32, u32, Ptr)),
        entry!(0x004a_8bb0, fn_004a8bb0(Ptr, Ptr, u8, u8)),
        entry!(0x004a_8fe0, fn_004a8fe0()),
    ]
}
