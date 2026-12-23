use super::components::{component_cast_entry, component_checked_cast};
use crate::crt::low_word;
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_cast_to_impact_data(e: &mut Engine, form: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_IMPACT_DATA: u32 = 0x0118_62fc;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_IMPACT_DATA),
            0u32
        )
    )
}

fn component_form_as_from(e: &mut Engine, form: u32, target: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    )
}

fn component_topic_from_form_id(e: &mut Engine, form_id: u32) -> Ptr {
    const TYPE_FORM: u32 = 0x0118_3028;
    const TYPE_TOPIC: u32 = 0x0118_4720;
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_FORM),
            crate::word_as(TYPE_TOPIC),
            0u32
        )
    ))
    .ptr::<()>()
}

// Typed from 005806e0
pub fn bgs_save_game_buffer_invoke_change_flags_2(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const CHANGE_BIT: u32 = 0x8000_0000;
    const FIELD_80: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let has = e.with_stack(FRAME_BYTES, |e, flags| {
        let word = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8110, crate::extra_data::classes::save_kind_to(e, crate::word_as(buffer), crate::word_as(flags)); words buffer, flags; unused CHANGE_BIT);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(word), crate::word_as(CHANGE_BIT)))
    });
    if has {
        let form = e.mem.u32(this.addr() + FIELD_80);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5df0,
            crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(form), 0u32)
        );
    }
}

// Typed from 00580730
pub fn bgs_load_game_buffer_update_change_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const CHANGE_BIT: u32 = 0x8000_0000;
    const TESFORM_TYPE: u32 = 0x0118_3028;
    const TESWATERFORM_TYPE: u32 = 0x0118_4118;
    const FIELD_80: u32 = 0x80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let has = e.with_stack(FRAME_BYTES, |e, flags| {
        let word = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8110, crate::extra_data::classes::save_kind_to(e, crate::word_as(buffer), crate::word_as(flags)); words buffer, flags; unused CHANGE_BIT);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(word), crate::word_as(CHANGE_BIT)))
    });
    if has {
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
        let water = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TESFORM_TYPE),
                crate::word_as(TESWATERFORM_TYPE),
                0u32
            )
        );
        e.mem.set_u32(this.addr() + FIELD_80, water);
    }
}

// Typed from 005807a0
pub fn clear(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const CHANGE_BIT: u32 = 0x8000_0000;
    const FIELD_80: u32 = 0x80;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let has = e.with_stack(FRAME_BYTES, |e, flags| {
        let word = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_ce30, crate::extra_data::classes::buffer_flags_to(e, crate::word_as(buffer), crate::word_as(flags)); words buffer, flags; unused CHANGE_BIT);
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(word), crate::word_as(CHANGE_BIT)))
    });
    if has {
        e.mem.set_u32(this.addr() + FIELD_80, 0);
    }
}

// Typed from 00582000
pub fn tes_image_space_modifiable_count_form_initialize_data_component(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 6;
    const STRIDE: u32 = 4;
    const FIELD_4: u32 = 4;
    for index in 0..COUNT {
        e.mem.set_u32((this.addr() + index * STRIDE) + FIELD_4, 0);
    }
}

// Typed from 00589450
pub fn initialize_2(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_18: u32 = 0x18;
    const FIELD_2C: u32 = 0x2c;
    const FIRST_FLOAT: u32 = 0x0102_6994;
    const FIELD_C: u32 = 0xc;
    const SECOND_FLOAT: u32 = 0x0103_20e4;
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 3;
    const ORIGIN: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const FIELD_24: u32 = 0x24;
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_18)
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + FIELD_2C))
    );
    let first = engine_core::x87::x87_quiet_bits(e.mem.u32(FIRST_FLOAT));
    e.mem.set_u32(base + FIELD_C, first);
    let second = engine_core::x87::x87_quiet_bits(e.mem.u32(SECOND_FLOAT));
    e.mem.set_u32(base + FIELD_10, second);
    for i in 0..COUNT {
        let word = e.mem.u32(ORIGIN + VALUE * i);
        e.mem.set_u32((base + FIELD_18) + VALUE * i, word);
    }
    e.mem.set_u32(base + FIELD_24, 0);
    this
}

// Typed from 00589980
pub fn initialize_offset_2(e: &mut Engine, this: Ptr) {
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_50: u32 = 0x50;
    const FIELD_30: u32 = 0x30;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    let base = this.addr();
    for offset in [FIELD_34, FIELD_38, FIELD_3C, FIELD_40, FIELD_44, FIELD_50] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + FIELD_30, 1);
    e.mem.set_u32(base + FIELD_48, 0);
    e.mem.set_u32(base + FIELD_4C, 1);
}

// Typed from 0058bb50
pub fn ni_form_array_query_offset(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    const FIELD_1: u32 = 1;
    let mut found = 0u32;
    if first != 0 {
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        let mut index = 0u32;
        while index < count {
            let form = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x004d_6170,
                crate::ai::actor_update::form_array_at(
                    e,
                    crate::word_as(this),
                    crate::word_as(index)
                )
            );
            if form != 0 {
                found = engine_core::typed_call!(
                    super::FAMILY,
                    0x0058_b510,
                    super::shared_queries::camera_path(e, Ptr::new(form), first, second)
                );
            }
            if found != 0 {
                break;
            }
            index += FIELD_1;
        }
    }
    if (found != 0)
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0058_b470,
            crate::forms::fields::test_bit_7_at_28(e, crate::word_as(found))
        )
    {
        let owner = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(found))
        );
        if !(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, owner)
        )) {
            found = 0;
        }
    }
    found
}

// Typed from 0058dd10
pub fn bgs_impact_data_update_copy_all_components(e: &mut Engine, this: Ptr, source: u32) {
    const FIELD_30: u32 = 0x30;
    const STEP: u32 = 0x30;
    const ARGUMENT: u32 = 0x18;
    const DECAL_DATA: u32 = 0x54;
    const FIELD_48: u32 = 0x48;
    const FIELD_4C: u32 = 0x4c;
    const FIELD_50: u32 = 0x50;
    let other = component_cast_to_impact_data(e, source);
    if other == 0 {
        return;
    }
    let at = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(at + FIELD_30),
            crate::word_as(other.wrapping_add(STEP)),
            crate::word_as(ARGUMENT)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0059_32b0,
        crate::forms::methods::invoke_argument(
            e,
            crate::word_as(at + DECAL_DATA),
            crate::word_as(other.wrapping_add(DECAL_DATA))
        )
    );
    for offset in [FIELD_48, FIELD_4C, FIELD_50] {
        let word = e.mem.u32(other.wrapping_add(offset));
        e.mem.set_u32(at + offset, word);
    }
}

// Typed from 0058e3a0
pub fn invoke_swap_word(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10] {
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

// Typed from 0058ed50
pub fn bgsimpactdataset_start_form(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 0x30;
    const COUNT: u32 = 0xc;
    const SLOTS: u32 = 0x1c;
    const STRIDE: u32 = 4;
    const CHUNK_DATA: u32 = 0x4154_4144;
    const ARGUMENT: u32 = 0xc;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    e.with_stack(FRAME_BYTES, |e, ids| {
        for material in 0..COUNT {
            let data = e.mem.u32((this.addr() + SLOTS) + material * STRIDE);
            let id = if data == 0 {
                0u32
            } else {
                engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, data)
                )
            };
            e.mem.set_u32(ids.addr() + material * STRIDE, id);
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5710,
            crate::forms::tesform::add_chunk_array_words(
                e,
                crate::word_as(CHUNK_DATA),
                crate::word_as(ids),
                crate::word_as(ARGUMENT)
            )
        );
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0058eeb0
pub fn bgsimpactdataset_update_set_impact(e: &mut Engine, set: u32) {
    const OVERRIDE_SET: u32 = 0x011c_a834;
    const COUNT: u32 = 0xa;
    e.mem.set_u32(OVERRIDE_SET, set);
    for material in 0..COUNT {
        let data = if set != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_f7f0,
                crate::forms::components::bgsimpactdataset_get_stride(
                    e,
                    crate::word_as(set),
                    crate::word_as(material)
                )
            )
        } else {
            0u32
        };
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0083_74e0,
            crate::main_unit::resource_management::store_table_entry(
                e,
                crate::word_as(material),
                crate::word_as(data)
            )
        );
    }
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0083_7500,
        crate::main_unit::lifecycle::impact_mixer_initialize_globals(e)
    );
}

// Typed from 0058f6f0
pub fn bgsimpactdataset_query_map_lookup(
    e: &mut Engine,
    this: Ptr,
    material: u32,
    data: u32,
) -> u32 {
    const STRIDE: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    let map = e
        .mem
        .u32(this.addr().wrapping_add(material.wrapping_mul(STRIDE)));
    if map == 0 {
        return data;
    }
    e.with_stack(FRAME_BYTES, |e, found| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(data),
                crate::word_as(found)
            )
        );
        e.mem.u32(found.addr())
    })
}

// Typed from 0058ffd0
pub fn update_form_list(e: &mut Engine, this: Ptr) {
    const FIELD_20: u32 = 0x20;
    let count = this.addr() + FIELD_20;
    while e.mem.u32(count) != 0 {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        let left = e.mem.u32(count).wrapping_sub(1);
        e.mem.set_u32(count, left);
    }
}

// Typed from 00590010
pub fn update_form_list_2(e: &mut Engine, this: Ptr, form: u32) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 0x48;
    const CHANGED_FLAG: u32 = 0x8000_0000;
    if form == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(this))
        );
        if !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        ) {
            let list = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(this))
            );
            crate::forms::unplaced_a_005::prepend(e, list, slot);
            let count = e.mem.u32(this.addr() + FIELD_20);
            e.mem.set_u32(this.addr() + FIELD_20, count.wrapping_add(1));
            e.vcall(this.addr(), SLOT, &args![CHANGED_FLAG]);
        }
    });
}

// Typed from 005901c0
pub fn invoke_base(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const CHANGED_FLAG: u32 = 0x8000_0000;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    e.with_stack(FRAME_BYTES, |e, word| {
        let checker = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word)
            )
        );
        if engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(checker),
                crate::word_as(CHANGED_FLAG)
            )
        ) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0058_ffd0,
                crate::forms::actor_forms::update_form_list(e, crate::word_as(this)); inline);
        }
    });
}

// Typed from 00592810
pub fn bgs_texture_set_save(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 6;
    const TEXTURE_CHUNKS: u32 = 0x0118_c574;
    const STRIDE: u32 = 4;
    const TEXTURES: u32 = 0x38;
    const STRIDE_2: u32 = 0xc;
    const DECAL: u32 = 0x80;
    const CHUNK_DODT: u32 = 0x5444_4f44;
    const FLAGS: u32 = 0x84;
    const CHUNK_DNAM: u32 = 0x4d41_4e44;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let base = this.addr();
    for index in 0..COUNT {
        let chunk = e.mem.u32(TEXTURE_CHUNKS + index * STRIDE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as((base + TEXTURES) + index * STRIDE_2),
                crate::word_as(chunk)
            )
        );
    }
    let decal = e.mem.u32(base + DECAL);
    if decal != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_3320,
            crate::forms::decal_data::save(e, crate::word_as(decal), crate::word_as(CHUNK_DODT))
        );
    }
    let flags = e.mem.u16(base + FLAGS);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5950,
        crate::forms::tesform::add_chunk_half(e, crate::word_as(CHUNK_DNAM), u32::from(flags))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00592f30
pub fn bgs_texture_set_get_texture(e: &mut Engine, this: Ptr, index: u32, out: Ptr) {
    const FRAME_BYTES: u32 = 0x108;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0x8c;
    const ARGUMENT: u32 = 0x104;
    const TEXTURES_DIRECTORY: u32 = 0x0103_3e9c;
    e.with_stack(FRAME_BYTES, |e, locals| {
        let pointer = locals.addr();
        let path = locals.addr() + FIELD_4;
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(pointer),
                engine_core::Ptr::new(0)
            )
        );
        let text = e.vcall(this.addr(), SLOT, &args![index]).u32();
        if (text != 0) && (e.mem.u8(text) != 0) {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(ARGUMENT),
                    crate::word_as(TEXTURES_DIRECTORY)
                )
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(ARGUMENT),
                    crate::word_as(text)
                )
            );
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5840, crate::shader::manager::get_texture(e, crate::word_as(path), crate::word_as(1u32), crate::word_as(pointer), crate::word_as(1u32), crate::word_as(0u32)); words path, 1u32, pointer, 1u32, 0u32);
        }
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(out), crate::word_as(pointer))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(pointer))
        );
    });
}

// Typed from 005930e0
pub fn bgs_texture_set_queue_texture_set(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    _unused_3: u32,
) {
    const COUNT: u32 = 6;
    const FIELD_88: u32 = 0x88;
    const STRIDE: u32 = 4;
    const MODEL_LOADER: u32 = 0x011c_3b3c;
    for index in 0..COUNT {
        let entry = e.mem.u32((this.addr() + FIELD_88) + index * STRIDE);
        if entry != 0 {
            let loader = e.mem.u32(MODEL_LOADER);
            let entry = e.mem.u32((this.addr() + FIELD_88) + index * STRIDE);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_3af0,
                crate::cell_refs::model_requests::model_loader_queue_texture_ov2(
                    e,
                    crate::word_as(loader),
                    crate::word_as(entry),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        }
    }
}

// Typed from 0059ae10
pub fn tescaravan_query_card_value(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let card = e.mem.u32(first.addr());
    let pair = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(card))
    )
    .addr();
    let left = i32::from_ne_bytes(e.mem.u32(pair).to_ne_bytes());
    let card = e.mem.u32(second.addr());
    let pair = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(card))
    )
    .addr();
    let right = i32::from_ne_bytes(e.mem.u32(pair).to_ne_bytes());
    if left > right {
        1
    } else {
        if left < right {
            -1
        } else {
            0
        }
    }
}

// Typed from 005a6b10
pub fn tesloadscreen_call_member_swap_word_in_place(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    for offset in [FIELD_0, FIELD_4, FIELD_8] {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.byte_add(offset)),
                0u32
            )
        );
    }
}

// Typed from 005e2d20
pub fn tes_sound_copy_from_form(e: &mut Engine, this: Ptr, form: u32) {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_SOUND: u32 = 0x0118_32fc;
    const STEP: u32 = 0x68;
    const FRAME_BYTES: u32 = 0x24;
    const COUNT: u32 = 9;
    const VALUE: u32 = 4;
    const VALUE_2: u32 = 0x44;
    let base = this.addr();
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_SOUND),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    let flags = e.mem.u8(source.wrapping_add(STEP));
    e.mem.set_u8(base.wrapping_add(STEP), flags);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(form))
    );
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let data = e
            .call(0x004e_75d0, &engine_core::args![source, buffer])
            .u32();
        for i in 0..COUNT {
            let word = e.mem.u32(data.wrapping_add(VALUE * i));
            e.mem.set_u32(base.wrapping_add(VALUE_2 + VALUE * i), word);
        }
    });
}

// Typed from 005e3600
pub fn tes_sound_generate_default_objects(e: &mut Engine) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x2f;
    const SOURCE_FILE_NAME: u32 = 0x0104_517c;
    const ARGUMENT_2: u32 = 0x559;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(SOURCE_FILE_NAME), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, SOURCE_FILE_NAME, ARGUMENT_2);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 005e9620
pub fn bgsperk_update_frame_bytes(e: &mut Engine, this: Ptr, entry_type: u8) {
    const FRAME_BYTES: u32 = 4;
    const FIELD_5: u32 = 5;
    const FIELD_2: u32 = 2;
    const FIELD_4: u32 = 4;
    const FIELD_1: u32 = 1;
    const CHUNK_PRKE: u32 = 0x454b_5250;
    const ARGUMENT: u32 = 3;
    e.with_stack(FRAME_BYTES, |e, header| {
        let priority = e.mem.u8(this.addr() + FIELD_5);
        e.mem.set_u8(header.addr() + FIELD_2, priority);
        let rank = e.mem.u8(this.addr() + FIELD_4);
        e.mem.set_u8(header.addr() + FIELD_1, rank);
        e.mem.set_u8(header.addr(), entry_type);
        super::record_values::component_save_swapped_block(e, CHUNK_PRKE, header.addr(), ARGUMENT);
    });
}

// Typed from 005ea330
pub fn bgs_entry_point_perk_entry_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const FIELD_A: u32 = 0xa;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 8;
    const FIELD_1: u32 = 1;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x18;
    let mut index = 0u32;
    while index < (u32::from(e.mem.u8(this.addr() + FIELD_A))) {
        let condition = (e.mem.u32(this.addr() + FIELD_10)).wrapping_add(index * STRIDE);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a20,
            crate::scripts::condition::condition_init_item(
                e,
                crate::word_as(condition),
                crate::word_as(owner)
            )
        );
        index += FIELD_1;
    }
    let data = e.mem.u32(this.addr() + FIELD_C);
    if data != 0 {
        e.vcall(data, SLOT, &args![owner]);
    }
}

// Typed from 005ea560
pub fn bgs_entry_point_perk_entry_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TYPE_ENTRY_POINT_PERK_ENTRY: u32 = 0x0119_7590;
    const FIELD_8: u32 = 8;
    const FIELD_9: u32 = 9;
    const FIELD_A: u32 = 0xa;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 8;
    const FIELD_1: u32 = 1;
    let source = component_cast_entry(e, other, TYPE_ENTRY_POINT_PERK_ENTRY);
    if (source == 0)
        || engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005e_95e0,
            crate::forms::methods::bgs_perk_entry_compare(
                e,
                crate::word_as(this),
                crate::word_as(other)
            )
        )
    {
        return true;
    }
    let base = this.addr();
    for field in [FIELD_8, FIELD_9, FIELD_A] {
        if e.mem.u8(base + field) != e.mem.u8(source + field) {
            return true;
        }
    }
    let mine = e.mem.u32(base + FIELD_C);
    let theirs = e.mem.u32(source + FIELD_C);
    if ((mine != 0) && (theirs == 0)) || ((mine == 0) && (theirs != 0)) {
        return true;
    }
    if ((mine != 0) && (theirs != 0)) && e.vcall(mine, SLOT, &args![theirs]).bool() {
        return true;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(base + FIELD_A)) {
        let my_condition = e.mem.u32(base + FIELD_10).wrapping_add(index * STRIDE);
        let their_condition = e.mem.u32(source + FIELD_10).wrapping_add(index * STRIDE);
        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0b70,
            crate::scripts::condition::condition_lists_differ(
                e,
                crate::word_as(my_condition),
                crate::word_as(their_condition)
            )
        ) {
            return true;
        }
        index += FIELD_1;
    }
    false
}

// Typed from 005ea6b0
pub fn bgs_entry_point_perk_entry_save(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u8 = 2;
    const CHUNK_DATA: u32 = 0x4154_4144;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 3;
    const FIELD_A: u32 = 0xa;
    const FIELD_10: u32 = 0x10;
    const STRIDE: u32 = 8;
    const CHUNK_PRKC: u32 = 0x434b_5250;
    const FIELD_C: u32 = 0xc;
    const SLOT: u32 = 0x10;
    engine_core::typed_call!(crate::forms::FAMILY, 0x005e_9620, crate::forms::actor_forms::bgsperk_update_frame_bytes(e, crate::word_as(this), crate::word_as(ARGUMENT_2)); inline);
    let base = this.addr();
    super::record_values::component_save_swapped_block(e, CHUNK_DATA, base + FIELD_8, ARGUMENT);
    let mut index = 0u8;
    while index < e.mem.u8(base + FIELD_A) {
        let condition = e
            .mem
            .u32(base + FIELD_10)
            .wrapping_add(u32::from(index) * STRIDE);
        if engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0f70,
            crate::scripts::condition::condition_get_condition_item(
                e,
                crate::word_as(condition),
                crate::word_as(0u32)
            )
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_58f0,
                crate::forms::tesform::add_chunk_byte(
                    e,
                    crate::word_as(CHUNK_PRKC),
                    u32::from(index)
                )
            );
            let condition = e
                .mem
                .u32(base + FIELD_10)
                .wrapping_add(u32::from(index) * STRIDE);
            engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0068_0910,
                crate::scripts::condition::condition_save(e, crate::word_as(condition))
            );
        }
        index = index.wrapping_add(1);
    }
    let data = e.mem.u32(base + FIELD_C);
    if data != 0 {
        e.vcall(data, SLOT, &args![]);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x005e_9690,
        crate::dispatch::forward::bgsperk_forward_add_chunk_empty(e, crate::word_as(this))
    );
}

// Typed from 005eb410
pub fn bgsperk_test_offset(e: &mut Engine, this: Ptr, entry: Ptr) -> bool {
    const FIELD_48: u32 = 0x48;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x005e_b460;
    if entry.is_null() {
        return false;
    }
    let list = this.addr() + FIELD_48;
    let present = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), entry.addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::list_contains(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        )
    });
    if present {
        return false;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x007a_7eb0,
        crate::magic::active_effect::bs_simple_list_active_effect_insert(
            e,
            crate::word_as(list),
            crate::word_as(entry),
            crate::word_as(ARGUMENT)
        )
    );
    true
}

// Typed from 005ed5f0
pub fn update_offset(e: &mut Engine, this: Ptr, other: u32) {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_12: u32 = 0x12;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_1c10,
        crate::forms::lifecycle::query(
            e,
            crate::word_as(base + FIELD_4),
            crate::word_as(other + FIELD_4)
        )
    );
    let byte = e.mem.u8(other);
    e.mem.set_u8(base, byte);
    for offset in [FIELD_C, FIELD_E, FIELD_10] {
        let half = e.mem.u16(other + offset);
        e.mem.set_u16(base + offset, half);
    }
    for offset in [FIELD_14, FIELD_1C] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other + offset));
        e.mem.set_u32(base + offset, value);
    }
    let byte = e.mem.u8(other + FIELD_12);
    e.mem.set_u8(base + FIELD_12, byte);
    for offset in [FIELD_18, FIELD_20] {
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(other + offset));
        e.mem.set_u32(base + offset, value);
    }
}

// Typed from 005ed8c0
pub fn initialize_count(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 7;
    const VALUE: u32 = 4;
    for i in 0..COUNT {
        e.mem.set_f32(this.addr() + VALUE * i, 0.0f32);
    }
    this
}

// Typed from 005f64f0
pub fn test_form_kind(e: &mut Engine, form: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    const STRIDE: u32 = 8;
    const ACTIVE_LISTS: u32 = 0x011c_b3e0;
    const OTHER_LISTS: u32 = 0x011c_b450;
    if form == 0 {
        return true;
    }
    let kind = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_1b60,
        crate::pathing::navmesh::info_mesh(e, crate::word_as(form))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_6570, crate::forms::components::clear_6(e, crate::word_as(Ptr::<()>::new(form)), crate::word_as(1u8)); words Ptr::<()>::new(form), 1u8);
    e.with_stack(FRAME_BYTES, |e, argument| {
        e.mem.set_u32(argument.addr(), form);
        let active = kind.wrapping_mul(STRIDE).wrapping_add(ACTIVE_LISTS);
        if !e
            .inline_helper()
            .call(
                0x005f_65d0,
                &engine_core::args![Ptr::<()>::new(active), argument],
            )
            .bool()
        {
            crate::forms::unplaced_a_005::prepend(e, active, argument);
        }
        let other = kind.wrapping_mul(STRIDE).wrapping_add(OTHER_LISTS);
        if e.inline_helper()
            .call(
                0x005f_65d0,
                &engine_core::args![Ptr::<()>::new(other), argument],
            )
            .bool()
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(other),
                    crate::word_as(argument)
                )
            );
        }
    });
    true
}

// Typed from 005f67c0
pub fn invoke_memset(e: &mut Engine, this: Ptr) {
    const FIELD_44: u32 = 0x44;
    const ARGUMENT: u32 = 0x1c;
    const COUNT: u32 = 4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr() + FIELD_44),
            crate::word_as(0u32),
            crate::word_as(ARGUMENT)
        )
    );
    for index in 0..COUNT {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_6e80,
            crate::forms::components::tes_class_set_tag_skill(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(u32::MAX)
            )
        );
    }
}

// Typed from 005f6810
pub fn tes_class_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIELD_44: u32 = 0x44;
    const CHUNK_DATA: u32 = 0x4154_4144;
    const ARGUMENT: u32 = 0x1c;
    const FRAME_BYTES: u32 = 8;
    const FIELD_38: u32 = 0x38;
    const CHUNK_ATTR: u32 = 0x5254_5441;
    const ARGUMENT_2: u32 = 7;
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
        0x0048_2cb0,
        crate::forms::operations::tes_description_save(e, crate::word_as(at + FIELD_24))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(at + FIELD_2C),
            crate::word_as(CHUNK_ICON)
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
            0x005f_68d0,
            crate::forms::actor_forms::tesclass_invoke_swap_word(
                e,
                crate::word_as(Ptr::<()>::new(at + FIELD_44))
            ); inline);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(CHUNK_DATA),
            crate::word_as(at + FIELD_44),
            crate::word_as(ARGUMENT)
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
            0x005f_68d0,
            crate::forms::actor_forms::tesclass_invoke_swap_word(
                e,
                crate::word_as(Ptr::<()>::new(at + FIELD_44))
            ); inline);
    }
    e.with_stack(FRAME_BYTES, |e, attributes| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0100,
            crate::forms::attributes::save_data(
                e,
                crate::word_as(at + FIELD_38),
                crate::word_as(attributes)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_56f0,
            crate::forms::tesform::add_chunk_array(
                e,
                crate::word_as(CHUNK_ATTR),
                crate::word_as(attributes),
                crate::word_as(ARGUMENT_2)
            )
        );
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005f68d0
pub fn tesclass_invoke_swap_word(e: &mut Engine, this: Ptr) {
    const FIELD_14: u32 = 0x14;
    const COUNT: u32 = 4;
    const STRIDE: u32 = 4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(this.addr() + FIELD_14),
            0u32
        )
    );
    for index in 0..COUNT {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + index * STRIDE),
                0u32
            )
        );
    }
}

// Typed from 005f6c90
pub fn tesclass_invoke_swap_word_2(e: &mut Engine, this: Ptr) {
    const FIELD_10: u32 = 0x10;
    const COUNT: u32 = 3;
    const STRIDE: u32 = 4;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(
            e,
            crate::word_as(this.addr() + FIELD_10),
            0u32
        )
    );
    for index in 0..COUNT {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as(this.addr() + index * STRIDE),
                0u32
            )
        );
    }
}

// Typed from 005f7150
pub fn invoke_base_2(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 2;
    const COUNT: u32 = 4;
    const FIELD_44: u32 = 0x44;
    const VALUE: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let passed = e.with_stack(FRAME_BYTES, |e, local| {
        let filled = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(filled),
                crate::word_as(ARGUMENT)
            )
        )
    });
    if passed {
        for index in 0..COUNT {
            let destination = (this.addr() + FIELD_44) + VALUE * index;
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(destination),
                    crate::word_as(ARGUMENT_2),
                    0u32
                )
            );
        }
    }
}

// Typed from 005f71c0
pub fn invoke_buffer_local(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 2;
    const COUNT: u32 = 4;
    const FIELD_44: u32 = 0x44;
    const VALUE: u32 = 4;
    const ARGUMENT_2: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    let passed = e.with_stack(FRAME_BYTES, |e, local| {
        let filled = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(
                e,
                crate::word_as(filled),
                crate::word_as(ARGUMENT)
            )
        )
    });
    if passed {
        for index in 0..COUNT {
            let destination = (this.addr() + FIELD_44) + VALUE * index;
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(destination),
                    crate::word_as(ARGUMENT_2)
                )
            );
        }
    }
}

// Typed from 005f7a40
pub fn tescreature_construct(e: &mut Engine, this: Ptr) {
    const FIELD_12C: u32 = 0x12c;
    const FIELD_12D: u32 = 0x12d;
    const VALUE: u8 = 0x32;
    const FIELD_12E: u32 = 0x12e;
    const FIELD_12F: u32 = 0x12f;
    const C_HAND_REACH: u32 = 0x130;
    const VALUE_2: u8 = 0x20;
    const P_IMPACT_DATA_SET: u32 = 0x14c;
    const P_WEAPON_LIST: u32 = 0x158;
    const F_TURN_SPEED: u32 = 0x134;
    const FOOT_WEIGHT_DEFAULT: u32 = 0x0101_7718;
    const FIELD_138: u32 = 0x138;
    const F_BASE_SCALE: u32 = 0x13c;
    const P_SOUND_CREATURE: u32 = 0x128;
    const P_COMBAT_STYLE: u32 = 0x140;
    const P_BODY_PART_DATA: u32 = 0x144;
    const B_EMBEDDED_WEAPON_CHECKED: u32 = 0x150;
    const E_SOUND_LEVEL: u32 = 0x154;
    const E_BLOOD_IMPACT_MATERIAL: u32 = 0x148;
    const VALUE_3: u32 = 6;
    const C_CAN_USE_HAND_TO_HAND: u32 = 0x15c;
    const FIELD_30: u32 = 0x30;
    const ARGUMENT: u32 = 0x40;
    const FIELD_B0: u32 = 0xb0;
    const ARGUMENT_2: u32 = 0x32;
    let base = this.addr();
    e.mem.set_u8(base + FIELD_12C, 0);
    e.mem.set_u8(base + FIELD_12D, VALUE);
    e.mem.set_u8(base + FIELD_12E, VALUE);
    e.mem.set_u8(base + FIELD_12F, VALUE);
    e.mem.set_u8(this.byte_add(C_HAND_REACH).addr(), VALUE_2);
    e.mem.set_u32(this.byte_add(P_IMPACT_DATA_SET).addr(), 0);
    e.mem.set_u32(this.byte_add(P_WEAPON_LIST).addr(), 0);
    e.mem.set_f32(this.byte_add(F_TURN_SPEED).addr(), 0.0f32);
    let foot_weight = engine_core::x87::x87_quiet_bits(e.mem.u32(FOOT_WEIGHT_DEFAULT));
    e.mem.set_u32(base + FIELD_138, foot_weight);
    e.mem.set_f32(this.byte_add(F_BASE_SCALE).addr(), 1.0f32);
    e.mem.set_u32(this.byte_add(P_SOUND_CREATURE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_COMBAT_STYLE).addr(), 0);
    e.mem.set_u32(this.byte_add(P_BODY_PART_DATA).addr(), 0);
    e.mem.set_u8(
        this.byte_add(B_EMBEDDED_WEAPON_CHECKED).addr(),
        u8::from(false),
    );
    e.mem.set_u32(this.byte_add(E_SOUND_LEVEL).addr(), 1);
    e.mem
        .set_u32(this.byte_add(E_BLOOD_IMPACT_MATERIAL).addr(), VALUE_3);
    e.mem
        .set_u8(this.byte_add(C_CAN_USE_HAND_TO_HAND).addr(), u8::MAX);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_dd50, crate::forms::actor_base_data::set_flag_bit(e, crate::word_as(base + FIELD_30), crate::word_as(ARGUMENT), 1u8, 0u8); words base + FIELD_30, ARGUMENT, 1u32, 0u32);
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_7b50, crate::forms::methods::tescreature_invoke_argument(e, crate::word_as(Ptr::<()>::new(base + FIELD_30)), crate::word_as(0u8), crate::word_as(0u8)); words Ptr::<()>::new(base + FIELD_30), 0u8, 0u8);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::write_u32_at_4(
            e,
            crate::word_as(base + FIELD_B0),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 005fb1e0
pub fn tescreature_invoke_base_save_game(e: &mut Engine, this: Ptr, flags: u32) {
    const MASK: u32 = 0x200;
    const FIELD_12D: u32 = 0x12d;
    const FIELD_12E: u32 = 0x12e;
    const FIELD_12F: u32 = 0x12f;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_18c0,
        crate::forms::actor_base::save_game(e, crate::word_as(this), crate::word_as(flags))
    );
    if (flags & MASK) != 0 {
        for offset in [FIELD_12D, FIELD_12E, FIELD_12F] {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(this.addr() + offset),
                    1u32
                )
            );
        }
    }
}

// Typed from 005fb270
pub fn tescreature_invoke_base_load_game(e: &mut Engine, this: Ptr, flags: u32, second: u32) {
    const MASK: u32 = 0x200;
    const FIELD_12D: u32 = 0x12d;
    const FIELD_12E: u32 = 0x12e;
    const FIELD_12F: u32 = 0x12f;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1b30,
        crate::forms::actor_base::load_game(
            e,
            crate::word_as(this),
            crate::word_as(flags),
            crate::word_as(second)
        )
    );
    if (flags & MASK) != 0 {
        for offset in [FIELD_12D, FIELD_12E, FIELD_12F] {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(this.addr() + offset),
                    1u32
                )
            );
        }
    }
}

// Typed from 005fb330
pub fn tescreature_invoke_buffer_flags(e: &mut Engine, this: Ptr, buffer: u32) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x200;
    const FIELD_12D: u32 = 0x12d;
    const FIELD_12E: u32 = 0x12e;
    const FIELD_12F: u32 = 0x12f;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1f30,
        crate::forms::actor_base::save_to_buffer(e, crate::word_as(this), crate::word_as(buffer))
    );
    let saves = e.with_stack(FRAME_BYTES, |e, local| {
        let flags = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(local)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_80f0,
            crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(ARGUMENT))
        )
    });
    if saves {
        for offset in [FIELD_12D, FIELD_12E, FIELD_12F] {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5e50,
                crate::save::savegame_buffer::save_bytes(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(base + offset),
                    1u32,
                    0u32
                )
            );
        }
    }
}

// Typed from 005fb3b0
pub fn tescreature_invoke_base_load_game_buffer(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x200;
    const FIELD_12D: u32 = 0x12d;
    const FIELD_12E: u32 = 0x12e;
    const FIELD_12F: u32 = 0x12f;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_1fd0,
        crate::forms::actor_base::load_from_buffer(e, crate::word_as(this), crate::word_as(buffer))
    );
    let changed = e.with_stack(FRAME_BYTES, |e, scratch| {
        let flags = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8110, crate::extra_data::classes::save_kind_to(e, crate::word_as(buffer), crate::word_as(scratch)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(ARGUMENT)); registers flags, ARGUMENT).u8()
    });
    if changed != 0 {
        for offset in [FIELD_12D, FIELD_12E, FIELD_12F] {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_4980,
                crate::save::load_game_buffer::load_raw(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(this.addr() + offset),
                    1u32
                )
            );
        }
    }
}

// Typed from 005fc860
pub fn invoke_rank_list(e: &mut Engine, this: Ptr) {
    loop {
        let list = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x005a_8080,
            crate::multibound::getters::address_3c(e, crate::word_as(this))
        );
        if engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, list)
        ) {
            break;
        }
        let list = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x005a_8080,
            crate::multibound::getters::address_3c(e, crate::word_as(this))
        );
        let at = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, list)
        );
        let rank = e.mem.u32(at);
        if rank != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_c8d0,
                crate::forms::destroy::scalar_deleting_destructor_59(
                    e,
                    crate::word_as(Ptr::<()>::new(rank)),
                    1u32
                )
            );
        }
        let list = engine_core::typed_call!(
            crate::multibound::FAMILY,
            0x005a_8080,
            crate::multibound::getters::address_3c(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
}

// Typed from 005fcf80
pub fn tes_faction_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_24: u32 = 0x24;
    const FIELD_38: u32 = 0x38;
    const FRAME_BYTES: u32 = 4;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bc30,
        crate::forms::reactions::resolve(e, Ptr::new(base + FIELD_24), this)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, true);
    if e.mem.u32(base + FIELD_38) == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, id_at| {
        let id = e.mem.u32(base + FIELD_38);
        e.mem.set_u32(id_at.addr(), id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(id_at),
                crate::word_as(file)
            )
        );
        e.mem.u32(id_at.addr())
    });
    let handler = e.mem.u32(DATA_HANDLER);
    let reputation = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1630,
        crate::forms::components::tes_data_handler_get_reputation(
            e,
            crate::word_as(handler),
            crate::word_as(id)
        )
    )
    .addr();
    e.mem.set_u32(base + FIELD_38, reputation);
}

// Typed from 005fd800
pub fn tesfaction_update_form(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(buffer))
    );
    let changed = e.with_stack(FRAME_BYTES, |e, scratch| {
        let flags = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_ce30, crate::extra_data::classes::buffer_flags_to(e, crate::word_as(buffer), crate::word_as(scratch)));
        engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(RECORD)); registers flags, RECORD).u8()
    });
    if changed != 0 {
        e.mem.set_u32(this.addr() + FIELD_44, 0);
        e.mem.set_u32(this.addr() + FIELD_48, 0);
    }
}

// Typed from 005fe510
pub fn tes_idle_form_compare_with_form(e: &mut Engine, this: Ptr, form: u32) -> bool {
    const CAST_SOURCE: u32 = 0x0118_3028;
    const IDLE_FORM_TYPE: u32 = 0x0118_6a18;
    const FIELD_38: u32 = 0x38;
    const FIELD_39: u32 = 0x39;
    const FIELD_3A: u32 = 0x3a;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_3E: u32 = 0x3e;
    let base = this.addr();
    let other = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(CAST_SOURCE),
            crate::word_as(IDLE_FORM_TYPE),
            0u32
        )
    );
    if other == 0 {
        return true;
    }
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    let theirs = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(other))
    )
    .addr();
    let mine = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    if engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0068_0b70,
        crate::scripts::condition::condition_lists_differ(
            e,
            crate::word_as(mine),
            crate::word_as(theirs)
        )
    ) {
        return true;
    }
    for offset in [FIELD_38, FIELD_39, FIELD_3A] {
        if e.mem.u8(base + offset) != e.mem.u8(other + offset) {
            return true;
        }
    }
    e.mem.u16(base + FIELD_3C) != e.mem.u16(other + FIELD_3C)
        || e.mem.u8(base + FIELD_3E) != e.mem.u8(other + FIELD_3E)
}

// Typed from 00601570
pub fn tesnpc_initialize_data(e: &mut Engine, this: Ptr) {
    const F_WEIGHT: u32 = 0x1f8;
    const F_HEIGHT: u32 = 0x1f4;
    const P_HAIR: u32 = 0x1b8;
    const F_HAIR_LENGTH: u32 = 0x1bc;
    const P_EYE_COLOR: u32 = 0x1c0;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const FIELD_1C8: u32 = 0x1c8;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1CC: u32 = 0x1cc;
    const S_LAST_RACE_FACE_NUM: u32 = 0x1d0;
    const VALUE: u16 = 0xff;
    const P_CL: u32 = 0x130;
    const P_COMBAT_STYLE: u32 = 0x1d4;
    const I_HAIR_COLOR: u32 = 0x1d8;
    const VALUE_2: u32 = 0x0019_324b;
    const P_ALTERNATE_FACE_OFFSET_COORD: u32 = 0x1b4;
    const COUNT: u32 = 2;
    const FIELD_134: u32 = 0x134;
    const STRIDE: u32 = 0x40;
    const STRIDE_2: u32 = 0x20;
    const COUNT_2: u32 = 0xe;
    const FIELD_114: u32 = 0x114;
    const VALUE_3: u8 = 5;
    const FIELD_122: u32 = 0x122;
    const E_BLOOD_IMPACT_MATERIAL: u32 = 0x1e4;
    const VALUE_4: u32 = 6;
    const P_ORIGINAL_RACE: u32 = 0x1ec;
    const P_FACE_NPC: u32 = 0x1f0;
    const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
    const COMPONENT_HEALTH: u32 = 0xb0;
    const ARGUMENT: u32 = 0x32;
    let base = this.addr();
    e.mem.set_f32(this.byte_add(F_WEIGHT).addr(), 0.0f32);
    e.mem.set_f32(this.byte_add(F_HEIGHT).addr(), 0.0f32);
    e.mem
        .set_u32(this.byte_add(P_HAIR).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_f32(this.byte_add(F_HAIR_LENGTH).addr(), 0.0f32);
    e.mem
        .set_u32(this.byte_add(P_EYE_COLOR).addr(), (Ptr::<()>::NULL).addr());
    let save_load = e.mem.u32(SAVE_LOAD_GAME);
    if !engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load))
    ) {
        let cleared = engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_1C8),
                engine_core::Ptr::new(0)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(base + FIELD_1C4),
                crate::word_as(cleared)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_1CC),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.mem
        .set_u16(this.byte_add(S_LAST_RACE_FACE_NUM).addr(), VALUE);
    e.mem
        .set_u32(this.byte_add(P_CL).addr(), (Ptr::<()>::NULL).addr());
    e.mem.set_u32(
        this.byte_add(P_COMBAT_STYLE).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem.set_u32(this.byte_add(I_HAIR_COLOR).addr(), VALUE_2);
    e.mem.set_u32(
        this.byte_add(P_ALTERNATE_FACE_OFFSET_COORD).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    let own_coord = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_1800,
        crate::forms::methods::race_face_offset_coord_get_p_alternate_face_offset_coord(
            e,
            crate::word_as(this)
        )
    )
    .addr();
    let default_coord = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_21e0,
        crate::facegen::coords::face_coordinates(e)
    );
    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_29a0, crate::facegen::coords::copy_coordinates(e, crate::word_as(default_coord), crate::word_as(own_coord), 0u8, 0u8); words default_coord, own_coord, 0u32, 0u32);
    for i in 0..COUNT {
        for j in 0..COUNT {
            let matrix = ((base + FIELD_134) + i * STRIDE) + j * STRIDE_2;
            if engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(matrix))
            ) != 0
            {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0060_b3b0,
                    crate::forms::methods::tesnpc_invoke_vector_element_address(
                        e,
                        crate::word_as(matrix)
                    )
                );
            }
        }
    }
    for k in 0..COUNT_2 {
        e.mem.set_u8((base + FIELD_114) + k, VALUE_3);
        e.mem.set_u8((base + FIELD_122) + k, 0);
    }
    e.mem
        .set_u32(this.byte_add(E_BLOOD_IMPACT_MATERIAL).addr(), VALUE_4);
    e.mem.set_u32(
        this.byte_add(P_ORIGINAL_RACE).addr(),
        (Ptr::<()>::NULL).addr(),
    );
    e.mem
        .set_u32(this.byte_add(P_FACE_NPC).addr(), (Ptr::<()>::NULL).addr());
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_7b50, crate::forms::methods::tescreature_invoke_argument(e, crate::word_as(base + COMPONENT_ACTOR_BASE_DATA), 1u8, 0u8); words base + COMPONENT_ACTOR_BASE_DATA, 1u32, 0u32);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::write_u32_at_4(
            e,
            crate::word_as(base + COMPONENT_HEALTH),
            crate::word_as(ARGUMENT)
        )
    );
}

// Typed from 006045f0
pub fn bs_face_gen_manager_get_default_base_modulation_texture(e: &mut Engine) -> Ptr {
    const FACE_GEN_MANAGER: u32 = 0x011d_59e8;
    const FIELD_119C: u32 = 0x119c;
    const FRAME_BYTES: u32 = 4;
    let manager = e.mem.u32(FACE_GEN_MANAGER);
    if manager != 0 {
        Ptr::<()>::new(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, manager + FIELD_119C)
        ))
    } else {
        e.with_stack(FRAME_BYTES, |e, empty| {
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(empty),
                    engine_core::Ptr::new(0)
                )
            );
            let texture = Ptr::<()>::new(engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, empty)
            ));
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(empty))
            );
            texture
        })
    }
}

// Typed from 006055f0
pub fn tesnpc_create_biped_anim(e: &mut Engine, this: Ptr, actor: Ptr) -> Ptr {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x33;
    const RECORD: u32 = 0x0104_a77c;
    const ARGUMENT_2: u32 = 0x15d1;
    const SLOT: u32 = 0x1e8;
    const SLOT_2: u32 = 0x130;
    const RECORD_2: u32 = 0x0104_a720;
    const ARGUMENT_3: u32 = 0x2b4;
    const SLOT_3: u32 = 0x1f0;
    e.with_stack(FRAME_BYTES, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(ARGUMENT), 1u8, crate::word_as(RECORD), crate::word_as(ARGUMENT_2)); words guard, ARGUMENT, 1u32, RECORD, ARGUMENT_2);
        let mut biped = e.vcall(actor.addr(), SLOT, &args![]).u32();
        if biped != 0 {
            let name = e.vcall(this.addr(), SLOT_2, &args![]).u32();
            e.call(0x005b_5e40, &args![RECORD_2, name]);
        } else {
            let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
            biped = if memory != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_aca0, crate::cell_refs::components::biped_anim_biped_anim(e, crate::word_as(memory), crate::word_as(actor), engine_core::Ptr::new(0))).addr()
            } else {
                0
            };
            e.vcall(actor.addr(), SLOT_3, &args![biped]);
        }
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        Ptr::<()>::new(biped)
    })
}

// Typed from 00607810
pub fn tesnpc_set_stride(e: &mut Engine, this: Ptr, index: u32, value: f32) {
    const STRIDE: u32 = 0x50;
    const FIELD_F8: u32 = 0xf8;
    e.mem
        .set_f32((this.addr() + index.wrapping_mul(STRIDE)) + FIELD_F8, value);
}

// Typed from 0060aeb0
pub fn tesnpc_update_operator_new(e: &mut Engine, this: Ptr, argument: u32) {
    const FIELD_1C: u32 = 0x1c;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 0x10;
    let owner = this.addr() + FIELD_1C;
    e.with_stack(FRAME_BYTES, |e, cell| {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, owner, 0)
        );
        let mut object = e.mem.u32(slot);
        e.mem.set_u32(cell.addr(), object);
        if object == 0 {
            let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))).addr();
            object = if memory != 0 {
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9dd0, crate::nimain::texturing_property::map_construct_default(e, crate::word_as(memory)); registers memory).u32()
            } else {
                0
            };
            e.mem.set_u32(cell.addr(), object);
            engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(owner), 0u32, crate::word_as(cell)));
        }
        let object = e.mem.u32(cell.addr());
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0060_af60, crate::dispatch::forward::tesnpc_forward_2(e, crate::word_as(Ptr::<()>::new(object)), crate::word_as(u16::from_le_bytes([argument.to_le_bytes()[0], argument.to_le_bytes()[1]]))); words Ptr::<()>::new(object), u16::from_le_bytes([argument.to_le_bytes()[0], argument.to_le_bytes()[1]]));
    });
}

// Typed from 0060b410
pub fn tesnpc_update_vector_size(e: &mut Engine, this: Ptr, count: u32, value: f32) {
    const FRAME_BYTES: u32 = 0x28;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_10: u32 = 0x10;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    e.with_stack(FRAME_BYTES, |e, frame| {
        let f = frame.addr();
        e.mem.set_f32(f, value);
        let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0066_2820,
            crate::facegen::matrix::float_count(e, crate::word_as(this))
        ))
        .u32();
        if size < count {
            let end = engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_f550,
                crate::facegen::vectors::end_iterator(
                    e,
                    crate::word_as(this),
                    crate::word_as(f + FIELD_8)
                )
            )
            .addr();
            let proxy = e.mem.u32(end);
            let position = e.mem.u32(end + FIELD_4);
            let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0066_2820,
                crate::facegen::matrix::float_count(e, crate::word_as(this))
            ))
            .u32();
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_b4d0,
                crate::forms::actor_forms::tesnpc_update_vector_size_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(proxy),
                    crate::word_as(position),
                    crate::word_as(count.wrapping_sub(size)),
                    crate::word_as(Ptr::<()>::new(f))
                ); inline);
        } else {
            let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0066_2820,
                crate::facegen::matrix::float_count(e, crate::word_as(this))
            ))
            .u32();
            if count < size {
                let end = engine_core::typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_f550,
                    crate::facegen::vectors::end_iterator(
                        e,
                        crate::word_as(this),
                        crate::word_as(f + FIELD_8)
                    )
                )
                .addr();
                let end_proxy = e.mem.u32(end);
                let end_position = e.mem.u32(end + FIELD_4);
                let begin = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a170,
                    crate::forms::word_vector::word_vector_begin(
                        e,
                        crate::word_as(this),
                        crate::word_as(f + FIELD_10)
                    )
                );
                let target = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0060_b820,
                    crate::forms::actor_forms::tesnpc_initialize(
                        e,
                        crate::word_as(Ptr::<()>::new(begin)),
                        crate::word_as(Ptr::<()>::new(f + FIELD_18)),
                        crate::word_as(count)
                    ); inline);
                let proxy = e.mem.u32(target.addr());
                let position = e.mem.u32(target.addr() + FIELD_4);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a1a0,
                    crate::forms::word_vector::word_vector_erase(
                        e,
                        crate::word_as(this),
                        crate::word_as(f + FIELD_20),
                        crate::word_as(proxy),
                        crate::word_as(position),
                        crate::word_as(end_proxy),
                        crate::word_as(end_position)
                    )
                );
            }
        }
    });
}

// Typed from 0060b4d0
pub fn tesnpc_update_vector_size_2(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    where_pointer: u32,
    count: u32,
    value: Ptr,
) {
    const FIELD_8: u32 = 8;
    const FIRST: u32 = 0xc;
    const LAST: u32 = 0x10;
    const END_OF_STORAGE: u32 = 0x14;
    const SHIFT: i32 = 2;
    const STRIDE: u32 = 4;
    const FRAME_BYTES: u32 = 4;
    let base = this.addr();
    let mut capacity = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_b860,
        crate::forms::methods::tesnpc_get_first(e, crate::word_as(this))
    );
    if count == 0 {
        return;
    }
    let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0066_2820,
        crate::facegen::matrix::float_count(e, crate::word_as(this))
    ))
    .u32();
    let max_size = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a2c0,
        crate::forms::word_vector::word_vector_max_size(e, crate::word_as(this))
    );
    if max_size.wrapping_sub(size) < count {
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0065_f640,
            crate::facegen::vectors::length_error(e)
        );
        return;
    }
    let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0066_2820,
        crate::facegen::matrix::float_count(e, crate::word_as(this))
    ))
    .u32();
    if capacity < size.wrapping_add(count) {
        let half = capacity >> 1;
        let max_size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a2c0,
            crate::forms::word_vector::word_vector_max_size(e, crate::word_as(this))
        );
        capacity = if max_size.wrapping_sub(half) < capacity {
            0
        } else {
            (capacity >> 1).wrapping_add(capacity)
        };
        let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0066_2820,
            crate::facegen::matrix::float_count(e, crate::word_as(this))
        ))
        .u32();
        if capacity < size.wrapping_add(count) {
            let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0066_2820,
                crate::facegen::matrix::float_count(e, crate::word_as(this))
            ))
            .u32();
            capacity = size.wrapping_add(count);
        }
        let buffer = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_abd0,
            crate::forms::word_vector::word_allocator_allocate(
                e,
                crate::word_as(base + FIELD_8),
                crate::word_as(capacity)
            )
        );
        let first = e.mem.u32(this.byte_add(FIRST).addr());
        let cursor = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_bb40,
            crate::forms::operations::tesnpc_query_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(where_pointer),
                crate::word_as(buffer)
            )
        );
        let cursor = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_b8a0,
            crate::forms::operations::tesnpc_query_offset(
                e,
                crate::word_as(this),
                crate::word_as(cursor),
                crate::word_as(count),
                crate::word_as(value)
            )
        );
        let last = e.mem.u32(this.byte_add(LAST).addr());
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_bb40,
            crate::forms::operations::tesnpc_query_offset_2(
                e,
                crate::word_as(this),
                crate::word_as(where_pointer),
                crate::word_as(last),
                crate::word_as(cursor)
            )
        );
        let new_size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0066_2820,
            crate::facegen::matrix::float_count(e, crate::word_as(this))
        ))
        .u32()
        .wrapping_add(count);
        let old_first = e.mem.u32(this.byte_add(FIRST).addr());
        if old_first != 0 {
            let old_last = e.mem.u32(this.byte_add(LAST).addr());
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0065_f2b0,
                crate::facegen::vectors::destroy_a(
                    e,
                    crate::word_as(this),
                    crate::word_as(old_first),
                    crate::word_as(old_last)
                )
            );
            let first = e.mem.u32(this.byte_add(FIRST).addr());
            let old_capacity = u32::from_ne_bytes(
                (i32::from_ne_bytes(
                    e.mem
                        .u32(this.byte_add(END_OF_STORAGE).addr())
                        .wrapping_sub(first)
                        .to_ne_bytes(),
                ) >> SHIFT)
                    .to_ne_bytes(),
            );
            engine_core::typed_call!(
                crate::facegen::FAMILY,
                0x0064_df10,
                crate::facegen::colours::deallocate(
                    e,
                    crate::word_as(base + FIELD_8),
                    crate::word_as(e.mem.u32(this.byte_add(FIRST).addr())),
                    crate::word_as(old_capacity)
                )
            );
        }
        e.mem.set_u32(
            this.byte_add(END_OF_STORAGE).addr(),
            buffer.wrapping_add(capacity.wrapping_mul(STRIDE)),
        );
        e.mem.set_u32(
            this.byte_add(LAST).addr(),
            buffer.wrapping_add(new_size.wrapping_mul(STRIDE)),
        );
        e.mem.set_u32(this.byte_add(FIRST).addr(), buffer);
        return;
    }
    let last = e.mem.u32(this.byte_add(LAST).addr());
    let tail = u32::from_ne_bytes(
        (i32::from_ne_bytes(last.wrapping_sub(where_pointer).to_ne_bytes()) >> SHIFT).to_ne_bytes(),
    );
    let copy = engine_core::x87::x87_quiet_bits(e.mem.u32(value.addr()));
    e.with_stack(FRAME_BYTES, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, copy);
        if tail < count {
            let last = e.mem.u32(this.byte_add(LAST).addr());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_bb40,
                crate::forms::operations::tesnpc_query_offset_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(where_pointer),
                    crate::word_as(last),
                    crate::word_as(where_pointer.wrapping_add(count.wrapping_mul(STRIDE)))
                )
            );
            let last = e.mem.u32(this.byte_add(LAST).addr());
            let existing = u32::from_ne_bytes(
                (i32::from_ne_bytes(
                    e.mem
                        .u32(this.byte_add(LAST).addr())
                        .wrapping_sub(where_pointer)
                        .to_ne_bytes(),
                ) >> SHIFT)
                    .to_ne_bytes(),
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_b8a0,
                crate::forms::operations::tesnpc_query_offset(
                    e,
                    crate::word_as(this),
                    crate::word_as(last),
                    crate::word_as(count.wrapping_sub(existing)),
                    crate::word_as(Ptr::<()>::new(slot))
                )
            );
            let new_last = e
                .mem
                .u32(this.byte_add(LAST).addr())
                .wrapping_add(count.wrapping_mul(STRIDE));
            e.mem.set_u32(this.byte_add(LAST).addr(), new_last);
            e.inline_helper().call(
                0x0060_bb70,
                &args![
                    where_pointer,
                    new_last.wrapping_sub(count.wrapping_mul(STRIDE)),
                    slot
                ],
            );
        } else {
            let last = e.mem.u32(this.byte_add(LAST).addr());
            let old_tail_start = last.wrapping_sub(count.wrapping_mul(STRIDE));
            let destination = e.mem.u32(this.byte_add(LAST).addr());
            let new_last = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_bb40,
                crate::forms::operations::tesnpc_query_offset_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(old_tail_start),
                    crate::word_as(last),
                    crate::word_as(destination)
                )
            );
            e.mem.set_u32(this.byte_add(LAST).addr(), new_last);
            e.inline_helper()
                .call(0x0060_bba0, &args![where_pointer, old_tail_start, last]);
            e.inline_helper().call(
                0x0060_bb70,
                &args![
                    where_pointer,
                    where_pointer.wrapping_add(count.wrapping_mul(STRIDE)),
                    slot
                ],
            );
        }
    });
}

// Typed from 0060b820
pub fn tesnpc_initialize(e: &mut Engine, this: Ptr, out: Ptr, count: u32) -> Ptr {
    const FIELD_4: u32 = 4;
    const FRAME_BYTES: u32 = 8;
    let proxy = e.mem.u32(this.addr());
    let position = e.mem.u32(this.addr() + FIELD_4);
    e.with_stack(FRAME_BYTES, |e, copy| {
        e.mem.set_u32(copy.addr(), proxy);
        e.mem.set_u32(copy.addr() + FIELD_4, position);
        let moved = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_b8e0,
            crate::forms::operations::tesnpc_query(e, crate::word_as(copy), crate::word_as(count))
        ))
        .ptr::<()>();
        let moved_proxy = e.mem.u32(moved.addr());
        let moved_position = e.mem.u32(moved.addr() + FIELD_4);
        e.mem.set_u32(out.addr(), moved_proxy);
        e.mem.set_u32(out.addr() + FIELD_4, moved_position);
    });
    out
}

// Typed from 00611db0
pub fn tesrace_invoke_swap_word(e: &mut Engine, this: Ptr) {
    const COUNT: u32 = 2;
    const FIELD_10: u32 = 0x10;
    const VALUE: u32 = 4;
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    let base = this.addr();
    for i in 0..COUNT {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as((base + FIELD_10) + VALUE * i),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                crate::word_as((base + FIELD_18) + VALUE * i),
                0u32
            )
        );
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1080,
        crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(base + FIELD_20), 0u32)
    );
}

// Typed from 00616660
pub fn tesreputation_invoke_form_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4d60,
        crate::forms::tesform::write_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [FIELD_44, FIELD_48] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            crate::save::savegame_buffer::save_bytes(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(ARGUMENT),
                0u32
            )
        );
    }
}

// Typed from 006166a0
pub fn tesreputation_invoke_form_load_game_buffer(e: &mut Engine, this: Ptr, buffer: u32) {
    const FIELD_44: u32 = 0x44;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 4;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4da0,
        crate::forms::tesform::read_flags(e, crate::word_as(this), crate::word_as(buffer))
    );
    for offset in [FIELD_44, FIELD_48] {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_4980,
            crate::save::load_game_buffer::load_raw(
                e,
                crate::word_as(buffer),
                crate::word_as(this.addr() + offset),
                crate::word_as(ARGUMENT)
            )
        );
    }
}

// Typed from 00616c70
pub fn tesresponse_invoke_byte_swap_word(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    for offset in [FIELD_0, FIELD_4, FIELD_8, FIELD_10] {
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

// Typed from 00617400
pub fn tes_response_get_audio_filename(
    e: &mut Engine,
    this: Ptr,
    quest: u32,
    topic: u32,
    info: u32,
    result: Ptr,
) {
    const TEXT_NEW_RESPONSE: u32 = 0x0104_c990;
    const FRAME_BYTES: u32 = 0x10c;
    const PATH_SIZE: u32 = 0x104;
    const MASK: u32 = 0x00ff_ffff;
    const FORMAT_AUDIO_FILENAME: u32 = 0x0104_c9a0;
    if ((quest == 0) || (topic == 0)) || (info == 0) {
        return;
    }
    let number = u32::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_74b0,
        crate::forms::records::get_tes_response_uc_response_id(e, crate::word_as(this))
    ));
    if number == 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(result),
                crate::word_as(TEXT_NEW_RESPONSE),
                crate::word_as(0u32)
            )
        );
        return;
    }
    e.with_stack(FRAME_BYTES, |e, buffer| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_72c0, crate::forms::voice_paths::quest_topic(e, quest, topic, buffer, PATH_SIZE); inline);
        let id = (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, info)
        )) & MASK;
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![result, FORMAT_AUDIO_FILENAME, buffer, id, number]); words result, FORMAT_AUDIO_FILENAME, buffer, id, number);
    });
}

// Typed from 00619430
pub fn testopic_query_form_type_of(e: &mut Engine, this: Ptr, form: u32) -> u8 {
    const LIMIT: u32 = 0x45;
    const TYPE_TES_TOPIC: u32 = 0x0118_4720;
    const LIMIT_2: u32 = 0x46;
    const TYPE_TES_TOPIC_INFO: u32 = 0x0118_4738;
    const SLOT: u32 = 0x3c;
    let kind = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if kind == LIMIT {
        let topic = component_form_as_from(e, form, TYPE_TES_TOPIC);
        if topic != 0 {
            let mine = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            return u8::from(
                mine < (engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, topic)
                )),
            );
        }
        0
    } else {
        if kind == LIMIT_2 {
            let info = component_form_as_from(e, form, TYPE_TES_TOPIC_INFO);
            if info == 0 {
                return 0;
            }
            let owner = e.call(0x0061_a310, &args![info]).u32();
            if owner == 0 {
                return 0;
            }
            if owner == this.addr() {
                return 1;
            }
            e.vcall(this.addr(), SLOT, &args![owner]).u8()
        } else {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4020, crate::forms::tesform::type_ranks_before(e, crate::word_as(this), crate::word_as(form)); registers this, form).u8()
        }
    }
}

// Typed from 00644490
pub fn construct_3(e: &mut Engine, _this: Ptr, buffer: u32, count: u32) {
    const SHIFT: u32 = 4;
    const ELEMENT_SIZE: u32 = 0x10;
    let mut index = 0u32;
    while index < count {
        let element = (index << SHIFT).wrapping_add(buffer);
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_6da0,
            crate::pathing::placement_new::placement_new(
                e,
                crate::word_as(ELEMENT_SIZE),
                crate::word_as(element)
            )
        );
        index = index.wrapping_add(1);
    }
}

// Typed from 00647ba0
pub fn initialize_3(e: &mut Engine, value: Ptr, low: i32, high: i32) {
    let at = value.addr();
    if (i32::from_ne_bytes(e.mem.u32(at).to_ne_bytes())) > high {
        e.mem.set_u32(at, u32::from_ne_bytes(high.to_ne_bytes()));
    } else {
        if (i32::from_ne_bytes(e.mem.u32(at).to_ne_bytes())) < low {
            e.mem.set_u32(at, u32::from_ne_bytes(low.to_ne_bytes()));
        }
    }
}

// Typed from 00647bd0
pub fn initialize_4(e: &mut Engine, value: Ptr, low: u32, high: u32) {
    let at = value.addr();
    if e.mem.u32(at) > high {
        e.mem.set_u32(at, high);
    } else {
        if e.mem.u32(at) < low {
            e.mem.set_u32(at, low);
        }
    }
}

// Typed from 00648b50
pub fn game_play_formulas_get_required_experience_points(e: &mut Engine, level: i32) -> i32 {
    const I_XP_BASE: u32 = 0x011d_03e8;
    const I_XP_BUMP_BASE: u32 = 0x011d_0ae4;
    const FIELD_1: i32 = 1;
    if level <= 1 {
        return 0;
    }
    let base = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(I_XP_BASE))
    );
    let mut total = e.mem.i32(base);
    let mut step = total;
    let bump = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(I_XP_BUMP_BASE))
    );
    let bump = e.mem.i32(bump);
    let mut i = 1i32;
    while i < level.wrapping_sub(1) {
        step = step.wrapping_add(bump);
        total = total.wrapping_add(step);
        i += FIELD_1;
    }
    total
}

// Typed from 0067af50
pub fn tes_ambush_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
    const TES_AMBUSH_PACKAGE_DATA_TYPE: u32 = 0x0119_bdc8;
    const FIELD_4: u32 = 4;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_PACKAGE_DATA_TYPE),
            crate::word_as(TES_AMBUSH_PACKAGE_DATA_TYPE),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    let mine = e.mem.u32(this.addr() + FIELD_4);
    if mine != 0 {
        let theirs = e.mem.u32(cast + FIELD_4);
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
        if e.mem.u32(cast + FIELD_4) != 0 {
            return true;
        }
    }
    false
}

// Typed from 0067b000
pub fn tes_use_item_package_data_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const P_SEARCH_LOCATION: u32 = 4;
    let has_location =
        !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()))).is_null());
    let flag = e.with_stack(1, |e, flag| {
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
        e.mem.u8(flag.addr())
    });
    if flag != 0 {
        let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_SEARCH_LOCATION).addr()));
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

// Typed from 0067b590
pub fn tes_dialogue_package_data_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const PTOPIC: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x130;
    const TOPIC_NOT_FOUND_FORMAT: u32 = 0x0106_88d0;
    let form_id = (Ptr::<()>::new(e.mem.u32(this.byte_add(PTOPIC).addr()))).addr();
    e.with_stack(FRAME_BYTES, |e, id_slot| {
        e.mem.set_u32(id_slot.addr(), form_id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(-1))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(id_slot),
                crate::word_as(file)
            )
        );
        let resolved_id = e.mem.u32(id_slot.addr());
        let topic = component_topic_from_form_id(e, resolved_id);
        e.mem.set_u32(this.byte_add(PTOPIC).addr(), topic.addr());
        if topic.is_null() && (resolved_id != 0) {
            let owner_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, owner)
            );
            let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
            e.call(
                0x005b_5e40,
                &args![TOPIC_NOT_FOUND_FORMAT, resolved_id, name, owner_id],
            );
        }
    });
}

// Typed from 0067b630
pub fn tes_dialogue_package_data_save(e: &mut Engine, this: Ptr) {
    const CHUNK_SIZE: u32 = 0x18;
    const B_NO_HEADTRACKING: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const F_FOV: u32 = 4;
    const B_DO_NOT_CONTROL_TARGET: u32 = 0x11;
    const FIELD_9: u32 = 9;
    const B_SAY_TO: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    const E_TRIGGER_TYPE: u32 = 0x1c;
    const FIELD_14: u32 = 0x14;
    const F_DISTANCE_START_TALKING: u32 = 0x14;
    const FIELD_C: u32 = 0xc;
    const PTOPIC: u32 = 8;
    const FIELD_4: u32 = 4;
    const CHUNK_DIALOGUE_DATA: u32 = 0x4444_4b50;
    const P_TARGET_LOCATION: u32 = 0xc;
    const CHUNK_TARGET_LOCATION: u32 = 0x3244_4c50;
    e.with_stack(CHUNK_SIZE, |e, chunk| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(chunk),
                crate::word_as(0u32),
                crate::word_as(CHUNK_SIZE)
            )
        );
        let base = chunk.addr();
        let no_headtracking = e.mem.u8(this.byte_add(B_NO_HEADTRACKING).addr());
        e.mem.set_u8(base + FIELD_8, no_headtracking);
        let fov = e.mem.f32(this.byte_add(F_FOV).addr());
        e.mem.set_f32(base, fov);
        let do_not_control = e.mem.u8(this.byte_add(B_DO_NOT_CONTROL_TARGET).addr());
        e.mem.set_u8(base + FIELD_9, do_not_control);
        let say_to = e.mem.u8(this.byte_add(B_SAY_TO).addr());
        e.mem.set_u8(base + FIELD_10, say_to);
        let trigger = e.mem.u32(this.byte_add(E_TRIGGER_TYPE).addr());
        e.mem.set_u32(base + FIELD_14, trigger);
        let distance = e.mem.f32(this.byte_add(F_DISTANCE_START_TALKING).addr());
        e.mem.set_f32(base + FIELD_C, distance);
        let topic = Ptr::<()>::new(e.mem.u32(this.byte_add(PTOPIC).addr()));
        if !topic.is_null() {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, topic)
            );
            e.mem.set_u32(base + FIELD_4, form_id);
        }
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_b100,
                crate::forms::package_data::dialogue_swap_endian(e, crate::word_as(chunk))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_DIALOGUE_DATA),
                crate::word_as(chunk),
                crate::word_as(CHUNK_SIZE)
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
                0x0067_b100,
                crate::forms::package_data::dialogue_swap_endian(e, crate::word_as(chunk))
            );
        }
    });
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_TARGET_LOCATION).addr()));
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f6c0,
            crate::forms::actor_forms::package_location_save(
                e,
                crate::word_as(location),
                crate::word_as(CHUNK_TARGET_LOCATION)
            )
        );
    }
}

// Typed from 0067bb40
pub fn tes_eat_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
    const TES_EAT_PACKAGE_DATA_TYPE: u32 = 0x0119_be3c;
    const FIELD_4: u32 = 4;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_PACKAGE_DATA_TYPE),
            crate::word_as(TES_EAT_PACKAGE_DATA_TYPE),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    let mine = e.mem.u32(this.addr() + FIELD_4);
    if mine != 0 {
        let theirs = e.mem.u32(cast + FIELD_4);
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
        if e.mem.u32(cast + FIELD_4) != 0 {
            return true;
        }
    }
    false
}

// Typed from 0067be40
pub fn tes_escort_package_data_compare(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const TES_PACKAGE_DATA_TYPE: u32 = 0x0119_bdec;
    const TES_ESCORT_PACKAGE_DATA_TYPE: u32 = 0x0119_be60;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TES_PACKAGE_DATA_TYPE),
            crate::word_as(TES_ESCORT_PACKAGE_DATA_TYPE),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    let mine = e.mem.u32(this.addr() + FIELD_4);
    if mine != 0 {
        let theirs = e.mem.u32(cast + FIELD_4);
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
        if e.mem.u32(cast + FIELD_4) != 0 {
            return true;
        }
    }
    (e.mem.u32(this.addr() + FIELD_8)) != e.mem.u32(cast + FIELD_8)
}

// Typed from 0067bec0
pub fn tes_escort_package_data_save(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const FIELD_8: u32 = 8;
    const RECORD: u32 = 0x3245_4b50;
    const FIELD_4: u32 = 4;
    const RECORD_2: u32 = 0x3244_4c50;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        let value = e.mem.u32(this.addr() + FIELD_8);
        e.mem.set_u32(buffer.addr(), value);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(buffer))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(RECORD),
                crate::word_as(buffer),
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
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(buffer))
            );
        }
    });
    let location = e.mem.u32(this.addr() + FIELD_4);
    if location != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f6c0,
            crate::forms::actor_forms::package_location_save(
                e,
                crate::word_as(location),
                crate::word_as(RECORD_2)
            )
        );
    }
}

// Typed from 0067bf40
pub fn tes_follow_package_data_save_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 4;
    const P_START_LOCATION: u32 = 4;
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(this.addr() + FIELD_8),
            crate::word_as(ARGUMENT),
            0u32
        )
    );
    let has_location =
        !((Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()))).is_null());
    let flag = e.with_stack(1, |e, flag| {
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
        e.mem.u8(flag.addr())
    });
    if flag != 0 {
        let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()));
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

// Typed from 0067c2b0
pub fn tes_follow_package_data_save(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 4;
    const F_TRIGGER_RADIUS: u32 = 8;
    const CHUNK_FOLLOW_DATA: u32 = 0x4446_4b50;
    const P_START_LOCATION: u32 = 4;
    const CHUNK_START_LOCATION: u32 = 0x3244_4c50;
    e.with_stack(FRAME_BYTES, |e, chunk| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(chunk),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        let radius = e.mem.f32(this.byte_add(F_TRIGGER_RADIUS).addr());
        e.mem
            .set_f32(chunk.addr(), engine_core::x87::x87_quiet(radius));
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(chunk))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_FOLLOW_DATA),
                crate::word_as(chunk),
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
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(chunk))
            );
        }
    });
    let location = Ptr::<()>::new(e.mem.u32(this.byte_add(P_START_LOCATION).addr()));
    if !location.is_null() {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f6c0,
            crate::forms::actor_forms::package_location_save(
                e,
                crate::word_as(location),
                crate::word_as(CHUNK_START_LOCATION)
            )
        );
    }
}

// Typed from 0067c570
pub fn tes_patrol_package_data_save(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT: u32 = 2;
    const FIELD_4: u32 = 4;
    const RECORD: u32 = 0x5450_4b50;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        let value = e.mem.u8(this.addr() + FIELD_4);
        e.mem.set_u8(buffer.addr(), value);
        if (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0)
        {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(buffer))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(RECORD),
                crate::word_as(buffer),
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
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(buffer))
            );
        }
    });
}

// Typed from 0067f6c0
pub fn package_location_save(e: &mut Engine, this: Ptr, form: Ptr) {
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0xc;
    const LOC_TYPE_OBJECT_TYPE: i32 = 5;
    const FIELD_4: u32 = 4;
    const P_OBJECT: u32 = 8;
    const FIELD_8: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, record| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(record),
                crate::word_as(0u32),
                crate::word_as(ARGUMENT)
            )
        );
        let location_type = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
        );
        e.mem.set_u8(record.addr(), location_type.to_le_bytes()[0]);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_8ca0,
            crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
        ) == LOC_TYPE_OBJECT_TYPE
        {
            let object_type = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_f480,
                crate::forms::methods::package_location_get_loc_object_type(
                    e,
                    crate::word_as(this)
                )
            );
            e.mem.set_u32(record.addr() + FIELD_4, object_type);
        } else {
            let stored = Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT).addr()));
            if !stored.is_null() {
                let id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, stored)
                );
                e.mem.set_u32(record.addr() + FIELD_4, id);
            }
        }
        let radius = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0067_f1c0,
            crate::forms::methods::packagelocation_get_i_rad(e, crate::word_as(this))
        );
        e.mem.set_u32(record.addr() + FIELD_8, radius);
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0067_eff0,
                crate::forms::package_data::location_swap_endian(e, crate::word_as(record))
            );
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(form),
                crate::word_as(record),
                crate::word_as(ARGUMENT)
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
                0x0067_eff0,
                crate::forms::package_data::location_swap_endian(e, crate::word_as(record))
            );
        }
    });
}

// Typed from 00759030
pub fn tes_object_door_door_teleport_player_arrival_callback(
    e: &mut Engine,
    _this: Ptr,
    source: u32,
) {
    const FRAME_BYTES: u32 = 0xc;
    const ARGUMENT: u32 = 0x101;
    let sound = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005e_9100,
        crate::forms::components::bgsnote_query(e, crate::word_as(source))
    );
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, sound)
    );
    e.with_stack(FRAME_BYTES, |e, handle| {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let filled = engine_core::typed_call!(
            crate::audio::FAMILY,
            0x00ad_73b0,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(id),
                crate::word_as(ARGUMENT)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(filled), crate::word_as(0u32))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

// Typed from 00857aa0
pub fn tes_save_load_game_load_numeric_id(e: &mut Engine, this: Ptr, ids: Ptr, size: u32) -> bool {
    const M_P_BUFFER: u32 = 0x14;
    const SHIFT: u32 = 2;
    const STRIDE: u32 = 4;
    let mut unresolved = false;
    let buffer = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_BUFFER).addr()));
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(ids),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    if crate::forms::unplaced_a_005::read_byte_81(e, this) != 0 {
        for index in 0..(size >> SHIFT) {
            let slot = ids.addr() + index * STRIDE;
            let resolved = e
                .call(0x0086_1c00, &engine_core::args![this, e.mem.u32(slot)])
                .u32();
            if (e.mem.u32(slot) != 0) && (resolved == 0) {
                unresolved = true;
            }
            e.mem.set_u32(slot, resolved);
        }
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_7bd0,
        crate::forms::methods::tessaveloadgame_set_m_p_buffer(
            e,
            crate::word_as(this),
            crate::word_as(size)
        )
    );
    unresolved
}

// Typed from 00857bf0
pub fn tessaveloadgame_get_shift(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const SHIFT: u32 = 0x18;
    const M_P_FILE_INDEX_ARRAY: u32 = 0x50;
    const M_I_SAVED_PLUGIN_COUNT: u32 = 0x4c;
    const MASK: u32 = 0x00ff_ffff;
    let plugin = (id >> SHIFT).to_le_bytes()[0];
    let table = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE_INDEX_ARRAY).addr()));
    if table.is_null() || (plugin == u8::MAX) {
        return id;
    }
    let count = e.mem.u8(this.byte_add(M_I_SAVED_PLUGIN_COUNT).addr());
    if plugin < count {
        let mapped = e.mem.u8(table.addr() + u32::from(plugin));
        if mapped != u8::MAX {
            return (id & MASK).wrapping_add((u32::from(mapped)) << SHIFT);
        }
    }
    0
}

// Typed from 00857c70
pub fn tessaveloadgame_get_shift_2(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    const SHIFT: u32 = 0x18;
    const M_P_FILE_INDEX_ARRAY: u32 = 0x50;
    const M_I_SAVED_PLUGIN_COUNT: u32 = 0x4c;
    const MASK: u32 = 0x00ff_ffff;
    let plugin = (id >> SHIFT).to_le_bytes()[0];
    let table = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_FILE_INDEX_ARRAY).addr()));
    if table.is_null() || (plugin == u8::MAX) {
        return id;
    }
    let count = e.mem.u8(this.byte_add(M_I_SAVED_PLUGIN_COUNT).addr());
    let mut found = u8::MAX;
    for index in 0..u32::from(count) {
        if (e.mem.u8(table.addr() + index)) == plugin {
            found = index.to_le_bytes()[0];
        }
    }
    if found != u8::MAX {
        (id & MASK).wrapping_add((u32::from(found)) << SHIFT)
    } else {
        0
    }
}

// Typed from 00859120
pub fn tes_save_load_game_check_new_reference(
    e: &mut Engine,
    _this: Ptr,
    form: Ptr,
    flags: u32,
) -> u32 {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const RTTI_FORM: u32 = 0x0118_3028;
    const RTTI_REFERENCE: u32 = 0x0118_41cc;
    const VALUE: u32 = 2;
    const RTTI_CELL: u32 = 0x0118_3fb4;
    let mut flags = flags;
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let handler = e.mem.u32(DATA_HANDLER);
    if engine_core::typed_call!(
        crate::save::FAMILY,
        0x0046_9860,
        crate::save::refs::is_created_id(e, crate::word_as(handler), crate::word_as(id))
    ) {
        if component_checked_cast(e, form.addr(), RTTI_FORM, RTTI_REFERENCE) != 0 {
            flags &= !VALUE;
        }
        component_checked_cast(e, form.addr(), RTTI_FORM, RTTI_CELL);
    }
    flags
}

// Typed from 0085b170
pub fn tessaveloadgame_query_object_entry_at(e: &mut Engine, this: Ptr, form: Ptr) -> u32 {
    const SLOT: u32 = 0x1e8;
    const COUNT: u32 = 5;
    const ENTRY_HASH_MULTIPLIER: u32 = 0x0001_003f;
    let mut hash = 0u32;
    let object = e.vcall(form.addr(), SLOT, &args![]).u32();
    if object != 0 {
        for index in 0..COUNT {
            let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_f220,
                crate::cell_refs::model_requests::biped_slot(
                    e,
                    crate::word_as(object),
                    crate::word_as(index)
                )
            ))
            .u32();
            if (entry != 0) && (e.mem.u32(entry) != 0) {
                let held = e.mem.u32(entry);
                let id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, held)
                );
                let mapped = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0085_7c70,
                    crate::forms::actor_forms::tessaveloadgame_get_shift_2(
                        e,
                        crate::word_as(this),
                        crate::word_as(id)
                    ); inline);
                hash = hash
                    .wrapping_mul(ENTRY_HASH_MULTIPLIER)
                    .wrapping_add(mapped);
            }
        }
    }
    hash
}

// Typed from 0085fb40
pub fn save_game_file_construct(
    e: &mut Engine,
    this: Ptr,
    path: Ptr,
    mode: u32,
    buffer_size: u32,
) -> Ptr {
    const SAVE_GAME_FILE_VTABLE: u32 = 0x0108_1a5c;
    const B_HAS_FILE_TIME: u32 = 0x158;
    engine_core::typed_call!(crate::archives::FAMILY, 0x00b0_0260, crate::archives::files::construct(e, crate::word_as(this), crate::word_as(path), crate::word_as(mode), crate::word_as(buffer_size), 0u8); words this, path, mode, buffer_size, 0u32);
    e.mem.set_u32(this.addr(), SAVE_GAME_FILE_VTABLE);
    e.mem
        .set_u8(this.byte_add(B_HAS_FILE_TIME).addr(), u8::from(false));
    this
}

// Typed from 0085fe80
pub fn tessaveloadgame_initialize_file_time_low(e: &mut Engine, this: Ptr, low: u32, high: u32) {
    const FILE_TIME_LOW: u32 = 0x15c;
    const FILE_TIME_HIGH: u32 = 0x160;
    const B_HAS_FILE_TIME: u32 = 0x158;
    e.mem.set_u32(this.byte_add(FILE_TIME_LOW).addr(), low);
    e.mem.set_u32(this.byte_add(FILE_TIME_HIGH).addr(), high);
    e.mem
        .set_u8(this.byte_add(B_HAS_FILE_TIME).addr(), u8::from(true));
}

// Typed from 00861610
pub fn tessaveloadgame_get_offset(e: &mut Engine, this: Ptr, index: u32, _unused_2: u32) -> u32 {
    const FIELD_5C: u32 = 0x5c;
    const STRIDE: u32 = 4;
    const STEP: u32 = 4;
    let table = e.mem.u32(this.addr() + FIELD_5C);
    let next = e
        .mem
        .u32(table + index.wrapping_mul(STRIDE).wrapping_add(STEP));
    let start = e.mem.u32(table + index.wrapping_mul(STRIDE));
    next.wrapping_sub(start)
}

// Typed from 0097ede0
pub fn bgsworldlocation_initialize_count(e: &mut Engine, this: Ptr) -> Ptr {
    const COUNT: u32 = 3;
    const DEFAULT_POINT: u32 = 0x011f_426c;
    const VALUE: u32 = 4;
    const P_SPACE: u32 = 0xc;
    for word in 0..COUNT {
        let value = e.mem.u32(DEFAULT_POINT + VALUE * word);
        e.mem.set_u32(this.addr() + VALUE * word, value);
    }
    e.mem.set_u32(this.byte_add(P_SPACE).addr(), 0);
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_dda0, impact_differs(Ptr,u32)->bool),
        entry!(0x0058_dea0, load_impact(Ptr,Ptr)->bool),
        entry!(
            0x0058_06e0,
            bgs_save_game_buffer_invoke_change_flags_2(Ptr, u32)
        ),
        entry!(
            0x0058_0730,
            bgs_load_game_buffer_update_change_flags(Ptr, u32)
        ),
        entry!(0x0058_07a0, clear(Ptr, u32)),
        entry!(
            0x0058_2000,
            tes_image_space_modifiable_count_form_initialize_data_component(Ptr)
        ),
        entry!(0x0058_9450, initialize_2(Ptr) -> Ptr),
        entry!(0x0058_9980, initialize_offset_2(Ptr)),
        entry!(0x0058_bb50, ni_form_array_query_offset(Ptr, u32, u32) -> u32),
        entry!(
            0x0058_dd10,
            bgs_impact_data_update_copy_all_components(Ptr, u32)
        ),
        entry!(0x0058_e3a0, invoke_swap_word(Ptr)),
        entry!(0x0058_ed50, bgsimpactdataset_start_form(Ptr)),
        entry!(0x0058_eeb0, bgsimpactdataset_update_set_impact(u32)),
        entry!(0x0058_f6f0, bgsimpactdataset_query_map_lookup(Ptr, u32, u32) -> u32),
        entry!(0x0058_ffd0, update_form_list(Ptr)),
        entry!(0x0059_0010, update_form_list_2(Ptr, u32)),
        entry!(0x0059_01c0, invoke_base(Ptr, u32)),
        entry!(0x0059_2810, bgs_texture_set_save(Ptr)),
        entry!(0x0059_2f30, bgs_texture_set_get_texture(Ptr, u32, Ptr)),
        entry!(
            0x0059_30e0,
            bgs_texture_set_queue_texture_set(Ptr, u32, u32, u32)
        ),
        entry!(0x0059_ae10, tescaravan_query_card_value(Ptr, Ptr) -> i32),
        entry!(
            0x005a_6b10,
            tesloadscreen_call_member_swap_word_in_place(Ptr)
        ),
        entry!(0x005e_2d20, tes_sound_copy_from_form(Ptr, u32)),
        entry!(0x005e_3600, tes_sound_generate_default_objects()),
        entry!(0x005e_9620, bgsperk_update_frame_bytes(Ptr, u8)),
        entry!(0x005e_a330, bgs_entry_point_perk_entry_init_item(Ptr, Ptr)),
        entry!(0x005e_a560, bgs_entry_point_perk_entry_compare(Ptr, Ptr) -> bool),
        entry!(0x005e_a6b0, bgs_entry_point_perk_entry_save(Ptr)),
        entry!(0x005e_b410, bgsperk_test_offset(Ptr, Ptr) -> bool),
        entry!(0x005e_d5f0, update_offset(Ptr, u32)),
        entry!(0x005e_d8c0, initialize_count(Ptr) -> Ptr),
        entry!(0x005f_64f0, test_form_kind(u32) -> bool),
        entry!(0x005f_67c0, invoke_memset(Ptr)),
        entry!(0x005f_6810, tes_class_save(Ptr)),
        entry!(0x005f_68d0, tesclass_invoke_swap_word(Ptr)),
        entry!(0x005f_6c90, tesclass_invoke_swap_word_2(Ptr)),
        entry!(0x005f_7150, invoke_base_2(Ptr, Ptr)),
        entry!(0x005f_71c0, invoke_buffer_local(Ptr, u32)),
        entry!(0x005f_7a40, tescreature_construct(Ptr)),
        entry!(0x005f_b1e0, tescreature_invoke_base_save_game(Ptr, u32)),
        entry!(
            0x005f_b270,
            tescreature_invoke_base_load_game(Ptr, u32, u32)
        ),
        entry!(0x005f_b330, tescreature_invoke_buffer_flags(Ptr, u32)),
        entry!(
            0x005f_b3b0,
            tescreature_invoke_base_load_game_buffer(Ptr, Ptr)
        ),
        entry!(0x005f_c860, invoke_rank_list(Ptr)),
        entry!(0x005f_cf80, tes_faction_init_item(Ptr)),
        entry!(0x005f_d800, tesfaction_update_form(Ptr, Ptr)),
        entry!(0x005f_e510, tes_idle_form_compare_with_form(Ptr, u32) -> bool),
        entry!(0x0060_1570, tesnpc_initialize_data(Ptr)),
        entry!(0x0060_45f0, bs_face_gen_manager_get_default_base_modulation_texture() -> Ptr),
        entry!(0x0060_55f0, tesnpc_create_biped_anim(Ptr, Ptr) -> Ptr),
        entry!(0x0060_7810, tesnpc_set_stride(Ptr, u32, f32)),
        entry!(0x0060_aeb0, tesnpc_update_operator_new(Ptr, u32)),
        entry!(0x0060_b410, tesnpc_update_vector_size(Ptr, u32, f32)),
        entry!(
            0x0060_b4d0,
            tesnpc_update_vector_size_2(Ptr, u32, u32, u32, Ptr)
        ),
        entry!(0x0060_b820, tesnpc_initialize(Ptr, Ptr, u32) -> Ptr),
        entry!(0x0061_1db0, tesrace_invoke_swap_word(Ptr)),
        entry!(0x0061_6660, tesreputation_invoke_form_save_game(Ptr, u32)),
        entry!(
            0x0061_66a0,
            tesreputation_invoke_form_load_game_buffer(Ptr, u32)
        ),
        entry!(0x0061_6c70, tesresponse_invoke_byte_swap_word(Ptr)),
        entry!(
            0x0061_7400,
            tes_response_get_audio_filename(Ptr, u32, u32, u32, Ptr)
        ),
        entry!(0x0061_9430, testopic_query_form_type_of(Ptr, u32) -> u8),
        entry!(0x0064_4490, construct_3(Ptr, u32, u32)),
        entry!(0x0064_7ba0, initialize_3(Ptr, i32, i32)),
        entry!(0x0064_7bd0, initialize_4(Ptr, u32, u32)),
        entry!(0x0064_8b50, game_play_formulas_get_required_experience_points(i32) -> i32),
        entry!(0x0067_af50, tes_ambush_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_b000, tes_use_item_package_data_save_game(Ptr, Ptr)),
        entry!(0x0067_b590, tes_dialogue_package_data_init_item(Ptr, Ptr)),
        entry!(0x0067_b630, tes_dialogue_package_data_save(Ptr)),
        entry!(0x0067_bb40, tes_eat_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_be40, tes_escort_package_data_compare(Ptr, Ptr) -> bool),
        entry!(0x0067_bec0, tes_escort_package_data_save(Ptr)),
        entry!(0x0067_bf40, tes_follow_package_data_save_game(Ptr, Ptr)),
        entry!(0x0067_c2b0, tes_follow_package_data_save(Ptr)),
        entry!(0x0067_c570, tes_patrol_package_data_save(Ptr)),
        entry!(0x0067_f6c0, package_location_save(Ptr, Ptr)),
        entry!(
            0x0075_9030,
            tes_object_door_door_teleport_player_arrival_callback(Ptr, u32)
        ),
        entry!(0x0085_7aa0, tes_save_load_game_load_numeric_id(Ptr, Ptr, u32) -> bool),
        entry!(0x0085_7bf0, tessaveloadgame_get_shift(Ptr, u32) -> u32),
        entry!(0x0085_7c70, tessaveloadgame_get_shift_2(Ptr, u32) -> u32),
        entry!(0x0085_9120, tes_save_load_game_check_new_reference(Ptr, Ptr, u32) -> u32),
        entry!(0x0085_b170, tessaveloadgame_query_object_entry_at(Ptr, Ptr) -> u32),
        entry!(0x0085_fb40, save_game_file_construct(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(
            0x0085_fe80,
            tessaveloadgame_initialize_file_time_low(Ptr, u32, u32)
        ),
        entry!(0x0086_1610, tessaveloadgame_get_offset(Ptr, u32, u32) -> u32),
        entry!(0x0097_ede0, bgsworldlocation_initialize_count(Ptr) -> Ptr),
    ]
}

// Typed from 0058dda0
/// Impact records without decals ignore differences in their decal payload.
pub fn impact_differs(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = component_cast_to_impact_data(e, form);
    let base = this.addr();
    if other == 0
        || engine_core::typed_call!(
            super::FAMILY,
            0x0048_5270,
            super::tesform::compare_all_components(e, base, other)
        ) != 0
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(e, base + 0x30, other.wrapping_add(0x30), 0x18u32)
    ) != 0
    {
        return true;
    }
    if !engine_core::typed_call!(
        super::FAMILY,
        0x0058_de80,
        super::fields::test_bit_0_at_44_2(e, this)
    ) && engine_core::typed_call!(
        super::FAMILY,
        0x0059_32e0,
        super::methods::test_memcmp(e, this.byte_add(0x54), other.wrapping_add(0x54))
    ) {
        return true;
    }
    [0x48, 0x4c, 0x50]
        .into_iter()
        .any(|offset| e.mem.u32(base + offset) != e.mem.u32(other.wrapping_add(offset)))
}

fn swap_impact(e: &mut Engine, this: Ptr, file: Ptr) {
    if engine_core::typed_call!(
        super::FAMILY,
        0x0040_1680,
        super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
    ) != 0
    {
        engine_core::typed_call!(
            super::FAMILY,
            0x0058_e3a0,
            invoke_swap_word(e, this.byte_add(0x30))
        );
    }
}

fn read_impact_block(e: &mut Engine, this: Ptr, file: Ptr, out: Ptr, size: u16) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, out, 0i32, u32::from(size))
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x0048_61f0,
        super::tesform::load_data(e, this.addr(), file.addr(), out.addr(), size)
    );
}

fn legacy_impact(e: &mut Engine, this: Ptr, file: Ptr) {
    let bytes = e.with_stack(0x38, |e, record| {
        read_impact_block(e, this, file, record, 0x38);
        if engine_core::typed_call!(
            super::FAMILY,
            0x0040_1680,
            super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
        ) != 0
        {
            engine_core::typed_call!(
                super::FAMILY,
                0x0058_e250,
                super::entry_conditions::record_words_0058_e250_invoke_swap_word(e, record)
            );
        }
        e.mem.bytes(record.addr(), 0x38)
    });
    let word = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let float = |i| engine_core::x87::x87_quiet_bits(word(i));
    let data = this.byte_add(0x30);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, data, 0i32, 0x18u32)
    );
    let base = data.addr();
    e.mem.set_u32(base, float(4));
    e.mem.set_u32(base + 4, word(12));
    e.mem.set_u32(base + 8, float(0x28));
    e.mem.set_u32(base + 12, float(0x2c));
    e.mem.set_u32(base + 16, word(0x34));
    let decal = this.addr() + 0x54;
    for (field, source) in [0, 0x14, 0x1c, 0x20, 0x18, 0x24, 8].into_iter().enumerate() {
        let dst = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, decal)
        );
        e.mem
            .set_u32(dst + 4 * low_word(field as u64), float(source));
    }
    let dst = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, decal)
    );
    e.mem.set_u8(dst + 0x1c, bytes[0x11]);
    let dst = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, decal)
    );
    e.mem.set_u8(dst + 0x1d, bytes[0x10]);
    let dst = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, decal)
    );
    e.mem.set_u32(dst + 0x20, word(0x30));
}

// Typed from 0058dea0
/// Versions before 10 combine impact and decal fields in a single DATA block.
pub fn load_impact(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    use super::{
        components, fields, methods, operations, plugin_loading, records, tesform, FAMILY,
    };
    use engine_core::typed_call;
    if typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    ) != 0x5e
    {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, this.addr(), file.addr())
    );
    swap_impact(e, this, file);
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"MODL" | b"MODT" => {
                let model = if this.is_null() {
                    0
                } else {
                    this.addr() + 0x18
                };
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(model),
                        crate::word_as(file)
                    )
                );
            }
            b"EDID" => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        plugin_loading::read_sized_chunk(e, file.cast(), text, 0x200u32)
                    );
                    e.vcall(this.addr(), 0x134, &args![text]);
                });
            }
            b"OBND" => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            b"DATA" => {
                let version = typed_call!(
                    crate::magic::FAMILY,
                    0x0040_3570,
                    crate::magic::alchemy_item::form_version(e, file.cast())
                );
                if version < 10 {
                    legacy_impact(e, this, file);
                } else {
                    read_impact_block(e, this, file, this.byte_add(0x30), 0x18);
                    swap_impact(e, this, file);
                }
            }
            b"DODT" => {
                typed_call!(
                    FAMILY,
                    0x0059_3450,
                    methods::tes_file_invoke_tes_file_get_chunk_data(e, this.byte_add(0x54), file)
                );
            }
            b"DNAM" | b"SNAM" | b"NAM1" => {
                let id = e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), 0);
                    typed_call!(
                        FAMILY,
                        0x0047_27f0,
                        operations::tes_file_get_chunk_data(e, file, slot)
                    );
                    e.mem.u32(slot.addr())
                });
                match &tag.to_le_bytes() {
                    b"DNAM" => typed_call!(
                        crate::ai::FAMILY,
                        0x0067_3400,
                        crate::ai::fields::low_process_set_second_generic_location(
                            e,
                            this,
                            Ptr::new(id)
                        )
                    ),
                    b"SNAM" => typed_call!(
                        FAMILY,
                        0x0058_9f50,
                        records::set_bgs_acoustic_space_e_env_type(e, this, id)
                    ),
                    _ => typed_call!(FAMILY, 0x0058_e430, fields::write_u32_at_50(e, this, id)),
                }
            }
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}
