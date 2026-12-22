//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 005b5d20
pub fn tesscriptfunctions_test_process_lists(e: &mut Engine) -> bool {
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(PROCESS_LISTS))
    );
    true
}

// Typed from 005b6d20
pub fn tesscriptfunctions_read_global(e: &mut Engine) -> bool {
    const SAVE_LOAD_GAME: u32 = 0x011d_df38;
    let singleton = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8e70,
        crate::save::game::fn_00848e70(
            e,
            crate::word_as(singleton),
            engine_core::Ptr::new(0),
            engine_core::Ptr::new(0)
        )
    );
    true
}

// Typed from 005b76d0
pub fn tesscriptfunctions_test_sky_get_instance(e: &mut Engine) -> bool {
    let sky = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0046_dd00,
        crate::game_update::cell_frame::sky_instance(e)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_bc50,
        crate::magic::records::magic_hit_effect_clear_target(e, crate::word_as(sky))
    );
    true
}

// Typed from 005b9220
pub fn tes_read_global(e: &mut Engine) -> bool {
    const GLOBAL_0011DEA10: u32 = 0x011d_ea10;
    let tes = e.mem.u32(GLOBAL_0011DEA10);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6a60,
        crate::game_update::tes_helpers::cell_or_grid_query(e, crate::word_as(tes))
    );
    true
}

// Typed from 005b9500
pub fn tes_read_global_2(e: &mut Engine) -> bool {
    const GLOBAL_0011DEA10: u32 = 0x011d_ea10;
    let tes = e.mem.u32(GLOBAL_0011DEA10);
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_6aa0,
        crate::game_update::tes_helpers::toggle_cell_setting(e, crate::word_as(tes))
    );
    true
}

// Typed from 005b9520
pub fn tesscriptfunctions_test_interface_toggle_safe_zone(e: &mut Engine) -> bool {
    const ARGUMENT_1: u32 = 2;
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_38e0,
        crate::interface::interface_cpp::interface_toggle_safe_zone(e, crate::word_as(ARGUMENT_1))
    );
    true
}

// Typed from 005b9ed0
pub fn tesscriptfunctions_test(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_4a40,
        crate::scripts::commands::fn_005d4a40(e)
    );
    true
}

// Typed from 005bfd40
pub fn tesscriptfunctions_test_interface_action(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_5a60,
        crate::interface::interface_cpp::fn_00705a60(e)
    );
    true
}

// Typed from 005c1a00
pub fn tesscriptfunctions_initialize_field_654(e: &mut Engine, this: Ptr, value: u32, flag: u8) {
    const OFFSET_654: u32 = 0x654;
    const OFFSET_658: u32 = 0x658;
    e.mem.set_u32(this.addr() + OFFSET_654, value);
    e.mem.set_u8(this.addr() + OFFSET_658, flag);
}

// Typed from 005c4210
pub fn tesscriptfunctions_initialize_field_64c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD_64C: u32 = 0x64c;
    const FIELD_64A: u32 = 0x64a;
    e.mem.set_u8(this.addr() + FIELD_64C, value);
    e.mem.set_u8(this.addr() + FIELD_64A, value);
}

// Typed from 005c5420
pub fn tesscriptfunctions_query_random_object(e: &mut Engine) -> f32 {
    let object = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6c00,
        crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
    )
    .addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_ff60,
        crate::scene::unplaced_a_004::rng_unit(e, crate::word_as(object))
    )
}

// Typed from 005c5a20
pub fn tesscriptfunctions_test_shader_manager_dump(e: &mut Engine) -> bool {
    const PRINT_CALLBACK: u32 = 0x005c_5a00;
    let previous = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_5a50,
        crate::scripts::fields::tesscriptfunctions_read_callback_global(e)
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_5a60,
        crate::scripts::fields::tesscriptfunctions_write_callback_global(
            e,
            crate::word_as(PRINT_CALLBACK)
        )
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_57d0,
        crate::shader::manager::refresh_shaders(e)
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005c_5a60,
        crate::scripts::fields::tesscriptfunctions_write_callback_global(
            e,
            crate::word_as(previous)
        )
    );
    true
}

// Typed from 005d8280
pub fn tesscriptfunctions_test_radio_update(e: &mut Engine) -> bool {
    engine_core::typed_call!(crate::audio::FAMILY, 0x0083_2ad0, crate::audio::radio::fallout_radio_update(e, 1u8); words 1u32);
    true
}

// Typed from 005d8790
pub fn tesscriptfunctions_test_2(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004e_0870,
        crate::forms::methods::initialize_globals(e)
    );
    true
}

// Typed from 005d8920
pub fn tesscriptfunctions_test_3(e: &mut Engine) -> bool {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004d_efb0,
        crate::scene::unplaced_a_004::splatter_reset(e)
    );
    true
}

// Typed from 005d8b10
pub fn tesscriptfunctions_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FUNCTOR_BASE_VTABLE: u32 = 0x0103_cf5c;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), FUNCTOR_BASE_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 005dd560
pub fn tes_npc_clear_head(e: &mut Engine, this: Ptr) {
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C8: u32 = 0x1c8;
    let cleared = e
        .call(0x0066_b0d0, &args![this.addr() + FIELD_1C4, 0u32])
        .u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(
            e,
            crate::word_as(this.addr() + FIELD_1C8),
            crate::word_as(cleared)
        )
    );
}

// Typed from 005dd590
pub fn tesscriptfunctions_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0x20;
    const ARGUMENT_3: u32 = 4;
    const ELEMENT_CONSTRUCT: u32 = 0x0044_9610;
    const ELEMENT_DESTRUCT: u32 = 0x0044_9680;
    const OFFSET_94: u32 = 0x94;
    const FIELD_A4: u32 = 0xa4;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_E4: u32 = 0xe4;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_84: u32 = 0x84;
    const OFFSET_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_90: u32 = 0x90;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D5: u32 = 0xd5;
    const FIELD_E0: u32 = 0xe0;
    const RECORD: u32 = 0xffff_ffff;
    let base = this.addr();
    e.call(
        0x00ec_782f,
        &args![
            base,
            ARGUMENT_2,
            ARGUMENT_3,
            ELEMENT_CONSTRUCT,
            ELEMENT_DESTRUCT
        ],
    );
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0370, crate::scripts::operations::tesscriptfunctions_construct_3(e, crate::word_as(base + OFFSET_94), crate::word_as(0u32), crate::word_as(1u32)); words base + OFFSET_94, 0u32, 1u32);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0430, crate::scripts::operations::tesscriptfunctions_construct_4(e, crate::word_as(base + FIELD_A4), crate::word_as(0u32), crate::word_as(1u32)); words base + FIELD_A4, 0u32, 1u32);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0490, crate::scripts::operations::tesscriptfunctions_construct_5(e, crate::word_as(base + FIELD_B4), crate::word_as(0u32), crate::word_as(1u32)); words base + FIELD_B4, 0u32, 1u32);
    engine_core::typed_call!(crate::scripts::FAMILY, 0x005e_0310, crate::scripts::operations::tesscriptfunctions_construct_2(e, crate::word_as(base + FIELD_C4), crate::word_as(0u32), crate::word_as(1u32)); words base + FIELD_C4, 0u32, 1u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_E4))
    );
    e.mem.set_u32(base + OFFSET_80, 0);
    e.mem.set_u32(base + OFFSET_84, 0);
    e.mem.set_f32(base + OFFSET_88, 0.0);
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + OFFSET_90, 0);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(
            e,
            crate::word_as(base + OFFSET_94)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(
            e,
            crate::word_as(base + FIELD_A4)
        )
    );
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(
            e,
            crate::word_as(base + FIELD_B4)
        )
    );
    e.mem.set_u8(base + FIELD_D4, 0);
    e.mem.set_u8(base + FIELD_D5, 0);
    e.mem.set_u32(base + FIELD_E0, RECORD);
    this
}

// Typed from 005e0190
pub fn tesscriptfunctions_query_message_set_text(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c3_3170,
        crate::dispatch::object_callbacks::initialize_setting_key(
            e,
            crate::word_as(this),
            crate::word_as(text)
        )
    );
    this
}

// Typed from 005e02e0
pub fn tesscriptfunctions_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_d3e8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    let pointer = e.mem.u32(this.addr() + OFFSET_4);
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, crate::word_as(pointer))
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005b_5d20, tesscriptfunctions_test_process_lists() -> bool),
        entry!(0x005b_6d20, tesscriptfunctions_read_global() -> bool),
        entry!(0x005b_76d0, tesscriptfunctions_test_sky_get_instance() -> bool),
        entry!(0x005b_9220, tes_read_global() -> bool),
        entry!(0x005b_9500, tes_read_global_2() -> bool),
        entry!(0x005b_9520, tesscriptfunctions_test_interface_toggle_safe_zone() -> bool),
        entry!(0x005b_9ed0, tesscriptfunctions_test() -> bool),
        entry!(0x005b_fd40, tesscriptfunctions_test_interface_action() -> bool),
        entry!(
            0x005c_1a00,
            tesscriptfunctions_initialize_field_654(Ptr, u32, u8)
        ),
        entry!(
            0x005c_4210,
            tesscriptfunctions_initialize_field_64c(Ptr, u8)
        ),
        entry!(0x005c_5420, tesscriptfunctions_query_random_object() -> f32),
        entry!(0x005c_5a20, tesscriptfunctions_test_shader_manager_dump() -> bool),
        entry!(0x005d_8280, tesscriptfunctions_test_radio_update() -> bool),
        entry!(0x005d_8790, tesscriptfunctions_test_2() -> bool),
        entry!(0x005d_8920, tesscriptfunctions_test_3() -> bool),
        entry!(0x005d_8b10, tesscriptfunctions_construct(Ptr) -> Ptr),
        entry!(0x005d_d560, tes_npc_clear_head(Ptr)),
        entry!(0x005d_d590, tesscriptfunctions_construct_2(Ptr) -> Ptr),
        entry!(0x005e_0190, tesscriptfunctions_query_message_set_text(Ptr, u32) -> Ptr),
        entry!(0x005e_02e0, tesscriptfunctions_destruct(Ptr)),
    ]
}
