//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00403940
pub fn object_get(_e: &mut Engine, first: u32, second: u32) -> u32 {
    if first > second {
        first
    } else {
        second
    }
}

// Typed from 00403db0
pub fn effect_item_init_item(e: &mut Engine, this: Ptr, form: Ptr) {
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(form))
    ) {
        return;
    }
    let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if !conditions.is_null() {
        let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a20,
            crate::scripts::condition::condition_init_item(
                e,
                crate::word_as(conditions),
                crate::word_as(form)
            )
        );
    }
}

// Typed from 00403e80
pub fn effectitem_test(e: &mut Engine, setting: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(setting))
    ))
    .i32()
        != (-1)
}

// Typed from 004040b0
pub fn effect_item_save(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x5449_4645;
    const ARGUMENT: u32 = 0x14;
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_e3a0,
            crate::forms::actor_forms::invoke_swap_word(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(RECORD),
            crate::word_as(this),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_e3a0,
            crate::forms::actor_forms::invoke_swap_word(e, crate::word_as(this))
        );
    }
    let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if !conditions.is_null() {
        let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0910,
            crate::scripts::condition::condition_save(e, crate::word_as(conditions))
        );
    }
}

// Typed from 004045e0
pub fn effectitem_query_argument(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x40;
    const LIMIT: u32 = 0x11;
    let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    ))
    .ptr::<()>();
    let flags = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_0fd0,
        crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(setting))
    );
    if !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3c80,
        crate::magic::effect_processing::get_flag_table(
            e,
            crate::word_as(flags),
            crate::word_as(ARGUMENT)
        )
    ) {
        return Ptr::<()>::NULL;
    }
    let linked = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(setting))
    ))
    .ptr::<()>();
    if linked.is_null() {
        return Ptr::<()>::NULL;
    }
    let linked = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(setting))
    ))
    .ptr::<()>();
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(linked)); registers linked).u32() != LIMIT {
        return Ptr::<()>::NULL;
    }
    let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(setting))
    ))
    .ptr::<()>()
}

// Typed from 00404730
pub fn effect_item_is_usage_monitor_effect(e: &mut Engine, this: Ptr) -> bool {
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    );
    setting
        == engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_8b50,
            crate::magic::effect_setting_collection::usage_monitor_effect(e)
        )
}

// Typed from 004047f0
pub fn effectitem_query_in_order(e: &mut Engine, output: Ptr, source: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3970,
        crate::magic::operations::update_in_order(e, crate::word_as(output))
    );
    let chars = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, source)
    ));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(output),
            crate::word_as(chars),
            crate::word_as(0u32)
        )
    );
    output
}

// Typed from 004048e0
pub fn effectitem_query_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    let length = e.mem.u16(this.addr() + FIELD_4);
    if length == u16::MAX {
        let chars = e.mem.u32(this.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(chars))
        )
    } else {
        u32::from(length)
    }
}

// Typed from 00404a70
pub fn effectitem_read_global(e: &mut Engine) -> Ptr {
    const GLOBAL: u32 = 0x011c_8048;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4a80,
        crate::magic::operations::effectitem_initialize_globals(e)
    );
    Ptr::<()>::new(e.mem.u32(GLOBAL))
}

// Typed from 00404f90
pub fn setting_collection_map_remove(e: &mut Engine, this: Ptr, setting: Ptr) {
    const FIELD_10C: u32 = 0x10c;
    if (!setting.is_null())
        && (!((Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, setting)
        )))
        .is_null()))
    {
        let key = Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, setting)
        ));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0040_5430,
            crate::ai::combat_threat_map::remove_at(
                e,
                crate::word_as(this.byte_add(FIELD_10C)),
                crate::word_as(key)
            )
        );
    }
}

// Typed from 00407020
pub fn create_form_of_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_30: u32 = 0x30;
    const FIELD_38: u32 = 0x38;
    const FIELD_44: u32 = 0x44;
    const RECORD: u32 = 0x0101_2834;
    const RECORD_2: u32 = 0x0101_280c;
    const RECORD_3: u32 = 0x0101_27f4;
    const RECORD_4: u32 = 0x0101_27e0;
    const RECORD_5: u32 = 0x0101_27c0;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const FIELD_70: u32 = 0x70;
    const FIELD_78: u32 = 0x78;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_74: u32 = 0x74;
    const FIELD_80: u32 = 0x80;
    const FIELD_84: u32 = 0x84;
    const FIELD_88: u32 = 0x88;
    const FIELD_8C: u32 = 0x8c;
    const RECORD_6: u32 = 0x011c_36c0;
    const FIELD_90: u32 = 0x90;
    const RECORD_7: u32 = 0x011c_37e8;
    const FIELD_94: u32 = 0x94;
    const FIELD_98: u32 = 0x98;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_AC: u32 = 0xac;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const ARGUMENT: u32 = 0x10;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_2c50,
        crate::forms::component_members::construct_description(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + FIELD_38))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_44))
    );
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_18, RECORD_2);
    e.mem.set_u32(base + FIELD_30, RECORD_3);
    e.mem.set_u32(base + FIELD_38, RECORD_4);
    e.mem.set_u32(base + FIELD_44, RECORD_5);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_A0))
    );
    e.mem.set_u32(base + FIELD_58, 0);
    e.mem.set_f32(base + FIELD_5C, 0.0);
    e.mem.set_u32(base + FIELD_60, 0);
    e.mem.set_u32(base + FIELD_9C, u32::MAX);
    e.mem.set_u32(base + FIELD_64, u32::MAX);
    e.mem.set_u32(base + FIELD_68, u32::MAX);
    e.mem.set_u16(base + FIELD_6C, 0);
    e.mem.set_u32(base + FIELD_70, 0);
    e.mem.set_u32(base + FIELD_78, 0);
    e.mem.set_u32(base + FIELD_7C, 0);
    e.mem.set_f32(base + FIELD_74, 1.0);
    e.mem.set_u32(base + FIELD_80, 0);
    e.mem.set_u32(base + FIELD_84, 0);
    e.mem.set_u32(base + FIELD_88, 0);
    e.mem.set_u32(base + FIELD_8C, 0);
    let v7 = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD_6))
    );
    let f1 = e.mem.f32(v7);
    e.mem.set_f32(base + FIELD_90, f1);
    let v8 = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(RECORD_7))
    );
    let f2 = e.mem.f32(v8);
    e.mem.set_f32(base + FIELD_94, f2);
    e.mem.set_u32(base + FIELD_98, 0);
    e.mem.set_u32(base + FIELD_A8, 0);
    e.mem.set_u32(base + FIELD_AC, 0);
    e.mem.set_u32(base + FIELD_50, 0);
    e.mem.set_u32(base + FIELD_54, 0);
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    this
}

// Typed from 00409a30
pub fn get_offset(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_A0: u32 = 0xa0;
    ((u32::from(e.mem.u8(this.addr() + FIELD_A0))) & mask) != 0
}

// Typed from 00409aa0
pub fn set_offset(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    const FIELD_A0: u32 = 0xa0;
    let flags = u32::from(e.mem.u8(this.addr() + FIELD_A0));
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & (!mask)
    };
    e.mem.set_u8(this.addr() + FIELD_A0, flags.to_le_bytes()[0]);
}

// Typed from 00409fd0
pub fn magic_item_test_cast(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
    const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
    const STEP: u32 = 0x30;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_70: u32 = 0x70;
    let other = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_MAGIC_ITEM),
            crate::word_as(TYPE_INGREDIENT_ITEM),
            0u32
        )
    );
    if other == 0 {
        return true;
    }
    let theirs = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(other))
    )
    .addr();
    let ours = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(
            e,
            crate::word_as(this.addr().wrapping_sub(STEP))
        )
    )
    .addr();
    (theirs != ours) || (e.mem.u8(other + FIELD_A0) != (e.mem.u8(this.addr() + FIELD_70)))
}

// Typed from 0040a040
pub fn magic_item_update_cast(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
    const TYPE_INGREDIENT_ITEM: u32 = 0x0118_39dc;
    const STEP: u32 = 0x30;
    const FIELD_A0: u32 = 0xa0;
    const FIELD_70: u32 = 0x70;
    let other = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_MAGIC_ITEM),
            crate::word_as(TYPE_INGREDIENT_ITEM),
            0u32
        )
    );
    if other == 0 {
        return;
    }
    let value = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(other))
    )
    .addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_0570,
        crate::magic::magic_ball_projectile::fn_00810570(
            e,
            crate::word_as(this.addr().wrapping_sub(STEP)),
            crate::word_as(value)
        )
    );
    let flags = e.mem.u8(other + FIELD_A0);
    e.mem.set_u8(this.addr() + FIELD_70, flags);
}

// Typed from 0040c150
pub fn construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const GAME_SETTING_VTABLE: u32 = 0x0101_2114;
    const SLOT: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4920,
        crate::magic::lifecycle::effectitem_construct(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(value)
        )
    );
    e.mem.set_u32(this.addr(), GAME_SETTING_VTABLE);
    let collection = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4a70,
        crate::magic::methods::effectitem_read_global(e)
    )
    .addr();
    e.vcall(collection, SLOT, &args![this]);
    this
}

// Typed from 0040c5b0
pub fn magic_item_invoke_query(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x18;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040c030, crate::magic::effect_updates::magic_item_magic_item_init_item(e, crate::word_as(this.addr().wrapping_add(STEP)), crate::word_as(this)); registers this.addr().wrapping_add(STEP), this);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0040c9d0
pub fn magic_item_object_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040c030, crate::magic::effect_updates::magic_item_magic_item_init_item(e, crate::word_as(this.addr() + FIELD_30), crate::word_as(this)); registers this.addr() + FIELD_30, this);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0040ca10
pub fn object_get_2(_e: &mut Engine, _unused_0: u32) -> i32 {
    -1
}

// Typed from 0040e130
pub fn setting_construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const SETTING_VTABLE: u32 = 0x0101_2120;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    e.mem.set_u32(this.addr(), SETTING_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_8, name);
    e.mem.set_u32(
        this.addr() + FIELD_4,
        engine_core::x87::x87_quiet_bits(value),
    );
    this
}

// Typed from 0040e210
pub fn spellitem_get_offset(e: &mut Engine, this: Ptr, mask: u32) -> bool {
    const FIELD_40: u32 = 0x40;
    ((u32::from(e.mem.u8(this.addr() + FIELD_40))) & mask) != 0
}

// Typed from 0040e230
pub fn spellitem_set_offset(e: &mut Engine, this: Ptr, mask: u32, set: u8) {
    const FIELD_40: u32 = 0x40;
    let flags = u32::from(e.mem.u8(this.addr() + FIELD_40));
    let flags = if set != 0 {
        flags | mask
    } else {
        flags & (!mask)
    };
    e.mem.set_u8(this.addr() + FIELD_40, flags.to_le_bytes()[0]);
}

// Typed from 0040e360
pub fn spellitem_invoke_swap_on_save(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0x24;
    const ARGUMENT: u32 = 0x10;
    let data = this.addr() + FIELD_1C;
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_6b10,
            crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                e,
                crate::word_as(data)
            )
        );
    }
    let tag = e.vcall(this.addr(), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(tag),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_6b10,
            crate::forms::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                e,
                crate::word_as(data)
            )
        );
    }
}

// Typed from 005e6440
pub fn spellitem_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_6470,
        crate::forms::fields::bgsentrypointfunction_write_function_data_vtable_2(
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

// Typed from 005e7370
pub fn spellitem_destruct_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_73a0,
        crate::forms::run_005e::head_part_destruct(e, crate::word_as(this))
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

// Typed from 005e8140
pub fn spellitem_destruct_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_8170,
        crate::forms::run_005e::note_destruct(e, crate::word_as(this))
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

// Typed from 005e9560
pub fn spellitem_destruct_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9590,
        crate::forms::run_005e::perk_entry_destruct(e, crate::word_as(this))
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

// Typed from 006824e0
pub fn bstecreatetask_clear(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_8: u32 = 8;
    const LIMIT: u32 = 4;
    const LIMIT_2: u32 = 3;
    let status = e.mem.u32(this.addr() + FIELD_8);
    (status == LIMIT) || (status == LIMIT_2)
}

// Typed from 00682590
pub fn construct_2(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let base = this.addr();
    if count > 0 {
        let block = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, crate::word_as(count))
        )
        .addr();
        e.mem.set_u32(base, block);
    } else {
        e.mem.set_u32(base, 0);
    }
    e.mem.set_u32(base + FIELD_4, count);
    e.mem.set_u32(base + FIELD_8, 0);
    this
}

// Typed from 006827b0
pub fn bs_temp_effect_construct(e: &mut Engine, this: Ptr, cell: u32, lifetime: f32) -> Ptr {
    const VTABLE_BSTEMPEFFECT: u32 = 0x0106_9754;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    let base = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(base)); registers base);
    e.mem.set_u32(base, VTABLE_BSTEMPEFFECT);
    e.mem.set_u32(base + FIELD_C, cell);
    e.mem.set_u32(
        base + FIELD_8,
        engine_core::x87::x87_quiet_bits(lifetime.to_bits()),
    );
    e.mem.set_u32(base + FIELD_10, 0.0f32.to_bits());
    e.mem.set_u8(base + FIELD_14, 0);
    this
}

// Typed from 006834a0
pub fn bstempeffectdebris_get_offset(e: &mut Engine, this: Ptr, value: u32) -> bool {
    const FIELD_4: u32 = 4;
    if this.addr() == 0 {
        return false;
    }
    (e.mem.u32(this.addr() + FIELD_4)) == value
}

// Typed from 00683520
pub fn bstempeffectdebris_get_step(e: &mut Engine, _this: Ptr, position: Ptr) -> u32 {
    const STEP: u32 = 8;
    const STEP_2: u32 = 4;
    let node = e.mem.u32(position.addr());
    let item = node.wrapping_add(STEP);
    let next = e.mem.u32(node.wrapping_add(STEP_2));
    e.mem.set_u32(position.addr(), next);
    item
}

// Typed from 00683610
pub fn bstempeffectdebris_initialize_offset(e: &mut Engine, this: Ptr, node: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u32(node + FIELD_4, 0);
    let head = e.mem.u32(base + FIELD_4);
    e.mem.set_u32(node, head);
    if e.mem.u32(base + FIELD_4) != 0 {
        let head = e.mem.u32(base + FIELD_4);
        e.mem.set_u32(head + FIELD_4, node);
    } else {
        e.mem.set_u32(base + FIELD_8, node);
    }
    e.mem.set_u32(base + FIELD_4, node);
    let count = e.mem.u32(base + FIELD_C).wrapping_add(1);
    e.mem.set_u32(base + FIELD_C, count);
}

// Typed from 00683670
pub fn bstempeffectdebris_get_offset_2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let tail = e.mem.u32(base + FIELD_8);
    let previous = e.mem.u32(tail + FIELD_4);
    e.mem.set_u32(base + FIELD_8, previous);
    if e.mem.u32(base + FIELD_8) != 0 {
        let tail_now = e.mem.u32(base + FIELD_8);
        e.mem.set_u32(tail_now, 0);
    } else {
        e.mem.set_u32(base + FIELD_4, 0);
    }
    let item = e.mem.u32(tail + FIELD_8);
    e.vcall(base, SLOT, &args![tail]);
    let count = e.mem.u32(base + FIELD_C).wrapping_sub(1);
    e.mem.set_u32(base + FIELD_C, count);
    item
}

// Typed from 00683870
pub fn bstempeffectdebris_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_3850,
        crate::magic::fields::bstempeffectdebris_write_vtable_list_base(e, crate::word_as(this))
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

// Typed from 00688610
pub fn bs_dismember_skin_instance_destructor(e: &mut Engine, this: Ptr) {
    const BS_DISMEMBER_SKIN_INSTANCE_VTABLE: u32 = 0x0106_9a84;
    const STEP: u32 = 0x38;
    const STEP_2: u32 = 0x34;
    let a = this.addr();
    e.mem.set_u32(a, BS_DISMEMBER_SKIN_INSTANCE_VTABLE);
    let array = e.mem.u32(a.wrapping_add(STEP));
    if array != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(array))
        );
        e.mem.set_u32(a.wrapping_add(STEP), 0);
        e.mem.set_u32(a.wrapping_add(STEP_2), 0);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_5580,
        crate::dispatch::components::ni_skin_instance_destruct(e, crate::word_as(this))
    );
}

// Typed from 00688730
pub fn bstempeffectgeometrydecal_query_pointer_at_30(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_B8: u32 = 0xb8;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_B8)
    )) == 0
    {
        return 0;
    }
    let held = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_B8)
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, crate::word_as(held))
    )
}

// Typed from 00688fc0
pub fn bstempeffectparticle_construct(
    e: &mut Engine,
    this: Ptr,
    cell: u32,
    lifetime: f32,
    filename: u32,
    follow: u32,
) -> Ptr {
    const VTABLE: u32 = 0x0106_9c5c;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_68: u32 = 0x68;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_58: u32 = 0x58;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(cell),
            crate::word_as(engine_core::x87::x87_quiet_bits(lifetime.to_bits()))
        )
    );
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_18),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_20),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6a80,
        crate::dispatch::math::transform_new(e, crate::word_as(base + FIELD_24))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + FIELD_68))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_18),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_20),
            crate::word_as(follow)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, crate::word_as(base + FIELD_24))
    );
    e.mem.set_u32(base + FIELD_1C, filename);
    e.mem.set_u32(base + FIELD_58, 0);
    this
}

// Typed from 00689af0
pub fn bs_temp_effect_particle_check_should_save(e: &mut Engine, this: Ptr) -> bool {
    const FIELD_1C: u32 = 0x1c;
    const FIELD_18: u32 = 0x18;
    ((e.mem.u32(this.addr() + FIELD_1C)) != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        )) != 0)
}

// Typed from 0068a7d0
pub fn bstempeffectparticle_invoke_bs_sound_handle_set_position(
    e: &mut Engine,
    this: Ptr,
    position: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let x = engine_core::x87::x87_quiet_bits(e.mem.u32(position));
    let y = engine_core::x87::x87_quiet_bits(e.mem.u32(position + FIELD_4));
    let z = engine_core::x87::x87_quiet_bits(e.mem.u32(position + FIELD_8));
    e.call(0x00ad_8b60, &args![this, x, y, z]);
}

// Typed from 0068ac40
pub fn construct_3(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const NI_T_ARRAY_VTABLE: u32 = 0x0106_9d7c;
    const M_US_MAX_SIZE: u32 = 8;
    const M_US_GROW_BY: u32 = 0xe;
    const M_US_SIZE: u32 = 0xa;
    const M_US_E_SIZE: u32 = 0xc;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NI_T_ARRAY_VTABLE);
    e.mem.set_u16(this.byte_add(M_US_MAX_SIZE).addr(), max_size);
    e.mem.set_u16(this.byte_add(M_US_GROW_BY).addr(), grow_by);
    e.mem.set_u16(this.byte_add(M_US_SIZE).addr(), 0);
    e.mem.set_u16(this.byte_add(M_US_E_SIZE).addr(), 0);
    let max_size = e.mem.u16(this.byte_add(M_US_MAX_SIZE).addr());
    let elements = if max_size > 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0096_afc0,
            crate::forms::methods::allocate_words(e, u32::from(max_size))
        )
        .addr()
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(M_P_BASE).addr(), elements);
    this
}

// Typed from 0068c890
pub fn bstempeffectsimpledecal_get_offset(e: &mut Engine, this: Ptr, mask: u16) -> bool {
    const FIELD_18: u32 = 0x18;
    ((e.mem.u16(this.addr() + FIELD_18)) & mask) != 0
}

// Typed from 006c6200
pub fn magicshaderhiteffect_update_array_destruct_items(e: &mut Engine, this: Ptr, free: u8) {
    const STEP: u32 = 4;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(STEP)) == 0 {
        return;
    }
    let buffer = e.mem.u32(base.wrapping_add(STEP));
    let size = e.mem.u32(base.wrapping_add(STEP_2));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2820,
        crate::magic::arrays::destroy_elements(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    if free != 0 {
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_8500,
            crate::pathing::search::free_data(e, crate::word_as(this))
        );
        e.mem.set_u32(base.wrapping_add(STEP), 0);
        e.mem.set_u32(base.wrapping_add(STEP_3), 0);
    }
    e.mem.set_u32(base.wrapping_add(STEP_2), 0);
}

// Typed from 00806da0
pub fn value_and_conditions_effect_get_save_size(e: &mut Engine, this: Ptr, word: u32) -> u16 {
    const STEP: u16 = 4;
    let size = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4f80,
        crate::magic::active_effect::active_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    size.wrapping_add(STEP)
}

// Typed from 0080cea0
pub fn night_eye_effect_update(e: &mut Engine, this: Ptr, seconds: f32) {
    let seconds = engine_core::x87::x87_quiet_bits(seconds.to_bits());
    engine_core::typed_call!(crate::magic::FAMILY, 0x0082c660, crate::magic::effect_updates::value_modifier_effect_update(e, crate::word_as(this), crate::word_as(seconds)); registers this, seconds);
}

// Typed from 0080f350
pub fn value_and_conditions_effect_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const SLOT: u32 = 0;
    const LIMIT: u8 = 8;
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6420,
        crate::magic::active_effect::active_effect_load_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let byte = e.vcall(buffer, SLOT, &args![]).u8();
    if byte >= LIMIT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + FIELD_4C),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 0081b700
pub fn magic_hit_effect_constructor(e: &mut Engine, this: Ptr, target: u32, effect: u32) -> Ptr {
    const MAGIC_HIT_EFFECT_VTABLE: u32 = 0x0107_b0ec;
    const P_TARGET: u32 = 0x1c;
    const P_CELL: u32 = 0xc;
    const P_EFFECT: u32 = 0x18;
    const F_AGE: u32 = 0x20;
    const DEFAULT_LIFETIME: u32 = 0x0101_6970;
    const F_LIFETIME: u32 = 8;
    const B_FINISHED: u32 = 0x24;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_27b0,
        crate::magic::methods::bs_temp_effect_construct(e, crate::word_as(this), 0u32, 0.0f32)
    );
    e.mem.set_u32(this.addr(), MAGIC_HIT_EFFECT_VTABLE);
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), target);
    if e.mem.u32(this.byte_add(P_TARGET).addr()) != 0 {
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
        );
        e.mem.set_u32(this.byte_add(P_CELL).addr(), cell);
    }
    e.mem.set_u32(this.byte_add(P_EFFECT).addr(), effect);
    e.mem.set_u32(this.byte_add(F_AGE).addr(), 0);
    let lifetime = engine_core::x87::x87_quiet_bits(e.mem.u32(DEFAULT_LIFETIME));
    e.mem.set_u32(this.byte_add(F_LIFETIME).addr(), lifetime);
    e.mem.set_u8(this.byte_add(B_FINISHED).addr(), 0);
    this
}

// Typed from 0081bc70
pub fn magichiteffect_invoke_effect_object(e: &mut Engine, this: Ptr, node: u32) {
    const SLOT: u32 = 0xdc;
    if engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    let object = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    );
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(object))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this),
            crate::word_as(cell)
        )
    );
    if (node == 0)
        || ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        )) == 0)
    {
        return;
    }
    let cell = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    if engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0054_5cb0,
        crate::multibound::getters::cell_3d(e, crate::word_as(cell))
    ) == 0
    {
        return;
    }
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_11e0,
        crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
    ) != 0
    {
        let cell = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        let cell_3d = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, crate::word_as(cell))
        );
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        );
        if cell_3d
            == engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(parent))
            )
        {
            return;
        }
    }
    let cell = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    let root = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_97a0,
        crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(cell))
    )
    .addr();
    e.vcall(root, SLOT, &args![node, 1u32]);
}

// Typed from 0081bd80
pub fn magic_hit_effect_save_game(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
    const STEP: u32 = 0x20;
    const ARGUMENT: u32 = 4;
    const STEP_2: u32 = 0x24;
    const LIMIT: u8 = 0x72;
    const STEP_3: u32 = 8;
    let base = this.addr();
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(STEP_2)),
            1u32
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= LIMIT
    {
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(manager),
                crate::word_as(base.wrapping_add(STEP_3)),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 0081bde0
pub fn magic_hit_effect_load_game(e: &mut Engine, this: Ptr, effect: u32, target: u32) {
    const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
    const STEP: u32 = 0x20;
    const ARGUMENT: u32 = 4;
    const STEP_2: u32 = 0x24;
    const LIMIT: u8 = 0x72;
    const STEP_3: u32 = 8;
    const P_EFFECT: u32 = 0x18;
    const P_TARGET: u32 = 0x1c;
    let base = this.addr();
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(STEP_2)),
            1u32
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= LIMIT
    {
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(manager),
                crate::word_as(base.wrapping_add(STEP_3)),
                crate::word_as(ARGUMENT)
            )
        );
    }
    e.mem.set_u32(this.byte_add(P_EFFECT).addr(), effect);
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), target);
}

// Typed from 0081be50
pub fn magic_hit_effect_init_load_game(e: &mut Engine, this: Ptr, _unused_1: u32, target: u32) {
    const P_CELL: u32 = 0xc;
    if target != 0 {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
        );
        e.mem.set_u32(this.byte_add(P_CELL).addr(), cell);
    }
}

// Typed from 0081c470
pub fn magic_light_fade(e: &mut Engine, this: Ptr, fade_in: u8, time: f32) {
    const B_FADE_IN: u32 = 0x18;
    const F_FADE_TARGET_TIME: u32 = 0x14;
    const F_FADE_TIMER: u32 = 0x10;
    e.mem.set_u8(this.byte_add(B_FADE_IN).addr(), fade_in);
    e.mem.set_u32(
        this.byte_add(F_FADE_TARGET_TIME).addr(),
        engine_core::x87::x87_quiet_bits(time.to_bits()),
    );
    e.mem.set_u32(this.byte_add(F_FADE_TIMER).addr(), 0);
}

// Typed from 0081c810
pub fn magic_model_hit_effect_destructor(e: &mut Engine, this: Ptr) {
    const MAGIC_MODEL_HIT_EFFECT_VTABLE: u32 = 0x0107_b24c;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0xe8;
    const FIELD_34: u32 = 0x34;
    const P_FILENAME: u32 = 0x2c;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const B_OWN_PATH: u32 = 0x28;
    const FIELD_38: u32 = 0x38;
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_MODEL_HIT_EFFECT_VTABLE);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_30)
    )) != 0
    {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_30)
        );
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
        );
        if parent != 0 {
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_30)
            );
            e.vcall(parent, SLOT, &args![object]);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_30),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_34),
            engine_core::Ptr::new(0)
        )
    );
    let name = e.mem.u32(this.byte_add(P_FILENAME).addr());
    if (name != 0) && (e.mem.i8(name) != 0) {
        let loader = e.mem.u32(MODEL_LOADER);
        let name = e.mem.u32(this.byte_add(P_FILENAME).addr());
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(name), 0u8, crate::word_as(1u32)); words loader, name, 0u32, 1u32);
        if e.mem.u8(this.byte_add(B_OWN_PATH).addr()) != 0 {
            let name = e.mem.u32(this.byte_add(P_FILENAME).addr());
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(name))
            );
        }
    }
    e.mem.set_u32(this.byte_add(P_FILENAME).addr(), 0);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_5b20,
        crate::cell_refs::lifecycle::extradataobjects_release(e, crate::word_as(base + FIELD_38))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_34))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b7b0,
        crate::magic::operations::magic_hit_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 0081d5a0
pub fn magic_model_hit_effect_check_should_save(e: &mut Engine, this: Ptr) -> u8 {
    const EFFECT: u32 = 0x18;
    const P_TARGET: u32 = 0x1c;
    const P_FILENAME: u32 = 0x2c;
    if e.mem.u32(this.addr().wrapping_add(EFFECT)) != 0 {
        return 0;
    }
    if (e.mem.u32(this.byte_add(P_TARGET).addr()) == 0)
        || (e.mem.u32(this.byte_add(P_FILENAME).addr()) == 0)
    {
        return 0;
    }
    1
}

// Typed from 0081e3d0
pub fn magicprojectile_query_reference_cell(e: &mut Engine, this: Ptr) -> u8 {
    const TES: u32 = 0x011d_ea10;
    const SLOT: u32 = 0x10;
    let cell = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let tes = e.mem.u32(TES);
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 1u8); words tes, cell, 1u32)
    {
        return 1;
    }
    if this.addr() != 0 {
        e.vcall(this.addr(), SLOT, &args![1u32]);
    }
    0
}

// Typed from 0081ea40
pub fn magic_projectile_init_load_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const P_CASTER: u32 = 0x94;
    const P_SPELL: u32 = 0x98;
    const STEP: u32 = 0xc;
    const ARGUMENT: u32 = 2;
    const P_DOMINANT_EFFECT: u32 = 0x9c;
    const P_AV_EFFECT: u32 = 0xa0;
    const SLOT: u32 = 0x1c8;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    let base = this.addr();
    let id = e.mem.u32(this.byte_add(P_CASTER).addr());
    let caster = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_8c60,
        crate::magic::magic_caster::magic_caster_get_magic_caster_by_numeric_id(
            e,
            crate::word_as(id)
        )
    );
    e.mem.set_u32(this.byte_add(P_CASTER).addr(), caster);
    let id = e.mem.u32(this.byte_add(P_SPELL).addr());
    let spell = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_a250,
        crate::magic::effect_processing::magic_item_get_magic_item_by_numeric_id(
            e,
            crate::word_as(id)
        )
    );
    e.mem.set_u32(this.byte_add(P_SPELL).addr(), spell);
    let list = e.mem.u32(this.byte_add(P_SPELL).addr()).wrapping_add(STEP);
    let dominant = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_64d0, crate::magic::effect_item_list::costliest_effect(e, crate::word_as(list), crate::word_as(ARGUMENT), 0u8); words list, ARGUMENT, 0u32);
    e.mem
        .set_u32(this.byte_add(P_DOMINANT_EFFECT).addr(), dominant);
    let spell = e.mem.u32(this.byte_add(P_SPELL).addr());
    let setting = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(spell), crate::word_as(0u32)); registers spell, 0u32).u32();
    e.mem.set_u32(this.byte_add(P_AV_EFFECT).addr(), setting);
    e.vcall(base, SLOT, &args![0u32]);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_2490,
        crate::ai::mobile_object::init_load_game(
            e,
            crate::word_as(base),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(base))
    ))
    .u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_d470,
        crate::ai::process_lists::remove_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(base),
            crate::word_as(kind)
        )
    );
    let kind = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_1850,
        crate::ai::mobile_object::current_process_type(e, crate::word_as(base))
    ))
    .u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_d450,
        crate::ai::process_lists::add_reference(
            e,
            crate::word_as(PROCESS_LISTS),
            crate::word_as(base),
            crate::word_as(kind),
            0u32,
            0u32,
            0u32
        )
    );
    if (e.mem.u32(this.byte_add(P_CASTER).addr()) == 0)
        || (e.mem.u32(this.byte_add(P_SPELL).addr()) == 0)
    {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_a3d0,
            crate::forms::record_streams::tes_save_load_game_add_form_to_deferred_deletions_list(
                e,
                crate::word_as(save_load),
                crate::word_as(base)
            )
        );
    }
}

// Typed from 0081eb50
pub fn magicprojectile_get_p_caster(e: &mut Engine, this: Ptr, caster: u32) -> u8 {
    const P_CASTER: u32 = 0x94;
    const SLOT: u32 = 0xc4;
    if caster != e.mem.u32(this.byte_add(P_CASTER).addr()) {
        return 0;
    }
    e.mem.set_u32(this.byte_add(P_CASTER).addr(), 0);
    e.vcall(this.addr(), SLOT, &args![1u32]);
    1
}

// Typed from 00820b70
pub fn magicshaderhiteffect_initialize_step(e: &mut Engine, this: Ptr, value: f32) {
    const STEP: u32 = 0x64;
    const VALUE: u32 = 2;
    const STEP_2: u32 = 0x68;
    e.mem.set_u32(this.addr().wrapping_add(STEP), VALUE);
    e.mem.set_u32(
        this.addr().wrapping_add(STEP_2),
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00821600
pub fn magicshaderhiteffect_set_step(e: &mut Engine, this: Ptr, value: u32) {
    const STEP: u32 = 0x78;
    e.mem.set_u32(
        this.addr().wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(value),
    );
}

// Typed from 00821620
pub fn magicshaderhiteffect_set_step_2(e: &mut Engine, this: Ptr, value: f32) {
    const STEP: u32 = 0x130;
    e.mem.set_u32(
        this.addr().wrapping_add(STEP),
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00821f70
pub fn magic_shader_hit_effect_finish_init_load_game(
    e: &mut Engine,
    this: Ptr,
    effect: u32,
    reference: u32,
    shader: u32,
) {
    const P_EFFECT_DATA: u32 = 0x30;
    const F_AGE: u32 = 0x20;
    const B_FINISHED: u32 = 0x24;
    const SLOT: u32 = 0xc4;
    const SLOT_2: u32 = 0x94;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_05e0,
        crate::ai::run_008d05c0::empty_3(
            e,
            crate::word_as(base),
            crate::word_as(effect),
            crate::word_as(reference),
            0u32
        )
    );
    if effect != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, effect)
        );
        let setting = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(item), crate::word_as(0u32)); registers item, 0u32).u32();
        let found = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7820,
            crate::magic::effect_setting::effect_shader(e, crate::word_as(setting))
        );
        e.mem.set_u32(this.byte_add(P_EFFECT_DATA).addr(), found);
    } else {
        e.mem.set_u32(this.byte_add(P_EFFECT_DATA).addr(), shader);
    }
    let age = engine_core::x87::x87_quiet_bits(e.mem.u32(this.byte_add(F_AGE).addr()));
    let finished = e.mem.u8(this.byte_add(B_FINISHED).addr());
    e.vcall(base, SLOT, &args![]);
    e.mem.set_u32(
        this.byte_add(F_AGE).addr(),
        engine_core::x87::x87_quiet_bits(age),
    );
    e.mem.set_u8(this.byte_add(B_FINISHED).addr(), finished);
    e.vcall(base, SLOT_2, &args![0u32]);
}

// Typed from 00822010
pub fn magic_shader_hit_effect_check_should_save(e: &mut Engine, this: Ptr) -> u8 {
    const STEP: u32 = 0x18;
    const P_TARGET: u32 = 0x1c;
    const P_EFFECT_DATA: u32 = 0x30;
    const B_WEAPON_ENCHANTMENT: u32 = 0x28;
    if e.mem.u32(this.addr().wrapping_add(STEP)) != 0 {
        return 0;
    }
    if ((e.mem.u32(this.byte_add(P_TARGET).addr()) == 0)
        || (e.mem.u32(this.byte_add(P_EFFECT_DATA).addr()) == 0))
        || (e.mem.u8(this.byte_add(B_WEAPON_ENCHANTMENT).addr()) != 0)
    {
        return 0;
    }
    let skipped = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_d0d0,
        crate::magic::hit_effects::shader_word(e)
    );
    u8::from(e.mem.u32(this.byte_add(P_EFFECT_DATA).addr()) != skipped)
}

// Typed from 00822060
pub fn magic_shader_hit_effect_get_save_size_ov2(e: &mut Engine, this: Ptr) -> u16 {
    const VALUE: u16 = 4;
    const STEP: u16 = 4;
    const P_TARGET: u32 = 0x1c;
    const SLOT: u32 = 0xd0;
    let size = VALUE.wrapping_add(STEP);
    let target = e.mem.u32(this.byte_add(P_TARGET).addr());
    let more = e.vcall(this.addr(), SLOT, &args![0u32, target]).u16();
    size.wrapping_add(more)
}

// Typed from 008222f0
pub fn magic_shader_hit_effect_load_game_ov3(e: &mut Engine, this: Ptr, buffer: u32) {
    const STEP: u32 = 0x28;
    const STEP_2: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const SLOT: u32 = 0;
    const LIMIT: u8 = 8;
    const STEP_3: u32 = 0x60;
    const STEP_4: u32 = 0x64;
    const STEP_5: u32 = 0x4c;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const RTTI: u32 = 0x0118_3108;
    const P_WORN_OBJECT: u32 = 0x2c;
    const TYPE_TES_EFFECT_SHADER: u32 = 0x0118_3918;
    const P_EFFECT_DATA: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_bed0,
        crate::magic::lifecycle::magic_hit_effect_load_game_ov2(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(STEP)),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT)
        )
    );
    if e.vcall(buffer, SLOT, &args![]).u8() >= LIMIT {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base.wrapping_add(STEP_3)),
                crate::word_as(ARGUMENT)
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(base.wrapping_add(STEP_4)),
                crate::word_as(ARGUMENT)
            )
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(STEP_5)),
            1u32
        )
    );
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let worn = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(RTTI),
            0u32
        )
    );
    e.mem.set_u32(this.byte_add(P_WORN_OBJECT).addr(), worn);
    let id = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48a0,
        crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer))
    );
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let shader = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_EFFECT_SHADER),
            0u32
        )
    );
    e.mem.set_u32(this.byte_add(P_EFFECT_DATA).addr(), shader);
}

// Typed from 008223d0
pub fn magic_shader_hit_effect_finish_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const F_AGE: u32 = 0x20;
    const B_FINISHED: u32 = 0x24;
    const SLOT: u32 = 0xc4;
    const SLOT_2: u32 = 0x94;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009d_ace0,
        crate::ai::lifecycle::combat_procedure_use_combat_item_init_load_game(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    let age = engine_core::x87::x87_quiet_bits(e.mem.u32(this.byte_add(F_AGE).addr()));
    let finished = e.mem.u8(this.byte_add(B_FINISHED).addr());
    e.vcall(base, SLOT, &args![]);
    e.mem.set_u32(
        this.byte_add(F_AGE).addr(),
        engine_core::x87::x87_quiet_bits(age),
    );
    e.mem.set_u8(this.byte_add(B_FINISHED).addr(), finished);
    e.vcall(base, SLOT_2, &args![0u32]);
}

// Typed from 008225d0
pub fn magicshaderhiteffect_query_operator_new(e: &mut Engine, _this: Ptr, count: u32) -> u32 {
    const SHIFT: u32 = 2;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(count << SHIFT))
    )
    .addr()
}

// Typed from 00826060
pub fn non_actor_magic_target_add_target(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    flag: u8,
) -> u8 {
    let added = e
        .call(
            0x0082_30f0,
            &args![this, first, second, third, u32::from(flag)],
        )
        .u8();
    if added != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_3c40,
            crate::magic::magic_target::update_target(
                e,
                crate::word_as(this),
                crate::word_as(1.0f32.to_bits())
            )
        );
    }
    added
}

// Typed from 00826570
pub fn paralysis_effect_revert(e: &mut Engine, this: Ptr, reference: u32) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(reference))
    );
    let body = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
    )
    .addr();
    if body != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_f210, crate::havok::ragdoll_motion::set_fixed(e, Ptr::new(body), false, 1u32); words body, 0u32, 1u32);
    }
}

// Typed from 00827200
pub fn reanimateeffect_query_quaternion_set(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, this)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_26e0,
        crate::havok::operations::hk_quaternion_set(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    this
}

// Typed from 00827340
pub fn reanimate_effect_check_target(e: &mut Engine, _this: Ptr, target: u32) -> u8 {
    const SLOT: u32 = 4;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const TYPE_CHARACTER: u32 = 0x011a_0f14;
    const SLOT_2: u32 = 0x22c;
    const LIMIT: u32 = 6;
    let reference = e.vcall(target, SLOT, &args![]).u32();
    let character = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(reference),
            0u32,
            crate::word_as(TYPE_TES_OBJECT_REFR),
            crate::word_as(TYPE_CHARACTER),
            0u32
        )
    );
    if (((character != 0) && e.vcall(character, SLOT_2, &args![0u32]).bool())
        && (!engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_8d80,
            crate::forms::methods::tesnpc_test_limit(e, crate::word_as(character))
        )))
        && (engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(character))
        ) != LIMIT)
    {
        return 1;
    }
    0
}

// Typed from 00827440
pub fn reanimate_effect_get_save_size(e: &mut Engine, this: Ptr, argument: u32) -> u16 {
    const STEP: u16 = 4;
    const STEP_2: u16 = 0xc;
    const STEP_3: u16 = 0x10;
    let size = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4f80,
        crate::magic::active_effect::active_effect_get_save_size(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    size.wrapping_add(STEP)
        .wrapping_add(STEP)
        .wrapping_add(STEP_2)
        .wrapping_add(STEP_3)
}

// Typed from 008276e0
pub fn reanimate_effect_revert(e: &mut Engine, this: Ptr, reference: u32) {
    const I_STATE: u32 = 0x4c;
    const STATE_COMMANDED: i32 = 0x32;
    const SLOT: u32 = 0x1d0;
    const P_BODY: u32 = 0x48;
    const SLOT_2: u32 = 0xe4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(reference))
    );
    if (((e.mem.i32(this.byte_add(I_STATE).addr()) < STATE_COMMANDED) && (reference != 0))
        && (e.vcall(reference, SLOT, &args![]).u32() != 0))
        && (e.mem.u32(this.byte_add(P_BODY).addr()) != 0)
    {
        let body = e.mem.u32(this.byte_add(P_BODY).addr());
        e.vcall(body, SLOT_2, &args![1u32]);
    }
}

// Typed from 0082b8a0
pub fn value_and_conditions_effect_copy_data(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
    const TYPE_VALUE_AND_CONDITIONS_EFFECT: u32 = 0x011a_13d0;
    const E_TARGET_BODY_PART: u32 = 0x4c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_bbe0,
        crate::magic::operations::value_modifier_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    );
    let target = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_ACTIVE_EFFECT),
            crate::word_as(TYPE_VALUE_AND_CONDITIONS_EFFECT),
            0u32
        )
    );
    if target != 0 {
        let body_part = e.mem.u32(this.byte_add(E_TARGET_BODY_PART).addr());
        e.mem.set_u32(
            ((Ptr::<()>::new(target)).byte_add(E_TARGET_BODY_PART)).addr(),
            body_part,
        );
    }
}

// Typed from 0082bc30
pub fn value_modifier_effect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(block),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    )
    .addr()
}

// Typed from 0082d060
pub fn vampirismeffect_test_rt_cast(e: &mut Engine, _this: Ptr, target: u32) -> bool {
    const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
    const TYPE_CHARACTER: u32 = 0x011a_0f14;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(target),
            0u32,
            crate::word_as(TYPE_MAGIC_TARGET),
            crate::word_as(TYPE_CHARACTER),
            0u32
        )
    ) != 0
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_3940, object_get(u32, u32) -> u32),
        entry!(0x0040_3db0, effect_item_init_item(Ptr, Ptr)),
        entry!(0x0040_3e80, effectitem_test(Ptr) -> bool),
        entry!(0x0040_40b0, effect_item_save(Ptr)),
        entry!(0x0040_45e0, effectitem_query_argument(Ptr) -> Ptr),
        entry!(0x0040_4730, effect_item_is_usage_monitor_effect(Ptr) -> bool),
        entry!(0x0040_47f0, effectitem_query_in_order(Ptr, Ptr) -> Ptr),
        entry!(0x0040_48e0, effectitem_query_offset(Ptr) -> u32),
        entry!(0x0040_4a70, effectitem_read_global() -> Ptr),
        entry!(0x0040_4f90, setting_collection_map_remove(Ptr, Ptr)),
        entry!(0x0040_7020, create_form_of_type_construct(Ptr) -> Ptr),
        entry!(0x0040_9a30, get_offset(Ptr, u32) -> bool),
        entry!(0x0040_9aa0, set_offset(Ptr, u32, u8)),
        entry!(0x0040_9fd0, magic_item_test_cast(Ptr, u32) -> bool),
        entry!(0x0040_a040, magic_item_update_cast(Ptr, u32)),
        entry!(0x0040_c150, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0040_c5b0, magic_item_invoke_query(Ptr)),
        entry!(0x0040_c9d0, magic_item_object_init_item(Ptr)),
        entry!(0x0040_ca10, object_get_2(u32) -> i32),
        entry!(0x0040_e130, setting_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0040_e210, spellitem_get_offset(Ptr, u32) -> bool),
        entry!(0x0040_e230, spellitem_set_offset(Ptr, u32, u8)),
        entry!(0x0040_e360, spellitem_invoke_swap_on_save(Ptr)),
        entry!(0x005e_6440, spellitem_destruct(Ptr, u32) -> Ptr),
        entry!(0x005e_7370, spellitem_destruct_2(Ptr, u32) -> Ptr),
        entry!(0x005e_8140, spellitem_destruct_3(Ptr, u32) -> Ptr),
        entry!(0x005e_9560, spellitem_destruct_4(Ptr, u32) -> Ptr),
        entry!(0x0068_24e0, bstecreatetask_clear(Ptr) -> bool),
        entry!(0x0068_2590, construct_2(Ptr, u32) -> Ptr),
        entry!(0x0068_27b0, bs_temp_effect_construct(Ptr, u32, f32) -> Ptr),
        entry!(0x0068_34a0, bstempeffectdebris_get_offset(Ptr, u32) -> bool),
        entry!(0x0068_3520, bstempeffectdebris_get_step(Ptr, Ptr) -> u32),
        entry!(0x0068_3610, bstempeffectdebris_initialize_offset(Ptr, u32)),
        entry!(0x0068_3670, bstempeffectdebris_get_offset_2(Ptr) -> u32),
        entry!(0x0068_3870, bstempeffectdebris_destruct(Ptr, u32) -> Ptr),
        entry!(0x0068_8610, bs_dismember_skin_instance_destructor(Ptr)),
        entry!(0x0068_8730, bstempeffectgeometrydecal_query_pointer_at_30(Ptr) -> u32),
        entry!(0x0068_8fc0, bstempeffectparticle_construct(Ptr, u32, f32, u32, u32) -> Ptr),
        entry!(0x0068_9af0, bs_temp_effect_particle_check_should_save(Ptr) -> bool),
        entry!(
            0x0068_a7d0,
            bstempeffectparticle_invoke_bs_sound_handle_set_position(Ptr, u32)
        ),
        entry!(0x0068_ac40, construct_3(Ptr, u16, u16) -> Ptr),
        entry!(0x0068_c890, bstempeffectsimpledecal_get_offset(Ptr, u16) -> bool),
        entry!(
            0x006c_6200,
            magicshaderhiteffect_update_array_destruct_items(Ptr, u8)
        ),
        entry!(0x0080_6da0, value_and_conditions_effect_get_save_size(Ptr, u32) -> u16),
        entry!(0x0080_cea0, night_eye_effect_update(Ptr, f32)),
        entry!(
            0x0080_f350,
            value_and_conditions_effect_load_game_ov2(Ptr, u32)
        ),
        entry!(0x0081_b700, magic_hit_effect_constructor(Ptr, u32, u32) -> Ptr),
        entry!(0x0081_bc70, magichiteffect_invoke_effect_object(Ptr, u32)),
        entry!(0x0081_bd80, magic_hit_effect_save_game(Ptr, u32, u32)),
        entry!(0x0081_bde0, magic_hit_effect_load_game(Ptr, u32, u32)),
        entry!(0x0081_be50, magic_hit_effect_init_load_game(Ptr, u32, u32)),
        entry!(0x0081_c470, magic_light_fade(Ptr, u8, f32)),
        entry!(0x0081_c810, magic_model_hit_effect_destructor(Ptr)),
        entry!(0x0081_d5a0, magic_model_hit_effect_check_should_save(Ptr) -> u8),
        entry!(0x0081_e3d0, magicprojectile_query_reference_cell(Ptr) -> u8),
        entry!(0x0081_ea40, magic_projectile_init_load_game(Ptr, u32, u32)),
        entry!(0x0081_eb50, magicprojectile_get_p_caster(Ptr, u32) -> u8),
        entry!(0x0082_0b70, magicshaderhiteffect_initialize_step(Ptr, f32)),
        entry!(0x0082_1600, magicshaderhiteffect_set_step(Ptr, u32)),
        entry!(0x0082_1620, magicshaderhiteffect_set_step_2(Ptr, f32)),
        entry!(
            0x0082_1f70,
            magic_shader_hit_effect_finish_init_load_game(Ptr, u32, u32, u32)
        ),
        entry!(0x0082_2010, magic_shader_hit_effect_check_should_save(Ptr) -> u8),
        entry!(0x0082_2060, magic_shader_hit_effect_get_save_size_ov2(Ptr) -> u16),
        entry!(0x0082_22f0, magic_shader_hit_effect_load_game_ov3(Ptr, u32)),
        entry!(
            0x0082_23d0,
            magic_shader_hit_effect_finish_load_game(Ptr, u32)
        ),
        entry!(0x0082_25d0, magicshaderhiteffect_query_operator_new(Ptr, u32) -> u32),
        entry!(0x0082_6060, non_actor_magic_target_add_target(Ptr, u32, u32, u32, u8) -> u8),
        entry!(0x0082_6570, paralysis_effect_revert(Ptr, u32)),
        entry!(0x0082_7200, reanimateeffect_query_quaternion_set(Ptr, u32) -> Ptr),
        entry!(0x0082_7340, reanimate_effect_check_target(Ptr, u32) -> u8),
        entry!(0x0082_7440, reanimate_effect_get_save_size(Ptr, u32) -> u16),
        entry!(0x0082_76e0, reanimate_effect_revert(Ptr, u32)),
        entry!(0x0082_b8a0, value_and_conditions_effect_copy_data(Ptr, u32)),
        entry!(0x0082_bc30, value_modifier_effect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_d060, vampirismeffect_test_rt_cast(Ptr, u32) -> bool),
    ]
}
