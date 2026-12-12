//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = e.call(0x0040_3e20, &args![setting]).u32();
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(value)))
}

fn component_item_setting_has_flag(e: &mut Engine, item: u32, mask: u32) -> bool {
    let setting = e.call(0x0082_5c00, &args![item]).u32();
    e.call(0x0040_3e60, &args![setting, mask]).bool()
}

fn component_item_associated_form(e: &mut Engine, item: u32) -> u32 {
    let setting = e.call(0x0082_5c00, &args![item]).u32();
    e.call(0x005f_5f80, &args![setting]).u32()
}

fn component_array_element(e: &mut Engine, array: Ptr, index: u32) -> u32 {
    const FIELD_4: u32 = 4;
    e.call(0x0045_34f0, &args![array, index]);
    let size = e.mem.u32(array.addr() + FIELD_4);
    index
        .wrapping_mul(size)
        .wrapping_add(e.mem.u32(array.addr()))
}

fn component_targets_the_player(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    let target = e.call(0x0059_bb30, &args![this]).u32();
    let reference = e.vcall(target, SLOT, &args![]).u32();
    reference == e.mem.u32(PLAYER)
}

fn component_set_flag(e: &mut Engine, this: Ptr, bit: u32, on: bool) {
    const FIELD_1C: u32 = 0x1c;
    let flags = e.mem.u32(this.addr() + FIELD_1C);
    let flags = if on { flags | bit } else { flags & (!bit) };
    e.mem.set_u32(this.addr() + FIELD_1C, flags);
}

// Typed from 0040df50
pub fn query_float_setting(e: &mut Engine) -> f32 {
    const FLOAT_SETTING: u32 = 0x011c_36d8;
    component_setting_float(e, FLOAT_SETTING)
}

// Typed from 0040df70
pub fn query_float_setting_2(e: &mut Engine) -> f32 {
    const FLOAT_SETTING: u32 = 0x011c_3664;
    component_setting_float(e, FLOAT_SETTING)
}

// Typed from 0040dfa0
pub fn check_add_effect_test_dynamic_cast(e: &mut Engine, first: u32, second: u32) -> bool {
    const ARGUMENT: u32 = 0x0002_0000;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    const ARGUMENT_2: u32 = 0x0001_0000;
    if (first == 0) || (second == 0) {
        return false;
    }
    if component_item_setting_has_flag(e, first, ARGUMENT)
        && component_item_setting_has_flag(e, second, ARGUMENT)
    {
        let first_form = component_item_associated_form(e, first);
        let second_form = component_item_associated_form(e, second);
        let first_biped = e
            .call(
                0x00ec_43fb,
                &args![
                    first_form,
                    0u32,
                    TYPE_TES_FORM,
                    TYPE_TES_BIPED_MODEL_FORM,
                    0u32
                ],
            )
            .u32();
        let second_biped = e
            .call(
                0x00ec_43fb,
                &args![
                    second_form,
                    0u32,
                    TYPE_TES_FORM,
                    TYPE_TES_BIPED_MODEL_FORM,
                    0u32
                ],
            )
            .u32();
        if (first_biped != 0) && (second_biped != 0) {
            return e
                .call(0x0048_0ad0, &args![first_biped, second_biped])
                .bool();
        }
    }
    component_item_setting_has_flag(e, first, ARGUMENT_2)
        && component_item_setting_has_flag(e, second, ARGUMENT_2)
}

// Typed from 00685e20
pub fn bstempeffectgeometrydecal_update(e: &mut Engine, this: Ptr, index: u32, out: u32) {
    let element = component_array_element(e, this, index);
    let word = e.mem.u32(element);
    e.mem.set_u32(out, word);
}

// Typed from 00687d40
#[allow(clippy::too_many_arguments)]
pub fn bstempeffectgeometrydecal_invoke_word_at_8(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    let count = e.call(0x004a_8ae0, &args![source]).u16();
    let second = e.call(0x0059_bb30, &args![source]).u32();
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, source)
    );
    e.call(
        0x00a8_55f0,
        &args![this, first, second, u32::from(count), a, b, c, d, f],
    );
}

// Typed from 0081bd30
pub fn magic_hit_effect_get_save_size(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u16 {
    const STEP: u16 = 4;
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x72;
    let mut size = 0u16;
    size = size.wrapping_add(STEP);
    size = size.wrapping_add(1);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if e.call(0x008d_f040, &args![manager]).u8() >= LIMIT {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 0081e830
pub fn magicprojectile_query_mobile_object_save_size(
    e: &mut Engine,
    this: Ptr,
    argument: u32,
) -> u16 {
    const STEP: u16 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x48;
    const LIMIT_2: u8 = 0x64;
    let mut size = e.call(0x0093_1ff0, &args![this, argument]).u16();
    size = size
        .wrapping_add(STEP)
        .wrapping_add(STEP)
        .wrapping_add(STEP);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(0x008d_f040, &args![save_load]).u8() >= LIMIT {
        size = size.wrapping_add(STEP);
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(0x008d_f040, &args![save_load]).u8() >= LIMIT_2 {
        size = size.wrapping_add(STEP);
    }
    size
}

// Typed from 00821dd0
pub fn magic_shader_hit_effect_get_save_size(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u16 {
    const STEP: u16 = 4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x37;
    let mut size = e.call(0x0081_bd30, &args![this, first, second]).u16();
    size = size.wrapping_add(STEP);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if e.call(0x008d_f040, &args![save_load]).u8() >= LIMIT {
        size = size.wrapping_add(1).wrapping_add(STEP);
    }
    size
}

// Typed from 008226f0
pub fn bs_simple_array_particle_shader_property_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        e.call(0x0082_2560, &args![this]);
        if (flags & 1) != 0 {
            e.call(0x0040_1030, &args![this]);
        }
        this
    }
}

// Typed from 00822720
pub fn bs_simple_array_ni_av_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        e.call(0x0082_25b0, &args![this]);
        if (flags & 1) != 0 {
            e.call(0x0040_1030, &args![this]);
        }
        this
    }
}

// Typed from 00822750
pub fn bs_simple_array_char_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    {
        e.call(0x0082_2630, &args![this]);
        if (flags & 1) != 0 {
            e.call(0x0040_1030, &args![this]);
        }
        this
    }
}

// Typed from 00825810
pub fn night_eye_effect_start(e: &mut Engine, this: Ptr) {
    e.call(0x0080_4cb0, &args![this, 1.0f32.to_bits()]);
    e.call(0x0082_c000, &args![this]);
    if component_targets_the_player(e, this) {
        e.call(0x0082_5990, &[]);
    }
}

// Typed from 00825860
pub fn night_eye_effect_finish(e: &mut Engine, this: Ptr) {
    e.call(0x0082_c810, &args![this]);
    if component_targets_the_player(e, this) {
        e.call(0x0082_5990, &[]);
    }
}

// Typed from 00826b40
pub fn reanimateeffect_set(e: &mut Engine, this: Ptr, on: bool) {
    const ARGUMENT: u32 = 2;
    component_set_flag(e, this, ARGUMENT, on);
}

// Typed from 00826b90
pub fn reanimateeffect_set_2(e: &mut Engine, this: Ptr, on: bool) {
    const ARGUMENT: u32 = 4;
    component_set_flag(e, this, ARGUMENT, on);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_df50, query_float_setting() -> f32),
        entry!(0x0040_df70, query_float_setting_2() -> f32),
        entry!(0x0040_dfa0, check_add_effect_test_dynamic_cast(u32, u32) -> bool),
        entry!(0x0068_5e20, bstempeffectgeometrydecal_update(Ptr, u32, u32)),
        entry!(
            0x0068_7d40,
            bstempeffectgeometrydecal_invoke_word_at_8(Ptr, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0081_bd30, magic_hit_effect_get_save_size(Ptr, u32, u32) -> u16),
        entry!(0x0081_e830, magicprojectile_query_mobile_object_save_size(Ptr, u32) -> u16),
        entry!(0x0082_1dd0, magic_shader_hit_effect_get_save_size(Ptr, u32, u32) -> u16),
        entry!(0x0082_26f0, bs_simple_array_particle_shader_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_2720, bs_simple_array_ni_av_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_2750, bs_simple_array_char_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0082_5810, night_eye_effect_start(Ptr)),
        entry!(0x0082_5860, night_eye_effect_finish(Ptr)),
        entry!(0x0082_6b40, reanimateeffect_set(Ptr, bool)),
        entry!(0x0082_6b90, reanimateeffect_set_2(Ptr, bool)),
    ]
}
