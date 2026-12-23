//! Object fields and shared component operations.

use engine_core::{args, entry, AbiFn, Engine, Ptr};
fn component_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    f32::from_bits(engine_core::x87::x87_quiet_bits(e.mem.u32(value)))
}

fn component_item_setting_has_flag(e: &mut Engine, item: u32, mask: u32) -> bool {
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(mask)
        )
    )
}

fn component_item_associated_form(e: &mut Engine, item: u32) -> u32 {
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(item))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(setting))
    )
}

pub(crate) fn component_array_element(e: &mut Engine, array: Ptr, index: u32) -> u32 {
    const FIELD_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(array), crate::word_as(index))
    );
    let size = e.mem.u32(array.addr() + FIELD_4);
    index
        .wrapping_mul(size)
        .wrapping_add(e.mem.u32(array.addr()))
}

fn component_targets_the_player(e: &mut Engine, this: Ptr) -> bool {
    const SLOT: u32 = 4;
    const PLAYER: u32 = 0x011d_ea3c;
    let target = crate::forms::unplaced_a_005::read_word_24(e, this);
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
pub fn associated_items_match(e: &mut Engine, first: u32, second: u32) -> bool {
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
pub fn pack_skinned_positions(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    f: u32,
) {
    let count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8ae0,
        crate::forms::actor_base_data::fatigue(e, crate::word_as(source))
    );
    let second = crate::forms::unplaced_a_005::read_word_24(e, source);
    let first = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, source)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_55f0,
        crate::dispatch::unplaced_b_g2::skin_instance_deform(
            e,
            crate::word_as(this),
            first,
            second,
            u32::from(count),
            a,
            b,
            c,
            d,
            f
        )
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
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= LIMIT
    {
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
    let mut size = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1ff0,
        crate::ai::mobile_object::save_size(e, crate::word_as(this), crate::word_as(argument))
    );
    size = size
        .wrapping_add(STEP)
        .wrapping_add(STEP)
        .wrapping_add(STEP);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT
    {
        size = size.wrapping_add(STEP);
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT_2
    {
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
    let mut size = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_bd30,
        crate::magic::components::magic_hit_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    size = size.wrapping_add(STEP);
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT
    {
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
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2560,
            crate::magic::operations::bs_simple_array_particle_shader_property_destructor(
                e,
                crate::word_as(this)
            )
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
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
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_25b0,
            crate::magic::operations::bs_simple_array_ni_av_object_destructor(
                e,
                crate::word_as(this)
            )
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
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
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2630,
            crate::magic::lifecycle::magicshaderhiteffect_destruct(e, crate::word_as(this))
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 00825810
pub fn night_eye_effect_start(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4cb0,
        crate::magic::active_effect::fn_00804cb0(
            e,
            crate::word_as(this),
            crate::word_as(1.0f32.to_bits())
        )
    );
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c000, crate::magic::effect_updates::value_modifier_effect_start(e, crate::word_as(this)); registers this);
    if component_targets_the_player(e, this) {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_5990,
            crate::magic::effect_processing::night_eye_effect_apply_visual_effect(e)
        );
    }
}

// Typed from 00825860
pub fn night_eye_effect_finish(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c810, crate::magic::effect_updates::value_modifier_effect_finish(e, crate::word_as(this)); registers this);
    if component_targets_the_player(e, this) {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_5990,
            crate::magic::effect_processing::night_eye_effect_apply_visual_effect(e)
        );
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
        entry!(0x0040_dfa0, associated_items_match(u32, u32) -> bool),
        entry!(0x0068_5e20, bstempeffectgeometrydecal_update(Ptr, u32, u32)),
        entry!(
            0x0068_7d40,
            pack_skinned_positions(Ptr, u32, u32, u32, u32, u32, u32)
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
