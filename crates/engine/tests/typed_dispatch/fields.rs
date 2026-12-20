//! Leaf methods with nonzero neighbors around each field and distinct input words.
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::dispatch::{fields, DISPATCH};

fn object(e: &mut Engine, size: u32) -> u32 {
    let base = e.mem.alloc(size);
    for i in (0..size).step_by(4) {
        e.mem.set_u32(base + i, 0x9284_6b19 + i);
    }
    base
}

#[test]
fn menu() {
    Diff::new(entry!(0x00a0_bae0, fields::tile_special_bounds_check(Ptr, u32, u32) -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x9021_4323, 0x5533_1113])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a0_e750, fields::current_line(Ptr, i32) -> i32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = object(e, 0x2290);
            vec![this, c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_1860, fields::set_current_line(Ptr, i32, i32)))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let this = object(e, 0x2290);
            vec![this, c.word(0), 0x5533_1113]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00a1_e720,
        fields::store_map_item(Ptr, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let node = object(e, 0x120);
        vec![0x1234_5678, node, 0x5533_1113, 0x7755_4422]
    })
    .run()
    .assert_same();
}

#[test]
fn services() {
    Diff::new(entry!(0x00af_23d0, fields::init_award_pair(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2c40, fields::dlc_ready(u32) -> u8))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2d20, fields::utility_ready() -> u8))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_2f60, fields::clear_save_word(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3000, fields::set_save_word(u32, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3120, fields::destroy_system_utility(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3420, fields::destroy_message_dialog(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_35c0, fields::destroy_strings(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_38d0, fields::init_cache_drive(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3900, fields::destroy_cache_drive(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3980, fields::init_game_data(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x850);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_39c0, fields::destroy_game_data(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3a40, fields::init_disc_boot(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3a80, fields::destroy_disc_boot(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3b20, fields::init_system_info(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3b50, fields::destroy_system_info(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00af_3b80, fields::reset_system_info(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn files() {
    Diff::new(entry!(0x00b0_0880, fields::init_package(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_08b0, fields::set_package_word(Ptr, u32) -> Ptr))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_0970, fields::set_package_global(u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.map(0x011f_8000, 0x1000);
            e.mem.set_u32(0x011f_8250, 0x1122_3344);
            vec![0x1234_5678]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b0_1c40, fields::set_file_flag(Ptr, u8)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0xa7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b0_1cf0,
        fields::file_cache_slot_2c(Ptr, u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .setup(|_, _| {
        vec![
            0x1234_5678,
            0x9021_4323,
            0x5533_1113,
            0x7755_4422,
            0x3355_2121,
        ]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b0_29a0, fields::init_cache_entry(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3d60, fields::open_settings(Ptr, u32) -> bool))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_3d80, fields::close_settings(Ptr) -> bool))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn lighting() {
    Diff::new(entry!(0x00b4_f5d0, fields::second_accumulator() -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.mem.set_u32(0x011f_95f0, 0x1122_3344);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_4620, fields::init_pointer(Ptr)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_7fc0, fields::distant_lod_status(Ptr, u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x9021_4323, 0x5533_1113, 0x7755_4422])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0330, fields::extra_lighting_enabled() -> u32))
        .family(&DISPATCH)
        .inputs(&[
            Input::Flag,
            Input::Flag,
            Input::Of(&[0x10, 0x30]),
            Input::Of(&[u32::MAX, 1, 2]),
        ])
        .setup(|e, c| {
            e.map(0x011f_9000, 0x1000);
            e.mem.set_u8(0x011f_9427, c.word(0) as u8);
            e.mem.set_u32(0x011f_95e4, c.word(1));
            e.mem.set_u8(0x011f_91d8, c.word(2) as u8);
            e.mem.set_u32(0x011f_91c0, c.word(3));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_0d70, fields::set_shader_word(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b6_3bd0,
        fields::set_accumulator_item(u32, u32, u32, u8)
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let target = object(e, 0x120);
        vec![0x1234_5678, target, 0x5533_1113, 0xa7]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00b6_71d0, fields::set_clamp_mode(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_71e0, fields::lighting_count(Ptr) -> u16))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_71f0, fields::lighting_index(Ptr) -> u16))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_7260, fields::lighting_texture(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            let array = object(e, 16);
            e.mem.set_u32(this + 0xb4, array);
            vec![this, 2, 3]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_7280, fields::first_texture(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            let array = object(e, 16);
            e.mem.set_u32(this + 0xac, array);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b6_d120, fields::shadow_texture(Ptr) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_88c0, fields::init_persistent_list(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_6050, fields::distant_tree_declaration(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323, 0x5533_1113]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_79d0, fields::set_tree_flag(Ptr, u8)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0xa7]
        })
        .run()
        .assert_same();
}

#[test]
fn effects() {
    Diff::new(entry!(0x00ba_4250, fields::set_effect_word(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4260, fields::set_effect_flag(Ptr, u8)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0xa7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d4d0, fields::hdr_active(Ptr) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let this = object(e, 0x120);
            e.map(0x011f_9000, 0x1000);
            e.mem.set_u8(0x011f_941e, c.word(0) as u8);
            e.mem.set_u32(this + 0x6c, c.word(1));
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d4f0, fields::set_hdr_data(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00bc_2b20,
        fields::set_texture_word(Ptr, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let this = object(e, 0x120);
        vec![this, 0x9021_4323, 0x5533_1113, 0x7755_4422]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00bc_4980, fields::set_beam_state(Ptr, u32, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323, 0x5533_1113]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5470, fields::set_shader_state(Ptr, u32, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323, 0x5533_1113]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_3340, fields::effect_active(Ptr) -> u8))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.mem.set_u32(0x0120_23f0, 0x1122_3344);
            vec![0x1234_5678]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_36e0, fields::set_effect_data(Ptr, u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x9021_4323]
        })
        .run()
        .assert_same();
}

#[test]
fn records() {
    Diff::new(entry!(0x00a9_9940, fields::integers_extra_data_rtti() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a9_9c60, fields::integer_extra_data_rtti() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_27b0, fields::effect_record_a() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_87b0, fields::effect_record_b() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_1d30, fields::decal_record(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_7d60, fields::tile_shader_property_rtti() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_8170, fields::tile_shader_record() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_1f90, fields::bolt_shader_property_rtti() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_29d0, fields::bolt_shader_record() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_2bc0, fields::texture_record() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_4970, fields::beam_shader_record(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bc_5440, fields::fog_shader_record(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_2c30, fields::pass_record(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_4560, fields::environment_record() -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00bd_5460, fields::lighting_record(Ptr) -> Ptr))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678])
        .run()
        .assert_same();
}

#[test]
fn scene() {
    Diff::new(entry!(0x00c1_f4e0, fields::set_modifier_active(Ptr, u8)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0xa7]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_be40, fields::message_v_send(u32, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x9021_4323, 0x5533_1113])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_be50, fields::message_ready() -> bool))
        .family(&DISPATCH)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_5820, fields::set_time_budget(u32)))
        .family(&DISPATCH)
        .setup(|e, _| {
            e.map(0x011a_f000, 0x1000);
            e.mem.set_u32(0x011a_f758, 0x1122_3344);
            vec![0x1234_5678]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c4_6230, fields::clear_handle(Ptr)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this]
        })
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c4_f420,
        fields::copy_portal_sides(Ptr, Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let this = object(e, 0x120);
        let clone = object(e, 0x120);
        e.mem.set_u32(clone + 0xfc, 0);
        e.mem.set_u32(clone + 0x100, 0);
        vec![this, clone, 0x5533_1113]
    })
    .run()
    .assert_same();
    Diff::new(entry!(0x00c5_0ec0, fields::find_child_index(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .inputs(&[Input::Of(&[0, 3]), Input::Of(&[7, 11, 29, 37])])
        .setup(|e, c| {
            let this = object(e, 0x120);
            let array = e.mem.alloc(12);
            for (offset, value) in [(0, 7), (4, 11), (8, 29)] {
                e.mem.set_u32(array + offset, value);
            }
            e.mem.set_u32(this + 0xa0, array);
            e.mem.set_u16(this + 0xa8, c.word(0) as u16);
            vec![this, c.word(1)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_dcb0, fields::set_texture_index(Ptr, u16)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            vec![this, 0x1234]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c5_ede0, fields::texture_buffer_entry(Ptr, u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            let array = object(e, 16);
            e.mem.set_u32(this + 0x10, array);
            vec![this, 3]
        })
        .run()
        .assert_same();
}

#[test]
fn keys() {
    Diff::new(entry!(0x00c3_f650, fields::key_bucket(Ptr, u32, u32) -> u32))
        .family(&DISPATCH)
        .setup(|e, _| {
            let this = object(e, 0x120);
            e.mem.set_u32(this + 8, 13);
            vec![this, 0x9021_4323, 0x5533_1113]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f670, fields::key_word_pair(Ptr, u32, u32) -> u64))
        .family(&DISPATCH)
        .setup(|_, _| vec![0x1234_5678, 0x9021_4323, 0x5533_1113])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_f690, fields::store_key(Ptr, u32, u32, Ptr)))
        .family(&DISPATCH)
        .setup(|e, _| {
            let out = object(e, 0x120);
            vec![0x1234_5678, 0x9021_4323, 0x5533_1113, out]
        })
        .run()
        .assert_same();
}
