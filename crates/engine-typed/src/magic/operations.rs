//! Field tests, component operations, and calls through object slots.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00403790
pub fn alchemy_item_data_invoke_step(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0xb8;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3720,
        crate::magic::lifecycle::alchemy_item_data_invoke_swap_word_endian(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_add(STEP)))
        )
    );
}

// Typed from 00403970
pub fn update_in_order(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_39c0,
        crate::magic::records::set_string_length(e, crate::word_as(this), crate::word_as(0u32))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3a00,
        crate::magic::records::set_string_capacity(e, crate::word_as(this), crate::word_as(0u32))
    );
}

// Typed from 00403b30
pub fn effect_item_construct(e: &mut Engine, this: Ptr, setting: u32) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ba0,
        crate::magic::lifecycle::effect_item_data_initialize_i_area(
            e,
            crate::word_as(Ptr::<()>::new(this.addr()))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this.addr() + FIELD_1C))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3be0,
        crate::magic::effect_processing::update_word_at_9_c(
            e,
            crate::word_as(this),
            crate::word_as(setting)
        )
    );
    this
}

// Typed from 00403c60
pub fn test_word_at_98(e: &mut Engine, this: Ptr) -> bool {
    const ARGUMENT_2: u32 = 2;
    let index = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_0fd0,
        crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3c80,
        crate::magic::effect_processing::get_flag_table(
            e,
            crate::word_as(index),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 00403ca0
pub fn effect_item_copy_construct(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    const FIELD_1C: u32 = 0x1c;
    const P_EFFECT_SETTING: u32 = 0x14;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ba0,
        crate::magic::lifecycle::effect_item_data_initialize_i_area(
            e,
            crate::word_as(Ptr::<()>::new(this.addr()))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(this.addr() + FIELD_1C))
    );
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3be0,
        crate::magic::effect_processing::update_word_at_9_c(
            e,
            crate::word_as(this),
            crate::word_as(setting)
        )
    );
    e.mem.set_u32(
        this.byte_add(P_EFFECT_SETTING).addr(),
        (Ptr::<()>::new(0)).addr(),
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4210,
        crate::magic::effect_processing::effectitem_update_p_effect_setting(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    this
}

// Typed from 00403ea0
pub fn effectitem_query_i_actor_value(e: &mut Engine, this: Ptr) -> i32 {
    const I_ACTOR_VALUE: u32 = 0x10;
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ee0,
        crate::magic::lifecycle::effectitem_test_p_effect_setting(e, crate::word_as(this))
    ) {
        i32::from_ne_bytes(e.mem.u32(this.byte_add(I_ACTOR_VALUE).addr()).to_ne_bytes())
    } else {
        -1
    }
}

// Typed from 00404390
pub fn effect_item_get_magnitude(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x100;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(ARGUMENT)
        )
    ) {
        0
    } else {
        e.mem.i32(this.addr())
    }
}

// Typed from 00404420
pub fn effect_item_get_area(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x200;
    const I_AREA: u32 = 4;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(ARGUMENT)
        )
    ) || ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    )) == 0)
    {
        0
    } else {
        e.mem.i32(this.byte_add(I_AREA).addr())
    }
}

// Typed from 004044d0
pub fn effect_item_get_duration(e: &mut Engine, this: Ptr) -> i32 {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x80;
    const I_DURATION: u32 = 8;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(ARGUMENT)
        )
    ) {
        0
    } else {
        e.mem.i32(this.byte_add(I_DURATION).addr())
    }
}

// Typed from 00404670
pub fn effect_item_get_effect_name(e: &mut Engine, this: Ptr, output: Ptr) -> Ptr {
    const P_EFFECT_SETTING: u32 = 0x14;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_46b0,
        crate::magic::operations::effectitem_query_offset(
            e,
            crate::word_as(setting),
            crate::word_as(output)
        )
    ))
    .ptr::<()>()
}

// Typed from 004046b0
pub fn effectitem_query_offset(e: &mut Engine, setting: Ptr, output: Ptr) -> Ptr {
    const FIELD_38: u32 = 0x38;
    let name = e
        .call(0x0071_7e50, &args![setting.byte_add(FIELD_38)])
        .ptr::<()>();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_47f0,
        crate::magic::methods::effectitem_query_in_order(
            e,
            crate::word_as(output),
            crate::word_as(name)
        )
    ))
    .ptr::<()>()
}

// Typed from 00404710
pub fn effect_item_is_hostile(e: &mut Engine, this: Ptr) -> bool {
    let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 1u32)
    )
}

// Typed from 00404820
pub fn bs_string_append(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    if source.is_null() {
        return this;
    }
    let chars = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    ));
    if chars.is_null() {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this),
                crate::word_as(source),
                crate::word_as(0u32)
            )
        );
    } else {
        let length = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(source))
        );
        let new_length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
        )
        .wrapping_add(length);
        let capacity = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_39a0,
            crate::magic::records::get_bs_string_t_s_max_len(e, crate::word_as(this))
        );
        if new_length > capacity {
            let old_chars = Ptr::<()>::new(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this)
            ));
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(this),
                    crate::word_as(old_chars),
                    crate::word_as(new_length)
                )
            );
        }
        let old_length = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(this))
        );
        let destination = e.mem.u32(this.addr()).wrapping_add(old_length);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(length.wrapping_add(1))
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_39c0,
            crate::magic::records::set_string_length(
                e,
                crate::word_as(this),
                crate::word_as(new_length)
            )
        );
    }
    this
}

// Typed from 00404a00
pub fn effectitem_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_2114;
    const SLOT: u32 = 8;
    e.mem.set_u32(this.addr(), RECORD);
    let collection = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4a70,
        crate::magic::methods::effectitem_read_global(e)
    ))
    .ptr::<()>();
    e.vcall(collection.addr(), SLOT, &args![this]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4950,
        crate::magic::effect_processing::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 00404a80
pub fn effectitem_initialize_globals(e: &mut Engine) {
    const GLOBAL: u32 = 0x011c_8048;
    const ARGUMENT: u32 = 0x120;
    if e.mem.u32(GLOBAL) == 0 {
        let storage = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
        ))
        .ptr::<()>();
        let collection = if storage.is_null() {
            Ptr::<()>::NULL
        } else {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_4b10,
                crate::magic::operations::effectitem_construct(e, crate::word_as(storage))
            ))
            .ptr::<()>()
        };
        e.mem.set_u32(GLOBAL, collection.addr());
    }
}

// Typed from 00404b10
pub fn effectitem_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const GLOBAL: u32 = 0x0118_9c40;
    const RECORD: u32 = 0x0101_212c;
    let map_size = e.mem.u32(GLOBAL);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4b90,
        crate::magic::operations::effectitem_construct_2(
            e,
            crate::word_as(this),
            crate::word_as(map_size)
        )
    );
    e.mem.set_u32(this.addr(), RECORD);
    this
}

// Typed from 00404b70
pub fn game_setting_collection_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4c00,
        crate::magic::operations::effectitem_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00404b90
pub fn effectitem_construct_2(e: &mut Engine, this: Ptr, map_size: u32) -> Ptr {
    const RECORD: u32 = 0x0101_215c;
    const FIELD_10C: u32 = 0x10c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4d00,
        crate::magic::lifecycle::effectitem_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_4d50, crate::magic::lifecycle::effectitem_construct_3(e, crate::word_as(this.byte_add(FIELD_10C)), crate::word_as(map_size), crate::word_as(0u8)); words this.byte_add(FIELD_10C), map_size, 0u8);
    this
}

// Typed from 00404c00
pub fn effectitem_destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_215c;
    const FIELD_10C: u32 = 0x10c;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this.byte_add(FIELD_10C)))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4da0,
        crate::magic::operations::effectitem_destruct_3(
            e,
            crate::word_as(this.byte_add(FIELD_10C))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4c80,
        crate::magic::lifecycle::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 00404da0
pub fn effectitem_destruct_3(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_21b4;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5230,
        crate::magic::operations::effectitem_invoke(e, crate::word_as(this))
    );
}

// Typed from 00405230
pub fn effectitem_invoke(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5250,
        crate::magic::effect_item::fn_00405250(e, crate::word_as(this))
    );
}

// Typed from 00405310
pub fn effectitem_destruct_4(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_2258;
    e.mem.set_u32(this.addr(), RECORD);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_5370,
        crate::magic::lifecycle::effectitem_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00409a10
pub fn test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x3c;
    const ARGUMENT: u32 = 2;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9a30,
        crate::magic::methods::get_offset(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),
            crate::word_as(ARGUMENT)
        )
    )
}

// Typed from 00409a50
pub fn flag_one_clear_at_a0(e: &mut Engine, this: Ptr) -> bool {
    !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9a30,
        crate::magic::methods::get_offset(e, crate::word_as(this), 1u32)
    )
}

// Typed from 00409a70
pub fn invoke(e: &mut Engine, this: Ptr, clear: u8) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_9aa0, crate::magic::methods::set_offset(e, crate::word_as(this), 1u32, crate::word_as(u8::from(clear == 0))); words this, 1u32, u8::from(clear == 0));
}

// Typed from 0040a140
pub fn destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_1d0c;
    const FIELD_C: u32 = 0xc;
    const RECORD_2: u32 = 0x0101_1cf4;
    let base = this.addr();
    e.mem.set_u32(base, RECORD);
    e.mem.set_u32(base + FIELD_C, RECORD_2);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_6340,
        crate::magic::effect_item_list::clear(e, crate::word_as(base + FIELD_C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_a1c0,
        crate::dispatch::forward::forward_to_member_3(
            e,
            crate::word_as(Ptr::<()>::new(base + FIELD_C))
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(this))
    );
}

// Typed from 0040c110
pub fn invoke_2(e: &mut Engine, this: Ptr) {
    let object = e.mem.u32(this.addr());
    if object != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_c130,
            crate::magic::lifecycle::wait_for_single_object_ex_invoke_wait(
                e,
                crate::word_as(Ptr::<()>::new(object))
            )
        );
    }
}

// Typed from 0040e0b0
pub fn construct(e: &mut Engine, this: Ptr, name: u32, value: u32) -> Ptr {
    const GAME_SETTING_VTABLE: u32 = 0x0101_2114;
    const SLOT: u32 = 4;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e130,
        crate::magic::methods::setting_construct(
            e,
            crate::word_as(this),
            crate::word_as(name),
            crate::word_as(engine_core::x87::x87_quiet_bits(value))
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

// Typed from 0040e1e0
pub fn magic_item_test_step(e: &mut Engine, this: Ptr) -> bool {
    const STEP: u32 = 0x18;
    !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e210,
        crate::magic::methods::spellitem_get_offset(
            e,
            crate::word_as(Ptr::<()>::new(this.addr().wrapping_sub(STEP))),
            1u32
        )
    )
}

// Typed from 00682530
pub fn construct_2(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2570,
        crate::magic::operations::query(e, crate::word_as(this), 0u32)
    );
    let base = this.addr();
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + FIELD_10, value);
    e.mem.set_u32(base + FIELD_14, value);
    this
}

// Typed from 00682570
pub fn query(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2590,
        crate::magic::methods::construct_2(e, crate::word_as(this), crate::word_as(count))
    );
    this
}

// Typed from 00682600
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0052_8820,
        crate::multibound::getters::clear_cull_result(e, crate::word_as(base))
    );
    let owned = e.mem.u32(base + FIELD_C);
    if owned != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_26a0,
            crate::magic::destroy::run_scalar_deleting_destructor_8(e, crate::word_as(owned), 1u32)
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_2680,
        crate::dispatch::forward::run_forward_3(e, crate::word_as(this))
    );
}

// Typed from 006826f0
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const FIELD_8: u32 = 8;
    let array = e.mem.u32(this.addr());
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2740,
        crate::magic::effect_processing::destruct_2(e, crate::word_as(array))
    );
    let next = e.mem.u32(this.addr() + FIELD_8);
    if next != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_26a0,
            crate::magic::destroy::run_scalar_deleting_destructor_8(
                e,
                crate::word_as(Ptr::<()>::new(next)),
                1u32
            )
        );
    }
}

// Typed from 00682f40
pub fn bs_temp_effect_debris_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE_DEBRIS: u32 = 0x0106_986c;
    const FIELD_1C: u32 = 0x1c;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xe8;
    const RECORD: u32 = 0x011c_3ea4;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_DEBRIS);
    let model = e.mem.u32(base + FIELD_1C);
    if model != 0 {
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(model), 0u8, crate::word_as(1u32)); words loader, model, 0u32, 1u32);
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        ) != 0
        {
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
            );
            let owner = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            );
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
            );
            e.vcall(owner, SLOT, &args![node]);
        }
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0068_3480,
        crate::dispatch::forward::bstempeffectdebris_forward(
            e,
            crate::word_as(Ptr::<()>::new(RECORD)),
            1u32
        )
    ) {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_a270,
            crate::havok::display_streams::bhk_world_activate(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_9ee0,
            crate::havok::display_streams::bhk_world_remove_objects(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    } else {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr() + FIELD_18)
        );
        let queue = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0045_37b0,
            crate::ai::actor_update::current_object(e)
        );
        engine_core::typed_call!(
            crate::task_queue::FAMILY,
            0x0087_b140,
            crate::task_queue::interface::task_queue_interface_queue_havok_remove(
                e,
                crate::word_as(queue),
                crate::word_as(node)
            )
        );
    }
    if e.mem.u8(base + FIELD_20) != 0 {
        engine_core::typed_call!(crate::magic::FAMILY, 0x00683330, crate::magic::effect_updates::remove_debris(e, crate::word_as(base)); registers base);
    }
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
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(base))
    );
}

// Typed from 006834e0
pub fn bstempeffectdebris_update_slot(e: &mut Engine, this: Ptr, item: Ptr) {
    const SLOT: u32 = 4;
    const FIELD_8: u32 = 8;
    let node = e.vcall(this.addr(), SLOT, &args![]).u32();
    let value = e.mem.u32(item.addr());
    e.mem.set_u32(node + FIELD_8, value);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_3610,
        crate::magic::methods::bstempeffectdebris_initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    );
}

// Typed from 00683550
pub fn bstempeffectdebris_update_offset(e: &mut Engine, this: Ptr, position: Ptr) -> u32 {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    let node = e.mem.u32(position.addr());
    if node == e.mem.u32(base + FIELD_4) {
        let next = e.mem.u32(node);
        e.mem.set_u32(position.addr(), next);
        return engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_e0a0,
            crate::env::trap::remove_front(e, crate::word_as(base))
        );
    }
    if node == e.mem.u32(base + FIELD_8) {
        e.mem.set_u32(position.addr(), 0);
        return engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_3670,
            crate::magic::methods::remove_tail(e, crate::word_as(this))
        );
    }
    let previous = e.mem.u32(node + FIELD_4);
    let next = e.mem.u32(node);
    e.mem.set_u32(position.addr(), next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + FIELD_4, previous);
    }
    let item = e.mem.u32(node + FIELD_8);
    e.vcall(base, SLOT, &args![node]);
    let count = e.mem.u32(base + FIELD_C).wrapping_sub(1);
    e.mem.set_u32(base + FIELD_C, count);
    item
}

// Typed from 00683740
pub fn bstempeffectdebris_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_37f0,
        crate::magic::lifecycle::bstempeffectdebris_destruct(e, crate::word_as(this))
    );
}

// Typed from 00683760
pub fn bstempeffectdebris_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_POINTER_LIST: u32 = 0x0106_9958;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_37b0,
        crate::magic::lifecycle::bstempeffectdebris_construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_POINTER_LIST);
    this
}

// Typed from 00685d20
pub fn bstempeffectgeometrydecal_query(e: &mut Engine, base: f32, exponent: i32) -> f32 {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_8f10,
        crate::magic::effect_processing::bstempeffectgeometrydecal_get(
            e,
            crate::word_as(engine_core::x87::x87_quiet(base)),
            crate::word_as(exponent)
        )
    )
}

// Typed from 00688470
pub fn bs_dismember_skin_instance_construct(
    e: &mut Engine,
    this: Ptr,
    skin_data: u32,
    root: u32,
    bones: u32,
    partitions: u32,
    count: u32,
) -> Ptr {
    const BS_DISMEMBER_SKIN_INSTANCE_VTABLE: u32 = 0x0106_9a84;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_84c0,
        crate::magic::effect_processing::ni_skin_instance_construct(
            e,
            crate::word_as(this),
            crate::word_as(skin_data),
            crate::word_as(root),
            crate::word_as(bones)
        )
    );
    e.mem
        .set_u32(this.addr(), BS_DISMEMBER_SKIN_INSTANCE_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_34, count);
    e.mem.set_u32(this.addr() + FIELD_38, partitions);
    e.mem.set_u8(this.addr() + FIELD_3C, 1);
    this
}

// Typed from 00688660
pub fn bs_temp_effect_geometry_decal_initialize(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_14: u32 = 0x14;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x8c;
    let base = this.addr();
    let target = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fad0,
        crate::cell_refs::operations::ni_pointer_address_of_offset(e, crate::word_as(target))
    )
    .addr()
        == 0
    {
        return;
    }
    if e.mem.u8(base + FIELD_14) == 0 {
        let parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_30)
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, parent)
        )) > 1
        {
            let target = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
            );
            if (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0072_6070,
                engine_core::typed::leaf::word_at_4(e, target)
            )) > 1
            {
                let target = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, base + FIELD_2C)
                );
                let skin = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_8730,
                    crate::magic::methods::bstempeffectgeometrydecal_query_pointer_at_30(
                        e,
                        crate::word_as(Ptr::<()>::new(target))
                    )
                );
                if (skin != 0) && (e.vcall(skin, SLOT, &args![]).u8() != 0) {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0068_3c10,
                        crate::magic::geometry_decal_projection::fn_00683c10(
                            e,
                            crate::word_as(this)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0068_5ef0,
                        crate::magic::geometry_decal_projection::fn_00685ef0(
                            e,
                            crate::word_as(this)
                        )
                    );
                }
            }
        }
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2810,
        crate::magic::records::bs_temp_effect_initialize(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_2C),
            engine_core::Ptr::new(0)
        )
    );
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

// Typed from 00689720
pub fn bs_temp_effect_particle_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0106_9c5c;
    const FIELD_1C: u32 = 0x1c;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xe8;
    const FIELD_68: u32 = 0x68;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_a850,
        crate::magic::effect_processing::bs_temp_effect_particle_stop_sounds(
            e,
            crate::word_as(this)
        )
    );
    let filename = e.mem.u32(base + FIELD_1C);
    if filename != 0 {
        let loader = e.mem.u32(MODEL_LOADER);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(filename), 0u8, crate::word_as(1u32)); words loader, filename, 0u32, 1u32);
    }
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
    )) != 0
    {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
        ) != 0
        {
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            let parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
            );
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            e.vcall(parent, SLOT, &args![object]);
        }
    }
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
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + FIELD_68))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + FIELD_5C))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_20))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 0068abb0
pub fn ni_t_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    const NI_T_PRIMITIVE_ARRAY_VTABLE: u32 = 0x0106_9d84;
    engine_core::typed_call!(crate::magic::FAMILY, 0x0068_ac40, crate::magic::methods::construct_3(e, crate::word_as(this), crate::word_as(max_size), crate::word_as(grow_by)); words this, max_size, grow_by);
    e.mem.set_u32(this.addr(), NI_T_PRIMITIVE_ARRAY_VTABLE);
    this
}

// Typed from 0068c870
pub fn bstempeffectsimpledecal_test(e: &mut Engine, this: Ptr) -> bool {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0068_c890, crate::magic::methods::bstempeffectsimpledecal_get_offset(e, crate::word_as(this), crate::word_as(1u16)); words this, 1u16)
}

// Typed from 0081b7b0
pub fn magic_hit_effect_destructor(e: &mut Engine, this: Ptr) {
    const MAGIC_HIT_EFFECT_VTABLE: u32 = 0x0107_b0ec;
    const P_TARGET: u32 = 0x1c;
    const P_EFFECT: u32 = 0x18;
    e.mem.set_u32(this.addr(), MAGIC_HIT_EFFECT_VTABLE);
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), 0);
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    if effect != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_b830,
            crate::magic::effect_processing::magichiteffect_update_remove_hit_effect(
                e,
                crate::word_as(Ptr::<()>::new(effect)),
                crate::word_as(this.addr())
            )
        );
    }
    e.mem.set_u32(this.byte_add(P_EFFECT).addr(), 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 0081bf80
pub fn magic_light_magic_light(e: &mut Engine, this: Ptr, form: u32, parent: u32) -> Ptr {
    const LIGHT_DATA: u32 = 8;
    const P_LIGHT_OBJECT: u32 = 4;
    const F_LIGHT_DATA_FADE: u32 = 0xc;
    const B_FADE_IN: u32 = 0x18;
    const F_FADE_TIMER: u32 = 0x10;
    const F_FADE_TARGET_TIME: u32 = 0x14;
    let base = this.addr();
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(base), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_26c0,
        crate::refr_3d::queries::fn_005726c0(e, crate::word_as(base.wrapping_add(LIGHT_DATA)))
    );
    e.mem.set_u32(this.byte_add(P_LIGHT_OBJECT).addr(), 0);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(LIGHT_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem
        .set_u32(this.byte_add(F_LIGHT_DATA_FADE).addr(), 1.0f32.to_bits());
    e.mem.set_u8(this.byte_add(B_FADE_IN).addr(), 0);
    e.mem.set_u32(this.byte_add(F_FADE_TIMER).addr(), 0);
    e.mem.set_u32(this.byte_add(F_FADE_TARGET_TIME).addr(), 0);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_c030,
        crate::magic::magiclight::magic_light_init(
            e,
            crate::word_as(this),
            crate::word_as(form),
            crate::word_as(parent)
        )
    );
    this
}

// Typed from 0081c240
pub fn magiclight_destruct(e: &mut Engine, this: Ptr) {
    const LIGHT_DATA: u32 = 8;
    const SLOT: u32 = 0xe8;
    const P_LIGHT_OBJECT: u32 = 4;
    let base = this.addr();
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base)
    )) != 0
    {
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base)
        );
        let light_object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
        );
        e.vcall(node, SLOT, &args![light_object]);
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base), engine_core::Ptr::new(0))
    );
    let shadow = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    if shadow != 0 {
        let light_object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
        );
        engine_core::typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_eed0,
            crate::scene_node::lists::remove_light(
                e,
                crate::word_as(shadow),
                crate::word_as(light_object)
            )
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(LIGHT_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.byte_add(P_LIGHT_OBJECT).addr(), 0);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8f40,
        crate::extra_data::access::light_data_drop(
            e,
            crate::word_as(base.wrapping_add(LIGHT_DATA))
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(base))
    );
}

// Typed from 0081c4a0
pub fn magic_light_transfer(e: &mut Engine, this: Ptr, reference: u32) {
    const SLOT: u32 = 0x1d0;
    if e.vcall(reference, SLOT, &args![]).u32() != 0 {
        let node = e.vcall(reference, SLOT, &args![]).u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_c4e0,
            crate::magic::operations::magiclight_invoke_pointer_assign(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
    }
}

// Typed from 0081c4e0
pub fn magiclight_invoke_pointer_assign(e: &mut Engine, this: Ptr, node: u32) {
    const P_LIGHT_OBJECT: u32 = 4;
    const LIGHT_DATA: u32 = 8;
    const SLOT: u32 = 0xdc;
    if e.mem.u32(this.byte_add(P_LIGHT_OBJECT).addr()) == 0 {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base), crate::word_as(node))
    );
    let parent = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base)
    );
    let light_object = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(LIGHT_DATA))
    );
    e.vcall(parent, SLOT, &args![light_object, 1u32]);
}

// Typed from 0081e6c0
pub fn magicprojectile_invoke_get_char_controller(e: &mut Engine, this: Ptr, show: u8) {
    const SLOT: u32 = 0xd0;
    const SLOT_2: u32 = 0x310;
    let base = this.addr();
    let controller = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(base))
    );
    if controller == 0 {
        return;
    }
    if show != 0 {
        e.vcall(controller, SLOT, &args![0u32]);
        let geometry = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_0660,
            crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b910,
            crate::shader::shader_util::wireframe(e, crate::word_as(geometry), 1)
        );
        e.vcall(base, SLOT_2, &args![]);
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_ffc0,
            crate::havok::character_controller::bhk_character_controller_kill_display_geometry(
                e,
                crate::word_as(controller)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_e730,
            crate::magic::effect_processing::magicprojectile_invoke_fixed_string_construct(
                e,
                crate::word_as(this)
            )
        );
    }
}

// Typed from 00822440
pub fn magicshaderhiteffect_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const STEP: u32 = 0x10;
    const STEP_2: u32 = 0x20;
    engine_core::typed_call!(crate::magic::FAMILY, 0x00822600, crate::magic::effect_updates::construct_shader_array(e, crate::word_as(this)); registers this);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8660,
        crate::extra_data::object_templates::fn_00438660(
            e,
            crate::word_as(this.addr().wrapping_add(STEP))
        )
    );
    e.mem.set_u32(this.addr().wrapping_add(STEP_2), 0);
    this
}

// Typed from 008224b0
pub fn magicshaderhiteffect_destruct(e: &mut Engine, this: Ptr) {
    const STEP: u32 = 0x10;
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_8690,
        crate::extra_data::object_templates::fn_00438690(
            e,
            crate::word_as(this.addr().wrapping_add(STEP))
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_2630,
        crate::magic::lifecycle::magicshaderhiteffect_destruct(e, crate::word_as(this))
    );
}

// Typed from 00822560
pub fn bs_simple_array_particle_shader_property_destructor(e: &mut Engine, this: Ptr) {
    const PARTICLE_ARRAY_VTABLE: u32 = 0x0107_b824;
    e.mem.set_u32(this.addr(), PARTICLE_ARRAY_VTABLE);
    engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
}

// Typed from 008225b0
pub fn bs_simple_array_ni_av_object_destructor(e: &mut Engine, this: Ptr) {
    const OBJECT_ARRAY_VTABLE: u32 = 0x0107_b838;
    e.mem.set_u32(this.addr(), OBJECT_ARRAY_VTABLE);
    engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
}

// Typed from 008258a0
pub fn nighteyeeffect_query_operator_new(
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
    if block != 0 {
        return e
            .call(
                0x0082_5710,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .u32();
    }
    0
}

// Typed from 00825920
pub fn night_eye_effect_init_load_game(e: &mut Engine, this: Ptr, reference: u32) {
    const PLAYER: u32 = 0x011d_ea3c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5670,
        crate::magic::active_effect::active_effect_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    );
    if reference == e.mem.u32(PLAYER) {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_5990,
            crate::magic::effect_processing::night_eye_effect_apply_visual_effect(e)
        );
    }
}

// Typed from 00825950
pub fn night_eye_effect_revert(e: &mut Engine, this: Ptr, reference: u32) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const PLAYER: u32 = 0x011d_ea3c;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(reference))
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_f5b0,
        crate::cell_refs::fields::tes_save_load_game_read_u32_at_48(e, crate::word_as(save_load))
    ) && (reference == e.mem.u32(PLAYER))
    {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_5990,
            crate::magic::effect_processing::night_eye_effect_apply_visual_effect(e)
        );
    }
}

// Typed from 008264d0
pub fn paralysiseffect_query_operator_new(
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
    if block != 0 {
        return e
            .call(
                0x0082_62e0,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .u32();
    }
    0
}

// Typed from 008273c0
pub fn reanimateeffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x70;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if block != 0 {
        return e
            .call(
                0x0082_65b0,
                &args![Ptr::<()>::new(block), caster, spell, effect],
            )
            .ptr::<()>()
            .addr();
    }
    0
}

// Typed from 0082b8f0
pub fn valueandconditionseffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x50;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if memory == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_b7b0,
        crate::magic::lifecycle::value_and_conditions_effect_construct(
            e,
            crate::word_as(Ptr::<()>::new(memory)),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    )
    .addr()
}

// Typed from 0082bbe0
pub fn value_modifier_effect_copy_data(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_ACTIVE_EFFECT: u32 = 0x011a_0d1c;
    const TYPE_VALUE_MODIFIER_EFFECT: u32 = 0x011a_0cf8;
    const E_WHICH_ACTOR_VALUE: u32 = 0x48;
    const STEP: u32 = 0x48;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_4090,
        crate::magic::active_effect::active_effect_copy_data(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    );
    let target = e
        .call(
            0x00ec_43fb,
            &args![
                other,
                0u32,
                TYPE_ACTIVE_EFFECT,
                TYPE_VALUE_MODIFIER_EFFECT,
                0u32
            ],
        )
        .u32();
    if target != 0 {
        let value = e.mem.u32(this.byte_add(E_WHICH_ACTOR_VALUE).addr());
        e.mem.set_u32(target.wrapping_add(STEP), value);
    }
}

// Typed from 0082ccb0
pub fn value_modifier_effect_is_causing_damage(e: &mut Engine, this: Ptr) -> bool {
    const E_WHICH_ACTOR_VALUE: u32 = 0x48;
    const HEALTH: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 2;
    if e.mem.u32(this.byte_add(E_WHICH_ACTOR_VALUE).addr()) != HEALTH {
        return false;
    }
    let setting = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f1d0,
        crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(this))
    );
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(ARGUMENT)
        )
    ) {
        return false;
    }
    let setting = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x007d_f1d0,
        crate::interface::stats_menu::fn_007df1d0(e, crate::word_as(this))
    );
    !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(ARGUMENT_2)
        )
    )
}

// Typed from 0082d090
pub fn vampirismeffect_query_operator_new(
    e: &mut Engine,
    caster: u32,
    spell: u32,
    effect: u32,
) -> u32 {
    const ARGUMENT: u32 = 0x48;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if memory == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0082_cf80,
        crate::magic::lifecycle::vampirism_effect_construct(
            e,
            crate::word_as(Ptr::<()>::new(memory)),
            crate::word_as(caster),
            crate::word_as(spell),
            crate::word_as(effect)
        )
    )
    .addr()
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_3790, alchemy_item_data_invoke_step(Ptr)),
        entry!(0x0040_3970, update_in_order(Ptr)),
        entry!(0x0040_3b30, effect_item_construct(Ptr, u32) -> Ptr),
        entry!(0x0040_3c60, test_word_at_98(Ptr) -> bool),
        entry!(0x0040_3ca0, effect_item_copy_construct(Ptr, u32) -> Ptr),
        entry!(0x0040_3ea0, effectitem_query_i_actor_value(Ptr) -> i32),
        entry!(0x0040_4390, effect_item_get_magnitude(Ptr) -> i32),
        entry!(0x0040_4420, effect_item_get_area(Ptr) -> i32),
        entry!(0x0040_44d0, effect_item_get_duration(Ptr) -> i32),
        entry!(0x0040_4670, effect_item_get_effect_name(Ptr, Ptr) -> Ptr),
        entry!(0x0040_46b0, effectitem_query_offset(Ptr, Ptr) -> Ptr),
        entry!(0x0040_4710, effect_item_is_hostile(Ptr) -> bool),
        entry!(0x0040_4820, bs_string_append(Ptr, Ptr) -> Ptr),
        entry!(0x0040_4a00, effectitem_destruct(Ptr)),
        entry!(0x0040_4a80, effectitem_initialize_globals()),
        entry!(0x0040_4b10, effectitem_construct(Ptr) -> Ptr),
        entry!(0x0040_4b70, game_setting_collection_invoke(Ptr)),
        entry!(0x0040_4b90, effectitem_construct_2(Ptr, u32) -> Ptr),
        entry!(0x0040_4c00, effectitem_destruct_2(Ptr)),
        entry!(0x0040_4da0, effectitem_destruct_3(Ptr)),
        entry!(0x0040_5230, effectitem_invoke(Ptr)),
        entry!(0x0040_5310, effectitem_destruct_4(Ptr)),
        entry!(0x0040_9a10, test_step(Ptr) -> bool),
        entry!(0x0040_9a50, flag_one_clear_at_a0(Ptr) -> bool),
        entry!(0x0040_9a70, invoke(Ptr, u8)),
        entry!(0x0040_a140, destruct(Ptr)),
        entry!(0x0040_c110, invoke_2(Ptr)),
        entry!(0x0040_e0b0, construct(Ptr, u32, u32) -> Ptr),
        entry!(0x0040_e1e0, magic_item_test_step(Ptr) -> bool),
        entry!(0x0068_2530, construct_2(Ptr, u32) -> Ptr),
        entry!(0x0068_2570, query(Ptr, u32) -> Ptr),
        entry!(0x0068_2600, destruct_2(Ptr)),
        entry!(0x0068_26f0, destruct_3(Ptr)),
        entry!(0x0068_2f40, bs_temp_effect_debris_destructor(Ptr)),
        entry!(0x0068_34e0, bstempeffectdebris_update_slot(Ptr, Ptr)),
        entry!(0x0068_3550, bstempeffectdebris_update_offset(Ptr, Ptr) -> u32),
        entry!(0x0068_3740, bstempeffectdebris_destruct(Ptr)),
        entry!(0x0068_3760, bstempeffectdebris_construct(Ptr) -> Ptr),
        entry!(0x0068_5d20, bstempeffectgeometrydecal_query(f32, i32) -> f32),
        entry!(0x0068_8470, bs_dismember_skin_instance_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x0068_8660, bs_temp_effect_geometry_decal_initialize(Ptr)),
        entry!(0x0068_9720, bs_temp_effect_particle_destructor(Ptr)),
        entry!(0x0068_abb0, ni_t_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x0068_c870, bstempeffectsimpledecal_test(Ptr) -> bool),
        entry!(0x0081_b7b0, magic_hit_effect_destructor(Ptr)),
        entry!(0x0081_bf80, magic_light_magic_light(Ptr, u32, u32) -> Ptr),
        entry!(0x0081_c240, magiclight_destruct(Ptr)),
        entry!(0x0081_c4a0, magic_light_transfer(Ptr, u32)),
        entry!(0x0081_c4e0, magiclight_invoke_pointer_assign(Ptr, u32)),
        entry!(
            0x0081_e6c0,
            magicprojectile_invoke_get_char_controller(Ptr, u8)
        ),
        entry!(0x0082_2440, magicshaderhiteffect_construct(Ptr) -> Ptr),
        entry!(0x0082_24b0, magicshaderhiteffect_destruct(Ptr)),
        entry!(
            0x0082_2560,
            bs_simple_array_particle_shader_property_destructor(Ptr)
        ),
        entry!(0x0082_25b0, bs_simple_array_ni_av_object_destructor(Ptr)),
        entry!(0x0082_58a0, nighteyeeffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_5920, night_eye_effect_init_load_game(Ptr, u32)),
        entry!(0x0082_5950, night_eye_effect_revert(Ptr, u32)),
        entry!(0x0082_64d0, paralysiseffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_73c0, reanimateeffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_b8f0, valueandconditionseffect_query_operator_new(u32, u32, u32) -> u32),
        entry!(0x0082_bbe0, value_modifier_effect_copy_data(Ptr, u32)),
        entry!(0x0082_ccb0, value_modifier_effect_is_causing_damage(Ptr) -> bool),
        entry!(0x0082_d090, vampirismeffect_query_operator_new(u32, u32, u32) -> u32),
    ]
}
