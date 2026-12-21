use crate::native::Real;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

fn component_ni_pointer_get(e: &mut Engine, slot: u32) -> Ptr {
    Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    ))
}

fn component_setting_flag(e: &mut Engine, this: Ptr, flag: u32) -> bool {
    const P_EFFECT: u32 = 0xc;
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    let setting = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(effect))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(flag)
        )
    )
}

// Typed from 00403be0
pub fn update_word_at_9_c(e: &mut Engine, this: Ptr, setting: u32) {
    const P_EFFECT_SETTING: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const FIELD_18: u32 = 0x18;
    e.mem.set_u32(
        this.byte_add(P_EFFECT_SETTING).addr(),
        (Ptr::<()>::new(setting)).addr(),
    );
    e.mem.set_u32(this.addr() + FIELD_4, 0);
    e.mem.set_u32(this.addr() + FIELD_8, 0);
    e.mem.set_u32(this.addr(), 0);
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    let actor_value = if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3c60,
        crate::magic::operations::test_word_at_98(e, crate::word_as(setting))
    ) {
        let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(setting))
        )
        .addr()
    } else {
        u32::MAX
    };
    e.mem.set_u32(this.addr() + FIELD_10, actor_value);
    let invalid = engine_core::x87::x87_quiet_bits(e.mem.u32(MINUS_ONE_FLOAT));
    e.mem.set_u32(this.addr() + FIELD_18, invalid);
}

// Typed from 00404120
pub fn effect_item_load(e: &mut Engine, this: Ptr, file: Ptr, effect_name: Ptr) -> bool {
    const LIMIT: u32 = 0x4144_5443;
    const LIMIT_2: u32 = 0x5449_4645;
    const ARGUMENT: u32 = 0x14;
    const P_EFFECT_SETTING: u32 = 0x14;
    const RECORD: u32 = 0x0101_20d8;
    const RECORD_2: u32 = 0x0101_2078;
    const I_ACTOR_VALUE: u32 = 0x10;
    let chunk = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    );
    if chunk == LIMIT {
        let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
        ))
        .ptr::<()>();
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0960,
            crate::scripts::condition::condition_load(
                e,
                crate::word_as(conditions),
                crate::word_as(file)
            )
        );
    } else {
        if chunk == LIMIT_2 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32),
                    crate::word_as(ARGUMENT)
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(this), crate::word_as(ARGUMENT)); registers file, this, ARGUMENT);
            if (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            ) != 0)
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0058_e3a0,
                    crate::forms::actor_forms::invoke_swap_word(e, crate::word_as(this))
                );
            }
            let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
            if setting.is_null() {
                let name = if effect_name.is_null() {
                    Ptr::<()>::new(RECORD)
                } else {
                    effect_name
                };
                e.call(0x005b_5e40, &args![RECORD_2, name]);
            } else {
                if engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3c60,
                    crate::magic::operations::test_word_at_98(e, crate::word_as(setting))
                ) {
                    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
                    if engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_3e80,
                        crate::magic::methods::effectitem_test(e, crate::word_as(setting))
                    ) {
                        let setting =
                            Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
                        let index = engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0058_6150,
                            crate::cell_refs::records::get_tes_world_space_p_music_type(
                                e,
                                crate::word_as(setting)
                            )
                        )
                        .addr();
                        e.mem.set_u32(this.byte_add(I_ACTOR_VALUE).addr(), index);
                    }
                }
            }
        } else {
            return false;
        }
    }
    true
}

// Typed from 004042a0
pub fn effectitem_test_in_order(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let mut different = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(other))
    ) != engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(this))
    );
    if !different {
        different = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4390,
            crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(other))
        ) != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4390,
            crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(this))
        );
    }
    if !different {
        different = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4420,
            crate::magic::operations::effect_item_get_area(e, crate::word_as(other))
        ) != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4420,
            crate::magic::operations::effect_item_get_area(e, crate::word_as(this))
        );
    }
    if !different {
        different = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(other))
        ) != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(this))
        );
    }
    if !different {
        different = (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, other)
        )) != (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        ));
    }
    if !different {
        different = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(other))
        ) != engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(this))
        );
    }
    let left = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
    ))
    .ptr::<()>();
    if !left.is_null() {
        let right = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(other))
        ))
        .ptr::<()>();
        let left = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
        ))
        .ptr::<()>();
        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0b70,
            crate::scripts::condition::condition_lists_differ(
                e,
                crate::word_as(left),
                crate::word_as(right)
            )
        ) {
            return true;
        }
    } else {
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(other))
        ))
        .ptr::<()>()
        .is_null()
        {
            return true;
        }
    }
    different
}

// Typed from 00404760
pub fn effectitem_call_member_offset(e: &mut Engine, this: Ptr, source: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const FRAME_BYTES: u32 = 8;
    let destination = this.byte_add(FIELD_1C);
    if !source.is_null() {
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a70,
            crate::scripts::condition::condition_list_copy(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                0u32
            )
        );
    } else {
        e.with_stack(FRAME_BYTES, |e, empty| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_0890,
                crate::forms::conditions::construct(e, crate::word_as(empty))
            );
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0068_0a70,
                crate::scripts::condition::condition_list_copy(
                    e,
                    crate::word_as(destination),
                    crate::word_as(empty),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0068_08b0,
                crate::forms::conditions::destruct(e, crate::word_as(empty))
            );
        });
    }
}

// Typed from 00404de0
pub fn setting_collection_map_add(e: &mut Engine, this: Ptr, setting: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const ARGUMENT: u32 = 9;
    const RECORD: u32 = 0x0101_2220;
    const ARGUMENT_2: u32 = 0x21b;
    const FIELD_10C: u32 = 0x10c;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x0101_21d0;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), crate::word_as(1u8), crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u8, RECORD, ARGUMENT_2);
        if !setting.is_null() {
            let key = Ptr::<()>::new(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0044_ddc0,
                engine_core::typed::leaf::word_at_8(e, setting)
            ));
            if !key.is_null() {
                let key = Ptr::<()>::new(engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0044_ddc0,
                    engine_core::typed::leaf::word_at_8(e, setting)
                ));
                let duplicate = e
                    .call(
                        0x0085_3130,
                        &args![this.byte_add(FIELD_10C), key, guard.byte_add(FIELD_4)],
                    )
                    .bool();
                if duplicate {
                    let key = Ptr::<()>::new(engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0044_ddc0,
                        engine_core::typed::leaf::word_at_8(e, setting)
                    ));
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY, 0x00c3_35a0,
                        crate::dispatch::settings::warning(e, &args![RECORD_2, key]);
                        words RECORD_2, key
                    );
                } else {
                    let key = Ptr::<()>::new(engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0044_ddc0,
                        engine_core::typed::leaf::word_at_8(e, setting)
                    ));
                    engine_core::typed_call!(crate::scene::FAMILY, 0x0047_0200, crate::scene::string_maps::set_at(e, crate::word_as(this.byte_add(FIELD_10C)), crate::word_as(key), crate::word_as(setting)));
                }
            }
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 00406f90
pub fn query_string_assign(e: &mut Engine, this: Ptr, format: Ptr, arguments: Ptr) -> u32 {
    const FRAME_BYTES: u32 = 0x400;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let count = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_7000,
            crate::dispatch::forward::forward_vsprintf(
                e,
                crate::word_as(buffer),
                crate::word_as(format),
                crate::word_as(arguments)
            )
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this),
                crate::word_as(buffer),
                0u32
            )
        );
        count
    })
}

// Typed from 00409060
pub fn update_list_add(e: &mut Engine, setting: u32) {
    const FRAME_BYTES: u32 = 4;
    const EFFECT_SETTINGS: u32 = 0x011c_3400;
    if setting != 0 {
        e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), setting);
            crate::forms::unplaced_a_005::prepend(e, EFFECT_SETTINGS, slot);
        });
    }
}

// Typed from 0040a1e0
pub fn magic_item_get_magic_item_form_id(e: &mut Engine, this: Ptr) -> u32 {
    const MAGIC_ITEM_TYPE: u32 = 0x0118_3140;
    const MAGIC_ITEM_FORM_TYPE: u32 = 0x0118_395c;
    const MAGIC_ITEM_OBJECT_TYPE: u32 = 0x0118_30e8;
    let as_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(this),
            0u32,
            crate::word_as(MAGIC_ITEM_TYPE),
            crate::word_as(MAGIC_ITEM_FORM_TYPE),
            0u32
        )
    );
    let as_object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(this),
            0u32,
            crate::word_as(MAGIC_ITEM_TYPE),
            crate::word_as(MAGIC_ITEM_OBJECT_TYPE),
            0u32
        )
    );
    if as_form != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, as_form)
        )
    } else {
        if as_object != 0 {
            engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, as_object)
            )
        } else {
            0
        }
    }
}

// Typed from 0040a250
pub fn magic_item_get_magic_item_by_numeric_id(e: &mut Engine, form_id: u32) -> u32 {
    const RTTI_SOURCE_TYPE: u32 = 0x0118_3028;
    const MAGIC_ITEM_FORM_TYPE: u32 = 0x0118_395c;
    const MAGIC_ITEM_OBJECT_TYPE: u32 = 0x0118_30e8;
    const STEP: u32 = 0x18;
    const STEP_2: u32 = 0x30;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    if form == 0 {
        return 0;
    }
    let as_form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(RTTI_SOURCE_TYPE),
            crate::word_as(MAGIC_ITEM_FORM_TYPE),
            0u32
        )
    );
    let as_object = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(RTTI_SOURCE_TYPE),
            crate::word_as(MAGIC_ITEM_OBJECT_TYPE),
            0u32
        )
    );
    if as_form != 0 {
        as_form.wrapping_add(STEP)
    } else {
        if as_object != 0 {
            as_object.wrapping_add(STEP_2)
        } else {
            0
        }
    }
}

// Typed from 00682920
pub fn bs_temp_effect_save_game(e: &mut Engine, this: Ptr) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const P_CELL: u32 = 0xc;
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(ARGUMENT)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    e.with_stack(FRAME_BYTES, |e, id| {
        let cell = e.mem.u32(this.byte_add(P_CELL).addr());
        if cell != 0 {
            let cell_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, cell)
            );
            e.mem.set_u32(id.addr(), cell_id);
        }
        let game = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(id),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 00682990
pub fn bs_temp_effect_load_game(e: &mut Engine, this: Ptr) -> bool {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 4;
    const CAST_SOURCE_TESFORM: u32 = 0x0118_3028;
    const CAST_TARGET_TESOBJECTCELL: u32 = 0x0118_3fb4;
    const P_CELL: u32 = 0xc;
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(ARGUMENT)
        )
    );
    let game = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(this.addr() + FIELD_10),
            crate::word_as(ARGUMENT)
        )
    );
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        let game = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(game),
                crate::word_as(slot),
                crate::word_as(ARGUMENT)
            )
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let cell = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(CAST_SOURCE_TESFORM),
            crate::word_as(CAST_TARGET_TESOBJECTCELL),
            0u32
        )
    );
    e.mem.set_u32(this.byte_add(P_CELL).addr(), cell);
    let cell = e.mem.u32(this.byte_add(P_CELL).addr());
    (cell != 0)
        && (engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0054_5cb0,
            crate::multibound::getters::cell_3d(e, crate::word_as(cell))
        ) != 0)
}

// Typed from 00683190
pub fn bstempeffectdebris_invoke_slot(e: &mut Engine, this: Ptr, object: u32) {
    const SLOT: u32 = 0x98;
    const RECORD: u32 = 0x011f_9140;
    const SLOT_2: u32 = 0xc;
    const SLOT_3: u32 = 0x100;
    const FRAME_BYTES: u32 = 4;
    const SLOT_4: u32 = 0xd4;
    let base = this.addr();
    let holder = e.vcall(base, SLOT, &args![]).u32();
    let mut target = holder;
    if holder == 0 {
        return;
    }
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(RECORD), crate::word_as(holder))
    );
    if found != 0 {
        target = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(found), 0u32)
        );
    } else {
        let list = e.vcall(holder, SLOT_2, &args![]).u32();
        let flagged = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004a_8b00,
            crate::forms::methods::query_pointer_getter(e, crate::word_as(target))
        );
        if (((flagged == 0) && (list != 0)) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(list)); registers list).u32() != 0))
            && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(list), 0u32)).addr() != 0)
        {
            target = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(list), 0u32)).addr();
            let flagged = engine_core::typed_call!(crate::forms::FAMILY, 0x004a_8b00, crate::forms::methods::query_pointer_getter(e, crate::word_as(target)));
            if (((flagged == 0) && (list != 0)) && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(list)); registers list).u32() > 1))
                && (engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(list), 1u32)).addr() != 0)
            {
                target = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(list), 1u32)).addr();
            }
        }
    }
    if target == 0 {
        return;
    }
    let outer = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, base)
    );
    if outer == 0 {
        return;
    }
    let receiver = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(outer))
    );
    if receiver == 0 {
        return;
    }
    if (object != 0) && ((e.vcall(object, SLOT_3, &args![]).u32().to_le_bytes()[0]) != 0) {
        e.with_stack(FRAME_BYTES, |e, local| {
            let made = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(
                    e,
                    crate::word_as(object),
                    crate::word_as(local)
                )
            );
            let value = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(made))
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a3d0, crate::havok::display_streams::set_request_word(e, crate::word_as(target), crate::word_as(value), crate::word_as(1u32), crate::word_as(1u32)); words target, value, 1u32, 1u32);
        });
    }
    e.vcall(receiver, SLOT_4, &args![target, holder]);
}

// Typed from 00683310
pub fn bstempeffectdebris_update_frame_bytes(e: &mut Engine, debris: u32) {
    const FRAME_BYTES: u32 = 4;
    const DEBRIS_LIST: u32 = 0x011d_6a74;
    if debris == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), debris);
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_34e0,
            crate::magic::operations::bstempeffectdebris_update_slot(
                e,
                crate::word_as(Ptr::<()>::new(DEBRIS_LIST)),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 006833b0
pub fn bstempeffectdebris_read_global(e: &mut Engine) {
    const DEBRIS_LIST: u32 = 0x011d_6a74;
    const RECORD: u32 = 0x011c_f3e4;
    if (engine_core::typed_call!(crate::pathing::FAMILY, 0x0069_b080, crate::pathing::vertex_map::map_is_empty(e, crate::word_as(DEBRIS_LIST)); registers DEBRIS_LIST).u32().to_le_bytes()[0]) != 0 {
        return;
    }
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, DEBRIS_LIST)
    );
    let limit_at = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(RECORD))
    );
    if count <= e.mem.u32(limit_at) {
        return;
    }
    let count = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, DEBRIS_LIST)
    );
    let limit_at = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(RECORD))
    );
    let mut excess = i32::from_ne_bytes(count.wrapping_sub(e.mem.u32(limit_at)).to_ne_bytes());
    let mut node = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, DEBRIS_LIST)
    );
    while (node != 0) && (excess > 0) {
        let item_at = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x0063_17a0,
            crate::multibound::getters::item_address(
                e,
                crate::word_as(DEBRIS_LIST),
                crate::word_as(node)
            )
        );
        let item = e.mem.u32(item_at);
        if item != 0 {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0068_3460,
                crate::magic::lifecycle::bstempeffectdebris_set_field_21(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
            excess = excess.wrapping_sub(1);
        }
        node = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x007b_5300,
            crate::dispatch::unplaced_a_011::list_node_item(
                e,
                Ptr::new(DEBRIS_LIST),
                Ptr::new(node)
            )
        );
    }
}

// Typed from 00688430
pub fn bstempeffectgeometrydecal_initialize_count(e: &mut Engine, this: Ptr, source: u32) {
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x68;
    for i in 0..COUNT {
        let word = e.mem.u32(source.wrapping_add(VALUE * i));
        e.mem
            .set_u32(this.addr().wrapping_add(VALUE_2 + VALUE * i), word);
    }
}

// Typed from 006884c0
pub fn ni_skin_instance_construct(
    e: &mut Engine,
    this: Ptr,
    skin_data: u32,
    root: u32,
    bones: u32,
) -> Ptr {
    const NI_SKIN_INSTANCE_VTABLE: u32 = 0x0106_9b14;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(base)); registers base);
    e.mem.set_u32(base, NI_SKIN_INSTANCE_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_8),
            crate::word_as(skin_data)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_C),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(base + FIELD_10, root);
    e.mem.set_u32(base + FIELD_14, bones);
    e.mem.set_u32(base + FIELD_18, u32::MAX);
    for offset in [FIELD_1C, FIELD_20, FIELD_24, FIELD_28, FIELD_30] {
        e.mem.set_u32(base + offset, 0);
    }
    this
}

// Typed from 00688770
pub fn bs_temp_effect_geometry_decal_destruct(e: &mut Engine, this: Ptr) {
    const GEOMETRY_DECAL_VTABLE: u32 = 0x0106_99bc;
    const FIELD_1C: u32 = 0x1c;
    const SLOT: u32 = 0xe8;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_DECAL_VTABLE);
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
    )) != 0
    {
        let geometry = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(geometry))
        ) != 0
        {
            let geometry = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
            );
            let parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(geometry))
            );
            let geometry = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
            );
            e.vcall(parent, SLOT, &args![geometry]);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_1C),
                engine_core::Ptr::new(0)
            )
        );
    }
    let old_index = e.mem.u32(base + FIELD_24);
    if old_index != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(old_index))
        );
    }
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
    for offset in [FIELD_34, FIELD_30, FIELD_2C, FIELD_1C] {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base + offset))
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_2860,
        crate::magic::lifecycle::bs_temp_effect_destructor(e, crate::word_as(this))
    );
}

// Typed from 006896c0
pub fn bs_temp_effect_particle_detach(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const SLOT: u32 = 0xc;
    let base = this.addr();
    let node = if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
    )) == 0
    {
        0u32
    } else {
        let object = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
        );
        e.vcall(object, SLOT, &args![]).u32()
    };
    if node != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8170,
            crate::cell_refs::scene_effects::tes_object_refr_remove_master_particle_addon_nodes(
                e,
                crate::word_as(node)
            )
        ));
    }
}

// Typed from 00689a10
pub fn bs_temp_effect_particle_update(e: &mut Engine, this: Ptr, time: f32) -> bool {
    const FIELD_20: u32 = 0x20;
    const FIELD_18: u32 = 0x18;
    const FRAME_BYTES: u32 = 0x38;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    let answer = u8::from(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_28a0,
        crate::magic::effect_processing::bs_temp_effect_update(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet_bits(time.to_bits()))
        )
    ));
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_20)
    )) != 0
    {
        let follow = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_20)
        );
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, follow)
        )) == 1
        {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(base + FIELD_20),
                    engine_core::Ptr::new(0)
                )
            );
        }
    }
    if ((engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
    )) != 0)
        && ((engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_20)
        )) != 0)
    {
        e.with_stack(FRAME_BYTES, |e, transform| {
            let transform = transform.addr();
            let follow = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_20)
            );
            let world = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(follow))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0062_c250,
                crate::dispatch::math::compose(
                    e,
                    crate::word_as(world),
                    crate::word_as(transform),
                    crate::word_as(base + FIELD_24)
                )
            );
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(object),
                    crate::word_as(transform + FIELD_24)
                )
            );
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(object),
                    crate::word_as(transform)
                )
            );
            let scale = engine_core::x87::x87_quiet_bits(e.mem.u32(transform + FIELD_30));
            let object = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_18)
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(e, crate::word_as(object), crate::word_as(scale))
            );
        });
    }
    answer != 0
}

// Typed from 0068a850
pub fn bs_temp_effect_particle_stop_sounds(e: &mut Engine, this: Ptr) {
    const FIELD_5C: u32 = 0x5c;
    const FIELD_68: u32 = 0x68;
    for offset in [FIELD_5C, FIELD_68] {
        let sound = this.addr() + offset;
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8ce0,
            crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
        ))
        .bool()
        {
            engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_88f0,
                crate::bs_audio::handle::stop(e, crate::word_as(sound))
            );
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::bs_audio::FAMILY,
                0x00ad_8ce0,
                crate::bs_audio::handle::is_valid(e, crate::word_as(sound))
            ))
            .bool()
            {
                engine_core::typed_call!(
                    crate::bs_audio::FAMILY,
                    0x00ad_8d10,
                    crate::bs_audio::handle::release(e, crate::word_as(sound))
                );
            }
        }
    }
}

// Typed from 0068b3e0
pub fn bstempeffectsimpledecal_construct(e: &mut Engine) {
    const PRELOADED_TEXTURE_SETS: u32 = 0x011d_6c40;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 7;
    const SOURCE_FILE_NAME: u32 = 0x0106_9ea0;
    const ARGUMENT_2: u32 = 0x11f;
    const ARGUMENT_3: u32 = 0x28;
    const ARGUMENT_4: u32 = 5;
    if !component_ni_pointer_get(e, PRELOADED_TEXTURE_SETS).is_null() {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE_NAME), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE_NAME, ARGUMENT_2);
        let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
        let file = if memory == 0 {
            0u32
        } else {
            engine_core::typed_call!(crate::lockfree::FAMILY,0x00c3_c590,crate::lockfree::queued_files::construct(e,crate::word_as(memory),ARGUMENT_4))
        };
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(PRELOADED_TEXTURE_SETS), crate::word_as(file)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0081b830
pub fn magichiteffect_update_remove_hit_effect(e: &mut Engine, this: Ptr, hit_effect: u32) {
    const FIELD_40: u32 = 0x40;
    const FRAME_BYTES: u32 = 4;
    let list = e.mem.u32(this.addr() + FIELD_40);
    if list == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), hit_effect);
        let list = e.mem.u32(this.addr() + FIELD_40);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 0081bf20
pub fn magic_hit_effect_init_load_game_ov2(e: &mut Engine, this: Ptr, buffer: u32) {
    const P_TARGET: u32 = 0x1c;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let id = e.mem.u32(this.byte_add(P_TARGET).addr());
    let target = if id != 0 {
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_OBJECT_REFR),
                0u32
            )
        )
    } else {
        0u32
    };
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), target);
}

// Typed from 0081d640
pub fn magic_model_hit_effect_save_game_ov2(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const STEP: u32 = 4;
    const STEP_2: u32 = 3;
    const P_TARGET: u32 = 0x1c;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 4;
    const P_FILENAME: u32 = 0x2c;
    const SLOT: u32 = 0xd4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let id = frame.addr().wrapping_add(STEP);
        let length = frame.addr().wrapping_add(STEP_2);
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let value = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, target)
        );
        e.mem.set_u32(id, value);
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(id),
                crate::word_as(ARGUMENT)
            )
        );
        let name = e.mem.u32(this.byte_add(P_FILENAME).addr());
        let count = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        );
        e.mem.set_u8(length, count.to_le_bytes()[0]);
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save_load),
                crate::word_as(length),
                1u32
            )
        );
        let count = u32::from(e.mem.u8(length));
        let name = e.mem.u32(this.byte_add(P_FILENAME).addr());
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save_load),
                crate::word_as(name),
                crate::word_as(count)
            )
        );
    });
    let target = e.mem.u32(this.byte_add(P_TARGET).addr());
    e.vcall(this.addr(), SLOT, &args![0u32, target]);
}

// Typed from 0081e460
pub fn magic_projectile_clone3_d_ov2(e: &mut Engine, path: u32) -> u32 {
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const FRAME_BYTES: u32 = 0x1c;
    const IDENTITY_ROTATION: u32 = 0x011a_9448;
    const ZERO_POINT: u32 = 0x011f_426c;
    let mut model = 0u32;
    if (path != 0) && (e.mem.i8(path) != 0) {
        let loader = e.mem.u32(MODEL_LOADER);
        model = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        ; words loader, path, 0u32, 1u32, 0u32, 0u32, 0u32))
        .u32();
    }
    if model == 0 {
        return 0;
    }
    e.with_stack(FRAME_BYTES, |e, process| {
        let process = process.addr();
        let one = 1.0f32.to_bits();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d050, crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(process), crate::word_as(one)));
        let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(model), crate::word_as(process)); registers model, process).u32();
        if clone != 0 {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(clone), crate::word_as(one)));
            engine_core::typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(clone), 0u8); words clone, 0u32);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(clone), crate::word_as(IDENTITY_ROTATION)));
            engine_core::typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(clone), crate::word_as(ZERO_POINT)));
            if engine_core::typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(clone))) != 0 {
                engine_core::typed_call!(crate::forms::FAMILY, 0x0050_f5a0, crate::forms::object::clear_parent_list(e, crate::word_as(clone)));
            }
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(clone)));
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_d270, crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(process)));
        clone
    })
}

// Typed from 0081e8c0
pub fn magic_projectile_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    const FRAME_BYTES: u32 = 8;
    const STEP: u32 = 4;
    const P_CASTER: u32 = 0x94;
    const ARGUMENT: u32 = 4;
    const P_SPELL: u32 = 0x98;
    const STEP_2: u32 = 0xa4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x48;
    const STEP_3: u32 = 0x90;
    const LIMIT_2: u8 = 0x64;
    const STEP_4: u32 = 0x8c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_2070,
        crate::ai::mobile_object::save_game(e, crate::word_as(base), crate::word_as(argument))
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let caster_id = frame.addr().wrapping_add(STEP);
        let item_id = frame.addr();
        let caster = e.mem.u32(this.byte_add(P_CASTER).addr());
        let id = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_8be0,
            crate::magic::magic_caster::magic_caster_get_magic_caster_form_id(
                e,
                crate::word_as(caster)
            )
        );
        e.mem.set_u32(caster_id, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(base),
                crate::word_as(caster_id),
                crate::word_as(ARGUMENT)
            )
        );
        let spell = e.mem.u32(this.byte_add(P_SPELL).addr());
        let id = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_a1e0,
            crate::magic::effect_processing::magic_item_get_magic_item_form_id(
                e,
                crate::word_as(spell)
            )
        );
        e.mem.set_u32(item_id, id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(base),
                crate::word_as(item_id),
                crate::word_as(ARGUMENT)
            )
        );
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(base),
            crate::word_as(base.wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(base),
                crate::word_as(base.wrapping_add(STEP_3)),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT_2
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(base),
                crate::word_as(base.wrapping_add(STEP_4)),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 0081e980
pub fn magicprojectile_update_mobile_object_load_game(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    const FRAME_BYTES: u32 = 8;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 4;
    const P_CASTER: u32 = 0x94;
    const P_SPELL: u32 = 0x98;
    const STEP_2: u32 = 0xa4;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const LIMIT: u8 = 0x48;
    const STEP_3: u32 = 0x90;
    const LIMIT_2: u8 = 0x64;
    const STEP_4: u32 = 0x8c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0093_20e0,
        crate::ai::mobile_object::load_game(
            e,
            crate::word_as(base),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.with_stack(FRAME_BYTES, |e, frame| {
        let caster_id = frame.addr().wrapping_add(STEP);
        let item_id = frame.addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(base),
                crate::word_as(caster_id),
                crate::word_as(ARGUMENT)
            )
        );
        let id = e.mem.u32(caster_id);
        e.mem.set_u32(this.byte_add(P_CASTER).addr(), id);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(base),
                crate::word_as(item_id),
                crate::word_as(ARGUMENT)
            )
        );
        let id = e.mem.u32(item_id);
        e.mem.set_u32(this.byte_add(P_SPELL).addr(), id);
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(base),
            crate::word_as(base.wrapping_add(STEP_2)),
            crate::word_as(ARGUMENT)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(base),
                crate::word_as(base.wrapping_add(STEP_3)),
                crate::word_as(ARGUMENT)
            )
        );
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) >= LIMIT_2
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(base),
                crate::word_as(base.wrapping_add(STEP_4)),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 00821e40
pub fn magic_shader_hit_effect_save_game(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const STEP: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const LIMIT: u8 = 0x37;
    const STEP_2: u32 = 0x28;
    const FRAME_BYTES: u32 = 4;
    const P_WORN_OBJECT: u32 = 0x2c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_bd80,
        crate::magic::methods::magic_hit_effect_save_game(
            e,
            crate::word_as(base),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save_load),
            crate::word_as(base.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(save_load))
    ) < LIMIT
    {
        return;
    }
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(save_load),
            crate::word_as(base.wrapping_add(STEP_2)),
            1u32
        )
    );
    e.with_stack(FRAME_BYTES, |e, id| {
        e.mem.set_u32(id.addr(), 0);
        if e.mem.u32(this.byte_add(P_WORN_OBJECT).addr()) != 0 {
            let worn = e.mem.u32(this.byte_add(P_WORN_OBJECT).addr());
            let value = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, worn)
            );
            e.mem.set_u32(id.addr(), value);
        }
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(id),
                crate::word_as(ARGUMENT)
            )
        );
    });
}

// Typed from 008220c0
pub fn magic_shader_hit_effect_save_game_ov2(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 8;
    const STEP: u32 = 4;
    const P_TARGET: u32 = 0x1c;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 4;
    const P_EFFECT_DATA: u32 = 0x30;
    const SLOT: u32 = 0xd4;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let target_id = frame.addr().wrapping_add(STEP);
        let shader_id = frame.addr();
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, target)
        );
        e.mem.set_u32(target_id, id);
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(target_id),
                crate::word_as(ARGUMENT)
            )
        );
        let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, shader)
        );
        e.mem.set_u32(shader_id, id);
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7a10,
            crate::forms::record_streams::tes_save_load_game_save_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(shader_id),
                crate::word_as(ARGUMENT)
            )
        );
    });
    let target = e.mem.u32(this.byte_add(P_TARGET).addr());
    e.vcall(this.addr(), SLOT, &args![0u32, target]);
}

// Typed from 00822650
pub fn magicshaderhiteffect_query_roll(e: &mut Engine, this: Ptr) -> u32 {
    const STEP: u32 = 0x20;
    const STEP_2: u32 = 0x10;
    let base = this.addr();
    let mut result = 0u32;
    let mut found = false;
    let total = e.mem.u32(base.wrapping_add(STEP));
    let mut left = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_00a0,
        crate::scripts::conditions::fn_005a00a0(e, crate::word_as(total))
    );
    let mut index = 0u32;
    loop {
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_ddc0,
            engine_core::typed::leaf::word_at_8(e, base)
        );
        if (index >= count) || found {
            break;
        }
        let weight = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(base.wrapping_add(STEP_2)),
                crate::word_as(index)
            )
        );
        if left < e.mem.u32(weight) {
            let entry = engine_core::typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(base), crate::word_as(index))
            );
            result = e.mem.u32(entry);
            found = true;
        }
        let weight = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(
                e,
                crate::word_as(base.wrapping_add(STEP_2)),
                crate::word_as(index)
            )
        );
        left = left.wrapping_sub(e.mem.u32(weight));
        index = index.wrapping_add(1);
    }
    result
}

// Typed from 00825760
pub fn night_eye_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    const STEP: u32 = 0x28;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if block != 0 {
        let base = this.addr();
        let caster = e.mem.u32(base.wrapping_add(STEP));
        let spell = e.mem.u32(base.wrapping_add(STEP_2));
        let effect = e.mem.u32(base.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_5710,
            crate::magic::lifecycle::value_modifier_effect_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

// Typed from 008260e0
pub fn open_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x48;
    const STEP: u32 = 0x28;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if block != 0 {
        let base = this.addr();
        let caster = e.mem.u32(base.wrapping_add(STEP));
        let spell = e.mem.u32(base.wrapping_add(STEP_2));
        let effect = e.mem.u32(base.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_60b0,
            crate::magic::open_effect::open_effect_construct(
                e,
                crate::word_as(block),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

// Typed from 00826310
pub fn paralysis_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    const STEP: u32 = 0x28;
    const STEP_2: u32 = 8;
    const STEP_3: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if block != 0 {
        let base = this.addr();
        let caster = e.mem.u32(base.wrapping_add(STEP));
        let spell = e.mem.u32(base.wrapping_add(STEP_2));
        let effect = e.mem.u32(base.wrapping_add(STEP_3));
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_62e0,
            crate::magic::lifecycle::value_modifier_effect_construct_2(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(caster),
                crate::word_as(spell),
                crate::word_as(effect)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

// Typed from 0082b7f0
pub fn value_and_conditions_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x50;
    const P_CASTER: u32 = 0x28;
    const P_SPELL: u32 = 8;
    const P_EFFECT: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if memory == 0 {
        0u32
    } else {
        let caster = e.mem.u32(this.byte_add(P_CASTER).addr());
        let spell = e.mem.u32(this.byte_add(P_SPELL).addr());
        let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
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
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

// Typed from 0082bb30
pub fn value_modifier_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x4c;
    const P_CASTER: u32 = 0x28;
    const P_SPELL: u32 = 8;
    const P_EFFECT: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if block != 0 {
        let caster = e.mem.u32(this.byte_add(P_CASTER).addr());
        let spell = e.mem.u32(this.byte_add(P_SPELL).addr());
        let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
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
    } else {
        0u32
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

// Typed from 0082be10
pub fn value_modifier_effect_show_attribute_reduction_message(e: &mut Engine, this: Ptr) {
    const PLAYER: u32 = 0x011d_ea3c;
    const STEP: u32 = 0x94;
    const P_EFFECT: u32 = 0xc;
    const SLOT: u32 = 0x18;
    const LIMIT: u32 = 4;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 2;
    const MESSAGE_ENDING_A: u32 = 0x011d_21a8;
    const MESSAGE_ENDING_B: u32 = 0x011d_4a5c;
    const MESSAGE_FIRST: u32 = 0x011d_2ce8;
    const FRAME_BYTES: u32 = 0xc8;
    const TEXT_FORMAT: u32 = 0x0107_34e0;
    const MESSAGE_TIME: u32 = 0x0101_62c0;
    let player = e.mem.u32(PLAYER);
    let player_target = if player == 0 {
        0u32
    } else {
        player.wrapping_add(STEP)
    };
    if crate::forms::unplaced_a_005::read_word_24(e, this) != player_target {
        return;
    }
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ea0,
        crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
    ))
    .u32();
    if !typed_call!(
        crate::scripts::FAMILY,
        0x005d_1260,
        crate::scripts::quest_commands::change_attribute(e, value as i32)
    ) {
        let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_3ea0,
            crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
        ))
        .u32();
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_f060,
            crate::forms::ai_form::is_skill(e, crate::word_as(value))
        ) {
            return;
        }
    }
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    if !engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4710,
        crate::magic::operations::effect_item_is_hostile(e, crate::word_as(effect))
    ) {
        return;
    }
    let item = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this)
    );
    if e.vcall(item, SLOT, &args![]).u32() == LIMIT {
        return;
    }
    if !component_setting_flag(e, this, ARGUMENT) {
        return;
    }
    let first_ending = component_setting_flag(e, this, ARGUMENT_2)
        || engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0080_4b60,
            crate::magic::active_effect::fn_00804b60(e, crate::word_as(this))
        );
    let ending = if first_ending {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_ENDING_A))
        )
    } else {
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_ENDING_B))
        )
    };
    let effect = e.mem.u32(this.byte_add(P_EFFECT).addr());
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ea0,
        crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(effect))
    ))
    .u32();
    let name = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0066_e950,
        crate::forms::actorvalue::actor_value_get_actor_value_name(e, crate::word_as(value))
    );
    let first = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_FIRST))
    );
    e.with_stack(FRAME_BYTES, |e, text| {
        e.call(0x00ec_623a, &args![text, TEXT_FORMAT, first, name, ending]);
        let time = engine_core::x87::x87_quiet_bits(e.mem.u32(MESSAGE_TIME));
        e.call(0x0070_52f0, &args![text, 0u32, 0u32, 0u32, time, 0u32]);
    });
}

// Typed from 0082cfb0
pub fn vampirism_effect_copy(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x48;
    const FIELD_28: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x44;
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    let copy = if memory == 0 {
        0u32
    } else {
        let caster = e.mem.u32(this.addr() + FIELD_28);
        let spell = e.mem.u32(this.addr() + FIELD_8);
        let effect = e.mem.u32(this.addr() + FIELD_C);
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
    };
    e.vcall(this.addr(), SLOT, &args![copy]);
    copy
}

fn component_as_spell_item(e: &mut Engine, other: u32) -> u32 {
    const TYPE_MAGIC_ITEM: u32 = 0x0118_3140;
    const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_MAGIC_ITEM),
            crate::word_as(TYPE_SPELL_ITEM),
            0u32
        )
    )
}

fn component_setting(e: &mut Engine, setting: u32) -> u32 {
    let p = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.u32(p)
}

fn component_target_reference(e: &mut Engine, target: u32) -> u32 {
    const TARGET_REFERENCE_BASE: u32 = 0xc;
    const SLOT: u32 = 4;
    e.vcall(target.wrapping_add(TARGET_REFERENCE_BASE), SLOT, &args![])
        .u32()
}

fn component_held(e: &mut Engine, this: u32, offset: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.wrapping_add(offset))
    )
}

fn component_stop_texture_shader(e: &mut Engine, this: Ptr, target: u32) {
    const TEX_EFFECT_DATA: u32 = 0x68;
    const P_EFFECT_DATA: u32 = 0x30;
    let data = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this.addr().wrapping_add(TEX_EFFECT_DATA))
    );
    let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
    e.call(0x0050_7c90, &args![shader, target, data]);
}

fn component_array_count(e: &mut Engine, this: u32, array: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, this.wrapping_add(array))
    )
}

fn component_array_item(e: &mut Engine, this: u32, array: u32, index: u32) -> u32 {
    let slot = e
        .call(0x006a_7ad0, &args![this.wrapping_add(array), index])
        .u32();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )
}

fn component_scaled_by_setting(e: &mut Engine, value: f32, setting: u32) -> u32 {
    let mult = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(value.to_bits()),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(mult))))
        .wide(),
    )
    .to_bits()
}

// Typed from 00402d50
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0101_1964;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0101_191c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0101_1900;
    const FIELD_4C: u32 = 0x4c;
    const VTABLE_4: u32 = 0x0101_18dc;
    const FIELD_6C: u32 = 0x6c;
    const VTABLE_5: u32 = 0x0101_18bc;
    const FIELD_78: u32 = 0x78;
    const VTABLE_6: u32 = 0x0101_18a8;
    const FIELD_88: u32 = 0x88;
    const VTABLE_7: u32 = 0x0101_1894;
    const FIELD_94: u32 = 0x94;
    const VTABLE_8: u32 = 0x0101_1880;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_9: u32 = 0x0101_186c;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE_10: u32 = 0x0101_1858;
    const FIELD_AC: u32 = 0xac;
    const VTABLE_11: u32 = 0x0101_1844;
    const FIELD_CC: u32 = 0xcc;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_4C, VTABLE_4),
        (FIELD_6C, VTABLE_5),
        (FIELD_78, VTABLE_6),
        (FIELD_88, VTABLE_7),
        (FIELD_94, VTABLE_8),
        (FIELD_9C, VTABLE_9),
        (FIELD_A4, VTABLE_10),
        (FIELD_AC, VTABLE_11),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2ef0,
        crate::magic::lifecycle::invoke_field_3c(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + FIELD_CC))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b520,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
            e,
            crate::word_as(base + FIELD_AC)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(base + FIELD_A4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_eaf0,
        crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + FIELD_94))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a1a0,
        crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + FIELD_78))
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

// Typed from 004037f0
pub fn bs_string_set(e: &mut Engine, this: Ptr, text: Ptr, min_capacity: u32) -> bool {
    let length = if text.addr() == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(text))
        )
    };
    let wanted = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3940,
        crate::magic::methods::object_get(e, crate::word_as(length), crate::word_as(min_capacity))
    );
    let current = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_39a0,
        crate::magic::records::get_bs_string_t_s_max_len(e, crate::word_as(this))
    );
    if wanted > current {
        let old = e.mem.u32(this.addr());
        let buffer = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(wanted.wrapping_add(1)))
        )
        .addr();
        e.mem.set_u32(this.addr(), buffer);
        let buffer = e.mem.u32(this.addr());
        if text.addr() != 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(text),
                    crate::word_as(length.wrapping_add(1))
                )
            );
        } else {
            e.mem.set_u8(buffer, 0);
        }
        if old != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(old))
            );
        }
        string_set_capacity(e, this, wanted);
    } else {
        if wanted == 0 {
            let old = e.mem.u32(this.addr());
            if old != 0 {
                engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1030,
                    crate::draw_f::memory::operator_delete(e, crate::word_as(old))
                );
            }
            e.mem.set_u32(this.addr(), 0);
            string_set_capacity(e, this, 0);
        } else {
            if text.addr() != 0 {
                let buffer = e.mem.u32(this.addr());
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(text),
                        crate::word_as(length.wrapping_add(1))
                    )
                );
            } else {
                let buffer = e.mem.u32(this.addr());
                e.mem.set_u8(buffer, 0);
            }
        }
    }
    string_set_length(e, this, length);
    length != 0
}

/// A `BSStringT`'s 16-bit length and capacity, and the most either holds.
const STRING_LENGTH: u32 = 4;
const STRING_CAPACITY: u32 = 6;
const STRING_SIZE_LIMIT: u32 = u16::MAX as u32;

/// `004039c0`: the length, held to 16 bits. A plain helper, as the translation of `004037f0`
/// calls it.
fn string_set_length(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u16(
        this.addr() + STRING_LENGTH,
        value.min(STRING_SIZE_LIMIT) as u16,
    );
}

/// `00403a00`: the capacity, held to 16 bits. A plain helper, as the translation of `004037f0`
/// calls it.
fn string_set_capacity(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u16(
        this.addr() + STRING_CAPACITY,
        value.min(STRING_SIZE_LIMIT) as u16,
    );
}

// Typed from 00404090
pub fn effectitem_query(e: &mut Engine, value: f32) -> f64 {
    f64::from(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, f64::from(value))
        ))
        .i32(),
    )
}

// Typed from 0040a0a0
pub fn effect_item_list_query_flags_at_a0_have(e: &mut Engine, this: Ptr, _unused_1: u32) -> f64 {
    const STEP: u32 = 0x3c;
    let form = this.addr().wrapping_sub(STEP);
    if engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9a30,
        crate::magic::methods::get_offset(e, crate::word_as(form), 1u32)
    ) {
        let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(form))
        ))
        .i32();
        f64::from(value)
    } else {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_63e0, crate::magic::effect_item_list::cost(e, crate::word_as(this), 0u32); registers this, 0u32).f64()
    }
}

// Typed from 0040bef0
pub fn magicitem_query_setting_value(e: &mut Engine, _this: Ptr, result: u32, kind: u32) -> u32 {
    const TYPE_TEXT_SETTING_1: u32 = 0x011c_34c0;
    const TYPE_TEXT_SETTING_2: u32 = 0x011c_344c;
    const CASE: u32 = 2;
    const TYPE_TEXT_SETTING_3: u32 = 0x011c_348c;
    const CASE_2: u32 = 3;
    const TYPE_TEXT_SETTING_4: u32 = 0x011c_34a0;
    const CASE_3: u32 = 4;
    const TYPE_TEXT_SETTING_5: u32 = 0x011c_3458;
    const CASE_4: u32 = 5;
    const TYPE_TEXT_SETTING_6: u32 = 0x011c_34d8;
    const TYPE_TEXT_SETTING_OTHER: u32 = 0x011c_3474;
    let setting = match kind.wrapping_sub(1) {
        0 => TYPE_TEXT_SETTING_1,
        1 => TYPE_TEXT_SETTING_2,
        CASE => TYPE_TEXT_SETTING_3,
        CASE_2 => TYPE_TEXT_SETTING_4,
        CASE_3 => TYPE_TEXT_SETTING_5,
        CASE_4 => TYPE_TEXT_SETTING_6,
        _ => TYPE_TEXT_SETTING_OTHER,
    };
    let text = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_c0e0,
        crate::magic::lifecycle::construct(e, crate::word_as(result), crate::word_as(text))
    );
    result
}

// Typed from 0040e470
pub fn magic_item_update_set_word_at_34(e: &mut Engine, this: Ptr, other: u32) {
    const STEP: u32 = 0x18;
    const SLOT: u32 = 0x18;
    const FIELD_40: u32 = 0x40;
    const FIELD_28: u32 = 0x28;
    let other = component_as_spell_item(e, other);
    if other == 0 {
        return;
    }
    let form = this.addr().wrapping_sub(STEP);
    let kind = e.vcall(other.wrapping_add(STEP), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(form),
            crate::word_as(kind)
        )
    );
    let cost = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009e_32d0,
        crate::ai::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_e500,
        crate::magic::fields::spellitem_write_u32_at_38(
            e,
            crate::word_as(Ptr::<()>::new(form)),
            crate::word_as(cost)
        )
    );
    let level = engine_core::typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9480,
        crate::magic::enchantment_item::set_cost_override(
            e,
            crate::word_as(form),
            crate::word_as(level)
        )
    );
    let flags = e.mem.u8(other + FIELD_40);
    e.mem.set_u8(this.addr() + FIELD_28, flags);
}

// Typed from 0040e520
pub fn spell_item_get_cost(e: &mut Engine, this: Ptr, actor: u32) -> f32 {
    const STEP: u32 = 0xc;
    const SLOT: u32 = 0x18;
    const LIMIT: u32 = 2;
    const LIMIT_2: u32 = 3;
    const STEP_2: u32 = 0x24;
    const STEP_3: u32 = 0xa4;
    const ARGUMENT: u32 = 0xb;
    let magic_item = this.addr().wrapping_sub(STEP);
    let actor = if (e.vcall(magic_item, SLOT, &args![]).u32() == LIMIT)
        || (e.vcall(magic_item, SLOT, &args![]).u32() == LIMIT_2)
    {
        0u32
    } else {
        actor
    };
    let form = this.addr().wrapping_sub(STEP_2);
    let cost = if e
        .call(0x0040_e210, &args![Ptr::<()>::new(form), 1u32])
        .bool()
    {
        let override_cost = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_32d0,
            crate::ai::fields::detailedactorpathhandler_read_u32_at_38(e, crate::word_as(form))
        ))
        .i32();
        let mut cost = crate::native::to_float(f64::from(override_cost)).to_bits();
        if actor != 0 {
            let values = actor.wrapping_add(STEP_3);
            let value_b = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_ef20,
                crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                    e,
                    crate::word_as(values),
                    crate::word_as(ARGUMENT)
                )
            ))
            .u32();
            let skill = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_65e0,
                crate::magic::effect_item_list::associated_skill(e, crate::word_as(this))
            );
            let skill_value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0066_ef20,
                crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                    e,
                    crate::word_as(values),
                    crate::word_as(skill)
                )
            ))
            .u32();
            let adjusted = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0064_9180,
                crate::magic::effect_processing::magic_formulas_adjust_magic_spell_cost(
                    e,
                    crate::word_as(engine_core::x87::x87_quiet_bits(cost)),
                    crate::word_as(skill_value),
                    crate::word_as(value_b)
                )
            );
            cost = crate::native::to_float(adjusted).to_bits();
        }
        cost
    } else {
        let total = engine_core::typed_call!(crate::magic::FAMILY, 0x0040_63e0, crate::magic::effect_item_list::cost(e, crate::word_as(this), crate::word_as(actor)); registers this, actor).f64();
        crate::native::to_float(total).to_bits()
    };
    f32::from_bits(engine_core::x87::x87_quiet_bits(cost))
}

// Typed from 006490b0
pub fn magic_formulas_get_magic_effect_cost(
    e: &mut Engine,
    base_cost: f32,
    magnitude: i32,
    area: i32,
    duration: i32,
    target: u8,
) -> f64 {
    const AREA_BASE_COST_MULT: u32 = 0x011d_195c;
    const DUR_MAG_BASE_COST_MULT: u32 = 0x011d_1998;
    const COST_SCALE: u32 = 0x011d_198c;
    const RANGE_TARGET_COST_MULT: u32 = 0x011d_1950;
    let one = 1.0f32.to_bits();
    let mult = component_setting(e, AREA_BASE_COST_MULT);
    let scaled = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(magnitude))
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(mult)))
        .wide(),
    )
    .to_bits();
    let magnitude_term =
        crate::native::to_float(engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_4010, crate::draw_f::helpers::float_max(e, crate::word_as(scaled), crate::word_as(one)); registers scaled, one).f64()).to_bits();
    let area_factor = if area == 0 {
        one
    } else {
        crate::native::to_float(f64::from(area)).to_bits()
    };
    let mult = component_setting(e, DUR_MAG_BASE_COST_MULT);
    let base = crate::native::to_float(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(base_cost.to_bits()))
                * crate::native::Main24::narrow(engine_core::x87::x87_m32(mult)))
            .wide(),
        ) * crate::native::Main24::narrow(engine_core::x87::x87_m32(area_factor)))
        .wide(),
    )
    .to_bits();
    let duration_factor = if duration == 0 {
        one
    } else {
        let scale = engine_core::x87::x87_quiet_bits(component_setting(e, COST_SCALE));
        let duration = crate::native::to_float(f64::from(duration)).to_bits();
        crate::native::to_float(engine_core::typed_call!(crate::dispatch::FAMILY, 0x004d_d130, crate::dispatch::forward::renderer_forward_powf(e, crate::word_as(duration), crate::word_as(scale)); registers duration, scale).f64()).to_bits()
    };
    let duration_factor = engine_core::x87::x87_quiet_bits(duration_factor);
    let cost = crate::native::to_float(
        (crate::native::Main24::narrow(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(magnitude_term))
                * crate::native::Main24::narrow(engine_core::x87::x87_m32(base)))
            .wide(),
        ) * crate::native::Main24::narrow(engine_core::x87::x87_m32(duration_factor)))
        .wide(),
    )
    .to_bits();
    let range_factor = if target != 0 {
        engine_core::x87::x87_quiet_bits(component_setting(e, RANGE_TARGET_COST_MULT))
    } else {
        one
    };
    let result = crate::native::to_float(
        (crate::native::Main24::narrow(engine_core::x87::x87_m32(range_factor))
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(cost)))
        .wide(),
    )
    .to_bits();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(result)))
}

// Typed from 00649180
pub fn magic_formulas_adjust_magic_spell_cost(
    e: &mut Engine,
    cost: f32,
    skill: i32,
    _unused_2: u32,
) -> f64 {
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    const SETTING: u32 = 0x011d_16e0;
    const SETTING_2: u32 = 0x011d_1794;
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    let fraction = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(skill)) / crate::native::Main24::narrow(hundred))
            .wide(),
    )
    .to_bits();
    let base = super::telekinesis_effect::setting_address(e, SETTING);
    let remaining = (crate::native::Main24::narrow(1.0f64)
        - crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(fraction),
        ))))
    .wide();
    let mult = super::telekinesis_effect::setting_address(e, SETTING_2);
    let factor = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(mult)),
    ))) * crate::native::Main24::narrow(remaining))
    .wide();
    let factor = crate::native::to_float(
        (crate::native::Main24::narrow(factor)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(base))))
        .wide(),
    )
    .to_bits();
    let result = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(cost.to_bits()),
        ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(factor)))
        .wide(),
    )
    .to_bits();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(result)))
}

// Typed from 006492a0
pub fn magicformulas_get_hundred_double(e: &mut Engine, first: f32, second: f32) -> f64 {
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    let hundred = e.mem.f64(HUNDRED_DOUBLE);
    if !matches!(
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            first.to_bits(),
        )))
        .partial_cmp(&hundred),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) && !matches!(
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
            second.to_bits(),
        )))
        .partial_cmp(&hundred),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) {
        let a = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(first.to_bits()),
            ))) / crate::native::Main24::narrow(hundred))
            .wide(),
        )
        .to_bits();
        let b = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(second.to_bits()),
            ))) / crate::native::Main24::narrow(hundred))
            .wide(),
        )
        .to_bits();
        let value = (crate::native::Main24::narrow(1.0f64)
            - crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(a),
            ))))
        .wide();
        let value = (crate::native::Main24::narrow(value)
            * crate::native::Main24::narrow(engine_core::x87::x87_m32(b)))
        .wide();
        let value = (crate::native::Main24::narrow(value)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(a)))
        .wide();
        let result = crate::native::to_float(
            (crate::native::Main24::narrow(1.0f64) - crate::native::Main24::narrow(value)).wide(),
        )
        .to_bits();
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(result)))
    } else {
        0.0f64
    }
}

// Typed from 00649300
pub fn magicformulas_query_setting(
    e: &mut Engine,
    base: i32,
    range: i32,
    distance: f32,
    count: i32,
) -> f64 {
    const SETTING: u32 = 0x011d_1ce8;
    const SETTING_2: u32 = 0x011d_1bb0;
    const SETTING_3: u32 = 0x011d_1cd0;
    let fall = if range > 0 {
        let ratio = crate::native::to_float(
            (crate::native::Main24::narrow(engine_core::x87::x87_m32(distance.to_bits()))
                / crate::native::Main24::narrow(f64::from(range)))
            .wide(),
        )
        .to_bits();
        let squared = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(ratio),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(ratio)))
            .wide(),
        )
        .to_bits();
        crate::native::to_float(
            (crate::native::Main24::narrow(1.0f64)
                - crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(squared),
                ))))
            .wide(),
        )
        .to_bits()
    } else {
        1.0f32.to_bits()
    };
    let mult = super::telekinesis_effect::setting_address(e, SETTING);
    let term = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(mult)),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(fall)))
    .wide();
    let term = (crate::native::Main24::narrow(term)
        * crate::native::Main24::narrow(f64::from(base)))
    .wide();
    let offset = super::telekinesis_effect::setting_address(e, SETTING_2);
    let value = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(e.mem.u32(offset)),
        ))) + crate::native::Main24::narrow(term))
        .wide(),
    )
    .to_bits();
    let count = crate::native::to_float(f64::from(count)).to_bits();
    let per = super::telekinesis_effect::setting_address(e, SETTING_3);
    let less = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(count),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(per))))
    .wide();
    let result = crate::native::to_float(
        (crate::native::Main24::narrow(engine_core::x87::x87_m32(value))
            - crate::native::Main24::narrow(less))
        .wide(),
    )
    .to_bits();
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(result)))
}

// Typed from 006494b0
pub fn magicformulas_query_duration_term(e: &mut Engine, first: f32, second: f32) -> f64 {
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x004d_d130, crate::dispatch::forward::renderer_forward_powf(e, crate::word_as(engine_core::x87::x87_quiet_bits(first.to_bits())), crate::word_as(engine_core::x87::x87_quiet_bits(second.to_bits()))); registers engine_core::x87::x87_quiet_bits(first.to_bits()), engine_core::x87::x87_quiet_bits(second.to_bits()))
    .f64()
}

// Typed from 00682740
pub fn destruct_2(e: &mut Engine, array: u32) {
    const STEP: u32 = 4;
    const SLOT: u32 = 0;
    const ARGUMENT: u32 = 3;
    if array == 0 {
        return;
    }
    if e.mem.u32(array.wrapping_sub(STEP)) != 0 {
        e.vcall(array, SLOT, &args![ARGUMENT]);
    } else {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(array.wrapping_sub(STEP)))
        );
    }
}

// Typed from 006828a0
pub fn bs_temp_effect_update(e: &mut Engine, this: Ptr, seconds: u32) -> bool {
    const F_AGE: u32 = 0x10;
    const F_LIFETIME: u32 = 8;
    let age = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.byte_add(F_AGE).addr()),
    )));
    let age = crate::native::to_float(
        (crate::native::Main24::narrow(age)
            + crate::native::Main24::narrow(engine_core::x87::x87_m32(seconds)))
        .wide(),
    )
    .to_bits();
    e.mem.set_u32(this.byte_add(F_AGE).addr(), age);
    let age = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.byte_add(F_AGE).addr()),
    )));
    let lifetime = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.byte_add(F_LIFETIME).addr()),
    )));
    lifetime.partial_cmp(&age) != Some(std::cmp::Ordering::Less)
}

// Typed from 00685d40
pub fn bstempeffectgeometrydecal_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_0: u32 = 0;
    for offset in [FIELD_C, FIELD_8, FIELD_4, FIELD_0] {
        e.mem.set_u32(
            this.addr() + offset,
            crate::native::to_float(0.0f64).to_bits(),
        );
    }
    this
}

// Typed from 00685d70
pub fn bstempeffectgeometrydecal_update_color_component(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    color: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 3;
    let element = super::components::component_array_element(e, this, index);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(element));
    let mut rest = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64)
            - crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(value),
            ))))
        .wide(),
    )
    .to_bits();
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(color), 0u32)
    )
    .addr();
    e.mem.set_u32(slot, value);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(element + FIELD_4));
    rest = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(rest),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(value)))
        .wide(),
    )
    .to_bits();
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(color), 1u32)
    )
    .addr();
    e.mem.set_u32(slot, value);
    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(element + FIELD_8));
    rest = crate::native::to_float(
        (crate::native::Main24::narrow(f64::from(f32::from_bits(
            engine_core::x87::x87_quiet_bits(rest),
        ))) - crate::native::Main24::narrow(engine_core::x87::x87_m32(value)))
        .wide(),
    )
    .to_bits();
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(color), crate::word_as(ARGUMENT))
    )
    .addr();
    e.mem.set_u32(slot, value);
    let slot = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0d30,
        crate::dispatch::math::lane(e, crate::word_as(color), crate::word_as(ARGUMENT_2))
    )
    .addr();
    e.mem.set_u32(slot, engine_core::x87::x87_quiet_bits(rest));
}

// Typed from 00685e80
pub fn ni_skin_partition_partition_vector_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const MASK: u32 = 2;
    const STEP: u32 = 4;
    const ARGUMENT: u32 = 0x2c;
    const PARTITION_DESTRUCTOR: u32 = 0x00a8_1bd0;
    let a = this.addr();
    if (flags & MASK) != 0 {
        let count = e.mem.u32(a.wrapping_sub(STEP));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(a),
                crate::word_as(ARGUMENT),
                crate::word_as(count),
                crate::word_as(PARTITION_DESTRUCTOR)
            )
        );
        if (flags & 1) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(a.wrapping_sub(STEP)))
            );
        }
        return a.wrapping_sub(STEP);
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a8_1bd0,
        crate::geometry::nimain_objects::partition_destruct(e, crate::word_as(a))
    );
    if (flags & 1) != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(a))
        );
    }
    a
}

// Typed from 006888a0
pub fn bs_temp_effect_geometry_decal_update(e: &mut Engine, this: Ptr, seconds: f32) -> bool {
    const FIELD_28: u32 = 0x28;
    const SLOT: u32 = 0x98;
    const ARGUMENT: u32 = 3;
    const FIELD_10: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0xbc;
    const FIELD_34: u32 = 0x34;
    const FIELD_1C: u32 = 0x1c;
    const SLOT_2: u32 = 0xe8;
    const DECAL_COUNT: u32 = 0x011c_57f0;
    let base = this.addr();
    if e.mem.u8(base + FIELD_28) != 0 {
        return false;
    }
    let alive = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_28a0,
        crate::magic::effect_processing::bs_temp_effect_update(
            e,
            crate::word_as(this),
            crate::word_as(engine_core::x87::x87_quiet_bits(seconds.to_bits()))
        )
    );
    let geometry = e.vcall(base, SLOT, &args![]).u32();
    let property = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(geometry),
            crate::word_as(ARGUMENT)
        )
    );
    let age = e.mem.u32(base + FIELD_10);
    let lifetime = e.mem.u32(base + FIELD_8);
    e.mem.set_u32(
        property.wrapping_add(STEP),
        crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(age),
            ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(lifetime)))
            .wide(),
        )
        .to_bits(),
    );
    let age = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_10),
    )));
    let lifetime = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(base + FIELD_8),
    )));
    if lifetime.partial_cmp(&age) != Some(std::cmp::Ordering::Less) {
        return alive;
    }
    let mut parent = 0u32;
    if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
    )) != 0
    {
        let decal_parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
        );
        let geometry = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_1C)
        );
        e.vcall(decal_parent, SLOT_2, &args![geometry]);
        let decal_parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
        );
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(decal_parent))
        ) != 0
        {
            let decal_parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
            );
            parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(decal_parent))
            );
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004e_e4f0,
                crate::dispatch::decal_node::remove_object(
                    e,
                    crate::word_as(parent),
                    crate::word_as(this)
                )
            );
        }
    }
    if parent != 0 {
        let decal_parent = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
        );
        if engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_3470,
            crate::dispatch::scene::esize_of_children(e, crate::word_as(decal_parent))
        ) == 0
        {
            let decal_parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
            );
            let grand_parent = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(decal_parent))
            );
            let decal_parent = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + FIELD_34)
            );
            e.vcall(grand_parent, SLOT_2, &args![decal_parent]);
            let count = e.mem.u32(DECAL_COUNT).wrapping_sub(1);
            e.mem.set_u32(DECAL_COUNT, count);
        }
    }
    e.mem.set_u8(base + FIELD_28, 1);
    alive
}

// Typed from 00688f10
pub fn bstempeffectgeometrydecal_get(_e: &mut Engine, base: f32, exponent: i32) -> f32 {
    let mut remaining = if exponent >= 0 {
        u32::from_ne_bytes(exponent.to_ne_bytes())
    } else {
        u32::from_ne_bytes(exponent.wrapping_neg().to_ne_bytes())
    };
    let mut result = crate::native::to_float(1.0f64).to_bits();
    let mut square = base.to_bits();
    loop {
        if (remaining & 1) != 0 {
            result = crate::native::to_float(
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(result),
                ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(square)))
                .wide(),
            )
            .to_bits();
        }
        remaining >>= 1;
        if remaining == 0 {
            break;
        }
        square = crate::native::to_float(
            (crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(square),
            ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(square)))
            .wide(),
        )
        .to_bits();
    }
    let value = if exponent < 0 {
        (crate::native::Main24::narrow(1.0f64)
            / crate::native::Main24::narrow(f64::from(f32::from_bits(
                engine_core::x87::x87_quiet_bits(result),
            ))))
        .wide()
    } else {
        f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(result)))
    };
    f32::from_bits(crate::native::to_float(value).to_bits())
}

// Typed from 0080f580
pub fn open_effect_check_target(e: &mut Engine, _this: Ptr, target: u32) -> u8 {
    const TYPE_MAGIC_TARGET: u32 = 0x011a_0ef8;
    const TYPE_NON_ACTOR_MAGIC_TARGET: u32 = 0x0118_444c;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_OBJECT_DOOR: u32 = 0x0118_6530;
    const TYPE_TES_OBJECT_CONT: u32 = 0x0118_a674;
    let target = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(target),
            0u32,
            crate::word_as(TYPE_MAGIC_TARGET),
            crate::word_as(TYPE_NON_ACTOR_MAGIC_TARGET),
            0u32
        )
    );
    if (target == 0) || (component_target_reference(e, target) == 0) {
        return 0;
    }
    let reference = component_target_reference(e, target);
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let door = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_OBJECT_DOOR),
            0u32
        )
    );
    let reference = component_target_reference(e, target);
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let container = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_OBJECT_CONT),
            0u32
        )
    );
    u8::from((door != 0) || (container != 0))
}

// Typed from 0081c630
pub fn magic_model_hit_effect_constructor(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    effect: u32,
) -> Ptr {
    const MAGIC_MODEL_HIT_EFFECT_VTABLE: u32 = 0x0107_b24c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const B3RD_PERSON: u32 = 0x29;
    const P_FILENAME: u32 = 0x2c;
    const STEP: u32 = 0x18;
    const SLOT: u32 = 0x14;
    const B_OWN_PATH: u32 = 0x28;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b700,
        crate::magic::methods::magic_hit_effect_constructor(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(effect)
        )
    );
    e.mem.set_u32(base, MAGIC_MODEL_HIT_EFFECT_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_30),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base + FIELD_34),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(base + FIELD_38))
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
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base + FIELD_34),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(B3RD_PERSON).addr(), 0);
    e.mem.set_u32(this.byte_add(P_FILENAME).addr(), 0);
    let item = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_ddc0,
        engine_core::typed::leaf::word_at_8(e, effect)
    );
    let av_effect = engine_core::typed_call!(crate::magic::FAMILY, 0x0040a300, crate::magic::effect_updates::magic_item_get_av_effect(e, crate::word_as(item), crate::word_as(0u32)); registers item, 0u32).u32();
    let object = av_effect.wrapping_add(STEP);
    let name = e.vcall(object, SLOT, &args![]).u32();
    e.mem.set_u32(this.byte_add(P_FILENAME).addr(), name);
    e.mem.set_u8(this.byte_add(B_OWN_PATH).addr(), 0);
    this
}

// Typed from 0081c720
pub fn magic_model_hit_effect_magic_model_hit_effect_ov2(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    name: u32,
    lifetime: f32,
) -> Ptr {
    const MAGIC_MODEL_HIT_EFFECT_VTABLE: u32 = 0x0107_b24c;
    const OBJECT: u32 = 0x30;
    const STEP: u32 = 0x34;
    const SUB_BUFFER: u32 = 0x38;
    const B3RD_PERSON: u32 = 0x29;
    const P_FILENAME: u32 = 0x2c;
    const B_OWN_PATH: u32 = 0x28;
    const ZERO: u32 = 0x0101_2060;
    const LONGEST_LIFETIME: u32 = 0x0101_6970;
    const LIFETIME: u32 = 8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_b700,
        crate::magic::methods::magic_hit_effect_constructor(
            e,
            crate::word_as(base),
            crate::word_as(target),
            0u32
        )
    );
    e.mem.set_u32(base, MAGIC_MODEL_HIT_EFFECT_VTABLE);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(OBJECT)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(STEP)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_dee0,
        crate::forms::fields::construct_zero_word(e, crate::word_as(base.wrapping_add(SUB_BUFFER)))
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(OBJECT)),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(STEP)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u8(this.byte_add(B3RD_PERSON).addr(), 0);
    e.mem.set_u32(this.byte_add(P_FILENAME).addr(), name);
    e.mem.set_u8(this.byte_add(B_OWN_PATH).addr(), 0);
    let stored = if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        lifetime.to_bits(),
    ))) < e.mem.f64(ZERO)
    {
        engine_core::x87::x87_quiet_bits(e.mem.u32(LONGEST_LIFETIME))
    } else {
        engine_core::x87::x87_quiet_bits(lifetime.to_bits())
    };
    e.mem.set_u32(base.wrapping_add(LIFETIME), stored);
    this
}

// Typed from 0081d6c0
pub fn magic_model_hit_effect_load_game_ov2(e: &mut Engine, this: Ptr) -> u8 {
    const FRAME_BYTES: u32 = 0x10;
    const STEP: u32 = 8;
    const STEP_2: u32 = 3;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const P_TARGET: u32 = 0x1c;
    const FIELD_1: u32 = 1;
    const B_OWN_PATH: u32 = 0x28;
    const SLOT: u32 = 0xd8;
    const SLOT_2: u32 = 0xdc;
    const SLOT_3: u32 = 0xe0;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let id = frame.addr().wrapping_add(STEP);
        let length = frame.addr().wrapping_add(STEP_2);
        let mut loaded = 1u8;
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(id),
                crate::word_as(ARGUMENT)
            )
        );
        let id_value = e.mem.u32(id);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id_value))
        );
        let target = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_OBJECT_REFR),
                0u32
            )
        );
        e.mem.set_u32(this.byte_add(P_TARGET).addr(), target);
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let good = ((target != 0)
            && (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
            ) != 0))
            && ({
                let target = e.mem.u32(this.byte_add(P_TARGET).addr());
                let cell = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
                );
                engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
            });
        if !good {
            loaded = 0;
        }
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(length),
                1u32
            )
        );
        let size = u32::from(e.mem.u8(length)) + FIELD_1;
        let name = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        let size = u32::from(e.mem.u8(length)) + FIELD_1;
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(name),
                crate::word_as(0u32),
                crate::word_as(size)
            )
        );
        let count = u32::from(e.mem.u8(length));
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(name),
                crate::word_as(count)
            )
        );
        e.mem.set_u8(this.byte_add(B_OWN_PATH).addr(), 1);
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        e.vcall(base, SLOT, &args![0u32, target]);
        if loaded != 0 {
            let target = e.mem.u32(this.byte_add(P_TARGET).addr());
            e.vcall(base, SLOT_2, &args![0u32, target]);
            let target = e.mem.u32(this.byte_add(P_TARGET).addr());
            e.vcall(base, SLOT_3, &args![0u32, target, name]);
        }
        loaded
    })
}

// Typed from 0081de70
pub fn magic_projectile_destructor(e: &mut Engine, this: Ptr) {
    const MAGIC_PROJECTILE_VTABLE: u32 = 0x0107_b394;
    const STEP: u32 = 0x18;
    const MAGIC_PROJECTILE_VTABLE_18: u32 = 0x0107_b388;
    const P_CURRENT_PROCESS: u32 = 0x68;
    const PROCESS_LISTS: u32 = 0x011e_0e80;
    const P_AV_EFFECT: u32 = 0xa0;
    const SLOT: u32 = 0x14;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    const GAME: u32 = 0x011c_3f2c;
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(STEP), MAGIC_PROJECTILE_VTABLE_18);
    if e.mem.u32(this.byte_add(P_CURRENT_PROCESS).addr()) != 0 {
        let process = e.mem.u32(this.byte_add(P_CURRENT_PROCESS).addr());
        let word = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0045_cd60,
            engine_core::typed::leaf::word_at_28(e, process)
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_d470,
            crate::ai::process_lists::remove_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(base),
                crate::word_as(word)
            )
        );
    }
    if e.mem.u32(this.byte_add(P_AV_EFFECT).addr()) != 0 {
        let model = e
            .mem
            .u32(this.byte_add(P_AV_EFFECT).addr())
            .wrapping_add(STEP);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(model))
        ) != 0
        {
            let model = e
                .mem
                .u32(this.byte_add(P_AV_EFFECT).addr())
                .wrapping_add(STEP);
            let path = e.vcall(model, SLOT, &args![]).u32();
            let loader = e.mem.u32(MODEL_LOADER);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5300, crate::cell_refs::reference_updates::model_loader_release_model(e, crate::word_as(loader), crate::word_as(path), crate::word_as(0u32), crate::word_as(1u32)); words loader, path, 0u32, 1u32);
        }
    }
    let game = e.mem.u32(GAME);
    if !(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(game))
    ) != 0)
    {
        engine_core::typed_call!(crate::ai::FAMILY, 0x0092_ed60, crate::ai::mobile_object::clean_up_other_mobile_objects(e, crate::word_as(base), 0u8); words base, 0u32);
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_ec40,
        crate::ai::mobile_object::destructor(e, crate::word_as(base))
    );
}

// Typed from 0081e440
pub fn magic_projectile_clone3_d(e: &mut Engine, setting: u32) -> u32 {
    const STEP: u32 = 0x18;
    const SLOT: u32 = 0x14;
    let path = e.vcall(setting.wrapping_add(STEP), SLOT, &args![]).u32();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_e460,
        crate::magic::effect_processing::magic_projectile_clone3_d_ov2(e, crate::word_as(path)); inline)
}

// Typed from 0081e730
pub fn magicprojectile_invoke_fixed_string_construct(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x1d0;
    const MAGIC_AREA_DISPLAY: u32 = 0x0107_a898;
    const SLOT_2: u32 = 0x9c;
    const SLOT_3: u32 = 0xe8;
    let base = this.addr();
    let display = e.with_stack(FRAME_BYTES, |e, name| {
        if e.vcall(base, SLOT, &args![]).u32() == 0 {
            return 0u32;
        }
        let node = e.vcall(base, SLOT, &args![]).u32();
        let made = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(MAGIC_AREA_DISPLAY)
            )
        )
        .addr();
        let found = e.vcall(node, SLOT_2, &args![made]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        found
    });
    if (display != 0)
        && (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(display))
        ) != 0)
    {
        let parent = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(display))
        );
        e.vcall(parent, SLOT_3, &args![display]);
    }
}

// Typed from 00821bd0
pub fn magic_shader_hit_effect_clear_target(e: &mut Engine, this: Ptr) {
    const P_TARGET: u32 = 0x1c;
    const P_EFFECT_DATA: u32 = 0x30;
    const FIRE_SHADER_852FE: u32 = 0x0008_52fe;
    const FIRE_SHADER_84A51: u32 = 0x0008_4a51;
    const SLOT: u32 = 0x1d0;
    const TEX_EFFECT_DATA: u32 = 0x68;
    const PLAYER: u32 = 0x011d_ea3c;
    const PARTICLE_NODE: u32 = 0x48;
    const PARTICLE_PROPERTY_ARRAY: u32 = 0x38;
    const FIELD_1: u32 = 1;
    let base = this.addr();
    let fire = ((e.mem.u32(this.byte_add(P_TARGET).addr()) != 0)
        && (e.mem.u32(this.byte_add(P_EFFECT_DATA).addr()) != 0))
        && ({
            let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
            ((engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, shader)
            )) == FIRE_SHADER_852FE)
                || ({
                    let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
                    (engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0084_e3a0,
                        engine_core::typed::leaf::word_at_c(e, shader)
                    )) == FIRE_SHADER_84A51
                })
        });
    if fire {
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let node = e.vcall(target, SLOT, &args![]).u32();
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_8570,
            crate::audio::bsaudio::bs_audio_stop_moving_sounds(
                e,
                crate::word_as(audio),
                crate::word_as(node),
                crate::word_as(1.0f32.to_bits()),
                0u32
            )
        );
    }
    if component_held(e, base, TEX_EFFECT_DATA) != 0 {
        let player = e.mem.u32(PLAYER);
        if e.mem.u32(this.byte_add(P_TARGET).addr()) == player {
            for view in [1, 0] {
                let player = e.mem.u32(PLAYER);
                let node = engine_core::typed_call!(crate::ai::FAMILY, 0x0095_0bb0, crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(view)); words player, view);
                if node != 0 {
                    component_stop_texture_shader(e, this, node);
                }
            }
        } else {
            if e.mem.u32(this.byte_add(P_TARGET).addr()) != 0 {
                let target = e.mem.u32(this.byte_add(P_TARGET).addr());
                let node = e.vcall(target, SLOT, &args![]).u32();
                if node != 0 {
                    component_stop_texture_shader(e, this, node);
                }
            }
        }
    }
    let particle_node = base.wrapping_add(PARTICLE_NODE);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_aa80,
        crate::forms::fallout_shared::word_differs(e, crate::word_as(particle_node), 0u32)
    ) {
        let mut index = 0u32;
        while index < component_array_count(e, base, PARTICLE_PROPERTY_ARRAY) {
            let property = component_array_item(e, base, PARTICLE_PROPERTY_ARRAY, index);
            let node = component_held(e, base, PARTICLE_NODE);
            let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0050_7810,
                crate::dispatch::forward::tes_effect_shader_stop_particle_shader(
                    e,
                    crate::word_as(shader),
                    crate::word_as(node),
                    crate::word_as(property)
                )
            );
            index += FIELD_1;
        }
    }
    engine_core::typed_call!(crate::magic::FAMILY, 0x006c_6200, crate::magic::methods::magicshaderhiteffect_update_array_destruct_items(e, crate::word_as(Ptr::<()>::new(base.wrapping_add(PARTICLE_PROPERTY_ARRAY))), crate::word_as(1u8)); words Ptr::<()>::new(base.wrapping_add(PARTICLE_PROPERTY_ARRAY)), 1u8);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_aa80,
        crate::forms::fallout_shared::word_differs(e, crate::word_as(particle_node), 0u32)
    ) {
        let node = component_held(e, base, PARTICLE_NODE);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9d00,
            crate::scene::passes::attach_parent(e, crate::word_as(node), engine_core::Ptr::new(0))
        );
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(particle_node),
            engine_core::Ptr::new(0)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(TEX_EFFECT_DATA)),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this.byte_add(P_TARGET).addr(), 0);
}

// Typed from 00822130
pub fn magic_shader_hit_effect_load_game_ov2(e: &mut Engine, this: Ptr) -> u8 {
    const FRAME_BYTES: u32 = 0x10;
    const STEP: u32 = 8;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const ARGUMENT: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const RTTI: u32 = 0x0118_41cc;
    const P_TARGET: u32 = 0x1c;
    const TYPE_TES_EFFECT_SHADER: u32 = 0x0118_3918;
    const SLOT: u32 = 0xd8;
    const SLOT_2: u32 = 0xdc;
    const SLOT_3: u32 = 0xe0;
    let base = this.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let target_id = frame.addr().wrapping_add(STEP);
        let shader_id = frame.addr();
        let mut loaded = 1u8;
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(target_id),
                crate::word_as(ARGUMENT)
            )
        );
        let id = e.mem.u32(target_id);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let target = engine_core::typed_call!(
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
        e.mem.set_u32(this.byte_add(P_TARGET).addr(), target);
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        let good = ((target != 0)
            && (engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
            ) != 0))
            && ({
                let target = e.mem.u32(this.byte_add(P_TARGET).addr());
                let cell = engine_core::typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(target))
                );
                engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_0ff0,
                    crate::game_update::cells::cell_is_loaded(e, crate::word_as(cell))
                )
            });
        if !good {
            loaded = 0;
        }
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_7aa0,
            crate::forms::actor_forms::tes_save_load_game_load_numeric_id(
                e,
                crate::word_as(save_load),
                crate::word_as(shader_id),
                crate::word_as(ARGUMENT)
            )
        );
        let id = e.mem.u32(shader_id);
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
        if shader == 0 {
            loaded = 0;
        }
        let target = e.mem.u32(this.byte_add(P_TARGET).addr());
        e.vcall(base, SLOT, &args![0u32, target]);
        if loaded != 0 {
            let target = e.mem.u32(this.byte_add(P_TARGET).addr());
            e.vcall(base, SLOT_2, &args![0u32, target]);
            let target = e.mem.u32(this.byte_add(P_TARGET).addr());
            e.vcall(base, SLOT_3, &args![0u32, target, shader]);
        }
        loaded
    })
}

// Typed from 00822250
pub fn magic_shader_hit_effect_save_game_ov3(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_28: u32 = 0x28;
    const FIELD_34: u32 = 0x34;
    const SIZE: u32 = 4;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_4C: u32 = 0x4c;
    const P_WORN_OBJECT: u32 = 0x2c;
    const P_EFFECT_DATA: u32 = 0x30;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_be80,
        crate::magic::lifecycle::magic_hit_effect_save_game_ov2(
            e,
            crate::word_as(base),
            crate::word_as(buffer)
        )
    );
    for (offset, size) in [
        (FIELD_28, 1),
        (FIELD_34, SIZE),
        (FIELD_60, SIZE),
        (FIELD_64, SIZE),
        (FIELD_4C, 1),
    ] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(base.wrapping_add(offset)),
                crate::word_as(size),
                0u32
            )
        );
    }
    let worn = e.mem.u32(this.byte_add(P_WORN_OBJECT).addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(worn), 0u32)
    );
    let shader = e.mem.u32(this.byte_add(P_EFFECT_DATA).addr());
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(shader), 0u32)
    );
}

// Typed from 00825990
pub fn night_eye_effect_apply_visual_effect(e: &mut Engine) {
    const ARGUMENT: u32 = 3;
    const PLAYER: u32 = 0x011d_ea3c;
    const PLAYER_VALUES: u32 = 0xa4;
    const SLOT: u32 = 8;
    const ARGUMENT_2: u32 = 0x32;
    const NIGHT_EYE_AMBIENT: u32 = 0x011d_1668;
    const NIGHT_EYE_LEVEL: u32 = 0x011f_947c;
    const SLOT_2: u32 = 0x2c;
    let modifiers = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    let modifier = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(
            e,
            crate::word_as(modifiers),
            crate::word_as(ARGUMENT)
        )
    );
    let values = e.mem.u32(PLAYER).wrapping_add(PLAYER_VALUES);
    let level = e.vcall(values, SLOT, &args![ARGUMENT_2]).i32();
    if level > 0 {
        let ambient = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(NIGHT_EYE_AMBIENT))
        );
        let ambient = engine_core::x87::x87_quiet_bits(e.mem.u32(ambient));
        e.mem.set_u32(NIGHT_EYE_LEVEL, ambient);
        e.vcall(modifier, SLOT_2, &args![1u32]);
    } else {
        e.mem.set_u32(NIGHT_EYE_LEVEL, 0);
        e.vcall(modifier, SLOT_2, &args![0u32]);
    }
}

// Typed from 008274a0
pub fn reanimate_effect_save_game(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_4C: u32 = 0x4c;
    const SIZE: u32 = 4;
    const FIELD_50: u32 = 0x50;
    const START_POS: u32 = 0x54;
    const SIZE_2: u32 = 0xc;
    const START_ROT: u32 = 0x60;
    const SIZE_3: u32 = 0x10;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_50d0,
        crate::magic::active_effect::active_effect_save_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    for (offset, size) in [
        (FIELD_4C, SIZE),
        (FIELD_50, SIZE),
        (START_POS, SIZE_2),
        (START_ROT, SIZE_3),
    ] {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79b0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy(
                e,
                crate::word_as(save_load),
                crate::word_as(this.addr().wrapping_add(offset)),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 00827510
pub fn reanimate_effect_load_game(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_4C: u32 = 0x4c;
    const SIZE: u32 = 4;
    const FIELD_50: u32 = 0x50;
    const START_POS: u32 = 0x54;
    const SIZE_2: u32 = 0xc;
    const START_ROT: u32 = 0x60;
    const SIZE_3: u32 = 0x10;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_5330,
        crate::magic::active_effect::active_effect_load_game(
            e,
            crate::word_as(this),
            crate::word_as(argument)
        )
    );
    for (offset, size) in [
        (FIELD_4C, SIZE),
        (FIELD_50, SIZE),
        (START_POS, SIZE_2),
        (START_ROT, SIZE_3),
    ] {
        let save_load = e.mem.u32(SAVE_LOAD_GAME);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(save_load),
                crate::word_as(this.addr().wrapping_add(offset)),
                crate::word_as(size)
            )
        );
    }
}

// Typed from 0082b970
pub fn value_and_conditions_effect_modify_actor_value(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    value: f32,
    _unused_2: u32,
) {
    const E_TARGET_BODY_PART: u32 = 0x4c;
    const BODY_PART_MULT: u32 = 0x011d_1860;
    const LIMB_MULT: u32 = 0x011d_17ac;
    const FIRST: u32 = 0x19;
    const COUNT: u32 = 0x20;
    let value_bits = engine_core::x87::x87_quiet_bits(value.to_bits());
    let body_part = e.mem.u32(this.byte_add(E_TARGET_BODY_PART).addr());
    if body_part != u32::MAX {
        let scaled = component_scaled_by_setting(e, value, BODY_PART_MULT);
        let body_part = e.mem.u32(this.byte_add(E_TARGET_BODY_PART).addr());
        engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(value_bits), crate::word_as(body_part)); registers this, actor, value_bits, body_part);
        engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(scaled), crate::word_as(u32::MAX)); registers this, actor, scaled, u32::MAX);
    } else {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(value_bits), crate::word_as(u32::MAX)); registers this, actor, value_bits, u32::MAX);
        let scaled = component_scaled_by_setting(e, value, LIMB_MULT);
        for actor_value in FIRST..COUNT {
            engine_core::typed_call!(crate::magic::FAMILY, 0x0082ca50, crate::magic::effect_updates::value_modifier_effect_modify_actor_value(e, crate::word_as(this), crate::word_as(actor), crate::word_as(scaled), crate::word_as(actor_value)); registers this, actor, scaled, actor_value);
        }
    }
}

// Typed from 00403a70
pub fn get_shift(e: &mut Engine, index: u32, value: u32) -> bool {
    const SHIFT: u32 = 4;
    const STEP: u32 = 0x0118_3324;
    let entry = (index << SHIFT).wrapping_add(STEP);
    if e.mem.u32(entry) == 0 {
        e.mem.set_u32(entry, value);
        true
    } else {
        false
    }
}

// Typed from 00403c80
pub fn get_flag_table(e: &mut Engine, index: u32, mask: u32) -> bool {
    const FLAG_TABLE: u32 = 0x0118_3328;
    const STEP: u32 = 4;
    let row = FLAG_TABLE.wrapping_add(index.wrapping_shl(STEP));
    (e.mem.u32(row) & mask) != 0
}

// Typed from 0082bcb0
pub fn value_modifier_effect_check_target(e: &mut Engine, _this: Ptr, target: u32) -> bool {
    const SLOT: u32 = 0x22c;
    let actor = if target == 0 {
        0u32
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0082_2b40,
            crate::magic::magic_target::target_as_actor(e, crate::word_as(target))
        )
    };
    (actor != 0) && (!e.vcall(actor, SLOT, &args![0u32]).bool())
}

fn component_invalidate_cost(e: &mut Engine, this: Ptr) {
    const INVALID_COST: u32 = 0x0101_2054;
    const F_RAW_COST: u32 = 0x18;
    let invalid = e.mem.f32(INVALID_COST);
    e.mem.set_f32(
        this.byte_add(F_RAW_COST).addr(),
        engine_core::x87::x87_quiet(invalid),
    );
}

// Typed from 00403f00
pub fn effect_item_get_raw_cost(e: &mut Engine, this: Ptr) -> f32 {
    const F_RAW_COST: u32 = 0x18;
    const GLOBAL: u32 = 0x0101_2060;
    const LIMIT: u32 = 2;
    let mut cost = e.mem.f32(this.byte_add(F_RAW_COST).addr());
    let zero = e.mem.f64(GLOBAL);
    if (f64::from(cost)) < zero {
        let range_two = (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        )) == LIMIT;
        let magnitude = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4390,
            crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(this))
        );
        let duration = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_44d0,
            crate::magic::operations::effect_item_get_duration(e, crate::word_as(this))
        );
        let area = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4420,
            crate::magic::operations::effect_item_get_area(e, crate::word_as(this))
        );
        let setting = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(this))
        ))
        .ptr::<()>();
        let base_cost = engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_9b20,
            crate::sky::precipitation::float_at_5c(e, crate::word_as(setting))
        );
        cost = crate::native::to_float(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0064_90b0,
            crate::magic::effect_processing::magic_formulas_get_magic_effect_cost(
                e,
                crate::word_as(base_cost),
                crate::word_as(area),
                crate::word_as(duration),
                crate::word_as(magnitude),
                crate::word_as(range_two)
            )
        ));
        e.mem.set_f32(this.byte_add(F_RAW_COST).addr(), cost);
    }
    engine_core::x87::x87_quiet(cost)
}

// Typed from 00403f80
pub fn effect_item_get_cost(e: &mut Engine, this: Ptr, actor: Ptr) -> f32 {
    const FIELD_A4: u32 = 0xa4;
    const ARGUMENT: u32 = 0xb;
    let mut cost = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3f00,
        crate::magic::effect_processing::effect_item_get_raw_cost(e, crate::word_as(this)); inline);
    if !actor.is_null() {
        let owner = actor.byte_add(FIELD_A4);
        let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef20,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                e,
                crate::word_as(owner),
                crate::word_as(ARGUMENT)
            )
        ))
        .u32();
        let skill = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_4650,
            crate::magic::lifecycle::effect_item_get_associated_skill(e, crate::word_as(this))
        );
        let skill_value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0066_ef20,
            crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                e,
                crate::word_as(owner),
                crate::word_as(skill)
            )
        ))
        .u32();
        cost = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0064_9180,
            crate::magic::effect_processing::magic_formulas_adjust_magic_spell_cost(
                e,
                crate::word_as(cost),
                crate::word_as(skill_value),
                crate::word_as(first)
            )
        ))
        .f32();
    }
    // 00403fdc and 00403ff4 call both helpers.
    let floored = engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4040,
        crate::draw_f::helpers::float_floor(e, cost); inline
    );
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, floored, 1.0f32); inline
    )
}

// Typed from 00404210
pub fn effectitem_update_p_effect_setting(e: &mut Engine, this: Ptr, source: Ptr) {
    const P_EFFECT_SETTING: u32 = 0x14;
    let setting = Ptr::<()>::new(e.mem.u32(source.byte_add(P_EFFECT_SETTING).addr()));
    e.mem
        .set_u32(this.byte_add(P_EFFECT_SETTING).addr(), setting.addr());
    let range = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, source)
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4560,
        crate::magic::effect_processing::effectitem_test(
            e,
            crate::word_as(this),
            crate::word_as(range)
        ); inline);
    let magnitude = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4390,
        crate::magic::operations::effect_item_get_magnitude(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_43d0,
        crate::magic::effect_processing::effectitem_test_p_effect_setting(
            e,
            crate::word_as(this),
            crate::word_as(magnitude)
        ); inline);
    let area = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4420,
        crate::magic::operations::effect_item_get_area(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4470,
        crate::magic::effect_processing::effectitem_test_p_effect_setting_2(
            e,
            crate::word_as(this),
            crate::word_as(area)
        ); inline);
    let duration = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_44d0,
        crate::magic::operations::effect_item_get_duration(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4510,
        crate::magic::effect_processing::effectitem_test_p_effect_setting_3(
            e,
            crate::word_as(this),
            crate::word_as(duration)
        ); inline);
    let actor_value = engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_3ea0,
        crate::magic::operations::effectitem_query_i_actor_value(e, crate::word_as(source))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_7730,
        crate::cell_refs::records::set_extra_say_to_topic_info_p_topic(
            e,
            crate::word_as(this),
            crate::word_as(actor_value)
        )
    );
    let conditions = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_9140,
        crate::magic::enchantment_item::plus_1c(e, crate::word_as(source))
    ))
    .ptr::<()>();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4760,
        crate::magic::effect_processing::effectitem_call_member_offset(
            e,
            crate::word_as(this),
            crate::word_as(conditions)
        ); inline);
    component_invalidate_cost(e, this);
}

// Typed from 004043d0
pub fn effectitem_test_p_effect_setting(e: &mut Engine, this: Ptr, value: i32) -> bool {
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
    ) || (value < 0)
    {
        return false;
    }
    e.mem.set_i32(this.addr(), value);
    component_invalidate_cost(e, this);
    true
}

// Typed from 00404470
pub fn effectitem_test_p_effect_setting_2(e: &mut Engine, this: Ptr, value: i32) -> bool {
    const P_EFFECT_SETTING: u32 = 0x14;
    const ARGUMENT: u32 = 0x200;
    const I_AREA: u32 = 4;
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if (engine_core::typed_call!(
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
    )) == 0))
        || (value < 0)
    {
        return false;
    }
    e.mem.set_i32(this.byte_add(I_AREA).addr(), value);
    component_invalidate_cost(e, this);
    true
}

// Typed from 00404510
pub fn effectitem_test_p_effect_setting_3(e: &mut Engine, this: Ptr, value: i32) -> bool {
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
    ) || (value < 0)
    {
        return false;
    }
    e.mem.set_i32(this.byte_add(I_DURATION).addr(), value);
    component_invalidate_cost(e, this);
    true
}

// Typed from 00404560
pub fn effectitem_test(e: &mut Engine, this: Ptr, range: u32) -> bool {
    const VALUE: u32 = 0x10;
    const VALUE_2: u32 = 0x20;
    const CASE: u32 = 2;
    const VALUE_3: u32 = 0x40;
    const P_EFFECT_SETTING: u32 = 0x14;
    const I_RANGE: u32 = 0xc;
    let mask = match range {
        0 => VALUE,
        1 => VALUE_2,
        CASE => VALUE_3,
        _ => {
            return false;
        }
    };
    let setting = Ptr::<()>::new(e.mem.u32(this.byte_add(P_EFFECT_SETTING).addr()));
    if !engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(
            e,
            crate::word_as(setting),
            crate::word_as(mask)
        )
    ) {
        return false;
    }
    e.mem.set_u32(this.byte_add(I_RANGE).addr(), range);
    component_invalidate_cost(e, this);
    true
}

// Typed from 00404950
pub fn effectitem_destruct(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0101_2120;
    const FIELD_8: u32 = 8;
    const LIMIT: u8 = 0x53;
    e.mem.set_u32(this.addr(), RECORD);
    let key = e.mem.u32(this.addr() + FIELD_8);
    if (key != 0) && (e.mem.u8(key) == LIMIT) {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(key))
        );
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_3be0, update_word_at_9_c(Ptr, u32)),
        entry!(0x0040_4120, effect_item_load(Ptr, Ptr, Ptr) -> bool),
        entry!(0x0040_42a0, effectitem_test_in_order(Ptr, Ptr) -> bool),
        entry!(0x0040_4760, effectitem_call_member_offset(Ptr, Ptr)),
        entry!(0x0040_4de0, setting_collection_map_add(Ptr, Ptr)),
        entry!(0x0040_6f90, query_string_assign(Ptr, Ptr, Ptr) -> u32),
        entry!(0x0040_9060, update_list_add(u32)),
        entry!(0x0040_a1e0, magic_item_get_magic_item_form_id(Ptr) -> u32),
        entry!(0x0040_a250, magic_item_get_magic_item_by_numeric_id(u32) -> u32),
        entry!(0x0068_2920, bs_temp_effect_save_game(Ptr)),
        entry!(0x0068_2990, bs_temp_effect_load_game(Ptr) -> bool),
        entry!(0x0068_3190, bstempeffectdebris_invoke_slot(Ptr, u32)),
        entry!(0x0068_3310, bstempeffectdebris_update_frame_bytes(u32)),
        entry!(0x0068_33b0, bstempeffectdebris_read_global()),
        entry!(
            0x0068_8430,
            bstempeffectgeometrydecal_initialize_count(Ptr, u32)
        ),
        entry!(0x0068_84c0, ni_skin_instance_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0068_8770, bs_temp_effect_geometry_decal_destruct(Ptr)),
        entry!(0x0068_96c0, bs_temp_effect_particle_detach(Ptr)),
        entry!(0x0068_9a10, bs_temp_effect_particle_update(Ptr, f32) -> bool),
        entry!(0x0068_a850, bs_temp_effect_particle_stop_sounds(Ptr)),
        entry!(0x0068_b3e0, bstempeffectsimpledecal_construct()),
        entry!(
            0x0081_b830,
            magichiteffect_update_remove_hit_effect(Ptr, u32)
        ),
        entry!(0x0081_bf20, magic_hit_effect_init_load_game_ov2(Ptr, u32)),
        entry!(0x0081_d640, magic_model_hit_effect_save_game_ov2(Ptr)),
        entry!(0x0081_e460, magic_projectile_clone3_d_ov2(u32) -> u32),
        entry!(0x0081_e8c0, magic_projectile_save_game(Ptr, u32)),
        entry!(
            0x0081_e980,
            magicprojectile_update_mobile_object_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0082_1e40,
            magic_shader_hit_effect_save_game(Ptr, u32, u32)
        ),
        entry!(0x0082_20c0, magic_shader_hit_effect_save_game_ov2(Ptr)),
        entry!(0x0082_2650, magicshaderhiteffect_query_roll(Ptr) -> u32),
        entry!(0x0082_5760, night_eye_effect_copy(Ptr) -> u32),
        entry!(0x0082_60e0, open_effect_copy(Ptr) -> u32),
        entry!(0x0082_6310, paralysis_effect_copy(Ptr) -> u32),
        entry!(0x0082_b7f0, value_and_conditions_effect_copy(Ptr) -> u32),
        entry!(0x0082_bb30, value_modifier_effect_copy(Ptr) -> u32),
        entry!(
            0x0082_be10,
            value_modifier_effect_show_attribute_reduction_message(Ptr)
        ),
        entry!(0x0082_cfb0, vampirism_effect_copy(Ptr) -> u32),
        entry!(0x0040_2d50, destruct(Ptr)),
        entry!(0x0040_37f0, bs_string_set(Ptr, Ptr, u32) -> bool),
        entry!(0x0040_4090, effectitem_query(f32) -> f64),
        entry!(0x0040_a0a0, effect_item_list_query_flags_at_a0_have(Ptr, u32) -> f64),
        entry!(0x0040_bef0, magicitem_query_setting_value(Ptr, u32, u32) -> u32),
        entry!(0x0040_e470, magic_item_update_set_word_at_34(Ptr, u32)),
        entry!(0x0040_e520, spell_item_get_cost(Ptr, u32) -> f32),
        entry!(0x0064_90b0, magic_formulas_get_magic_effect_cost(f32, i32, i32, i32, u8) -> f64),
        entry!(0x0064_9180, magic_formulas_adjust_magic_spell_cost(f32, i32, u32) -> f64),
        entry!(0x0064_92a0, magicformulas_get_hundred_double(f32, f32) -> f64),
        entry!(0x0064_9300, magicformulas_query_setting(i32, i32, f32, i32) -> f64),
        entry!(0x0064_94b0, magicformulas_query_duration_term(f32, f32) -> f64),
        entry!(0x0068_2740, destruct_2(u32)),
        entry!(0x0068_28a0, bs_temp_effect_update(Ptr, u32) -> bool),
        entry!(0x0068_5d40, bstempeffectgeometrydecal_construct(Ptr) -> Ptr),
        entry!(
            0x0068_5d70,
            bstempeffectgeometrydecal_update_color_component(Ptr, u32, u32)
        ),
        entry!(0x0068_5e80, ni_skin_partition_partition_vector_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x0068_88a0, bs_temp_effect_geometry_decal_update(Ptr, f32) -> bool),
        entry!(0x0068_8f10, bstempeffectgeometrydecal_get(f32, i32) -> f32),
        entry!(0x0080_f580, open_effect_check_target(Ptr, u32) -> u8),
        entry!(0x0081_c630, magic_model_hit_effect_constructor(Ptr, u32, u32) -> Ptr),
        entry!(0x0081_c720, magic_model_hit_effect_magic_model_hit_effect_ov2(Ptr, u32, u32, f32) -> Ptr),
        entry!(0x0081_d6c0, magic_model_hit_effect_load_game_ov2(Ptr) -> u8),
        entry!(0x0081_de70, magic_projectile_destructor(Ptr)),
        entry!(0x0081_e440, magic_projectile_clone3_d(u32) -> u32),
        entry!(
            0x0081_e730,
            magicprojectile_invoke_fixed_string_construct(Ptr)
        ),
        entry!(0x0082_1bd0, magic_shader_hit_effect_clear_target(Ptr)),
        entry!(0x0082_2130, magic_shader_hit_effect_load_game_ov2(Ptr) -> u8),
        entry!(0x0082_2250, magic_shader_hit_effect_save_game_ov3(Ptr, u32)),
        entry!(0x0082_5990, night_eye_effect_apply_visual_effect()),
        entry!(0x0082_74a0, reanimate_effect_save_game(Ptr, u32)),
        entry!(0x0082_7510, reanimate_effect_load_game(Ptr, u32)),
        entry!(
            0x0082_b970,
            value_and_conditions_effect_modify_actor_value(Ptr, u32, f32, u32)
        ),
        entry!(0x0040_3a70, get_shift(u32, u32) -> bool),
        entry!(0x0040_3c80, get_flag_table(u32, u32) -> bool),
        entry!(0x0082_bcb0, value_modifier_effect_check_target(Ptr, u32) -> bool),
        entry!(0x0040_3f00, effect_item_get_raw_cost(Ptr) -> f32),
        entry!(0x0040_3f80, effect_item_get_cost(Ptr, Ptr) -> f32),
        entry!(0x0040_4210, effectitem_update_p_effect_setting(Ptr, Ptr)),
        entry!(0x0040_43d0, effectitem_test_p_effect_setting(Ptr, i32) -> bool),
        entry!(0x0040_4470, effectitem_test_p_effect_setting_2(Ptr, i32) -> bool),
        entry!(0x0040_4510, effectitem_test_p_effect_setting_3(Ptr, i32) -> bool),
        entry!(0x0040_4560, effectitem_test(Ptr, u32) -> bool),
        entry!(0x0040_4950, effectitem_destruct(Ptr)),
    ]
}
