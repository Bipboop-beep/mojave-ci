//! Object initialization, teardown, and member access.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00402bc0
pub fn tes_bound_object_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_a140,
        crate::magic::operations::destruct(e, crate::word_as(this.byte_add(OFFSET_30)))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00402c20
pub fn tes_icon_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_1cd4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00402d00
pub fn tes_full_name_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_1d54;
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(
            e,
            crate::word_as(this.byte_add(OFFSET_4))
        )
    );
    this
}

// Typed from 00402ea0
pub fn update(e: &mut Engine, this: Ptr) {
    const FIELD_B8: u32 = 0xb8;
    const RECORD: u32 = 0xffff_ffff;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C8: u32 = 0xc8;
    let base = this.addr();
    e.mem.set_u32(base + FIELD_B8, RECORD);
    e.mem.set_u8(base + FIELD_BC, 0);
    e.mem.set_u32(base + FIELD_C0, 0);
    e.mem.set_f32(base + FIELD_C4, 0.0);
    e.mem.set_u32(base + FIELD_C8, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 00402ef0
pub fn invoke_field_3c(e: &mut Engine, this: Ptr) {
    const FIELD_3C: u32 = 0x3c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6340,
        crate::magic::effect_item_list::clear(e, crate::word_as(this.addr() + FIELD_3C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 00403720
pub fn alchemy_item_data_invoke_swap_word_endian(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base), 0u32)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base + OFFSET_8), 0u32)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base + FIELD_C), 0u32)
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base + OFFSET_10), 0u32)
    );
}

// Typed from 004037b0
pub fn calendar_get_date_string(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3970,
        crate::magic::operations::update_in_order(e, crate::word_as(this))
    );
    this
}

// Typed from 004037d0
pub fn destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00403ba0
pub fn effect_item_data_initialize_i_area(e: &mut Engine, this: Ptr) -> Ptr {
    const I_AREA: u32 = 4;
    const I_DURATION: u32 = 8;
    const I_RANGE: u32 = 0xc;
    const I_ACTOR_VALUE: u32 = 0x10;
    const RECORD: u32 = 0xffff_ffff;
    e.mem.set_i32(this.addr(), 0);
    e.mem.set_i32(this.addr() + I_AREA, 0);
    e.mem.set_i32(this.addr() + I_DURATION, 0);
    e.mem.set_u32(this.addr() + I_RANGE, 0);
    e.mem.set_u32(this.addr() + I_ACTOR_VALUE, RECORD);
    this
}

// Typed from 00403d50
pub fn effect_item_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    let conditions = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0fe0,
        crate::forms::conditions::clear(e, crate::word_as(conditions))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(this.addr() + FIELD_1C))
    );
}

// Typed from 00403ee0
pub fn effectitem_test_p_effect_setting(e: &mut Engine, this: Ptr) -> bool {
    const P_EFFECT_SETTING: u32 = 0x14;
    let setting = Ptr::<()>::new(e.mem.u32(this.addr() + P_EFFECT_SETTING));
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3c60,
        crate::magic::operations::test_word_at_98(e, crate::word_as(setting))
    )
}

// Typed from 00404650
pub fn effect_item_get_associated_skill(e: &mut Engine, this: Ptr) -> u32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    let setting = Ptr::<()>::new(e.mem.u32(this.addr() + P_EFFECT_SETTING));
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(setting))
    )
}

// Typed from 00404920
pub fn effectitem_construct(e: &mut Engine, this: Ptr, key: Ptr, value: u32) -> Ptr {
    const VTABLE: u32 = 0x0101_2120;
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, key.addr());
    e.mem.set_u32(this.addr() + OFFSET_4, value);
    this
}

// Typed from 00404c80
pub fn effectitem_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_2188;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x008d_0360,
        crate::cell_refs::answers_true(e, crate::word_as(this))
    );
}

// Typed from 00404d00
pub fn effectitem_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_2188;
    const OFFSET_108: u32 = 0x108;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_108, 0);
    e.mem.set_u8(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 00404d50
pub fn effectitem_construct_3(e: &mut Engine, this: Ptr, hash_size: u32, copy: u8) -> Ptr {
    const VTABLE: u32 = 0x0101_21b4;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_5570, crate::dispatch::string_map::map_new(e, crate::word_as(this), crate::word_as(hash_size), crate::word_as(copy)); words this, hash_size, copy);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00404d80
pub fn effectitem_query(e: &mut Engine, destination: Ptr, capacity: u32, source: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(
            e,
            crate::word_as(destination),
            crate::word_as(capacity),
            crate::word_as(source)
        )
    );
    destination
}

// Typed from 00405370
pub fn effectitem_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_2278;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let table = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(table))
    );
}

// Typed from 004098f0
pub fn create_form_of_type_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_4C: u32 = 0x4c;
    const FIELD_6C: u32 = 0x6c;
    const OFFSET_78: u32 = 0x78;
    const OFFSET_84: u32 = 0x84;
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_94: u32 = 0x94;
    const VTABLE: u32 = 0x0101_3284;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0101_323c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0101_3224;
    const VTABLE_4: u32 = 0x0101_3200;
    const VTABLE_5: u32 = 0x0101_31e0;
    const VTABLE_6: u32 = 0x0101_31cc;
    const VTABLE_7: u32 = 0x0101_31b8;
    const VTABLE_8: u32 = 0x0101_31a4;
    const VTABLE_9: u32 = 0x0101_3190;
    const ARGUMENT_2: u32 = 0x1d;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2b40,
        crate::magic::alchemy_item::new(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + FIELD_4C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + FIELD_6C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(
            e,
            crate::word_as(base + OFFSET_78)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + OFFSET_84))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_9320,
        crate::forms::lifecycle::bgs_equip_type_construct(e, crate::word_as(base + FIELD_8C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + OFFSET_94)
        )
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_4C, VTABLE_4);
    e.mem.set_u32(base + FIELD_6C, VTABLE_5);
    e.mem.set_u32(base + OFFSET_78, VTABLE_6);
    e.mem.set_u32(base + OFFSET_84, VTABLE_7);
    e.mem.set_u32(base + FIELD_8C, VTABLE_8);
    e.mem.set_u32(base + OFFSET_94, VTABLE_9);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9c40,
        crate::magic::lifecycle::update_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00409b40
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_3284;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0101_323c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0101_3224;
    const FIELD_4C: u32 = 0x4c;
    const VTABLE_4: u32 = 0x0101_3200;
    const FIELD_6C: u32 = 0x6c;
    const VTABLE_5: u32 = 0x0101_31e0;
    const OFFSET_78: u32 = 0x78;
    const VTABLE_6: u32 = 0x0101_31cc;
    const OFFSET_84: u32 = 0x84;
    const VTABLE_7: u32 = 0x0101_31b8;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_8: u32 = 0x0101_31a4;
    const OFFSET_94: u32 = 0x94;
    const VTABLE_9: u32 = 0x0101_3190;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_30, VTABLE_2);
    e.mem.set_u32(base + FIELD_3C, VTABLE_3);
    e.mem.set_u32(base + FIELD_4C, VTABLE_4);
    e.mem.set_u32(base + FIELD_6C, VTABLE_5);
    e.mem.set_u32(base + OFFSET_78, VTABLE_6);
    e.mem.set_u32(base + OFFSET_84, VTABLE_7);
    e.mem.set_u32(base + FIELD_8C, VTABLE_8);
    e.mem.set_u32(base + OFFSET_94, VTABLE_9);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2ef0,
        crate::magic::lifecycle::invoke_field_3c(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + OFFSET_94)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eaf0,
        crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + OFFSET_84))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + FIELD_6C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(base + FIELD_4C)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2bc0,
        crate::magic::lifecycle::tes_bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00409c40
pub fn update_2(e: &mut Engine, this: Ptr) {
    const FIELD_9C: u32 = 0x9c;
    const RECORD: u32 = 0xffff_ffff;
    const FIELD_A0: u32 = 0xa0;
    e.mem.set_u32(this.addr() + FIELD_9C, RECORD);
    e.mem.set_u8(this.addr() + FIELD_A0, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
}

// Typed from 0040ab50
pub fn magicitem_initialize_globals_preloaded_count(e: &mut Engine) {
    const PRELOADED_COUNT: u32 = 0x011c_3438;
    const OFFSET_1: u32 = 1;
    let count = e.mem.u32(PRELOADED_COUNT);
    e.mem.set_u32(PRELOADED_COUNT, count.wrapping_add(OFFSET_1));
}

// Typed from 0040bed0
pub fn magicitem_initialize_globals_preloaded_count_2(e: &mut Engine) {
    const PRELOADED_COUNT: u32 = 0x011c_3438;
    let count = e.mem.u32(PRELOADED_COUNT);
    e.mem.set_u32(PRELOADED_COUNT, count.wrapping_sub(1));
}

// Typed from 0040c0e0
pub fn construct(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3970,
        crate::magic::operations::update_in_order(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this),
            crate::word_as(text),
            crate::word_as(0u32)
        )
    );
    this
}

// Typed from 0040c130
pub fn wait_for_single_object_ex_invoke_wait(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(this.addr().wrapping_add(OFFSET_4)))
    );
}

// Typed from 0040e160
pub fn spellitem_spellitem(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0101_3f8c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0101_3f44;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0101_3f28;
    const ARGUMENT_2: u32 = 0x14;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9190,
        crate::magic::enchantment_item::magic_item_form_new(e, crate::word_as(this))
    );
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    e.call(0x004f_15a0, &args![this, ARGUMENT_2]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e330,
        crate::magic::lifecycle::spell_item_data_initialize_field_34(e, crate::word_as(this))
    );
    this
}

// Typed from 0040e2c0
pub fn spell_item_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0101_3f8c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0101_3f44;
    const OFFSET_24: u32 = 0x24;
    const VTABLE_3: u32 = 0x0101_3f28;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + OFFSET_24, VTABLE_3);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9340,
        crate::magic::enchantment_item::remove_effects(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9210,
        crate::magic::enchantment_item::magic_item_form_destroy(e, crate::word_as(this))
    );
}

// Typed from 0040e330
pub fn spell_item_data_initialize_field_34(e: &mut Engine, this: Ptr) {
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const RECORD: u32 = 0xffff_ffff;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_40: u32 = 0x40;
    e.mem.set_u32(this.addr() + OFFSET_34, 0);
    e.mem.set_u32(this.addr() + OFFSET_38, RECORD);
    e.mem.set_u32(this.addr() + FIELD_3C, 0);
    e.mem.set_u8(this.addr() + OFFSET_40, 0);
}

// Typed from 006824c0
pub fn bstecreatetask_destruct(e: &mut Engine, this: Ptr) {
    const NI_TASK_VTABLE: u32 = 0x0106_9674;
    e.mem.set_u32(this.addr(), NI_TASK_VTABLE);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00682510
pub fn query_constructor_body(e: &mut Engine, this: Ptr, argument: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2530,
        crate::magic::operations::construct_2(e, crate::word_as(this), crate::word_as(argument))
    );
    this
}

// Typed from 006826d0
pub fn invoke(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(block))
    );
}

// Typed from 00682860
pub fn bs_temp_effect_destructor(e: &mut Engine, this: Ptr) {
    const BS_TEMP_EFFECT_VTABLE: u32 = 0x0106_9754;
    const P_CELL: u32 = 0xc;
    const F_LIFETIME: u32 = 8;
    const F_AGE: u32 = 0x10;
    const B_INITIALIZED: u32 = 0x14;
    e.mem.set_u32(this.addr(), BS_TEMP_EFFECT_VTABLE);
    e.mem.set_u32(this.addr() + P_CELL, 0);
    e.mem.set_u32(this.addr() + F_LIFETIME, 0);
    e.mem.set_u32(this.addr() + F_AGE, 0);
    e.mem.set_u8(this.addr() + B_INITIALIZED, 0);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3d0, crate::nimain::object::destruct(e, crate::word_as(this)); registers this);
}

// Typed from 00682a30
pub fn bs_temp_effect_save_game_ov2(e: &mut Engine, this: Ptr, stream: u32) {
    const OFFSET_8: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_10),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_14),
            1u32,
            0u32
        )
    );
}

// Typed from 00682a80
pub fn bs_temp_effect_load_game_ov2(e: &mut Engine, this: Ptr, stream: u32) {
    const OFFSET_8: u32 = 8;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_10),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + OFFSET_14),
            1u32
        )
    );
}

// Typed from 00683460
pub fn bstempeffectdebris_set_field_21(e: &mut Engine, this: Ptr, force_delete: u32) {
    const OFFSET_21: u32 = 0x21;
    e.mem
        .set_u8(this.addr() + OFFSET_21, crate::crt::low_byte(force_delete));
}

// Typed from 006836f0
pub fn bstempeffectdebris_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE: u32 = 0x0106_9948;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_3760,
        crate::magic::operations::bstempeffectdebris_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 006837b0
pub fn bstempeffectdebris_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_LIST_BASE: u32 = 0x0106_9968;
    const FIELD_C: u32 = 0xc;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_LIST_BASE);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + OFFSET_4, 0);
    e.mem.set_u32(base + OFFSET_8, 0);
    this
}

// Typed from 006837f0
pub fn bstempeffectdebris_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_POINTER_LIST: u32 = 0x0106_9958;
    e.mem.set_u32(this.addr(), VTABLE_POINTER_LIST);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_e290,
        crate::env::trap::clear_queue(e, this)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_3850,
        crate::magic::fields::bstempeffectdebris_write_vtable_list_base(e, crate::word_as(this))
    );
}

// Typed from 00685e60
pub fn bstempeffectgeometrydecal_initialize_field_c(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr() + FIELD_C, first);
    e.mem.set_u32(this.addr() + OFFSET_8, second);
}

// Typed from 0068a8d0
pub fn update_restart_impact_sounds(e: &mut Engine, this: Ptr, impact_data: u32) {
    const OFFSET_58: u32 = 0x58;
    e.mem.set_u32(this.addr() + OFFSET_58, impact_data);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_a600,
        crate::magic::temp_effects::bs_temp_effect_particle_restart_impact_sounds(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 0068ab80
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const NI_T_ARRAY_VTABLE: u32 = 0x0106_9d7c;
    const M_P_BASE: u32 = 4;
    e.mem.set_u32(this.addr(), NI_T_ARRAY_VTABLE);
    let elements = e.mem.u32(this.addr() + M_P_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_de70,
        crate::dispatch::forward::forward_free(e, crate::word_as(elements))
    );
}

// Typed from 0068acb0
pub fn bstempeffectsimpledecal_get_rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    const RTTI: u32 = 0x011d_6bf0;
    Ptr::<()>::new(RTTI)
}

// Typed from 0068c9f0
pub fn bstempeffectsimpledecal_update_mark_changed(e: &mut Engine, this: Ptr, value: f32) {
    let value = engine_core::x87::x87_quiet(value);
    const FIELD_3C: u32 = 0x3c;
    e.mem.set_f32(this.addr() + FIELD_3C, value);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c480,
        crate::forms::lifecycle::set_counter(e, crate::word_as(this), 1u32)
    );
}

// Typed from 0068eb00
pub fn bstempeffectsimpledecal_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const DECAL_VERTEX_ARRAY_VTABLE: u32 = 0x0106_a038;
    e.mem.set_u32(this.addr(), DECAL_VERTEX_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0068eb30
pub fn bstempeffectsimpledecal_destruct(e: &mut Engine, this: Ptr) {
    const DECAL_VERTEX_ARRAY_VTABLE: u32 = 0x0106_a038;
    e.mem.set_u32(this.addr(), DECAL_VERTEX_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 0080f2f0
pub fn value_and_conditions_effect_load_game(e: &mut Engine, this: Ptr, word: u32) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_2dd0,
        crate::magic::absorb_effect::value_modifier_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_4C),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0080f320
pub fn value_and_conditions_effect_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_6230,
        crate::magic::active_effect::active_effect_save_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_4C),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
}

// Typed from 0081be80
pub fn magic_hit_effect_save_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_20: u32 = 0x20;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_24: u32 = 0x24;
    const P_TARGET: u32 = 0x1c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2a30,
        crate::magic::lifecycle::bs_temp_effect_save_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(OFFSET_20)),
            crate::word_as(ARGUMENT_3),
            0u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(OFFSET_24)),
            1u32,
            0u32
        )
    );
    let target = e.mem.u32(this.addr() + P_TARGET);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(target), 0u32)
    );
}

// Typed from 0081bed0
pub fn magic_hit_effect_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const OFFSET_20: u32 = 0x20;
    const ARGUMENT_3: u32 = 4;
    const OFFSET_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2a80,
        crate::magic::lifecycle::bs_temp_effect_load_game_ov2(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(OFFSET_20)),
            crate::word_as(ARGUMENT_3)
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(OFFSET_24)),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(base.wrapping_add(FIELD_1C))
        )
    );
}

// Typed from 00822530
pub fn magicshaderhiteffect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PARTICLE_ARRAY_VTABLE: u32 = 0x0107_b824;
    e.mem.set_u32(this.addr(), PARTICLE_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2860,
        crate::magic::arrays::array_object_construct(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00822580
pub fn magicshaderhiteffect_construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OBJECT_ARRAY_VTABLE: u32 = 0x0107_b838;
    e.mem.set_u32(this.addr(), OBJECT_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2860,
        crate::magic::arrays::array_object_construct(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 00822630
pub fn magicshaderhiteffect_destruct(e: &mut Engine, this: Ptr) {
    const STRING_ARRAY_VTABLE: u32 = 0x0107_b84c;
    e.mem.set_u32(this.addr(), STRING_ARRAY_VTABLE);
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0084_54f0, crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8); words this, 1u32);
}

// Typed from 00825710
pub fn value_modifier_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    const NIGHT_EYE_EFFECT_VTABLE: u32 = 0x0107_bd7c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), NIGHT_EYE_EFFECT_VTABLE);
    this
}

// Typed from 008262e0
pub fn value_modifier_effect_construct_2(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    const PARALYSIS_EFFECT_VTABLE: u32 = 0x0107_bfbc;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), PARALYSIS_EFFECT_VTABLE);
    this
}

// Typed from 0082b7b0
pub fn value_and_conditions_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    const VALUE_AND_CONDITIONS_EFFECT_VTABLE: u32 = 0x0107_c5dc;
    const E_TARGET_BODY_PART: u32 = 0x4c;
    const RECORD: u32 = 0xffff_ffff;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_ba60,
        crate::magic::value_modifier_effect::value_modifier_effect_construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem
        .set_u32(this.addr(), VALUE_AND_CONDITIONS_EFFECT_VTABLE);
    e.mem.set_u32(this.addr() + E_TARGET_BODY_PART, RECORD);
    this
}

// Typed from 0082ba30
pub fn value_and_conditions_effect_save_game_ov2(e: &mut Engine, this: Ptr, word: u32) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_4C: u32 = 0x4c;
    const ARGUMENT_3: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_2db0,
        crate::magic::absorb_effect::value_modifier_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_4C),
            crate::word_as(ARGUMENT_3)
        )
    );
}

// Typed from 0082cf80
pub fn vampirism_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    const VAMPIRISM_EFFECT_VTABLE: u32 = 0x0107_c7bc;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_3d30,
        crate::magic::active_effect_lifetime::construct(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(this.addr(), VAMPIRISM_EFFECT_VTABLE);
    this
}

// Typed from 0082d110
pub fn vampirism_effect_init_load_game(e: &mut Engine, this: Ptr, word: u32) {
    const TYPE_ACTOR: u32 = 0x0118_46d4;
    const TYPE_CHARACTER: u32 = 0x011a_0f14;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5670,
        crate::magic::active_effect::active_effect_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(word),
            0u32,
            crate::word_as(TYPE_ACTOR),
            crate::word_as(TYPE_CHARACTER),
            0u32
        )
    );
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_2bc0, tes_bound_object_destruct(Ptr)),
        entry!(0x0040_2c20, tes_icon_construct(Ptr) -> Ptr),
        entry!(0x0040_2d00, tes_full_name_construct(Ptr) -> Ptr),
        entry!(0x0040_2ea0, update(Ptr)),
        entry!(0x0040_2ef0, invoke_field_3c(Ptr)),
        entry!(0x0040_3720, alchemy_item_data_invoke_swap_word_endian(Ptr)),
        entry!(0x0040_37b0, calendar_get_date_string(Ptr) -> Ptr),
        entry!(0x0040_37d0, destruct(Ptr)),
        entry!(0x0040_3ba0, effect_item_data_initialize_i_area(Ptr) -> Ptr),
        entry!(0x0040_3d50, effect_item_destruct(Ptr)),
        entry!(0x0040_3ee0, effectitem_test_p_effect_setting(Ptr) -> bool),
        entry!(0x0040_4650, effect_item_get_associated_skill(Ptr) -> u32),
        entry!(0x0040_4920, effectitem_construct(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0040_4c80, effectitem_destruct(Ptr)),
        entry!(0x0040_4d00, effectitem_construct_2(Ptr) -> Ptr),
        entry!(0x0040_4d50, effectitem_construct_3(Ptr, u32, u8) -> Ptr),
        entry!(0x0040_4d80, effectitem_query(Ptr, u32, Ptr) -> Ptr),
        entry!(0x0040_5370, effectitem_destruct_2(Ptr)),
        entry!(0x0040_98f0, create_form_of_type_construct(Ptr) -> Ptr),
        entry!(0x0040_9b40, destruct_2(Ptr)),
        entry!(0x0040_9c40, update_2(Ptr)),
        entry!(0x0040_ab50, magicitem_initialize_globals_preloaded_count()),
        entry!(
            0x0040_bed0,
            magicitem_initialize_globals_preloaded_count_2()
        ),
        entry!(0x0040_c0e0, construct(Ptr, u32) -> Ptr),
        entry!(0x0040_c130, wait_for_single_object_ex_invoke_wait(Ptr)),
        entry!(0x0040_e160, spellitem_spellitem(Ptr) -> Ptr),
        entry!(0x0040_e2c0, spell_item_destruct(Ptr)),
        entry!(0x0040_e330, spell_item_data_initialize_field_34(Ptr)),
        entry!(0x0068_24c0, bstecreatetask_destruct(Ptr)),
        entry!(0x0068_2510, query_constructor_body(Ptr, u32) -> Ptr),
        entry!(0x0068_26d0, invoke(Ptr)),
        entry!(0x0068_2860, bs_temp_effect_destructor(Ptr)),
        entry!(0x0068_2a30, bs_temp_effect_save_game_ov2(Ptr, u32)),
        entry!(0x0068_2a80, bs_temp_effect_load_game_ov2(Ptr, u32)),
        entry!(0x0068_3460, bstempeffectdebris_set_field_21(Ptr, u32)),
        entry!(0x0068_36f0, bstempeffectdebris_construct(Ptr) -> Ptr),
        entry!(0x0068_37b0, bstempeffectdebris_construct_2(Ptr) -> Ptr),
        entry!(0x0068_37f0, bstempeffectdebris_destruct(Ptr)),
        entry!(
            0x0068_5e60,
            bstempeffectgeometrydecal_initialize_field_c(Ptr, u32, u32)
        ),
        entry!(0x0068_a8d0, update_restart_impact_sounds(Ptr, u32)),
        entry!(0x0068_ab80, destruct_3(Ptr)),
        entry!(0x0068_acb0, bstempeffectsimpledecal_get_rtti(Ptr) -> Ptr),
        entry!(
            0x0068_c9f0,
            bstempeffectsimpledecal_update_mark_changed(Ptr, f32)
        ),
        entry!(0x0068_eb00, bstempeffectsimpledecal_construct(Ptr) -> Ptr),
        entry!(0x0068_eb30, bstempeffectsimpledecal_destruct(Ptr)),
        entry!(0x0080_f2f0, value_and_conditions_effect_load_game(Ptr, u32)),
        entry!(0x0080_f320, value_and_conditions_effect_save_game(Ptr, u32)),
        entry!(0x0081_be80, magic_hit_effect_save_game_ov2(Ptr, u32)),
        entry!(0x0081_bed0, magic_hit_effect_load_game_ov2(Ptr, u32)),
        entry!(0x0082_2530, magicshaderhiteffect_construct(Ptr) -> Ptr),
        entry!(0x0082_2580, magicshaderhiteffect_construct_2(Ptr) -> Ptr),
        entry!(0x0082_2630, magicshaderhiteffect_destruct(Ptr)),
        entry!(0x0082_5710, value_modifier_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_62e0, value_modifier_effect_construct_2(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_b7b0, value_and_conditions_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x0082_ba30,
            value_and_conditions_effect_save_game_ov2(Ptr, u32)
        ),
        entry!(0x0082_cf80, vampirism_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_d110, vampirism_effect_init_load_game(Ptr, u32)),
    ]
}
