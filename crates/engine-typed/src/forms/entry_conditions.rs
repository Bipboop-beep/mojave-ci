use super::components::{component_setting, component_setting_pointer, component_store_constant};
use crate::native::Real;
use engine_core::x87::x87_step;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_delete_swap_map(e: &mut Engine, swap: u32, material: u32) {
    const STEP: u32 = 4;
    const SLOT: u32 = 0;
    let map = e.mem.u32(swap + material * STEP);
    if map != 0 {
        e.vcall(map, SLOT, &args![1u32]);
    }
    e.mem.set_u32(swap + material * STEP, 0);
}

fn component_cast_texture_set(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_BGS_TEXTURE_SET: u32 = 0x0118_7788;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_BGS_TEXTURE_SET),
            0u32
        )
    )
}

fn component_as_caravan_money(e: &mut Engine, form: Ptr) -> u32 {
    const TYPE_TES_FORM_DESCRIPTOR: u32 = 0x0118_3028;
    const TYPE_CARAVAN_MONEY: u32 = 0x0118_c5e4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM_DESCRIPTOR),
            crate::word_as(TYPE_CARAVAN_MONEY),
            0u32
        )
    )
}

fn component_positive_or_default(e: &mut Engine, this: Ptr, offset: u32, default: u32) -> f32 {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    let bits = e.mem.u32(this.addr() + offset);
    let chosen = if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits)))
        > e.mem.f64(ZERO_DOUBLE)
    {
        bits
    } else {
        e.mem.u32(default)
    };
    f32::from_bits(engine_core::x87::x87_quiet_bits(chosen))
}

fn component_swap_saved_data(e: &mut Engine, base: u32) {
    const STEP: u32 = 0x2c;
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_80a0, crate::forms::record_loaders::swap_skill(e, Ptr::new(base.wrapping_add(STEP))); inline);
    }
}

fn component_actor_value_owner(actor: Ptr) -> Ptr {
    const ACTOR_VALUE_OWNER: u32 = 0xa4;
    if actor.is_null() {
        Ptr::<()>::NULL
    } else {
        Ptr::<()>::new(actor.addr().wrapping_add(ACTOR_VALUE_OWNER))
    }
}

fn component_setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = component_setting_pointer(e, setting);
    e.mem.u32(at)
}

fn component_scale_by_setting(e: &mut Engine, value: u32, setting: u32) -> u32 {
    let bits = component_setting_bits(e, setting);
    crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(bits)))
        .wide(),
    )
    .to_bits()
}

fn component_grow_factor_last(e: &mut Engine, out: u32, factor: u32, setting: u32) {
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(out)),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(factor)))
    .wide();
    let value = component_setting_bits(e, setting);
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value),
    ))) * crate::native::Main24::narrow(product))
    .wide();
    let sum = (crate::native::Main24::narrow(product)
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(out))))
    .wide();
    e.mem.set_u32(out, crate::native::to_float(sum).to_bits());
}

fn component_cast_use_weapon(e: &mut Engine, other: Ptr) -> u32 {
    const TYPE_TES_PACKAGE_DATA: u32 = 0x0119_bdec;
    const TYPE_TES_USE_WEAPON_PACKAGE_DATA: u32 = 0x0119_bf00;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_PACKAGE_DATA),
            crate::word_as(TYPE_TES_USE_WEAPON_PACKAGE_DATA),
            0u32
        )
    )
}

fn component_wait_differs(e: &mut Engine, mine: u32, theirs: u32) -> bool {
    const WAIT_TOLERANCE: u32 = 0x0103_1148;
    let difference = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(mine),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(theirs)))
        .wide(),
    )
    .to_bits();
    let size = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_8860, crate::magic::effect_setting::float_abs(e, crate::word_as(difference)); registers difference).f64();
    let tolerance = e.mem.f64(WAIT_TOLERANCE);
    size > tolerance
}

// Typed from 0058e250
pub fn record_words_0058_e250_invoke_swap_word(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    for offset in [
        FIELD_0, FIELD_14, FIELD_1C, FIELD_20, FIELD_4, FIELD_8, FIELD_C, FIELD_18, FIELD_24,
        FIELD_28, FIELD_2C, FIELD_30, FIELD_34,
    ] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 0058e450
pub fn bgs_impact_data_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const DATA_OFFSET: u32 = 0x30;
    const DATA_SIZE: u32 = 0x18;
    const FIELD_54: u32 = 0x54;
    const CHUNK_DODT: u32 = 0x5444_4f44;
    const FIELD_48: u32 = 0x48;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    const FIELD_4C: u32 = 0x4c;
    const CHUNK_SNAM: u32 = 0x4d41_4e53;
    const FIELD_50: u32 = 0x50;
    const CHUNK_NAM1: u32 = 0x314d_414e;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_91d0,
        crate::forms::components::tes_model_save(
            e,
            crate::word_as(base + FIELD_18),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT)
        )
    );
    let data = base + DATA_OFFSET;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_e3a0,
            crate::forms::actor_forms::invoke_swap_word(e, crate::word_as(data))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(DATA_SIZE)
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_e3a0,
            crate::forms::actor_forms::invoke_swap_word(e, crate::word_as(data))
        );
    }
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0058_de80, crate::forms::fields::test_bit_0_at_44_2(e, crate::word_as(this)); registers this).u8() == 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0059_3320, crate::forms::decal_data::save(e, crate::word_as(base + FIELD_54), crate::word_as(CHUNK_DODT)));
    }
    for (offset, chunk) in [
        (FIELD_48, CHUNK_DNAM),
        (FIELD_4C, CHUNK_SNAM),
        (FIELD_50, CHUNK_NAM1),
    ] {
        let form = e.mem.u32(base + offset);
        if form != 0 {
            let id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, form)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(chunk), crate::word_as(id))
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0058e790
pub fn query_value_address(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_40: u32 = 0x40;
    const MODE_0_SOURCE: u32 = 0x011c_dde0;
    const MODE_1_SOURCE: u32 = 0x011c_d538;
    const CASE: u32 = 2;
    const MODE_2_SOURCE: u32 = 0x011c_d3b4;
    let source = match e.mem.u32(this.addr() + FIELD_40) {
        0 => MODE_0_SOURCE,
        1 => MODE_1_SOURCE,
        CASE => MODE_2_SOURCE,
        _ => {
            return 0;
        }
    };
    let address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(source))
    );
    e.mem.u32(address)
}

// Typed from 0058e8f0
pub fn bgsimpactdataset_get_case(_e: &mut Engine, material: u32) -> u32 {
    const CASE: u32 = 0xa;
    const CASE_2: u32 = 0x13;
    const VALUE: u32 = 7;
    const CASE_3: u32 = 2;
    const CASE_4: u32 = 0x12;
    const CASE_5: u32 = 3;
    const CASE_6: u32 = 0x18;
    const VALUE_2: u32 = 3;
    const CASE_7: u32 = 4;
    const VALUE_3: u32 = 2;
    const CASE_8: u32 = 6;
    const CASE_9: u32 = 7;
    const VALUE_4: u32 = 6;
    const CASE_10: u32 = 8;
    const VALUE_5: u32 = 8;
    const CASE_11: u32 = 9;
    const CASE_12: u32 = 0xc;
    const CASE_13: u32 = 0x1e;
    const CASE_14: u32 = 0x1f;
    const VALUE_6: u32 = 5;
    const CASE_15: u32 = 0x10;
    const CASE_16: u32 = 0x11;
    const CASE_17: u32 = 0x16;
    const CASE_18: u32 = 0x17;
    const CASE_19: u32 = 0x19;
    const CASE_20: u32 = 0x1c;
    const CASE_21: u32 = 0x1d;
    const VALUE_7: u32 = 9;
    const VALUE_8: u32 = 4;
    match material {
        0 | CASE | CASE_2 => 0,
        1 => VALUE,
        CASE_3 | CASE_4 => 1,
        CASE_5 | CASE_6 => VALUE_2,
        CASE_7 => VALUE_3,
        CASE_8 | CASE_9 => VALUE_4,
        CASE_10 => VALUE_5,
        CASE_11 | CASE_12 | CASE_13 | CASE_14 => VALUE_6,
        CASE_15 | CASE_16 | CASE_17 | CASE_18 | CASE_19 | CASE_20 | CASE_21 => VALUE_7,
        _ => VALUE_8,
    }
}

// Typed from 0058f010
pub fn impact_swap_destruct(e: &mut Engine, this: Ptr) {
    const SWAP_MAPS: u32 = 0xc;
    for material in 0..SWAP_MAPS {
        component_delete_swap_map(e, this.addr(), material);
    }
}

// Typed from 00592450
pub fn initialize_data_construct(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 6;
    const TEXTURES: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const ARGUMENT: u32 = 0x18;
    let base = this.addr();
    for index in 0..COUNT {
        e.vcall((base + TEXTURES) + index * STEP, SLOT, &args![]);
    }
    e.mem.set_u32(base + FIELD_80, 0);
    e.mem.set_u16(base + FIELD_84, 0);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + FIELD_88),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 005924d0
pub fn clear_data_clear(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 6;
    const TEXTURES: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 4;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    let base = this.addr();
    for index in 0..COUNT {
        e.vcall((base + TEXTURES) + index * STEP, SLOT, &args![]);
    }
    let decal = e.mem.u32(base + FIELD_80);
    if decal != 0 {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007b_3fa0,
            crate::interface::methods::trivial_deleting_destructor(e, crate::word_as(decal), 1u32)
        );
    }
    e.mem.set_u16(base + FIELD_84, 0);
}

// Typed from 00592560
pub fn bgstextureset_update_delete(e: &mut Engine, this: Ptr, other: Ptr) {
    const COUNT: u32 = 6;
    const TEXTURES: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 8;
    const DECAL: u32 = 0x80;
    const ARGUMENT: u32 = 0x24;
    const FLAGS: u32 = 0x84;
    let source = component_cast_texture_set(e, other);
    if source == 0 {
        return;
    }
    let base = this.addr();
    for index in 0..COUNT {
        let texture = (base + TEXTURES) + index * STEP;
        e.vcall(texture, SLOT, &args![(source + TEXTURES) + index * STEP]);
    }
    if e.mem.u32(source + DECAL) == 0 {
        let decal = e.mem.u32(base + DECAL);
        if decal != 0 {
            engine_core::typed_call!(
                crate::interface::FAMILY,
                0x007b_3fa0,
                crate::interface::methods::trivial_deleting_destructor(
                    e,
                    crate::word_as(decal),
                    1u32
                )
            );
            e.mem.set_u32(base + DECAL, 0);
        }
    } else {
        if e.mem.u32(base + DECAL) == 0 {
            let memory = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
            )
            .addr();
            let decal = if memory == 0 {
                0u32
            } else {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0059_3240,
                    crate::forms::components::construct_4(e, crate::word_as(memory))
                )
                .addr()
            };
            e.mem.set_u32(base + DECAL, decal);
        }
        let theirs = e.mem.u32(source + DECAL);
        let mine = e.mem.u32(base + DECAL);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_32b0,
            crate::forms::methods::invoke_argument(e, crate::word_as(mine), crate::word_as(theirs))
        );
    }
    let flags = e.mem.u16(source + FLAGS);
    e.mem.set_u16(base + FLAGS, flags);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 005926f0
pub fn bgstextureset_test_decal_data_differs(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const COUNT: u32 = 6;
    const TEXTURES: u32 = 0x38;
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0xc;
    const DECAL: u32 = 0x80;
    const FLAGS: u32 = 0x84;
    let source = component_cast_texture_set(e, other);
    if source == 0 {
        return true;
    }
    let base = this.addr();
    for index in 0..COUNT {
        let texture = (base + TEXTURES) + index * STEP;
        if e.vcall(texture, SLOT, &args![(source + TEXTURES) + index * STEP])
            .bool()
        {
            return true;
        }
    }
    let theirs = e.mem.u32(source + DECAL);
    if theirs == 0 {
        if e.mem.u32(base + DECAL) != 0 {
            return true;
        }
    } else {
        let mine = e.mem.u32(base + DECAL);
        if mine == 0 {
            return true;
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_32e0,
            crate::forms::methods::test_memcmp(e, crate::word_as(mine), crate::word_as(theirs))
        ) {
            return true;
        }
    }
    if e.mem.u16(base + FLAGS) != e.mem.u16(source + FLAGS) {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    ) != 0)
}

// Typed from 00592e70
pub fn bs_shader_texture_set_query_string_characters(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 0x14;
    const CASE: u32 = 2;
    const VALUE_3: u32 = 0x2c;
    const CASE_2: u32 = 3;
    const VALUE_4: u32 = 0x38;
    const CASE_3: u32 = 4;
    const VALUE_5: u32 = 0x44;
    const CASE_4: u32 = 5;
    const VALUE_6: u32 = 0x20;
    let string = match index {
        0 => VALUE,
        1 => VALUE_2,
        CASE => VALUE_3,
        CASE_2 => VALUE_4,
        CASE_3 => VALUE_5,
        CASE_4 => VALUE_6,
        _ => {
            return 0;
        }
    };
    let text = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(this.addr() + string)
        )
    );
    if (text != 0) && (e.mem.u8(text) == 0) {
        0
    } else {
        text
    }
}

// Typed from 00593030
pub fn bgstextureset_invoke_set_string(e: &mut Engine, this: Ptr, index: u32, text: u32) {
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 0x14;
    const CASE: u32 = 2;
    const VALUE_3: u32 = 0x2c;
    const CASE_2: u32 = 3;
    const VALUE_4: u32 = 0x38;
    const CASE_3: u32 = 4;
    const VALUE_5: u32 = 0x44;
    const CASE_4: u32 = 5;
    const VALUE_6: u32 = 0x20;
    let field = match index {
        0 => VALUE,
        1 => VALUE_2,
        CASE => VALUE_3,
        CASE_2 => VALUE_4,
        CASE_3 => VALUE_5,
        CASE_4 => VALUE_6,
        _ => {
            return;
        }
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(this.addr() + field),
            crate::word_as(text)
        )
    );
}

// Typed from 00593370
pub fn decal_words_invoke_swap_word(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_20: u32 = 0x20;
    for offset in [
        FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_18, FIELD_10, FIELD_14, FIELD_20,
    ] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + offset),
                0u32
            )
        );
    }
}

// Typed from 005962e0
pub fn media_location_controller_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_88: u32 = 0x88;
    const FIELD_90: u32 = 0x90;
    const FIELD_98: u32 = 0x98;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_B0: u32 = 0xb0;
    const P_FACTION: u32 = 0x60;
    const FRAME_BYTES: u32 = 4;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const MISSING_REPUTATION: u32 = 0x0103_4248;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    for offset in [FIELD_88, FIELD_90, FIELD_98, FIELD_A0, FIELD_A8, FIELD_B0] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_6190,
            crate::forms::forms_016::media_location_controller_init_item_list(
                e,
                crate::word_as(this),
                crate::word_as(this.addr() + offset)
            );
            inline
        );
    }
    if e.mem.u32(this.byte_add(P_FACTION).addr()) != 0 {
        e.with_stack(FRAME_BYTES, |e, form_id| {
            let id = e.mem.u32(this.byte_add(P_FACTION).addr());
            e.mem.set_u32(form_id.addr(), id);
            let file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(-1))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(form_id),
                    crate::word_as(file)
                )
            );
            let id = e.mem.u32(form_id.addr());
            let handler = e.mem.u32(DATA_HANDLER);
            let faction = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1600,
                crate::forms::components::tes_data_handler_get_faction(
                    e,
                    crate::word_as(handler),
                    crate::word_as(id)
                )
            )
            .addr();
            e.mem.set_u32(this.byte_add(P_FACTION).addr(), faction);
            if e.mem.u32(this.byte_add(P_FACTION).addr()) == 0 {
                let missing = e.mem.u32(this.byte_add(P_FACTION).addr());
                e.call(0x005b_5e40, &args![MISSING_REPUTATION, missing]);
            }
        });
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0059afc0
pub fn tescaravan_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0103_49b4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0103_499c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0103_4978;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0103_4958;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0103_4944;
    const FIELD_78: u32 = 0x78;
    const VTABLE_6: u32 = 0x0103_4924;
    const FIELD_80: u32 = 0x80;
    const VTABLE_7: u32 = 0x0103_4910;
    const FIELD_8C: u32 = 0x8c;
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 0x0048_a490;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_78, VTABLE_6),
        (FIELD_80, VTABLE_7),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_b0e0,
        crate::forms::entry_conditions::tes_caravan_money_destruct(e, crate::word_as(this)); inline);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + FIELD_8C),
            crate::word_as(ARGUMENT),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b520,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
            e,
            crate::word_as(base + FIELD_80)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e7d0,
        crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + FIELD_78))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a1a0,
        crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + FIELD_68))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base + FIELD_3C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0059b0e0
pub fn tes_caravan_money_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_8C: u32 = 0x8c;
    const SLOT: u32 = 4;
    const FIELD_AC: u32 = 0xac;
    let base = this.addr();
    e.vcall(base + FIELD_8C, SLOT, &args![]);
    e.vcall(base + FIELD_AC, SLOT, &args![]);
}

// Typed from 0059b120
pub fn tes_caravan_money_construct(e: &mut Engine, this: Ptr) {
    const FIELD_8C: u32 = 0x8c;
    const SLOT: u32 = 0;
    const FIELD_AC: u32 = 0xac;
    let base = this.addr();
    e.vcall(base + FIELD_8C, SLOT, &args![]);
    e.vcall(base + FIELD_AC, SLOT, &args![]);
}

// Typed from 0059b1b0
pub fn tes_caravan_money_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_68: u32 = 0x68;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const FIELD_80: u32 = 0x80;
    const CHUNK_MOD2: u32 = 0x3244_4f4d;
    const CHUNK_MOD3: u32 = 0x3344_4f4d;
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(at + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(at + FIELD_3C),
            crate::word_as(CHUNK_MODL),
            crate::word_as(CHUNK_MODT),
            crate::word_as(CHUNK_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(at + FIELD_5C),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(at + FIELD_68),
            crate::word_as(CHUNK_MICO)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b560,
        crate::forms::methods::bgs_pickup_putdown_sounds_save(e, crate::word_as(at + FIELD_80))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );
    for (index, chunk) in [(0, CHUNK_MOD2), (1, CHUNK_MOD3)] {
        let model = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_b270,
            crate::forms::methods::save_get_step(e, crate::word_as(this), crate::word_as(index))
        )
        .addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_a520,
            crate::forms::file_records::tes_model_texture_swap_save(
                e,
                crate::word_as(model),
                crate::word_as(chunk),
                crate::word_as(CHUNK_MODT),
                crate::word_as(CHUNK_MODS)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0059b680
pub fn tes_caravan_money_invoke_copy_all_components(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_8C: u32 = 0x8c;
    const FIELD_AC: u32 = 0xac;
    const SLOT: u32 = 0x14;
    const SLOT_2: u32 = 0x18;
    let money = component_as_caravan_money(e, source);
    if money == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(money))
    );
    for (index, offset) in [(0, FIELD_8C), (1, FIELD_AC)] {
        let entry = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_b270,
            crate::forms::methods::save_get_step(
                e,
                crate::word_as(Ptr::<()>::new(money)),
                crate::word_as(index)
            )
        )
        .addr();
        let path = e.vcall(entry, SLOT, &args![]).u32();
        e.vcall(this.addr() + offset, SLOT_2, &args![path]);
    }
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(source)); registers source).u32();
    e.call(0x004f_15a0, &args![this, kind]);
}

// Typed from 0059b740
pub fn tes_caravan_money_test_compare_all_components(
    e: &mut Engine,
    this: Ptr,
    other: Ptr,
) -> bool {
    const FIELD_8C: u32 = 0x8c;
    const FIELD_AC: u32 = 0xac;
    const SLOT: u32 = 0x14;
    let money = component_as_caravan_money(e, other);
    if money == 0 {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(money)
        )
    ) != 0
    {
        return true;
    }
    for (index, offset) in [(0, FIELD_8C), (1, FIELD_AC)] {
        let entry = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_b270,
            crate::forms::methods::save_get_step(
                e,
                crate::word_as(Ptr::<()>::new(money)),
                crate::word_as(index)
            )
        )
        .addr();
        let theirs = e.vcall(entry, SLOT, &args![]).u32();
        let mine = e.vcall(this.addr() + offset, SLOT, &args![]).u32();
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(mine),
                crate::word_as(theirs)
            )
        ))
        .u32()
            != 0
        {
            return true;
        }
    }
    false
}

// Typed from 005e3020
pub fn tessound_invoke_swap_u32(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 4;
    const LIMIT: u32 = 8;
    const LIMIT_2: u32 = 0x18;
    const STRIDE: u32 = 2;
    const AT: u32 = 0x18;
    const AT_2: u32 = 0x1c;
    const AT_3: u32 = 0x20;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(base.wrapping_add(STEP)),
            0u32
        )
    );
    for at in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(base.wrapping_add(at)), 0u32)
        );
    }
    for at in [AT, AT_2, AT_3] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(base.wrapping_add(at)),
                0u32
            )
        );
    }
}

// Typed from 005ea2c0
pub fn bgsperk_destruct(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const MASK: u32 = 2;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 8;
    const ARGUMENT_2: u32 = 0x0068_08b0;
    let base = this.addr();
    if (flags & MASK) != 0 {
        let count = e.mem.u32(base.wrapping_sub(STEP));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(base),
                crate::word_as(ARGUMENT),
                crate::word_as(count),
                crate::word_as(ARGUMENT_2)
            )
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(base.wrapping_sub(STEP)))
            );
        }
        return base.wrapping_sub(STEP);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(base))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(base))
        );
    }
    base
}

// Typed from 005eba00
pub fn bgs_perk_is_perk_attainable(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    const FIELD_40: u32 = 0x40;
    const FIELD_1: u32 = 1;
    const LIMIT: u32 = 0x46;
    const FRAME_BYTES: u32 = 8;
    const FIELD_4: u32 = 4;
    let mut result = true;
    let mut index = 0u32;
    let mut item = e
        .call(0x0068_0f70, &args![this.addr() + FIELD_40, index])
        .u32();
    index += FIELD_1;
    while item != 0 {
        let data = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(item))
        );
        if u32::from(e.mem.u16(data)) == LIMIT {
            let value = e.with_stack(FRAME_BYTES, |e, out| {
                e.mem.set_f64(out.addr(), 0.0f64);
                let data = engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(item))
                );
                let parameter = e.mem.u32(data + FIELD_4);
                engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x0059_f3c0,
                    crate::scripts::conditions::script_get_is_sex_condition_function(
                        e,
                        crate::word_as(actor),
                        crate::word_as(parameter),
                        0u32,
                        crate::word_as(out)
                    )
                );
                e.mem.f64(out.addr())
            });
            result = value == 1.0f64;
        }
        item = e
            .call(0x0068_0f70, &args![this.addr() + FIELD_40, index])
            .u32();
        index += FIELD_1;
    }
    result
}

// Typed from 005ed790
pub fn initialize_offset_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const CONSTANT: u32 = 0x0101_77e8;
    const FIELD_4: u32 = 4;
    const CONSTANT_2: u32 = 0x0103_0ff0;
    const FIELD_8: u32 = 8;
    const CONSTANT_3: u32 = 0x0102_31a8;
    const FIELD_C: u32 = 0xc;
    const CONSTANT_4: u32 = 0x0101_df44;
    const FIELD_10: u32 = 0x10;
    const CONSTANT_5: u32 = 0x0101_e2bc;
    const FIELD_14: u32 = 0x14;
    const CONSTANT_6: u32 = 0x0101_7870;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const CONSTANT_7: u32 = 0x0101_b268;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const CONSTANT_8: u32 = 0x0101_81e8;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const VALUE: u32 = 0x2710;
    const FIELD_38: u32 = 0x38;
    const VALUE_2: u32 = 0x7530;
    let base = this.addr();
    for (offset, constant) in [
        (FIELD_0, CONSTANT),
        (FIELD_4, CONSTANT_2),
        (FIELD_8, CONSTANT_3),
        (FIELD_C, CONSTANT_4),
        (FIELD_10, CONSTANT_5),
        (FIELD_14, CONSTANT_6),
    ] {
        component_store_constant(e, base + offset, constant);
    }
    e.mem.set_f32(base + FIELD_18, 0.0f32);
    for (offset, constant) in [
        (FIELD_1C, CONSTANT_7),
        (FIELD_20, CONSTANT_7),
        (FIELD_24, CONSTANT_8),
        (FIELD_28, CONSTANT_8),
        (FIELD_2C, CONSTANT_7),
        (FIELD_30, CONSTANT_7),
    ] {
        component_store_constant(e, base + offset, constant);
    }
    e.mem.set_u32(base + FIELD_34, VALUE);
    e.mem.set_u32(base + FIELD_38, VALUE_2);
    this
}

// Typed from 005f5540
pub fn tes_challenge_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_38: u32 = 0x38;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_44: u32 = 0x44;
    const CHUNK_MICO: u32 = 0x4f43_494d;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_24: u32 = 0x24;
    const FIELD_54: u32 = 0x54;
    const ARGUMENT: u32 = 0x18;
    const FIELD_74: u32 = 0x74;
    const CHUNK_SNAM: u32 = 0x4d41_4e53;
    const FIELD_78: u32 = 0x78;
    const CHUNK_XNAM: u32 = 0x4d41_4e58;
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(at + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(at + FIELD_38),
            crate::word_as(CHUNK_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(at + FIELD_44),
            crate::word_as(CHUNK_MICO)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(at + FIELD_2C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(at + FIELD_24))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        e.inline_helper()
            .call(0x005f_5480, &args![Ptr::<()>::new(at + FIELD_54)]);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(at + FIELD_54),
            crate::word_as(ARGUMENT)
        )
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        e.inline_helper()
            .call(0x005f_5480, &args![Ptr::<()>::new(at + FIELD_54)]);
    }
    for (offset, chunk) in [(FIELD_74, CHUNK_SNAM), (FIELD_78, CHUNK_XNAM)] {
        let form = e.mem.u32(at + offset);
        if form != 0 {
            let id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, form)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(e, crate::word_as(chunk), crate::word_as(id))
            );
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005f6ed0
pub fn query_string_text(e: &mut Engine, this: Ptr) -> u16 {
    const STEP: u16 = 0x1c;
    const FIELD_18: u32 = 0x18;
    const FIELD_2C: u32 = 0x2c;
    let mut size = 0u16;
    size = size.wrapping_add(STEP);
    for offset in [FIELD_18, FIELD_2C] {
        size = size.wrapping_add(1);
        if (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(
                e,
                crate::word_as(this.addr() + offset)
            )
        )) != 0
        {
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(this.addr() + offset)
                )
            );
            let length = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(text))
            );
            size = size.wrapping_add(u16::from_le_bytes([
                length.to_le_bytes()[0],
                length.to_le_bytes()[1],
            ]));
        }
    }
    size
}

// Typed from 005f6f70
pub fn update_buffer_write(e: &mut Engine, this: Ptr) {
    const SAVE_BUFFER: u32 = 0x011d_e45c;
    const FIELD_44: u32 = 0x44;
    const ARGUMENT: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_2C: u32 = 0x2c;
    let buffer = e.mem.u32(SAVE_BUFFER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_44),
            crate::word_as(ARGUMENT)
        )
    );
    e.with_stack(FRAME_BYTES, |e, length| {
        for offset in [FIELD_18, FIELD_2C] {
            let string = this.addr() + offset;
            e.mem.set_u8(length.addr(), 0);
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(string))
            ) != 0
            {
                let text = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(string))
                );
                let count = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(text))
                );
                e.mem.set_u8(length.addr(), count.to_le_bytes()[0]);
            }
            let buffer = e.mem.u32(SAVE_BUFFER);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(length),
                    1u32
                )
            );
            let count = e.mem.u8(length.addr());
            if count != 0 {
                let text = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0040_8da0,
                    crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(string))
                );
                let buffer = e.mem.u32(SAVE_BUFFER);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_79b0,
                    crate::forms::operations::tessaveloadgame_invoke_memcpy(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(text),
                        u32::from(count)
                    )
                );
            }
        }
    });
}

// Typed from 005f7230
pub fn tescreature_tescreature(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_10C: u32 = 0x10c;
    const FIELD_114: u32 = 0x114;
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0104_8f5c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0104_8eec;
    const FIELD_64: u32 = 0x64;
    const VTABLE_3: u32 = 0x0104_8ed8;
    const FIELD_70: u32 = 0x70;
    const VTABLE_4: u32 = 0x0104_8ec4;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_5: u32 = 0x0104_8ea4;
    const FIELD_90: u32 = 0x90;
    const VTABLE_6: u32 = 0x0104_8e84;
    const FIELD_B0: u32 = 0xb0;
    const VTABLE_7: u32 = 0x0104_8e6c;
    const FIELD_B8: u32 = 0xb8;
    const VTABLE_8: u32 = 0x0104_8e58;
    const FIELD_C4: u32 = 0xc4;
    const VTABLE_9: u32 = 0x0104_8e44;
    const FIELD_D0: u32 = 0xd0;
    const VTABLE_10: u32 = 0x0104_8e30;
    const FIELD_DC: u32 = 0xdc;
    const VTABLE_11: u32 = 0x0104_8e0c;
    const FIELD_F4: u32 = 0xf4;
    const VTABLE_12: u32 = 0x0104_8df8;
    const FIELD_100: u32 = 0x100;
    const VTABLE_13: u32 = 0x0104_8dc8;
    const FIELD_104: u32 = 0x104;
    const VTABLE_14: u32 = 0x0104_8db4;
    const VTABLE_15: u32 = 0x0104_8d9c;
    const VTABLE_16: u32 = 0x0104_8d88;
    const ARGUMENT: u32 = 0x2b;
    const ARGUMENT_2: u32 = 0x32;
    const ARGUMENT_3: u32 = 2;
    const GLOBAL: u32 = 0x011c_3f2c;
    const GLOBAL_2: u32 = 0x011c_b550;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_75e0,
        crate::forms::entry_conditions::tesactorbase_tesactorbase(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fdc0,
        crate::forms::component_members::construct_attack_damage(
            e,
            crate::word_as(base + FIELD_10C)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9a60,
        crate::forms::component_parts::model_list_construct(e, crate::word_as(base + FIELD_114))
    );
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_64, VTABLE_3),
        (FIELD_70, VTABLE_4),
        (FIELD_7C, VTABLE_5),
        (FIELD_90, VTABLE_6),
        (FIELD_B0, VTABLE_7),
        (FIELD_B8, VTABLE_8),
        (FIELD_C4, VTABLE_9),
        (FIELD_D0, VTABLE_10),
        (FIELD_DC, VTABLE_11),
        (FIELD_F4, VTABLE_12),
        (FIELD_100, VTABLE_13),
        (FIELD_104, VTABLE_14),
        (FIELD_10C, VTABLE_15),
        (FIELD_114, VTABLE_16),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_7a40,
        crate::forms::actor_forms::tescreature_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ef50, crate::forms::ai_form::set_responsibility(e, crate::word_as(base + FIELD_90), crate::word_as(ARGUMENT_2), 0u8); words base + FIELD_90, ARGUMENT_2, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ee00, crate::forms::ai_form::set_aggression(e, crate::word_as(base + FIELD_90), 1u8, 0u8); words base + FIELD_90, 1u32, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eed0, crate::forms::ai_form::set_confidence(e, crate::word_as(base + FIELD_90), crate::word_as(ARGUMENT_3), 0u8); words base + FIELD_90, ARGUMENT_3, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ef00, crate::forms::ai_form::set_energy(e, crate::word_as(base + FIELD_90), crate::word_as(ARGUMENT_3), 0u8); words base + FIELD_90, ARGUMENT_3, 0u32);
    let checked = e.mem.u32(GLOBAL);
    if !(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_16b0,
        crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(checked))
    ) != 0)
    {
        let faction = e.mem.u32(GLOBAL_2);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_d800, crate::forms::actor_base_data::set_faction_rank(e, crate::word_as(base + FIELD_30), crate::word_as(faction), crate::word_as(0u32)); words base + FIELD_30, faction, 0u32);
    }
    this
}

// Typed from 005f7420
pub fn actor_value_owner_get_permanent_actor_float_value(
    e: &mut Engine,
    this: Ptr,
    value: u32,
) -> f32 {
    const SLOT: u32 = 4;
    const SLOT_2: u32 = 0x18;
    let base = e.vcall(this.addr(), SLOT, &args![value]).f64();
    let modifier = e.vcall(this.addr(), SLOT_2, &args![value]).f64();
    f32::from_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(modifier) + crate::native::Main24::narrow(base)).wide(),
        )
        .to_bits(),
    )
}

// Typed from 005f75e0
pub fn tesactorbase_tesactorbase(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_30: u32 = 0x30;
    const FIELD_64: u32 = 0x64;
    const FIELD_70: u32 = 0x70;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_90: u32 = 0x90;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_F4: u32 = 0xf4;
    const FIELD_100: u32 = 0x100;
    const FIELD_104: u32 = 0x104;
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0104_92ac;
    const VTABLE_2: u32 = 0x0104_923c;
    const VTABLE_3: u32 = 0x0104_9224;
    const VTABLE_4: u32 = 0x0104_9210;
    const VTABLE_5: u32 = 0x0104_91f0;
    const VTABLE_6: u32 = 0x0104_91d0;
    const VTABLE_7: u32 = 0x0104_91b8;
    const VTABLE_8: u32 = 0x0104_91a4;
    const VTABLE_9: u32 = 0x0104_9190;
    const VTABLE_10: u32 = 0x0104_917c;
    const VTABLE_11: u32 = 0x0104_9158;
    const VTABLE_12: u32 = 0x0104_9144;
    const VTABLE_13: u32 = 0x0104_9114;
    const VTABLE_14: u32 = 0x0104_9100;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_c700,
        crate::forms::actor_base_data::construct(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1610,
        crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(base + FIELD_64))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_bd10,
        crate::forms::operations::base_form_component_construct(e, crate::word_as(base + FIELD_70))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cfe0,
        crate::forms::component_parts::spell_list_construct(e, crate::word_as(base + FIELD_7C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_ec40,
        crate::forms::ai_form::construct(e, crate::word_as(base + FIELD_90))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_71d0,
        crate::forms::form_components::construct_health_form(e, crate::word_as(base + FIELD_B0))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_ff70,
        crate::forms::component_members::construct_attributes(e, crate::word_as(base + FIELD_B8))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f9c0,
        crate::forms::animation::construct(e, crate::word_as(base + FIELD_C4))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + FIELD_D0))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + FIELD_DC))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + FIELD_F4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_78e0,
        crate::forms::fields::tescreature_install_vtable(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_100))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + FIELD_104)
        )
    );
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_64, VTABLE_3),
        (FIELD_70, VTABLE_4),
        (FIELD_7C, VTABLE_5),
        (FIELD_90, VTABLE_6),
        (FIELD_B0, VTABLE_7),
        (FIELD_B8, VTABLE_8),
        (FIELD_C4, VTABLE_9),
        (FIELD_D0, VTABLE_10),
        (FIELD_DC, VTABLE_11),
        (FIELD_F4, VTABLE_12),
        (FIELD_100, VTABLE_13),
        (FIELD_104, VTABLE_14),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    this
}

// Typed from 005f7900
pub fn tes_creature_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0104_8f5c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0104_8eec;
    const FIELD_64: u32 = 0x64;
    const VTABLE_3: u32 = 0x0104_8ed8;
    const FIELD_70: u32 = 0x70;
    const VTABLE_4: u32 = 0x0104_8ec4;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_5: u32 = 0x0104_8ea4;
    const FIELD_90: u32 = 0x90;
    const VTABLE_6: u32 = 0x0104_8e84;
    const FIELD_B0: u32 = 0xb0;
    const VTABLE_7: u32 = 0x0104_8e6c;
    const FIELD_B8: u32 = 0xb8;
    const VTABLE_8: u32 = 0x0104_8e58;
    const FIELD_C4: u32 = 0xc4;
    const VTABLE_9: u32 = 0x0104_8e44;
    const FIELD_D0: u32 = 0xd0;
    const VTABLE_10: u32 = 0x0104_8e30;
    const FIELD_DC: u32 = 0xdc;
    const VTABLE_11: u32 = 0x0104_8e0c;
    const FIELD_F4: u32 = 0xf4;
    const VTABLE_12: u32 = 0x0104_8df8;
    const FIELD_100: u32 = 0x100;
    const VTABLE_13: u32 = 0x0104_8dc8;
    const FIELD_104: u32 = 0x104;
    const VTABLE_14: u32 = 0x0104_8db4;
    const FIELD_10C: u32 = 0x10c;
    const VTABLE_15: u32 = 0x0104_8d9c;
    const FIELD_114: u32 = 0x114;
    const VTABLE_16: u32 = 0x0104_8d88;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_64, VTABLE_3),
        (FIELD_70, VTABLE_4),
        (FIELD_7C, VTABLE_5),
        (FIELD_90, VTABLE_6),
        (FIELD_B0, VTABLE_7),
        (FIELD_B8, VTABLE_8),
        (FIELD_C4, VTABLE_9),
        (FIELD_D0, VTABLE_10),
        (FIELD_DC, VTABLE_11),
        (FIELD_F4, VTABLE_12),
        (FIELD_100, VTABLE_13),
        (FIELD_104, VTABLE_14),
        (FIELD_10C, VTABLE_15),
        (FIELD_114, VTABLE_16),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_7b80,
        crate::forms::operations::tescreature_destruct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9ae0,
        crate::forms::component_parts::model_list_destruct(e, crate::word_as(base + FIELD_114))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fdf0,
        crate::forms::component_members::destruct_attack_damage(
            e,
            crate::word_as(base + FIELD_10C)
        )
    );
    e.inline_helper().call(0x005f_77b0, &args![this]);
}

// Typed from 005fa180
pub fn tes_attack_damage_form_query_argument(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const ARGUMENT: u32 = 0x400;
    const STEP: u32 = 0x100;
    const LIMIT: u32 = 0x38;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6d70,
        crate::magic::effect_item_list::value_has_flag(
            e,
            crate::word_as(index),
            crate::word_as(ARGUMENT)
        )
    ) {
        return u32::from(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_8f70,
            crate::forms::creature::combat_skill(e, Ptr::new(this.addr().wrapping_sub(STEP)))
        ));
    }
    if index == LIMIT {
        return u32::from(e.vcall(this.addr() + FIELD_C, SLOT, &args![]).u16());
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0fb0,
        crate::forms::actor_base::get_actor_value(e, crate::word_as(this), crate::word_as(index))
    )
}

// Typed from 005fbeb0
pub fn tescreature_query_setting_value_address(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_154: u32 = 0x154;
    const SETTING_SOUND_LEVEL_0: u32 = 0x011c_dde0;
    const SETTING_SOUND_LEVEL_1: u32 = 0x011c_d538;
    const CASE: u32 = 2;
    const SETTING_SOUND_LEVEL_2: u32 = 0x011c_d3b4;
    let setting = match e.mem.u32(this.addr() + FIELD_154) {
        0 => SETTING_SOUND_LEVEL_0,
        1 => SETTING_SOUND_LEVEL_1,
        CASE => SETTING_SOUND_LEVEL_2,
        _ => {
            return 0;
        }
    };
    let value = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

// Typed from 005fc5f0
pub fn tes_actor_base_test_frame_bytes(e: &mut Engine, this: Ptr, npc: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    if npc.is_null()
        || (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
        ) == 0)
    {
        return false;
    }
    let listed = e.with_stack(FRAME_BYTES, |e, eyes_at| {
        e.mem.set_u32(eyes_at.addr(), this.addr());
        let part = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(npc))
        );
        let race = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3650,
            crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(part))
        )
        .addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(race),
                crate::word_as(eyes_at)
            )
        )
    });
    if !listed {
        return false;
    }
    match engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(npc))
    ))
    .u32()
    {
        0 => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_c530,
            crate::forms::methods::tes_eyes_get_offset_2(e, crate::word_as(this))
        ),
        1 => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_c590,
            crate::forms::methods::tes_eyes_get_offset_3(e, crate::word_as(this))
        ),
        _ => false,
    }
}

// Typed from 005fdfa0
pub fn tes_actor_base_test_actor(e: &mut Engine, this: Ptr, actor: Ptr) -> bool {
    const FRAME_BYTES: u32 = 4;
    if actor.is_null()
        || (engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(actor))
        ) == 0)
    {
        return false;
    }
    let suits = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), this.addr());
        let first = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(actor))
        );
        let second = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(first))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(second),
                crate::word_as(slot)
            )
        )
    });
    if !suits {
        return false;
    }
    match engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_0cc0,
        crate::forms::actor_base::get_sex(e, crate::word_as(actor))
    ))
    .u32()
    {
        0 => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_df60,
            crate::forms::fields::test_bit_1_at_48(e, crate::word_as(this))
        ),
        1 => engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_df80,
            crate::forms::fields::test_bit_2_at_48(e, crate::word_as(this))
        ),
        _ => false,
    }
}

// Typed from 005ff280
pub fn tes_idle_form_check_idle_file(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0x14;
    const ARGUMENT: u32 = 0x2e;
    const IDLE_FILE_EXTENSION: u32 = 0x0104_9fc4;
    let name = e.vcall(this.addr() + FIELD_18, SLOT, &args![]).u32();
    let dot = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(ARGUMENT))
    ))
    .addr();
    if dot == 0 {
        return false;
    }
    e.call(0x0040_4dc0, &args![dot, IDLE_FILE_EXTENSION]).u32() == 0
}

// Typed from 00601170
pub fn tesnpc_tesnpc(e: &mut Engine, this: Ptr) -> Ptr {
    const COMPONENT_RACE: u32 = 0x10c;
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0104_a2f4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0104_a284;
    const FIELD_64: u32 = 0x64;
    const VTABLE_3: u32 = 0x0104_a270;
    const FIELD_70: u32 = 0x70;
    const VTABLE_4: u32 = 0x0104_a25c;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_5: u32 = 0x0104_a23c;
    const FIELD_90: u32 = 0x90;
    const VTABLE_6: u32 = 0x0104_a21c;
    const FIELD_B0: u32 = 0xb0;
    const VTABLE_7: u32 = 0x0104_a204;
    const FIELD_B8: u32 = 0xb8;
    const VTABLE_8: u32 = 0x0104_a1f0;
    const FIELD_C4: u32 = 0xc4;
    const VTABLE_9: u32 = 0x0104_a1dc;
    const FIELD_D0: u32 = 0xd0;
    const VTABLE_10: u32 = 0x0104_a1c8;
    const FIELD_DC: u32 = 0xdc;
    const VTABLE_11: u32 = 0x0104_a1a4;
    const FIELD_F4: u32 = 0xf4;
    const VTABLE_12: u32 = 0x0104_a190;
    const FIELD_100: u32 = 0x100;
    const VTABLE_13: u32 = 0x0104_a160;
    const FIELD_104: u32 = 0x104;
    const VTABLE_14: u32 = 0x0104_a14c;
    const FIELD_10C: u32 = 0x10c;
    const VTABLE_15: u32 = 0x0104_a138;
    const FIELD_134: u32 = 0x134;
    const ARGUMENT: u32 = 0x20;
    const ARGUMENT_2: u32 = 4;
    const ARGUMENT_3: u32 = 0x0044_9610;
    const ARGUMENT_4: u32 = 0x0044_9680;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C8: u32 = 0x1c8;
    const FIELD_1CC: u32 = 0x1cc;
    const FIELD_1DC: u32 = 0x1dc;
    const FIELD_1FC: u32 = 0x1fc;
    const ARGUMENT_5: u32 = 0x2a;
    const COMPONENT_AI_FORM: u32 = 0x90;
    const ARGUMENT_6: u32 = 0x32;
    const ARGUMENT_7: u32 = 2;
    const I_FILE_OFFSET: u32 = 0x1e8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_75e0,
        crate::forms::entry_conditions::tesactorbase_tesactorbase(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b800,
        crate::forms::component_parts::race_form_construct(
            e,
            crate::word_as(base + COMPONENT_RACE)
        )
    );
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_64, VTABLE_3),
        (FIELD_70, VTABLE_4),
        (FIELD_7C, VTABLE_5),
        (FIELD_90, VTABLE_6),
        (FIELD_B0, VTABLE_7),
        (FIELD_B8, VTABLE_8),
        (FIELD_C4, VTABLE_9),
        (FIELD_D0, VTABLE_10),
        (FIELD_DC, VTABLE_11),
        (FIELD_F4, VTABLE_12),
        (FIELD_100, VTABLE_13),
        (FIELD_104, VTABLE_14),
        (FIELD_10C, VTABLE_15),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    e.call(
        0x00ec_782f,
        &args![
            base + FIELD_134,
            ARGUMENT,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4
        ],
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_1C4),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_1C8),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_1CC),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_1DC))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b9e0,
        crate::forms::operations::ni_t_array_construct_2(
            e,
            crate::word_as(base + FIELD_1FC),
            0u32,
            1u32
        )
    );
    e.call(0x004f_15a0, &args![this, ARGUMENT_5]);
    e.inline_helper()
        .call(0x0060_1570, &engine_core::args![this]);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ef50, crate::forms::ai_form::set_responsibility(e, crate::word_as(base + COMPONENT_AI_FORM), crate::word_as(ARGUMENT_6), 0u8); words base + COMPONENT_AI_FORM, ARGUMENT_6, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ee00, crate::forms::ai_form::set_aggression(e, crate::word_as(base + COMPONENT_AI_FORM), 0u8, 0u8); words base + COMPONENT_AI_FORM, 0u32, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_eed0, crate::forms::ai_form::set_confidence(e, crate::word_as(base + COMPONENT_AI_FORM), crate::word_as(ARGUMENT_7), 0u8); words base + COMPONENT_AI_FORM, ARGUMENT_7, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_ef00, crate::forms::ai_form::set_energy(e, crate::word_as(base + COMPONENT_AI_FORM), crate::word_as(ARGUMENT_6), 0u8); words base + COMPONENT_AI_FORM, ARGUMENT_6, 0u32);
    e.mem.set_u32(this.byte_add(I_FILE_OFFSET).addr(), 0);
    this
}

// Typed from 006035e0
pub fn tesnpc_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    const LIMIT: u32 = 0x2a;
    const COMPONENT_AI_FORM: u32 = 0x90;
    const COMPONENT_SPELL_LIST: u32 = 0x7c;
    const COMPONENT_TOUCH_SPELL: u32 = 0x70;
    const COMPONENT_RACE: u32 = 0x10c;
    const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
    const COMPONENT_HEALTH: u32 = 0xb0;
    const COMPONENT_ATTRIBUTES: u32 = 0xb8;
    const COMPONENT_FULL_NAME: u32 = 0xd0;
    const COMPONENT_MODEL: u32 = 0xdc;
    const COMPONENT_SCRIPTABLE: u32 = 0xf4;
    const COMPONENT_CONTAINER: u32 = 0x64;
    const COMPONENT_ANIMATION: u32 = 0xc4;
    const COMPONENT_DESTRUCTIBLE: u32 = 0x104;
    const FIELD_114: u32 = 0x114;
    const ARGUMENT: u32 = 0x1c;
    const P_CL: u32 = 0x130;
    const SLOT: u32 = 0x188;
    const SLOT_2: u32 = 0x18c;
    const SLOT_3: u32 = 0x58;
    const SLOT_4: u32 = 0x5c;
    const F_HEIGHT: u32 = 0x1f4;
    const F_WEIGHT: u32 = 0x1f8;
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(source)); registers source).u32() != LIMIT {
        return;
    }
    let base = this.addr();
    let from = source.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f190,
        crate::forms::ai_form::copy_component(
            e,
            crate::word_as(base + COMPONENT_AI_FORM),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_d630,
        crate::forms::component_queries::tes_spell_list_copy_component(
            e,
            crate::word_as(base + COMPONENT_SPELL_LIST),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_bdd0,
        crate::forms::methods::bgs_touch_spell_form_invoke_rt_cast(
            e,
            crate::word_as(base + COMPONENT_TOUCH_SPELL),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_b870,
        crate::forms::methods::tes_race_form_copy_component(
            e,
            crate::word_as(base + COMPONENT_RACE),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_d220,
        crate::forms::actor_base_data::copy_component(
            e,
            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7240,
        crate::forms::methods::tes_health_form_copy_component(
            e,
            crate::word_as(base + COMPONENT_HEALTH),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_0000,
        crate::forms::attributes::copy_component(
            e,
            crate::word_as(base + COMPONENT_ATTRIBUTES),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_70f0,
        crate::forms::form_components::copy_full_name(
            e,
            crate::word_as(base + COMPONENT_FULL_NAME),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9430,
        crate::forms::components::tes_model_copy_component(
            e,
            crate::word_as(base + COMPONENT_MODEL),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cce0,
        crate::forms::methods::tesscriptableform_invoke_rt_cast(
            e,
            crate::word_as(base + COMPONENT_SCRIPTABLE),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1c80,
        crate::forms::record_values::tes_container_copy_component(
            e,
            crate::word_as(base + COMPONENT_CONTAINER),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_fb50,
        crate::forms::animation::copy_component(
            e,
            crate::word_as(base + COMPONENT_ANIMATION),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_86e0,
        crate::forms::impact_records::copy_destructible_data(
            e,
            crate::word_as(base + COMPONENT_DESTRUCTIBLE),
            crate::word_as(source)
        )
    );
    let source_data = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_4890,
        crate::sky::clouds::sky_texture_field(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(base + FIELD_114),
            crate::word_as(source_data),
            crate::word_as(ARGUMENT)
        )
    );
    let class = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0050_2430,
        crate::ai::actor_step::fire_node(e, crate::word_as(source))
    ))
    .ptr::<()>();
    e.mem.set_u32(this.byte_add(P_CL).addr(), class.addr());
    let combat_style = e.vcall(from, SLOT, &args![]).u32();
    e.vcall(base, SLOT_2, &args![combat_style]);
    let blood = e
        .vcall(from + COMPONENT_ACTOR_BASE_DATA, SLOT_3, &args![])
        .u32();
    e.vcall(base + COMPONENT_ACTOR_BASE_DATA, SLOT_4, &args![blood]);
    e.inline_helper()
        .call(0x0060_3790, &engine_core::args![this, source]);
    let height = e.mem.f32(source.byte_add(F_HEIGHT).addr());
    e.mem.set_f32(
        this.byte_add(F_HEIGHT).addr(),
        engine_core::x87::x87_quiet(height),
    );
    let weight = e.mem.f32(source.byte_add(F_WEIGHT).addr());
    e.mem.set_f32(
        this.byte_add(F_WEIGHT).addr(),
        engine_core::x87::x87_quiet(weight),
    );
}

// Typed from 00604250
pub fn tesnpc_get_weight(e: &mut Engine, this: Ptr) -> f32 {
    const PLAYER_BASE_FORM_ID: u32 = 7;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const F_WEIGHT: u32 = 0x1f8;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    )) != PLAYER_BASE_FORM_ID
    {
        return engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_4300,
            crate::ai::records::get_player_character_f_time_since_last_ammo_regen_tick(
                e,
                crate::word_as(this)
            )
        );
    }
    let weight = e.mem.f32(this.byte_add(F_WEIGHT).addr());
    if f64::from(weight) == e.mem.f64(ZERO_DOUBLE)
        && engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
        ) != 0
    {
        let sex = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(this))
        );
        let race = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_c110,
            crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(this))
        );
        return engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0060_42d0, crate::forms::actor_inventory::race_weight(e, crate::word_as(Ptr::<()>::new(race)), crate::word_as(sex)); inline)).f32();
    }
    engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(F_WEIGHT).addr()))
}

// Typed from 006044e0
pub fn ni_pointer_invoke_get_bool_setting_value(e: &mut Engine, this: Ptr, index: i32, slot: Ptr) {
    const RECORD: u32 = 0x011d_5adc;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 0x104;
    const ARGUMENT_4: u32 = 0x104;
    const FRAME_BYTES_2: u32 = 4;
    const TES_SINGLETON: u32 = 0x011d_ea10;
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(RECORD))
    );
    if e.mem.u8(setting) != 0 || {
        let player = e.mem.u32(PLAYER_SINGLETON);
        this.addr()
            == engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, player)
            )
    } {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(slot),
                engine_core::Ptr::new(0)
            )
        );
        return;
    }
    if index >= 1 {
        let texture = engine_core::abi::RetVal::into_ret(
            e.inline_helper().call(0x0060_45f0, &[]).ptr::<()>(),
        )
        .ptr::<()>();
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(texture))
        );
        return;
    }
    e.with_stack(FRAME_BYTES, |e, buffer| {
        if !e.inline_helper().call(0x0060_4310, &args![this, index, buffer, ARGUMENT_4])
            .bool()
        {
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(slot), engine_core::Ptr::new(0)));
            return;
        }
        e.with_stack(FRAME_BYTES_2, |e, loaded| {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(loaded), engine_core::Ptr::new(0)));
            let tes = e.mem.u32(TES_SINGLETON);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_68c0, crate::cell_refs::tes::tes_create_texture_image(e, crate::word_as(tes), crate::word_as(buffer), crate::word_as(loaded), 1u8, 0u8); words tes, buffer, loaded, 1u32, 0u32);
            engine_core::typed_call!(crate::ai::FAMILY, 0x006e_5cc0, crate::ai::movement::ni_pointer_assign(e, crate::word_as(slot), crate::word_as(loaded)));
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(loaded)));
        });
    });
}

// Typed from 00607850
pub fn tesnpc_query_argument(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const ARGUMENT: u32 = 2;
    const STEP: u32 = 0x14;
    const STEP_2: u32 = 0x100;
    const SLOT: u32 = 0x144;
    const STEP_3: u32 = 0x22;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_f060,
        crate::forms::ai_form::is_skill(e, crate::word_as(index))
    ) {
        let skill = u32::from_ne_bytes(
            i32::from(i8::from_ne_bytes(
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ec80,
                    crate::forms::actorvalue::fn_0066ec80(
                        e,
                        crate::word_as(ARGUMENT),
                        crate::word_as(index)
                    )
                )
                .to_ne_bytes(),
            ))
            .to_ne_bytes(),
        );
        let mut value = u32::from(e.mem.u8(this.addr().wrapping_add(skill).wrapping_add(STEP)));
        let npc = this.addr().wrapping_sub(STEP_2);
        if !e.vcall(npc, SLOT, &args![]).bool() {
            value += u32::from(
                e.mem
                    .u8(this.addr().wrapping_add(skill).wrapping_add(STEP_3)),
            );
        }
        value
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0fb0,
            crate::forms::actor_base::get_actor_value(
                e,
                crate::word_as(this),
                crate::word_as(index)
            )
        )
    }
}

// Typed from 0060b240
pub fn tes_race_form_update_set_word_at_4(e: &mut Engine, this: Ptr, race: Ptr, actor: Ptr) {
    const COMPONENT_RACE: u32 = 0x10c;
    const F_HEIGHT: u32 = 0x1f4;
    const P_ORIGINAL_RACE: u32 = 0x1ec;
    const SLOT: u32 = 0x4c;
    const RECORD: u32 = 0x0200_0000;
    const SLOT_2: u32 = 0x48;
    let base = this.addr();
    let current = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, base + COMPONENT_RACE)
    );
    if race.addr() == current {
        return;
    }
    let race_height = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_41d0,
        crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
    );
    let follows_race =
        f64::from(e.mem.f32(this.byte_add(F_HEIGHT).addr())) == f64::from(race_height);
    if ((Ptr::<()>::new(e.mem.u32(this.byte_add(P_ORIGINAL_RACE).addr()))).addr()) == race.addr() {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::write_u32_at_4(
                e,
                crate::word_as(base + COMPONENT_RACE),
                crate::word_as(race)
            )
        );
        e.mem.set_u32(
            this.byte_add(P_ORIGINAL_RACE).addr(),
            (Ptr::<()>::NULL).addr(),
        );
        e.vcall(base, SLOT, &args![RECORD]);
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::write_u32_at_4(
                e,
                crate::word_as(base + COMPONENT_RACE),
                crate::word_as(race)
            )
        );
        e.vcall(base, SLOT_2, &args![RECORD]);
        if (Ptr::<()>::new(e.mem.u32(this.byte_add(P_ORIGINAL_RACE).addr()))).is_null() {
            e.mem.set_u32(
                this.byte_add(P_ORIGINAL_RACE).addr(),
                (Ptr::<()>::new(current)).addr(),
            );
        }
    }
    if follows_race {
        let height = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_41d0,
            crate::forms::operations::tesnpc_get_race_height(e, crate::word_as(this))
        );
        e.mem.set_f32(this.byte_add(F_HEIGHT).addr(), height);
    }
    if !actor.is_null() {
        engine_core::typed_call!(crate::ai::FAMILY, 0x008b_78c0, crate::ai::actor_locomotion::refresh_locomotion(e, crate::word_as(actor), 0u8); words actor, 0u32);
    }
}

// Typed from 00613120
pub fn tesrace_get_f32(e: &mut Engine, this: Ptr) -> f32 {
    const ARGUMENT: u32 = 0xa0;
    const DEFAULT_A0: u32 = 0x0101_712c;
    component_positive_or_default(e, this, ARGUMENT, DEFAULT_A0)
}

// Typed from 00613160
pub fn tesrace_get_f32_2(e: &mut Engine, this: Ptr) -> f32 {
    const ARGUMENT: u32 = 0xa4;
    const DEFAULT_A4: u32 = 0x0101_7718;
    component_positive_or_default(e, this, ARGUMENT, DEFAULT_A4)
}

// Typed from 00615560
pub fn construct_2(e: &mut Engine, this: Ptr) {
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    e.mem.set_u32(
        this.addr() + FIELD_44,
        crate::native::to_float(0.0f64).to_bits(),
    );
    e.mem.set_u32(
        this.addr() + FIELD_48,
        crate::native::to_float(0.0f64).to_bits(),
    );
}

// Typed from 00616a20
pub fn tes_reputation_get_offset(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_44: u32 = 0x44;
    const FIELD_40: u32 = 0x40;
    let positive = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_44),
    )));
    let maximum = engine_core::x87::x87_m32(e.mem.u32(this.addr() + FIELD_40));
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(positive) / crate::native::Main24::narrow(maximum))
                .wide(),
        )
        .to_bits(),
    ))
}

// Typed from 00616a40
pub fn tes_reputation_get_offset_2(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_40: u32 = 0x40;
    let negative = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + FIELD_48),
    )));
    let maximum = engine_core::x87::x87_m32(e.mem.u32(this.addr() + FIELD_40));
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(
            (crate::native::Main24::narrow(negative) / crate::native::Main24::narrow(maximum))
                .wide(),
        )
        .to_bits(),
    ))
}

// Typed from 00617ea0
pub fn fld1_update_reset_tail(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_34: u32 = 0x34;
    const FIELD_30: u32 = 0x30;
    const VALUE: u32 = 5;
    const COUNT: u32 = 2;
    const FIELD_38: u32 = 0x38;
    const VALUE_2: u32 = 4;
    const COUNT_2: u32 = 4;
    const FIELD_40: u32 = 0x40;
    const VALUE_3: u32 = 8;
    const SLOT: u32 = 0;
    const SLOT_2: u32 = 0xc8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_2C, u32::MAX);
    e.mem.set_u32(base + FIELD_34, 0);
    e.mem.set_u32(base + FIELD_30, VALUE);
    for index in 0..COUNT {
        e.mem.set_u32(
            (base + FIELD_38) + VALUE_2 * index,
            crate::native::to_float(1.0f64).to_bits(),
        );
    }
    for index in 0..COUNT_2 {
        e.vcall((base + FIELD_40) + VALUE_3 * index, SLOT, &args![]);
    }
    e.vcall(base, SLOT_2, &args![0u32]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_0110,
        crate::forms::operations::tesdatahandler_invoke_form_list_clear(e, crate::word_as(this))
    );
}

// Typed from 00617fc0
pub fn tes_skill_save(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x2c;
    const CHUNK_INDX: u32 = 0x5844_4e49;
    const STEP_2: u32 = 0x18;
    const STEP_3: u32 = 0x20;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const ARGUMENT: u32 = 0x14;
    const FIELD_40: u32 = 0x40;
    const CHUNK_ANAM: u32 = 0x4d41_4e41;
    const FIELD_48: u32 = 0x48;
    const CHUNK_JNAM: u32 = 0x4d41_4e4a;
    const FIELD_50: u32 = 0x50;
    const CHUNK_ENAM: u32 = 0x4d41_4e45;
    const FIELD_58: u32 = 0x58;
    const CHUNK_MNAM: u32 = 0x4d41_4e4d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let index = e.mem.u32(base.wrapping_add(STEP));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_INDX), crate::word_as(index))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(
            e,
            crate::word_as(base.wrapping_add(STEP_2))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base.wrapping_add(STEP_3)),
            crate::word_as(CHUNK_ICON)
        )
    );
    component_swap_saved_data(e, base);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    component_swap_saved_data(e, base);
    for (offset, chunk) in [
        (FIELD_40, CHUNK_ANAM),
        (FIELD_48, CHUNK_JNAM),
        (FIELD_50, CHUNK_ENAM),
        (FIELD_58, CHUNK_MNAM),
    ] {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2cd0,
            crate::forms::file_records::tes_description_save_description_data(
                e,
                crate::word_as(base.wrapping_add(offset)),
                crate::word_as(chunk)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00644540
pub fn combatformulas_query_setting_ai_melee_hand_mult(
    e: &mut Engine,
    value: f32,
    _unused_1: u32,
    hand: bool,
) -> f32 {
    const SETTING_AI_MELEE_HAND_MULT: u32 = 0x011c_ec70;
    const SETTING_AI_MELEE_WEAPON_MULT: u32 = 0x011c_e448;
    let multiplier = if hand {
        component_setting(e, SETTING_AI_MELEE_HAND_MULT)
    } else {
        component_setting(e, SETTING_AI_MELEE_WEAPON_MULT)
    };
    (x87_step(f64::from(value)) * f64::from(multiplier)).single()
}

// Typed from 00644580
pub fn combatformulas_query_combat_style_block_skill_mult(
    e: &mut Engine,
    style: Ptr,
    skill: i32,
    _unused_2: u32,
    flag_14: bool,
    attacking: bool,
) -> f32 {
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const QUARTER_FLOAT: u32 = 0x0101_622c;
    const SETTING_BLOCK_SCORE_NO_SHIELD_MULT: u32 = 0x011c_f258;
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    let skill_fraction = (x87_step(f64::from(skill)) / hundred).single();
    let block_chance = i8::from_ne_bytes(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4640,
            crate::forms::fields::combatformulas_read_i8_at_7c(e, crate::word_as(style))
        ))
        .u8()
        .to_ne_bytes(),
    );
    let block_chance_double = f64::from(block_chance);
    let skill_base = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_4660,
        crate::forms::fields::combatformulas_read_f32_at_e0(e, crate::word_as(style))
    );
    let base_and_chance = (x87_step(f64::from(skill_base)) + block_chance_double).value();
    let skill_mult = engine_core::typed_call!(crate::ai::FAMILY, 0x0088_5d70, crate::ai::actor_p2_speed::float_dc(e, crate::word_as(style)); registers style).f64();
    let mut score = ((x87_step(skill_mult) * f64::from(skill_fraction)) + base_and_chance).single();
    let situation_mult = if attacking {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009a_5480,
            crate::ai::combat_threat_map::reference_duration(e, crate::word_as(style))
        )
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_45e0,
            crate::cell_refs::records::get_tes_water_form_f_noise_wind_direction0(
                e,
                crate::word_as(style)
            )
        )
    };
    score = (x87_step(f64::from(score)) * f64::from(situation_mult)).single();
    let result = if flag_14 {
        f64::from(score)
    } else {
        let attack_factor = if attacking {
            1.0f32
        } else {
            e.mem.f32(QUARTER_FLOAT)
        };
        let no_shield = component_setting(e, SETTING_BLOCK_SCORE_NO_SHIELD_MULT);
        ((x87_step(f64::from(score)) * f64::from(no_shield)) * f64::from(attack_factor)).value()
    };
    crate::native::to_float(result)
}

// Typed from 00644680
#[allow(clippy::too_many_arguments)]
pub fn combatformulas_query_combat_style_attack_hand_bonus(
    e: &mut Engine,
    style: Ptr,
    skill: i32,
    _unused_2: u32,
    attacking: bool,
    hand: bool,
    recoil_stagger: bool,
    unconscious: bool,
    blocking: bool,
) -> f32 {
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    let skill_fraction = (x87_step(f64::from(skill)) / hundred).single();
    let recoil_stagger_bonus = if recoil_stagger {
        engine_core::x87::x87_quiet(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_4790,
            crate::forms::fields::combatformulas_read_f32_at_80(e, crate::word_as(style))
        ))
    } else {
        0.0f32
    };
    let unconscious_bonus = if unconscious {
        engine_core::x87::x87_quiet(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_47b0,
            crate::forms::fields::combatformulas_read_f32_at_84(e, crate::word_as(style))
        ))
    } else {
        0.0f32
    };
    let hand_bonus = if hand {
        engine_core::x87::x87_quiet(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_b8e0,
            crate::forms::fallout_shared::float_88(e, crate::word_as(style))
        ))
    } else {
        0.0f32
    };
    let skill_base = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004e_4600, crate::cell_refs::records::get_tes_water_form_f_noise_wind_direction2(e, crate::word_as(style)); registers style).f64();
    let skill_mult = engine_core::typed_call!(crate::ai::FAMILY, 0x0096_6a20, crate::ai::playercharacter_p3::fn_00966a20(e, crate::word_as(style)); registers style).f64();
    let skill_term = ((x87_step(skill_mult) * f64::from(skill_fraction)) + skill_base).single();
    let attack_chance = i8::from_ne_bytes(
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_8420,
            crate::interface::map_menu_p2::fn_00798420(e, crate::word_as(style))
        )
        .to_ne_bytes(),
    );
    let mut score = ((((x87_step(f64::from(attack_chance)) + f64::from(recoil_stagger_bonus))
        + f64::from(unconscious_bonus))
        + f64::from(hand_bonus))
        + f64::from(skill_term))
    .single();
    let situation_mult = if attacking {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_47d0,
            crate::forms::fields::combatformulas_read_f32_at_f4(e, crate::word_as(style))
        )
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_4620,
            crate::cell_refs::records::get_tes_water_form_f_noise_wind_speed1(
                e,
                crate::word_as(style)
            )
        )
    };
    score = (x87_step(f64::from(score)) * f64::from(engine_core::x87::x87_quiet(situation_mult)))
        .single();
    let blocking_mult = if blocking {
        engine_core::x87::x87_quiet(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_47f0,
            crate::forms::fields::combatformulas_read_f32_at_fc(e, crate::word_as(style))
        ))
    } else {
        1.0f32
    };
    (x87_step(f64::from(score)) * f64::from(blocking_mult)).single()
}

// Typed from 006450f0
pub fn combat_formulas_calc_weapon_damage_for_display(
    e: &mut Engine,
    weapon: Ptr,
    condition: f32,
    item_change: Ptr,
    ammo: Ptr,
) -> f32 {
    const PLAYER_REFERENCE: u32 = 0x011d_ea3c;
    const ARGUMENT: u32 = 0xc;
    const SPLIT_BEAM_MULT_DOUBLE: u32 = 0x0105_1678;
    const FRAME_BYTES: u32 = 4;
    let holder = component_actor_value_owner(Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE)));
    let condition_copy = engine_core::x87::x87_quiet(condition);
    let ammo_word = 0u32;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_5380,
        crate::forms::unplaced_a_009::calculate_weapon_dps(
            e,
            crate::word_as(holder),
            crate::word_as(weapon),
            condition_copy,
            1u8,
            crate::word_as(item_change),
            0u8,
            0u8,
            -1,
            0.0f32,
            0.0f32,
            0u8,
            0u8,
            crate::word_as(ammo)
        );
        words holder, weapon, condition_copy, 1u32, item_change, 0u32, 0u32, -1, 0.0f32, 0.0f32, 0u32, 0u32, ammo
    );
    let mut result = if ((!weapon.is_null())
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_4b40,
            crate::forms::operations::tesobjectweap_address_of_data(e, crate::word_as(weapon))
        ))
        && engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0064_50c0,
            crate::game_update::readers::is_melee(e, crate::word_as(weapon))
        ) {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0064_5320, crate::forms::methods::combatformulas_clear_weapon_flags(e, crate::word_as(weapon), false); words weapon, false);
        let holder = component_actor_value_owner(Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE)));
        let damage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4ce0, crate::forms::impact_records::combat_formulas_calc_weapon_damage(e, crate::word_as(holder), crate::word_as(weapon), crate::word_as(condition_copy), crate::word_as(1.0f32), crate::word_as(ammo_word), crate::word_as(false), crate::word_as(item_change), crate::word_as(!ammo.is_null())); inline)).f32();
        engine_core::typed_call!(crate::forms::FAMILY, 0x0064_5320, crate::forms::methods::combatformulas_clear_weapon_flags(e, crate::word_as(weapon), true); words weapon, true);
        damage
    } else {
        let holder = component_actor_value_owner(Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE)));
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4ce0, crate::forms::impact_records::combat_formulas_calc_weapon_damage(e, crate::word_as(holder), crate::word_as(weapon), crate::word_as(condition_copy), crate::word_as(1.0f32), crate::word_as(ammo_word), crate::word_as(false), crate::word_as(item_change), crate::word_as(!ammo.is_null())); inline)).f32()
    };
    let mut ammo_form = Ptr::<()>::NULL;
    if !weapon.is_null() {
        ammo_form = if ammo.is_null() {
            let holder = Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE));
            e.call(0x0052_5980, &args![weapon, holder]).ptr::<()>()
        } else {
            ammo
        };
    }
    if ammo_form.is_null() {
        ammo_form = e.call(0x0052_5980, &args![weapon, 0u32]).ptr::<()>();
    }
    if ((!ammo_form.is_null()) && (!weapon.is_null())) && (ammo_form != weapon) {
        let effect = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0092_3000,
            crate::ai::actor_step::member_at_d4(e, crate::word_as(ammo_form))
        );
        result = e
            .call(
                0x0059_a030,
                &args![0u32, effect, engine_core::x87::x87_quiet(result)],
            )
            .f32();
    }
    if (!item_change.is_null()) && e.call(0x004b_da70, &args![item_change, ARGUMENT]).bool() {
        let split_beam = e.mem.f64(SPLIT_BEAM_MULT_DOUBLE);
        result = (x87_step(f64::from(result)) * split_beam).single();
    }
    let first_player = Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE));
    let second_player = Ptr::<()>::new(e.mem.u32(PLAYER_REFERENCE));
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_f32(slot.addr(), result);
        e.call(
            0x005e_58f0,
            &args![0u32, first_player, weapon, second_player, slot],
        );
        e.mem.f32(slot.addr())
    })
}

// Typed from 00646020
pub fn tes_object_weap_get_attack_speed(e: &mut Engine, this: Ptr, with_mod: bool) -> f32 {
    const ARGUMENT: u32 = 8;
    const WEAPON_FIELD_130: u32 = 0x130;
    if with_mod {
        let mod_value = e
            .call(0x004b_cf60, &engine_core::args![this, ARGUMENT, 0u32])
            .f64();
        let base = e.mem.f32(this.addr() + WEAPON_FIELD_130);
        (x87_step(f64::from(base)) + mod_value).single()
    } else {
        engine_core::x87::x87_quiet(e.mem.f32(this.addr() + WEAPON_FIELD_130))
    }
}

// Typed from 00646250
pub fn combatformulas_get(_e: &mut Engine, _unused_0: u32, value: i32) -> f64 {
    f64::from(value)
}

// Typed from 006462e0
pub fn combatformulas_query_setting_damage_to_armor_percentage(
    e: &mut Engine,
    first: f32,
    second: f32,
) -> f32 {
    const SETTING_DAMAGE_TO_ARMOR_PERCENTAGE: u32 = 0x011c_f0fc;
    let product = (x87_step(f64::from(first)) * f64::from(second)).value();
    let percentage = component_setting(e, SETTING_DAMAGE_TO_ARMOR_PERCENTAGE);
    (x87_step(f64::from(percentage)) * product).single()
}

// Typed from 00646310
pub fn combat_formulas_calc_hand_to_hand_damage(
    e: &mut Engine,
    owner: Ptr,
    skip_second: bool,
    damage: Ptr,
    second_damage: Ptr,
) {
    const HALF_DOUBLE: u32 = 0x0101_1588;
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_4ce0, crate::forms::impact_records::combat_formulas_calc_weapon_damage(e, crate::word_as(owner), crate::word_as(Ptr::<()>::NULL), crate::word_as(1.0f32), crate::word_as(1.0f32), crate::word_as(0u32), crate::word_as(false), crate::word_as(Ptr::<()>::NULL), crate::word_as(false)); inline)).f32();
    e.mem.set_f32(damage.addr(), value);
    if !skip_second {
        let half = e.mem.f64(HALF_DOUBLE);
        let stored = e.mem.f32(damage.addr());
        e.mem.set_f32(
            second_damage.addr(),
            (x87_step(f64::from(stored)) * half).single(),
        );
    }
}

// Typed from 006463a0
pub fn combatformulas_query_setting_block_skill_base(e: &mut Engine, value: i32) -> f32 {
    const SETTING_BLOCK_SKILL_BASE: u32 = 0x011c_e840;
    const SETTING_BLOCK_SKILL_MULT: u32 = 0x011c_fd8c;
    let as_float = crate::native::to_float(f64::from(value));
    let base_pointer = component_setting_pointer(e, SETTING_BLOCK_SKILL_BASE);
    let mult_pointer = component_setting_pointer(e, SETTING_BLOCK_SKILL_MULT);
    let mult = e.mem.f32(mult_pointer);
    let base = e.mem.f32(base_pointer);
    ((x87_step(f64::from(mult)) * f64::from(as_float)) + f64::from(base)).single()
}

// Typed from 006463e0
pub fn combat_formulas_calc_weapon_reach(e: &mut Engine, reach: f32) -> f32 {
    const SETTING_COMBAT_DISTANCE: u32 = 0x011c_f84c;
    let distance = component_setting(e, SETTING_COMBAT_DISTANCE);
    (x87_step(f64::from(reach)) * f64::from(distance)).single()
}

// Typed from 00646580
pub fn combat_formulas_get_knockback_speed(e: &mut Engine, target: Ptr, amount: i32) -> f32 {
    const ARGUMENT: u32 = 0xa;
    const TEN_DOUBLE: u32 = 0x0102_0758;
    const SETTING_KNOCKBACK_AGIL_BASE: u32 = 0x011c_e660;
    const SETTING_KNOCKBACK_AGIL_MULT: u32 = 0x011c_ea68;
    const SETTING_KNOCKBACK_DAMAGE_BASE: u32 = 0x011c_f9bc;
    const SETTING_KNOCKBACK_DAMAGE_MULT: u32 = 0x011c_fa1c;
    let agility = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_ef50,
        crate::forms::actorvalue::actor_value_owner_get_clamped_actor_float_value(
            e,
            crate::word_as(target),
            crate::word_as(ARGUMENT)
        )
    );
    let ten = e.mem.f64(TEN_DOUBLE);
    let agility_scaled = (x87_step(agility) * ten).single();
    let agil_base_pointer = component_setting_pointer(e, SETTING_KNOCKBACK_AGIL_BASE);
    let agil_mult_pointer = component_setting_pointer(e, SETTING_KNOCKBACK_AGIL_MULT);
    let agil_mult = e.mem.f32(agil_mult_pointer);
    let agil_base = e.mem.f32(agil_base_pointer);
    let from_agility = ((x87_step(f64::from(agil_mult)) * f64::from(agility_scaled))
        + f64::from(agil_base))
    .single();
    let damage_base_pointer = component_setting_pointer(e, SETTING_KNOCKBACK_DAMAGE_BASE);
    let damage_mult_pointer = component_setting_pointer(e, SETTING_KNOCKBACK_DAMAGE_MULT);
    let damage_mult = e.mem.f32(damage_mult_pointer);
    let damage_base = e.mem.f32(damage_base_pointer);
    let from_damage =
        ((x87_step(f64::from(amount)) * f64::from(damage_mult)) + f64::from(damage_base)).single();
    (x87_step(f64::from(from_agility)) * f64::from(from_damage)).single()
}

// Typed from 006466e0
pub fn combatformulas_query_float_function(e: &mut Engine, value: f32, ranged: bool) -> f32 {
    const SETTING_DEATH_FORCE_RANGED_DAMAGE_MIN: u32 = 0x011c_fd58;
    const SETTING_DEATH_FORCE_DAMAGE_MIN: u32 = 0x011c_f618;
    const SETTING_DEATH_FORCE_RANGED_DAMAGE_MAX: u32 = 0x011c_f624;
    const SETTING_DEATH_FORCE_DAMAGE_MAX: u32 = 0x011c_fe74;
    const SETTING_DEATH_FORCE_RANGED_FORCE_MIN: u32 = 0x011c_fd04;
    const SETTING_DEATH_FORCE_FORCE_MIN: u32 = 0x011c_f724;
    const SETTING_DEATH_FORCE_RANGED_FORCE_MAX: u32 = 0x011c_f950;
    const SETTING_DEATH_FORCE_FORCE_MAX: u32 = 0x011c_fb9c;
    let damage_min = if ranged {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_RANGED_DAMAGE_MIN))
    } else {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_DAMAGE_MIN))
    };
    let damage_max = if ranged {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_RANGED_DAMAGE_MAX))
    } else {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_DAMAGE_MAX))
    };
    let force_min = if ranged {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_RANGED_FORCE_MIN))
    } else {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_FORCE_MIN))
    };
    let force_max = if ranged {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_RANGED_FORCE_MAX))
    } else {
        engine_core::x87::x87_quiet(component_setting(e, SETTING_DEATH_FORCE_FORCE_MAX))
    };
    let mapped = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0040_8840,
        crate::pathing::point::abs(e, crate::word_as(engine_core::x87::x87_quiet(value)))
    );
    let fraction = ((x87_step(f64::from(mapped)) - f64::from(damage_min))
        / (x87_step(f64::from(damage_max)) - f64::from(damage_min)))
    .single();
    let at_least_zero = e
        .call(
            0x0040_4010,
            &args![engine_core::x87::x87_quiet(fraction), 0.0f32],
        )
        .f32();
    let parameter = e
        .call(
            0x0040_ebd0,
            &args![1.0f32, engine_core::x87::x87_quiet(at_least_zero)],
        )
        .f32();
    (((x87_step(f64::from(force_max)) - f64::from(force_min)) * f64::from(parameter))
        + f64::from(force_min))
    .single()
}

// Typed from 00646880
pub fn combatformulas_query_case(e: &mut Engine, owner: Ptr, kind: i32) -> f32 {
    const CASE: u32 = 2;
    const CASE_2: u32 = 5;
    const CASE_3: u32 = 9;
    const ARGUMENT_2: i32 = 0x1b;
    const ARGUMENT_2_2: i32 = 0x1c;
    const TWO_DOUBLE: u32 = 0x0101_1590;
    match u32::from_ne_bytes(kind.to_ne_bytes()) {
        0 | CASE | CASE_2..=CASE_3 => {
            let first = e
                .inline_helper()
                .call(0x0064_6800, &args![owner, ARGUMENT_2, false])
                .f32();
            let second = e
                .inline_helper()
                .call(0x0064_6800, &args![owner, ARGUMENT_2_2, false])
                .f32();
            let two = e.mem.f64(TWO_DOUBLE);
            ((x87_step(f64::from(second)) + f64::from(first)) / two).single()
        }
        _ => e
            .inline_helper()
            .call(0x0064_6800, &args![owner, ARGUMENT_2_2, false])
            .f32(),
    }
}

// Typed from 006479e0
pub fn query_value_of(e: &mut Engine, object: u32) -> f32 {
    const SETTING: u32 = 0x011c_fb5c;
    const SETTING_2: u32 = 0x011c_f264;
    let value = if object != 0 {
        crate::native::to_float(engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_78f0, crate::pathing::navmesh_search::center_radius(e, crate::word_as(object)); registers object).f64()).to_bits()
    } else {
        crate::native::to_float(0.0f64).to_bits()
    };
    let local = engine_core::x87::x87_quiet_bits(value);
    let first = component_setting_bits(e, SETTING);
    let second = component_setting_bits(e, SETTING_2);
    let sum = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(second),
    ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(first)))
    .wide();
    let result = crate::native::to_float(
        (crate::native::Main24::narrow(sum)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(local)))
        .wide(),
    )
    .to_bits();
    f32::from_bits(result)
}

// Typed from 00647ae0
pub fn query_random_float(e: &mut Engine, value: f32) -> i32 {
    const RECORD: u32 = 0x011c_ee24;
    const RECORD_2: u32 = 0x011c_f314;
    const RECORD_3: u32 = 0x011c_ed28;
    const RECORD_4: u32 = 0x011c_eb38;
    const MASK: u32 = 0x8000_0000;
    let base = engine_core::x87::x87_quiet_bits(component_setting_bits(e, RECORD));
    let offset_pointer = component_setting_pointer(e, RECORD_2);
    let factor = component_setting_bits(e, RECORD_3);
    let offset = e.mem.u32(offset_pointer);
    let scaled = crate::native::to_float(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(value.to_bits()),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(factor)))
            .wide(),
        ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(offset)))
        .wide(),
    )
    .to_bits();
    let high = engine_core::x87::x87_quiet_bits(component_setting_bits(e, RECORD_4));
    let low = engine_core::x87::x87_quiet_bits(component_setting_bits(e, RECORD_4)) ^ MASK;
    let random = crate::native::to_float(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6b70, crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high)); registers low, high).f64()).to_bits();
    let sum = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(base),
        ))) + crate::native::Main24::narrow(engine_core::x87::x87_m32(scaled)))
        .wide(),
    ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(random)))
    .wide();
    let whole = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, sum)
    ))
    .i32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(0i32), crate::word_as(whole))
    )
}

// Typed from 00647cf0
pub fn object_get(_e: &mut Engine, value: u32) -> f64 {
    f64::from(value)
}

// Typed from 00647f00
#[allow(clippy::too_many_arguments)]
pub fn query_setting(
    e: &mut Engine,
    actor: u32,
    second: u32,
    third: u32,
    fourth_flag: u8,
    fifth_flag: u8,
    sixth_flag: u8,
    seventh_flag: u8,
) -> f32 {
    const SETTING: u32 = 0x011d_0898;
    let zero = crate::native::to_float(0.0f64).to_bits();
    let value = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7d10,
        crate::forms::scales::walk_speed(
            e,
            actor,
            second,
            third,
            sixth_flag,
            fourth_flag,
            fifth_flag,
            seventh_flag
        )
    );
    let sum = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(value))
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(zero)))
        .wide(),
    )
    .to_bits();
    let result = component_scale_by_setting(e, sum, SETTING);
    f32::from_bits(engine_core::x87::x87_quiet_bits(result))
}

// Typed from 00648620
#[allow(clippy::too_many_arguments)]
pub fn gameplayformulas_update_record(
    e: &mut Engine,
    out: Ptr,
    second: f32,
    third: f32,
    mode: u32,
    flag: bool,
    first_factor: f32,
    second_factor: f32,
    third_factor: f32,
    other_flag: bool,
) {
    const RECORD: u32 = 0x011d_1998;
    const RECORD_2: u32 = 0x011d_0394;
    const RECORD_3: u32 = 0x011d_14e8;
    const CASE: u32 = 2;
    const RECORD_4: u32 = 0x011d_1524;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 4;
    let a = out.addr();
    let (f1, f2, f3) = (
        first_factor.to_bits(),
        second_factor.to_bits(),
        third_factor.to_bits(),
    );
    let ratio = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(third.to_bits()),
    ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(second.to_bits())))
    .wide();
    let divisor = component_setting_bits(e, RECORD);
    e.mem.set_u32(
        a,
        crate::native::to_float(
            (crate::native::Main24::narrow(ratio)
                / crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(divisor),
                ))))
            .wide(),
        )
        .to_bits(),
    );
    match mode.wrapping_sub(1) {
        0 | 1 => {
            if ((mode == 1) && (!flag)) && (!other_flag) {
                component_grow_factor_last(e, a, f1, RECORD_2);
            }
            if flag && (!other_flag) {
                component_grow_factor_last(e, a, f2, RECORD_3);
            }
        }
        CASE => component_grow_factor_last(e, a, f3, RECORD_4),
        CASE_2 => {
            if (!flag) && (!other_flag) {
                let first = super::component_queries::component_scaled_term(e, a, f1, RECORD_2);
                let second = super::component_queries::component_scaled_term(e, a, f3, RECORD_4);
                super::component_queries::component_add_terms(e, a, first, second);
            } else {
                component_grow_factor_last(e, a, f3, RECORD_4);
            }
        }
        CASE_3 => {
            if flag && (!other_flag) {
                let first = super::component_queries::component_scaled_term(e, a, f2, RECORD_3);
                let second = super::component_queries::component_scaled_term(e, a, f3, RECORD_4);
                super::component_queries::component_add_terms(e, a, first, second);
            } else {
                component_grow_factor_last(e, a, f3, RECORD_4);
            }
        }
        _ => {}
    };
}

// Typed from 00648a10
pub fn game_play_formulas_swim_breath_time(e: &mut Engine, value: i32) -> f32 {
    const F_ACTOR_SWIM_BREATH_BASE: u32 = 0x011d_0868;
    const F_ACTOR_SWIM_BREATH_MULT: u32 = 0x011d_0e28;
    let base = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(F_ACTOR_SWIM_BREATH_BASE))
    );
    let mult = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(F_ACTOR_SWIM_BREATH_MULT))
    );
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(mult)),
    ))) * crate::native::Main24::narrow(f64::from(value)))
    .wide();
    let sum = (crate::native::Main24::narrow(product)
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(base))))
    .wide();
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(sum).to_bits(),
    ))
}

// Typed from 00648a50
pub fn gameplayformulas_query_record(e: &mut Engine, value: i32) -> f32 {
    const RECORD: u32 = 0x011d_117c;
    let setting = component_setting_bits(e, RECORD);
    let product = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(setting),
        ))) * crate::native::Main24::narrow(f64::from(value)))
        .wide(),
    )
    .to_bits();
    f32::from_bits(engine_core::x87::x87_quiet_bits(product))
}

// Typed from 00648a80
pub fn gameplayformulas_query_record_2(e: &mut Engine, value: f32) -> f32 {
    const RECORD: u32 = 0x011d_111c;
    const RECORD_2: u32 = 0x011d_061c;
    const RECORD_3: u32 = 0x011d_08a4;
    let limit = component_setting_bits(e, RECORD);
    if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(limit)))
        < f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            value.to_bits(),
        )))
    {
        return 0.0f32;
    }
    let limit = component_setting_bits(e, RECORD);
    let share = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(limit)))
    .wide();
    let rest = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64) - crate::native::Main24::narrow(share)).wide(),
    )
    .to_bits();
    let low_pointer = component_setting_pointer(e, RECORD_2);
    let high_pointer = component_setting_pointer(e, RECORD_3);
    let second_low_pointer = component_setting_pointer(e, RECORD_2);
    let high = e.mem.u32(high_pointer);
    let low_again = e.mem.u32(second_low_pointer);
    let low = e.mem.u32(low_pointer);
    let span = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(high),
    ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(low_again)))
    .wide();
    let result = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(span)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(rest)))
        .wide(),
    ) + crate::native::Main24::narrow(engine_core::x87::x87_m32(low)))
    .wide();
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(result).to_bits(),
    ))
}

// Typed from 00648b00
pub fn gameplayformulas_query_hour_seconds(e: &mut Engine, value: f32, flag: bool) -> f32 {
    const HOUR_SECONDS: u32 = 0x0101_2640;
    const RECORD: u32 = 0x011d_01fc;
    const RECORD_2: u32 = 0x011d_1164;
    let hour = e.mem.f64(HOUR_SECONDS);
    let mut hours = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        ))) / crate::native::Main24::narrow(hour))
        .wide(),
    )
    .to_bits();
    if flag {
        let offset = component_setting_bits(e, RECORD);
        let offset = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(offset),
        ))) / crate::native::Main24::narrow(hour))
        .wide();
        let mult = component_setting_bits(e, RECORD_2);
        let scaled = (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(hours),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(mult)))
        .wide();
        hours = crate::native::to_float(
            (crate::native::Main24::narrow(scaled) + crate::native::Main24::narrow(offset)).wide(),
        )
        .to_bits();
    }
    f32::from_bits(engine_core::x87::x87_quiet_bits(hours))
}

// Typed from 00648c80
pub fn gameplayformulas_query_argument_2(e: &mut Engine, value: f32, kind: u32) -> f32 {
    const ARGUMENT_2: u32 = 0x18;
    let value = engine_core::x87::x87_quiet_bits(value.to_bits());
    let mult = engine_core::typed_call!(crate::forms::FAMILY, 0x00648cb0, crate::forms::forms_016::fn_00648cb0(e, crate::word_as(kind), crate::word_as(ARGUMENT_2), crate::word_as(true)); inline)
        .to_bits();
    let product = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(mult)))
        .wide(),
    )
    .to_bits();
    f32::from_bits(engine_core::x87::x87_quiet_bits(product))
}

// Typed from 00648d30
pub fn game_play_formulas_get_force_lock_chance(e: &mut Engine, first: i32, second: i32) -> u32 {
    const F_LOCK_SKILL_BASE: u32 = 0x011d_0550;
    const ARGUMENT: u32 = 0x64;
    let difference = first.wrapping_sub(second);
    let setting = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(F_LOCK_SKILL_BASE))
    );
    let base = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                e.mem.u32(setting)
            )))
        )
    ))
    .i32();
    let value = difference.wrapping_add(base);
    let limited = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(e, crate::word_as(value), crate::word_as(ARGUMENT))
    ))
    .u32();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_7b70,
        crate::forms::methods::object_get_3(e, crate::word_as(limited), crate::word_as(0u32))
    ))
    .u32()
}

// Typed from 00648e10
pub fn game_play_formulas_pain_change_per_second(e: &mut Engine, value: f32) -> f32 {
    const SIXTY: u32 = 0x0101_2638;
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    ))) * crate::native::Main24::narrow(e.mem.f64(SIXTY)))
    .wide();
    f32::from_bits(engine_core::x87::x87_quiet_bits(
        crate::native::to_float(product).to_bits(),
    ))
}

// Typed from 00648f60
pub fn gameplayformulas_query_record_3(e: &mut Engine, value: i32) -> f32 {
    const RECORD: u32 = 0x011c_ff1c;
    const RECORD_2: u32 = 0x011d_14d0;
    const HUNDRED: u32 = 0x0101_7a40;
    let base = component_setting_bits(e, RECORD);
    let negated = -f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(base)));
    let mult = component_setting_bits(e, RECORD_2);
    let share = (crate::native::Main24::narrow(f64::from(value))
        / crate::native::Main24::narrow(e.mem.f64(HUNDRED)))
    .wide();
    let rest = (crate::native::Main24::narrow(
        (crate::native::Main24::narrow(1.0f64) - crate::native::Main24::narrow(share)).wide(),
    ) * crate::native::Main24::narrow(engine_core::x87::x87_m32(mult)))
    .wide();
    let result = crate::native::to_float(
        (crate::native::Main24::narrow(negated) - crate::native::Main24::narrow(rest)).wide(),
    )
    .to_bits();
    f32::from_bits(engine_core::x87::x87_quiet_bits(result))
}

// Typed from 0067b470
pub fn tes_dialogue_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const F_FOV: u32 = 4;
    const F_DISTANCE_START_TALKING: u32 = 0x14;
    const B_NO_HEADTRACKING: u32 = 0x10;
    const PTOPIC: u32 = 8;
    const P_TARGET_LOCATION: u32 = 0xc;
    const B_DO_NOT_CONTROL_TARGET: u32 = 0x11;
    const B_SAY_TO: u32 = 0x18;
    const E_TRIGGER_TYPE: u32 = 0x1c;
    let other = super::record_streams::component_cast_to_dialogue_data(e, other);
    if other.is_null() {
        return true;
    }
    if e.mem.f32(this.byte_add(F_FOV).addr()) != e.mem.f32(other.byte_add(F_FOV).addr()) {
        return true;
    }
    if e.mem.f32(this.byte_add(F_DISTANCE_START_TALKING).addr())
        != e.mem.f32(other.byte_add(F_DISTANCE_START_TALKING).addr())
    {
        return true;
    }
    if e.mem.u8(this.byte_add(B_NO_HEADTRACKING).addr())
        != e.mem.u8(other.byte_add(B_NO_HEADTRACKING).addr())
    {
        return true;
    }
    if ((Ptr::<()>::new(e.mem.u32(this.byte_add(PTOPIC).addr()))).addr())
        != ((Ptr::<()>::new(e.mem.u32(other.byte_add(PTOPIC).addr()))).addr())
    {
        return true;
    }
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    let other_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_TARGET_LOCATION).addr()));
    if !location.is_null() {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f600,
            crate::forms::components::package_location_compare(
                e,
                crate::word_as(location),
                crate::word_as(other_location)
            )
        ) {
            return true;
        }
    } else {
        if !other_location.is_null() {
            return true;
        }
    }
    if e.mem.u8(this.byte_add(B_DO_NOT_CONTROL_TARGET).addr())
        != e.mem.u8(other.byte_add(B_DO_NOT_CONTROL_TARGET).addr())
    {
        return true;
    }
    if e.mem.u8(this.byte_add(B_SAY_TO).addr()) != e.mem.u8(other.byte_add(B_SAY_TO).addr()) {
        return true;
    }
    e.mem.u32(this.byte_add(E_TRIGGER_TYPE).addr())
        != e.mem.u32(other.byte_add(E_TRIGGER_TYPE).addr())
}

// Typed from 0067b6f0
pub fn tes_dialogue_package_data_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_4: u32 = 4;
    const SIZE: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const FIELD_12: u32 = 0x12;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const PTOPIC: u32 = 8;
    const P_TARGET_LOCATION: u32 = 0xc;
    let base = this.addr();
    for (offset, size) in [
        (FIELD_4, SIZE),
        (FIELD_10, 1),
        (FIELD_11, 1),
        (FIELD_12, 1),
        (FIELD_14, SIZE),
        (FIELD_18, 1),
        (FIELD_1C, SIZE),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    let topic = Ptr::<()>::new(e.mem.u32(this.byte_add(PTOPIC).addr()));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(topic), 0u32)
    );
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    let has_location = !location.is_null();
    let save_location = e.with_stack(1, |e, flag| {
        e.mem.set_u8(flag.addr(), u8::from(has_location));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(flag),
                1u32,
                0u32
            )
        );
        e.mem.u8(flag.addr()) != 0
    });
    if save_location {
        let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_fb60,
            crate::forms::location_save::save_game(
                e,
                crate::word_as(location),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 0067c220
pub fn tes_follow_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const F_TRIGGER_RADIUS: u32 = 8;
    const P_START_LOCATION: u32 = 4;
    let other = super::record_streams::component_cast_to_follow_data(e, other);
    if other.is_null() {
        return true;
    }
    let radius = e.mem.f32(this.byte_add(F_TRIGGER_RADIUS).addr());
    let other_radius = e.mem.f32(other.byte_add(F_TRIGGER_RADIUS).addr());
    if radius != other_radius {
        return true;
    }
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()));
    let other_location = Ptr::<()>::new(e.mem.u32(other.byte_add(P_START_LOCATION).addr()));
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f600,
            crate::forms::components::package_location_compare(
                e,
                crate::word_as(location),
                crate::word_as(other_location)
            )
        )
    } else {
        !other_location.is_null()
    }
}

// Typed from 0067c720
pub fn patrol_ref_data_compare(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_dbf0,
        crate::forms::methods::package_event_action_compare(
            e,
            crate::word_as(this.addr() + FIELD_4),
            crate::word_as(other.wrapping_add(STEP))
        )
    ) {
        return true;
    }
    let mine = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr()),
    )));
    let theirs = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(other),
    )));
    mine != theirs
}

// Typed from 0067cfc0
pub fn tes_use_weapon_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const P_WEAPON: u32 = 0x20;
    const P_ATTACK_TARGET: u32 = 4;
    const P_TARGET_LOCATION: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const FIELD_E: u32 = 0xe;
    const FIELD_F: u32 = 0xf;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const FIELD_12: u32 = 0x12;
    const FIELD_14: u32 = 0x14;
    const FIELD_16: u32 = 0x16;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    let cast = component_cast_use_weapon(e, other);
    if cast == 0 {
        return true;
    }
    let other = Ptr::<()>::new(cast);
    if e.mem.u32(this.byte_add(P_WEAPON).addr()) != e.mem.u32(other.byte_add(P_WEAPON).addr()) {
        return true;
    }
    let mine = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
    let theirs = e.mem.u32(other.byte_add(P_ATTACK_TARGET).addr());
    if mine != 0 {
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0068_0220,
            crate::forms::package_target::compare(e, crate::word_as(mine), crate::word_as(theirs))
        ) != 0)
        {
            return true;
        }
    } else {
        if theirs != 0 {
            return true;
        }
    }
    let mine = e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr());
    let theirs = e.mem.u32(other.byte_add(P_TARGET_LOCATION).addr());
    if mine != 0 {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f600,
            crate::forms::components::package_location_compare(
                e,
                crate::word_as(mine),
                crate::word_as(theirs)
            )
        ) {
            return true;
        }
    } else {
        if theirs != 0 {
            return true;
        }
    }
    for offset in [FIELD_C, FIELD_D, FIELD_E, FIELD_F, FIELD_10, FIELD_11] {
        if (e.mem.u8(this.addr() + offset)) != e.mem.u8(cast + offset) {
            return true;
        }
    }
    for offset in [FIELD_12, FIELD_14, FIELD_16] {
        if (e.mem.u16(this.addr() + offset)) != e.mem.u16(cast + offset) {
            return true;
        }
    }
    for offset in [FIELD_18, FIELD_1C] {
        let mine = e.mem.u32(this.addr() + offset);
        let theirs = e.mem.u32(cast + offset);
        if component_wait_differs(e, mine, theirs) {
            return true;
        }
    }
    false
}

// Typed from 0067d550
pub fn tes_use_weapon_package_data_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_C: u32 = 0xc;
    const FIELD_D: u32 = 0xd;
    const FIELD_E: u32 = 0xe;
    const FIELD_F: u32 = 0xf;
    const FIELD_10: u32 = 0x10;
    const FIELD_11: u32 = 0x11;
    const FIELD_12: u32 = 0x12;
    const SIZE: u32 = 2;
    const FIELD_14: u32 = 0x14;
    const FIELD_16: u32 = 0x16;
    const FIELD_18: u32 = 0x18;
    const SIZE_2: u32 = 4;
    const FIELD_1C: u32 = 0x1c;
    const P_WEAPON: u32 = 0x20;
    const FRAME_BYTES: u32 = 4;
    const FIELD_1: u32 = 1;
    const P_ATTACK_TARGET: u32 = 4;
    const P_TARGET_LOCATION: u32 = 8;
    for (offset, size) in [
        (FIELD_C, 1),
        (FIELD_D, 1),
        (FIELD_E, 1),
        (FIELD_F, 1),
        (FIELD_10, 1),
        (FIELD_11, 1),
        (FIELD_12, SIZE),
        (FIELD_14, SIZE),
        (FIELD_16, SIZE),
        (FIELD_18, SIZE_2),
        (FIELD_1C, SIZE_2),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(size),
                0u32
            )
        );
    }
    let weapon = e.mem.u32(this.byte_add(P_WEAPON).addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(weapon), 0u32)
    );
    e.with_stack(FRAME_BYTES, |e, flags| {
        let has_target = flags.addr();
        let has_location = flags.addr() + FIELD_1;
        let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
        e.mem.set_u8(has_target, u8::from(target != 0));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(has_target),
                1u32,
                0u32
            )
        );
        if e.mem.u8(has_target) != 0 {
            let target = e.mem.u32(this.byte_add(P_ATTACK_TARGET).addr());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0720,
                crate::forms::package_target::save_game(
                    e,
                    crate::word_as(target),
                    crate::word_as(buffer)
                )
            );
        }
        let location = e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr());
        e.mem.set_u8(has_location, u8::from(location != 0));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(has_location),
                1u32,
                0u32
            )
        );
        if e.mem.u8(has_location) != 0 {
            let location = e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_fb60,
                crate::forms::location_save::save_game(
                    e,
                    crate::word_as(location),
                    crate::word_as(buffer)
                )
            );
        }
    });
}

// Typed from 0067f060
pub fn packagelocation_initialize_offset(e: &mut Engine, this: Ptr, record: Ptr) -> Ptr {
    const FIELD_8: u32 = 8;
    const I_RAD: u32 = 4;
    const FIELD_4: u32 = 4;
    const P_OBJECT: u32 = 8;
    const CASE: i8 = 4;
    const CASE_2: i8 = 5;
    const CASE_3: i8 = 2;
    const CASE_4: i8 = 3;
    let record_type = e.mem.u8(record.addr());
    e.mem.set_u8(this.addr(), record_type);
    let radius = e.mem.u32(record.addr() + FIELD_8);
    e.mem.set_u32(this.byte_add(I_RAD).addr(), radius);
    let stored = Ptr::<()>::new(e.mem.u32(record.addr() + FIELD_4));
    match i8::from_ne_bytes(record_type.to_ne_bytes()) {
        1 => {
            e.mem.set_u32(this.byte_add(P_OBJECT).addr(), stored.addr());
            e.mem.set_u32(this.byte_add(I_RAD).addr(), 0);
        }
        0 | CASE | CASE_2 => e.mem.set_u32(this.byte_add(P_OBJECT).addr(), stored.addr()),
        CASE_3 | CASE_4 => e
            .mem
            .set_u32(this.byte_add(P_OBJECT).addr(), (Ptr::<()>::NULL).addr()),
        _ => {}
    };
    this
}

// Typed from 0067f140
pub fn package_location_set_loc_type(e: &mut Engine, this: Ptr, location_type: i32) {
    const P_OBJECT: u32 = 8;
    const I_RAD: u32 = 4;
    const CASE: i32 = 6;
    if location_type
        == engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
        )
    {
        return;
    }
    e.mem.set_i8(
        this.addr(),
        i8::from_ne_bytes([location_type.to_le_bytes()[0]]),
    );
    match engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
    ) {
        1 => {
            e.mem
                .set_u32(this.byte_add(P_OBJECT).addr(), (Ptr::<()>::NULL).addr());
            e.mem.set_u32(this.byte_add(I_RAD).addr(), 0);
        }
        0..=CASE => e
            .mem
            .set_u32(this.byte_add(P_OBJECT).addr(), (Ptr::<()>::NULL).addr()),
        _ => {}
    };
}

/// A float as `FLD dword` then `FSTP qword` pass it to a `cdecl(double)` callee: its two words.
fn component_double_words(e: &mut Engine, at: u32) -> (u32, u32) {
    crate::crt::words(engine_core::x87::x87_load32(e.mem.u32(at)).to_bits())
}

// Typed from 00862430
pub fn tessaveloadgame_test_crt_finite(e: &mut Engine, _this: Ptr, vector: Ptr) -> bool {
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    for index in 0..COUNT {
        let (low, high) = component_double_words(e, vector.addr() + VALUE * index);
        if engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7595,
            crate::crt::math::finite(e, low, high)
        ) == 0
        {
            return true;
        }
    }
    for index in 0..COUNT {
        let (low, high) = component_double_words(e, vector.addr() + VALUE * index);
        if engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_75b1,
            crate::crt::math::isnan(e, low, high)
        ) != 0
        {
            return true;
        }
    }
    false
}

// Typed from 00910b10
pub fn tes_weight_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    e.mem.set_u32(
        this.addr() + FIELD_4,
        crate::native::to_float(0.0f64).to_bits(),
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_e250, record_words_0058_e250_invoke_swap_word(Ptr)),
        entry!(0x0058_e450, bgs_impact_data_save(Ptr)),
        entry!(0x0058_e790, query_value_address(Ptr) -> u32),
        entry!(0x0058_e8f0, bgsimpactdataset_get_case(u32) -> u32),
        entry!(0x0058_f010, impact_swap_destruct(Ptr)),
        entry!(0x0059_2450, initialize_data_construct(Ptr)),
        entry!(0x0059_24d0, clear_data_clear(Ptr)),
        entry!(0x0059_2560, bgstextureset_update_delete(Ptr, Ptr)),
        entry!(0x0059_26f0, bgstextureset_test_decal_data_differs(Ptr, Ptr) -> bool),
        entry!(0x0059_2e70, bs_shader_texture_set_query_string_characters(Ptr, u32) -> u32),
        entry!(0x0059_3030, bgstextureset_invoke_set_string(Ptr, u32, u32)),
        entry!(0x0059_3370, decal_words_invoke_swap_word(Ptr)),
        entry!(0x0059_62e0, media_location_controller_init_item(Ptr)),
        entry!(0x0059_afc0, tescaravan_destruct(Ptr)),
        entry!(0x0059_b0e0, tes_caravan_money_destruct(Ptr)),
        entry!(0x0059_b120, tes_caravan_money_construct(Ptr)),
        entry!(0x0059_b1b0, tes_caravan_money_save(Ptr)),
        entry!(
            0x0059_b680,
            tes_caravan_money_invoke_copy_all_components(Ptr, Ptr)
        ),
        entry!(0x0059_b740, tes_caravan_money_test_compare_all_components(Ptr, Ptr) -> bool),
        entry!(0x005e_3020, tessound_invoke_swap_u32(Ptr)),
        entry!(0x005e_a2c0, bgsperk_destruct(Ptr, u32) -> u32),
        entry!(0x005e_ba00, bgs_perk_is_perk_attainable(Ptr, Ptr) -> bool),
        entry!(0x005e_d790, initialize_offset_2(Ptr) -> Ptr),
        entry!(0x005f_5540, tes_challenge_save(Ptr)),
        entry!(0x005f_6ed0, query_string_text(Ptr) -> u16),
        entry!(0x005f_6f70, update_buffer_write(Ptr)),
        entry!(0x005f_7230, tescreature_tescreature(Ptr) -> Ptr),
        entry!(0x005f_7420, actor_value_owner_get_permanent_actor_float_value(Ptr, u32) -> f32),
        entry!(0x005f_75e0, tesactorbase_tesactorbase(Ptr) -> Ptr),
        entry!(0x005f_7900, tes_creature_destruct(Ptr)),
        entry!(0x005f_a180, tes_attack_damage_form_query_argument(Ptr, u32) -> u32),
        entry!(0x005f_beb0, tescreature_query_setting_value_address(Ptr) -> u32),
        entry!(0x005f_c5f0, tes_actor_base_test_frame_bytes(Ptr, Ptr) -> bool),
        entry!(0x005f_dfa0, tes_actor_base_test_actor(Ptr, Ptr) -> bool),
        entry!(0x005f_f280, tes_idle_form_check_idle_file(Ptr) -> bool),
        entry!(0x0060_1170, tesnpc_tesnpc(Ptr) -> Ptr),
        entry!(0x0060_35e0, tesnpc_copy(Ptr, Ptr)),
        entry!(0x0060_4250, tesnpc_get_weight(Ptr) -> f32),
        entry!(
            0x0060_44e0,
            ni_pointer_invoke_get_bool_setting_value(Ptr, i32, Ptr)
        ),
        entry!(0x0060_7850, tesnpc_query_argument(Ptr, u32) -> u32),
        entry!(
            0x0060_b240,
            tes_race_form_update_set_word_at_4(Ptr, Ptr, Ptr)
        ),
        entry!(0x0061_3120, tesrace_get_f32(Ptr) -> f32),
        entry!(0x0061_3160, tesrace_get_f32_2(Ptr) -> f32),
        entry!(0x0061_5560, construct_2(Ptr)),
        entry!(0x0061_6a20, tes_reputation_get_offset(Ptr) -> f32),
        entry!(0x0061_6a40, tes_reputation_get_offset_2(Ptr) -> f32),
        entry!(0x0061_7ea0, fld1_update_reset_tail(Ptr)),
        entry!(0x0061_7fc0, tes_skill_save(Ptr)),
        entry!(0x0064_4540, combatformulas_query_setting_ai_melee_hand_mult(f32, u32, bool) -> f32),
        entry!(0x0064_4580, combatformulas_query_combat_style_block_skill_mult(Ptr, i32, u32, bool, bool) -> f32),
        entry!(0x0064_4680, combatformulas_query_combat_style_attack_hand_bonus(Ptr, i32, u32, bool, bool, bool, bool, bool) -> f32),
        entry!(0x0064_50f0, combat_formulas_calc_weapon_damage_for_display(Ptr, f32, Ptr, Ptr) -> f32),
        entry!(0x0064_6020, tes_object_weap_get_attack_speed(Ptr, bool) -> f32),
        entry!(0x0064_6250, combatformulas_get(u32, i32) -> f64),
        entry!(0x0064_62e0, combatformulas_query_setting_damage_to_armor_percentage(f32, f32) -> f32),
        entry!(
            0x0064_6310,
            combat_formulas_calc_hand_to_hand_damage(Ptr, bool, Ptr, Ptr)
        ),
        entry!(0x0064_63a0, combatformulas_query_setting_block_skill_base(i32) -> f32),
        entry!(0x0064_63e0, combat_formulas_calc_weapon_reach(f32) -> f32),
        entry!(0x0064_6580, combat_formulas_get_knockback_speed(Ptr, i32) -> f32),
        entry!(0x0064_66e0, combatformulas_query_float_function(f32, bool) -> f32),
        entry!(0x0064_6880, combatformulas_query_case(Ptr, i32) -> f32),
        entry!(0x0064_79e0, query_value_of(u32) -> f32),
        entry!(0x0064_7ae0, query_random_float(f32) -> i32),
        entry!(0x0064_7cf0, object_get(u32) -> f64),
        entry!(0x0064_7f00, query_setting(u32, u32, u32, u8, u8, u8, u8) -> f32),
        entry!(
            0x0064_8620,
            gameplayformulas_update_record(Ptr, f32, f32, u32, bool, f32, f32, f32, bool)
        ),
        entry!(0x0064_8a10, game_play_formulas_swim_breath_time(i32) -> f32),
        entry!(0x0064_8a50, gameplayformulas_query_record(i32) -> f32),
        entry!(0x0064_8a80, gameplayformulas_query_record_2(f32) -> f32),
        entry!(0x0064_8b00, gameplayformulas_query_hour_seconds(f32, bool) -> f32),
        entry!(0x0064_8c80, gameplayformulas_query_argument_2(f32, u32) -> f32),
        entry!(0x0064_8d30, game_play_formulas_get_force_lock_chance(i32, i32) -> u32),
        entry!(0x0064_8e10, game_play_formulas_pain_change_per_second(f32) -> f32),
        entry!(0x0064_8f60, gameplayformulas_query_record_3(i32) -> f32),
        entry!(0x0067_b470, tes_dialogue_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_b6f0, tes_dialogue_package_data_save_game(Ptr, Ptr)),
        entry!(0x0067_c220, tes_follow_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_c720, patrol_ref_data_compare(Ptr, u32) -> bool),
        entry!(0x0067_cfc0, tes_use_weapon_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_d550, tes_use_weapon_package_data_save_game(Ptr, u32)),
        entry!(0x0067_f060, packagelocation_initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(0x0067_f140, package_location_set_loc_type(Ptr, i32)),
        entry!(0x0086_2430, tessaveloadgame_test_crt_finite(Ptr, Ptr) -> bool),
        entry!(0x0091_0b10, tes_weight_form_initialize_data_component(Ptr)),
    ]
}
