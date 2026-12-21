use crate::native::Real;
use engine_core::x87::x87_step;

use super::components::{
    component_cast_caravan_card, component_checked_cast, component_game_unavailable,
    component_list_item, component_model_name, component_stage_at,
};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

fn component_compiled_file(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    const P_FILE_INDEX: u32 = 0x21c;
    const STEP: u32 = 4;
    e.mem
        .u32(this.byte_add(P_FILE_INDEX).addr() + (index * STEP))
}

fn component_form_of_type(e: &mut Engine, this: Ptr, form_type: u32) -> u32 {
    const FIELD_4: u32 = 4;
    let form = e.mem.u32(this.addr() + FIELD_4);
    if form != 0 {
        let form = e.mem.u32(this.addr() + FIELD_4);
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == form_type {
return e.mem.u32(this.addr() + FIELD_4);
}
    }
    0
}

fn component_new_container_object(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0xc;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_18b0,
            crate::forms::lifecycle::tescontainer_construct(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    }
}

fn component_add_to_list(e: &mut Engine, container: u32, item: u32) -> u32 {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        let head = super::record_values::component_list_head(e, container);
        crate::forms::unplaced_a_005::prepend(e, head, slot);
        e.mem.u32(slot.addr())
    })
}

fn component_model_of(e: &mut Engine, form: u32) -> u32 {
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_MODEL_TYPE: u32 = 0x0118_31e8;
    const TES_OBJECT_REFR_TYPE: u32 = 0x0118_41cc;
    let model = component_checked_cast(e, form, TES_FORM_TYPE, TES_MODEL_TYPE);
    if model != 0 {
        return model;
    }
    let reference = component_checked_cast(e, form, TES_FORM_TYPE, TES_OBJECT_REFR_TYPE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1010,
        crate::forms::components::tes_biped_model_form_get_world_tes_model(
            e,
            crate::word_as(form),
            crate::word_as(reference)
        )
    )
}

fn component_save_list_ids(e: &mut Engine, mut node: u32) {
    const CHUNK_SPLO: u32 = 0x4f4c_5053;
    while node != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let form = e.mem.u32(item);
        if form == 0 {
            break;
        }
        if !(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0044_0d80,
            engine_core::typed::leaf::form_flag_20(e, form)
        )) {
            let id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, form)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5910,
                crate::forms::tesform::add_chunk_word(
                    e,
                    crate::word_as(CHUNK_SPLO),
                    crate::word_as(id)
                )
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

fn component_copy_items(e: &mut Engine, mut from: u32, to: u32) {
    const FRAME_BYTES: u32 = 4;
    while from != 0 {
        let item = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, from)
        );
        let value = e.mem.u32(item);
        if value != 0 {
            e.with_stack(FRAME_BYTES, |e, slot| {
                e.mem.set_u32(slot.addr(), value);
                crate::forms::unplaced_a_005::prepend(e, to, slot);
            });
        }
        from = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, from)
        );
    }
}

fn component_list_holds(e: &mut Engine, mut node: u32, item: u32) -> bool {
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == item {
            return true;
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    false
}

fn component_attached_word(e: &mut Engine, object: Ptr) -> u32 {
    let pointed = engine_core::typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
    );
    if pointed == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(pointed))
    )
}

fn component_new_list_node(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 8;
    let node = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
    )
    .addr();
    if node == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(node))
    )
    .addr()
}

fn component_first_item(e: &mut Engine, this: Ptr) -> u32 {
    let node = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    if node == 0 {
        return 0;
    }
    crate::forms::tesform::list_item(e, node)
}

fn component_insert_group(e: &mut Engine, this: u32, item: u32, parent: u32, text: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const FIELD_20: u32 = 0x20;
    const VALUE: u32 = 5;
    const FIELD_24: u32 = 0x24;
    let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
    e.mem.set_u32(item + FIELD_18, shown);
    e.mem.set_u32(item + FIELD_20, VALUE);
    e.mem.set_u32(item + FIELD_24, VALUE);
    e.mem.set_u32(item, parent);
    super::file_records::component_insert_item(e, this, item)
}

fn component_set_constructible_object_vtables(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_45a4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_458c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_4568;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_4548;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_4534;
    const FIELD_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_4514;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_4500;
    const FIELD_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_44ec;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_9: u32 = 0x0102_44d8;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_10: u32 = 0x0102_44c4;
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_74, VTABLE_6),
        (FIELD_7C, VTABLE_7),
        (FIELD_84, VTABLE_8),
        (FIELD_8C, VTABLE_9),
        (FIELD_9C, VTABLE_10),
    ] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
}

fn component_set_bounded_float(
    e: &mut Engine,
    this: Ptr,
    value: f32,
    offset: u32,
    low: bool,
    high: u32,
) -> bool {
    let loaded = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    )));
    // Not `loaded <= high`: a NaN refuses too.
    if !low
        || !matches!(
            loaded.partial_cmp(&e.mem.f64(high)),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    {
        return false;
    }
    e.mem.set_u32(
        this.addr() + offset,
        engine_core::x87::x87_quiet_bits(value.to_bits()),
    );
    true
}

fn component_differs_unless_cast(e: &mut Engine, this: Ptr, other: u32, to: u32) -> bool {
    const RECORD: u32 = 0x0118_3028;
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(RECORD),
            crate::word_as(to),
            0u32
        )
    );
    if cast == 0 {
        return true;
    }
    (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(cast)
        )
    ) != 0)
}

fn component_store_arma_vtables(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_a31c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_a304;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_a2f0;
    const FIELD_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_a2d8;
    const FIELD_58: u32 = 0x58;
    const VTABLE_5: u32 = 0x0102_a2b8;
    const FIELD_60: u32 = 0x60;
    const VTABLE_6: u32 = 0x0102_a2a4;
    const FIELD_68: u32 = 0x68;
    const VTABLE_7: u32 = 0x0102_a28c;
    const FIELD_70: u32 = 0x70;
    const VTABLE_8: u32 = 0x0102_a278;
    const FIELD_14C: u32 = 0x14c;
    const VTABLE_9: u32 = 0x0102_a264;
    const FIELD_154: u32 = 0x154;
    const VTABLE_10: u32 = 0x0102_a250;
    const FIELD_15C: u32 = 0x15c;
    const VTABLE_11: u32 = 0x0102_a23c;
    const FIELD_164: u32 = 0x164;
    const VTABLE_12: u32 = 0x0102_a228;
    const FIELD_16C: u32 = 0x16c;
    const VTABLE_13: u32 = 0x0102_a214;
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_48, VTABLE_4),
        (FIELD_58, VTABLE_5),
        (FIELD_60, VTABLE_6),
        (FIELD_68, VTABLE_7),
        (FIELD_70, VTABLE_8),
        (FIELD_14C, VTABLE_9),
        (FIELD_154, VTABLE_10),
        (FIELD_15C, VTABLE_11),
        (FIELD_164, VTABLE_12),
        (FIELD_16C, VTABLE_13),
    ] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
}

fn component_resolve_sound(e: &mut Engine, this: Ptr, offset: u32, warning: u32) {
    const FRAME_BYTES: u32 = 4;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const SOUND_TYPE: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    let base = this.addr();
    let loaded = e.mem.u32(base + offset);
    if loaded == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), loaded);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let sound = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(SOUND_TYPE),
            0u32
        )
    );
    e.mem.set_u32(base + offset, sound);
    if e.mem.u32(base + offset) != 0 {
        return;
    }
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    let name = e.vcall(base, SLOT, &args![]).u32();
    e.call(0x005b_5e40, &args![warning, id, name, form_id]);
}

pub(super) fn component_as_tree(e: &mut Engine, other: u32) -> u32 {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_OBJECT_TREE: u32 = 0x0118_6060;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_TREE),
            0u32
        )
    )
}

fn component_float_less_mod_effect(e: &mut Engine, this: Ptr, value: f32, with_mod: bool) -> f32 {
    const ARGUMENT: u32 = 3;
    if !with_mod {
        return value;
    }
    let effect = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_cf60, crate::forms::inventory_updates::tes_object_weap_get_mod_effect_value(e, crate::word_as(this), crate::word_as(ARGUMENT), crate::word_as(0u32)); words this, ARGUMENT, 0u32);
    let reduced = crate::native::to_float(f64::from(value) - f64::from(effect));
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, 0.0f32, crate::word_as(reduced))
    )
}

fn component_resolve_sound_2(e: &mut Engine, this: Ptr, field: u32, message: u32) {
    const FRAME_BYTES: u32 = 4;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const TES_SOUND_TYPE: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    let id = e.mem.u32(this.addr() + field);
    if id == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), id);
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
                crate::word_as(local),
                crate::word_as(file)
            )
        );
        let id = e.mem.u32(local.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let sound = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TES_FORM_TYPE),
                crate::word_as(TES_SOUND_TYPE),
                0u32
            )
        );
        e.mem.set_u32(this.addr() + field, sound);
        if (e.mem.u32(this.addr() + field)) == 0 {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let name = e.vcall(this.addr(), SLOT, &args![]).u32();
            let id = e.mem.u32(local.addr());
            e.call(0x005b_5e40, &args![message, id, name, form_id]);
        }
    });
}

fn component_new_node(e: &mut Engine) -> u32 {
    const ARGUMENT: u32 = 0xac;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, crate::word_as(block), 0u32)
    )
    .addr()
}

fn component_resolve_member(
    e: &mut Engine,
    this: Ptr,
    offset: u32,
    target_type: u32,
    warning: u32,
) {
    const FRAME_BYTES: u32 = 4;
    const TES_FORM_TYPE: u32 = 0x0118_3028;
    const SLOT: u32 = 0x130;
    let base = this.addr();
    let loaded = e.mem.u32(base + offset);
    if loaded == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), loaded);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let cast = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TES_FORM_TYPE),
            crate::word_as(target_type),
            0u32
        )
    );
    e.mem.set_u32(base + offset, cast);
    if e.mem.u32(base + offset) != 0 {
        return;
    }
    let form_id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, this)
    );
    let name = e.vcall(base, SLOT, &args![]).u32();
    e.call(0x005b_5e40, &args![warning, id, name, form_id]);
}

fn component_resolve_sound_3(e: &mut Engine, this: Ptr, offset: u32) {
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_SOUND: u32 = 0x0118_32fc;
    const SLOT: u32 = 0x130;
    const MISSING_SOUND_FORMAT: u32 = 0x0103_4428;
    let base = this.addr();
    let stored = e.mem.u32(base + offset);
    if stored == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), stored);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let sound = engine_core::typed_call!(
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
    e.mem.set_u32(base + offset, sound);
    if e.mem.u32(base + offset) == 0 {
        let form_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        let name = e.vcall(base, SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![MISSING_SOUND_FORMAT, id, name, form_id]);
    }
}

fn component_resolve_entry_form(
    e: &mut Engine,
    this: Ptr,
    owner: Ptr,
    target: u32,
    named_warning: u32,
    id_warning: u32,
) {
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const SLOT: u32 = 0x130;
    if (e.mem.u32(this.addr() + FIELD_8)) == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, local| {
        let id = e.mem.u32(this.addr() + FIELD_8);
        e.mem.set_u32(local.addr(), id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(owner), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(
                e,
                crate::word_as(local),
                crate::word_as(file)
            )
        );
        e.mem.u32(local.addr())
    });
    let found = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let form = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(found),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    );
    e.mem.set_u32(this.addr() + FIELD_8, form);
    if form != 0 {
        return;
    }
    if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
        let editor_id = e.vcall(owner.addr(), SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![named_warning, id, editor_id]);
    } else {
        let owner_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, owner)
        );
        e.call(0x005b_5e40, &args![id_warning, id, owner_id]);
    }
}

fn component_float_differs(e: &mut Engine, this: u32, other: u32, offset: u32) -> bool {
    let mine = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this + offset),
    )));
    let theirs = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(other + offset),
    )));
    theirs != mine
}

fn component_swap_words(e: &mut Engine, at: u32, count: u32) {
    const VALUE: u32 = 4;
    for i in 0..count {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at + VALUE * i), 0u32)
        );
    }
}

fn component_swap_shorts(e: &mut Engine, at: u32, count: u32) {
    const VALUE: u32 = 2;
    for i in 0..count {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(at + VALUE * i), 0u32)
        );
    }
}

fn component_resolve(e: &mut Engine, this: Ptr, offset: u32, target: u32, format: u32) {
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const SLOT: u32 = 0x130;
    let id = e.mem.u32(this.addr() + offset);
    if id == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let id = e.mem.u32(slot.addr());
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let cast = engine_core::typed_call!(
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
        );
        e.mem.set_u32(this.addr() + offset, cast);
        if (e.mem.u32(this.addr() + offset)) == 0 {
            let own_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let text = e.vcall(this.addr(), SLOT, &args![]).u32();
            let id = e.mem.u32(slot.addr());
            e.call(0x005b_5e40, &args![format, id, text, own_id]);
        }
    });
}

fn component_resolve_form(e: &mut Engine, this: Ptr, offset: u32) {
    const FRAME_BYTES: u32 = 4;
    const SLOT: u32 = 0x130;
    const MISSING_FORM_FORMAT: u32 = 0x0104_8a58;
    let base = this.addr();
    let stored = e.mem.u32(base + offset);
    if stored == 0 {
        return;
    }
    let id = e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), stored);
        let file = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        e.mem.u32(slot.addr())
    });
    let form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    e.mem.set_u32(base + offset, form);
    if e.mem.u32(base + offset) == 0 {
        let form_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        let name = e.vcall(base, SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![MISSING_FORM_FORMAT, id, name, form_id]);
    }
}

fn component_add_to_kind_list(e: &mut Engine, lists: u32, form: u32) {
    const FRAME_BYTES: u32 = 4;
    const STRIDE: u32 = 8;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        let kind = engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_1b60,
            crate::pathing::navmesh::info_mesh(e, crate::word_as(form))
        );
        let list = lists.wrapping_add(kind.wrapping_mul(STRIDE));
        crate::forms::unplaced_a_005::prepend(e, list, slot);
    });
}

fn component_update_model_properties(e: &mut Engine, model: u32) {
    const FRAME_BYTES: u32 = 0x10;
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(model))
    );
    e.with_stack(FRAME_BYTES, |e, data| {
engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(model), crate::word_as(data)));
});
}

fn component_update_node(e: &mut Engine, node: u32) {
    const FRAME_BYTES: u32 = 0x10;
    e.with_stack(FRAME_BYTES, |e, data| {
engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(data), 0.0f32, 0u8, 0u8); words data, 0.0f32, 0u32, 0u32);
engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data)));
});
}

fn component_refresh_properties_and_update(e: &mut Engine, node: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    component_update_node(e, node);
}

fn component_clear_stage_items(e: &mut Engine, this: Ptr) {
    let mut node = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(this))
    );
    while node != 0 {
        let stage = component_list_item(e, node);
        if stage != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0067_fdb0, crate::forms::schedule::set_day_of_week(e, crate::word_as(stage), 0u8); words stage, 0u32);
            let mut entry_node = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(stage))
            );
            while entry_node != 0 {
                let entry = component_list_item(e, entry_node);
                let object = if entry != 0 {
                    engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x008d_8520,
                        engine_core::typed::leaf::word_at_68(e, entry)
                    )
                } else {
                    0u32
                };
                if object != 0 {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0040_7800,
                        crate::ai::fields::middle_high_process_set_saved_acquire_object(
                            e,
                            crate::word_as(entry),
                            engine_core::Ptr::new(0)
                        )
                    );
                    engine_core::typed_call!(
                        crate::interface::FAMILY,
                        0x007b_3fa0,
                        crate::interface::methods::racesexmenu_destruct_2(
                            e,
                            crate::word_as(object),
                            1u32
                        )
                    );
                }
                entry_node = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0072_6070,
                    engine_core::typed::leaf::word_at_4(e, entry_node)
                );
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

pub(super) fn component_change_flags_have(e: &mut Engine, buffer: Ptr, mask: u32) -> bool {
    const FRAME_BYTES: u32 = 4;
    const MASK: u32 = 0xff;
    e.with_stack(FRAME_BYTES, |e, local| {
let flags = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8110, crate::extra_data::classes::save_kind_to(e, crate::word_as(buffer), crate::word_as(local)));
(engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(flags), crate::word_as(mask)); registers flags, mask).u32() & MASK) != 0
})
}

fn component_at(this: Ptr, index: i32) -> u32 {
    const STRIDE: u32 = 4;
    const STEP: u32 = 0x4fc;
    this.addr()
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
}

fn component_find_by_form_id(e: &mut Engine, list: u32, id: u32) -> u32 {
    let mut node = list;
    while node != 0 {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(data) == 0 {
            break;
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let element = e.mem.u32(data);
        if (engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, element)
        )) == id
        {
            let data = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            return e.mem.u32(data);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    0
}

fn component_add_form(e: &mut Engine, list: u32, form: u32) {
    const FRAME_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, slot| {
        e.mem.set_u32(slot.addr(), form);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
    });
}

fn component_part_address(
    this: Ptr,
    base: u32,
    stride: u32,
    size: u32,
    count: i32,
    sex: i32,
    part: i32,
) -> Ptr {
    if (part < 0) || (part >= count) {
        return Ptr::<()>::NULL;
    }
    Ptr::<()>::new(
        this.addr()
            .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(stride))
            .wrapping_add(base)
            .wrapping_add((u32::from_ne_bytes(part.to_ne_bytes())).wrapping_mul(size)),
    )
}

fn component_texture(this: Ptr, sex: u32, index: i32) -> u32 {
    const STRIDE: u32 = 0x24;
    const STEP: u32 = 0x2f0;
    const STRIDE_2: u32 = 0xc;
    this.addr()
        .wrapping_add(sex.wrapping_mul(STRIDE))
        .wrapping_add(STEP)
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE_2))
}

fn component_last_template(e: &mut Engine, npc: u32) -> u32 {
    let mut form = npc;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_44c0,
        crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(npc))
    )
    .addr()
        != 0
    {
        form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_44c0,
            crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(npc))
        )
        .addr();
        while (form != 0)
            && (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_44c0,
                crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(form))
            )
            .addr()
                != 0)
        {
            form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0060_44c0,
                crate::forms::methods::tesnpc_address_of_p_face_npc(e, crate::word_as(form))
            )
            .addr();
        }
    }
    form
}

fn component_setting_float(e: &mut Engine, setting: u32) -> f64 {
    let value = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(value),
    )))
}

fn component_x87_compare(st0: f64, operand: f64) -> u8 {
    const VALUE: u8 = 0x45;
    const VALUE_2: u8 = 0x40;
    if st0.is_nan() || operand.is_nan() {
        VALUE
    } else if st0 > operand {
        0
    } else if st0 < operand {
        1
    } else {
        VALUE_2
    }
}

fn component_setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let at = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    e.mem.u32(at)
}

fn component_grow_factor_first(e: &mut Engine, out: u32, factor: u32, setting: u32) {
    let value = component_setting_bits(e, setting);
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(factor),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(value)))
    .wide();
    let product = (crate::native::Main24::narrow(product)
        * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(out))))
    .wide();
    let sum = (crate::native::Main24::narrow(product)
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(out))))
    .wide();
    e.mem.set_u32(out, crate::native::to_float(sum).to_bits());
}

pub(super) fn component_scaled_term(e: &mut Engine, from: u32, factor: u32, setting: u32) -> f64 {
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(from)),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(factor)))
    .wide();
    let value = component_setting_bits(e, setting);
    (crate::native::Main24::narrow(f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value,
    )))) * crate::native::Main24::narrow(product))
    .wide()
}

pub(super) fn component_add_terms(e: &mut Engine, out: u32, first: f64, second: f64) {
    let sum = (crate::native::Main24::narrow(second) + crate::native::Main24::narrow(first)).wide();
    let sum = (crate::native::Main24::narrow(sum)
        + crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(out))))
    .wide();
    e.mem.set_u32(out, crate::native::to_float(sum).to_bits());
}

fn component_factor_term(e: &mut Engine, from: u32, factor: u32, setting: u32) -> f64 {
    let value = component_setting_bits(e, setting);
    let product = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(factor),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(value)))
    .wide();
    (crate::native::Main24::narrow(product)
        * crate::native::Main24::narrow(engine_core::x87::x87_m32(e.mem.u32(from))))
    .wide()
}

fn component_construct(e: &mut Engine, this: Ptr, reference: u32) -> Ptr {
    const FIELD_8: u32 = 8;
    const ZERO_POINT: u32 = 0x011f_426c;
    const COUNT: u32 = 3;
    const VALUE: u32 = 4;
    const FIELD_4: u32 = 4;
    const SLOT: u32 = 0xf4;
    const FIELD_18: u32 = 0x18;
    const RECORD_COUNTER: u32 = 0x011d_60cc;
    const FIELD_14: u32 = 0x14;
    const FRAME_BYTES: u32 = 4;
    const RECORD_LIST: u32 = 0x011d_6124;
    let base = this.addr();
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0068_15c0,
        engine_core::typed::leaf::same_word(e, base + FIELD_8)
    );
    e.mem.set_u32(base, reference);
    let source = if e.mem.u32(base) != 0 {
        let stored = e.mem.u32(base);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(stored))
        )
        .addr()
    } else {
        ZERO_POINT
    };
    for word in 0..COUNT {
        let value = e.mem.u32(source + VALUE * word);
        e.mem.set_u32((base + FIELD_8) + VALUE * word, value);
    }
    e.mem.set_u32(base + FIELD_4, 0);
    let process = if e.mem.u32(base) != 0 {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x008d_8520,
            engine_core::typed::leaf::word_at_68(e, reference)
        )
    } else {
        0u32
    };
    if process != 0 {
        let stored = e.mem.u32(base);
        let answer = e.vcall(process, SLOT, &args![stored]).u32();
        e.mem.set_u32(base + FIELD_4, answer);
    }
    e.mem.set_u32(base + FIELD_18, 0);
    let number = e.mem.u32(RECORD_COUNTER);
    e.mem.set_u32(base + FIELD_14, number);
    let next = e.mem.u32(RECORD_COUNTER).wrapping_add(1);
    e.mem.set_u32(RECORD_COUNTER, next);
    e.with_stack(FRAME_BYTES, |e, local| {
        e.mem.set_u32(local.addr(), base);
        crate::forms::unplaced_a_005::prepend(e, RECORD_LIST, local);
    });
    this
}

fn component_object_value(e: &mut Engine, object: u32) -> i32 {
    let address = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(object))
    );
    e.mem.i32(address)
}

fn component_lookup_and_cast(e: &mut Engine, id: u32, target: u32) -> Ptr {
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    let found = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(found),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(target),
            0u32
        )
    ))
    .ptr::<()>()
}

fn component_report_missing(
    e: &mut Engine,
    owner: Ptr,
    id: u32,
    named_format: u32,
    id_format: u32,
) {
    const SLOT: u32 = 0x130;
    if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
        let name = e.vcall(owner.addr(), SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![named_format, id, name]);
    } else {
        let owner_id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, owner)
        );
        e.call(0x005b_5e40, &args![id_format, id, owner_id]);
    }
}

// Typed from 004016a0
pub fn update_allocate_pointer_array(e: &mut Engine, form: Ptr) {
    const SORTED_FORM_COUNT: u32 = 0x011c_3180;
    const SORTED_FORMS: u32 = 0x011c_3184;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let new_count = e.mem.u32(SORTED_FORM_COUNT).wrapping_add(1).to_le_bytes()[0];
    let array = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_24e0,
        crate::forms::unplaced_a_001::alloc_zeroed_word_array(e, u32::from(new_count))
    );
    let mut written = 0u32;
    let mut inserted = false;
    let mut index = 0u32;
    while index < e.mem.u32(SORTED_FORM_COUNT) {
        let own_key = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(form))
        );
        let forms = e.mem.u32(SORTED_FORMS);
        let other = e.mem.u32(forms.wrapping_add(index.wrapping_mul(STRIDE)));
        let other_key = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(other))
        );
        if (e.mem.u32(own_key) > e.mem.u32(other_key)) && (!inserted) {
            e.mem.set_u32(
                array.wrapping_add(written.wrapping_mul(STRIDE)),
                form.addr(),
            );
            written = written.wrapping_add(1);
            inserted = true;
        }
        let forms = e.mem.u32(SORTED_FORMS);
        let entry = e.mem.u32(forms.wrapping_add(index.wrapping_mul(STRIDE)));
        e.mem
            .set_u32(array.wrapping_add(written.wrapping_mul(STRIDE)), entry);
        written = written.wrapping_add(1);
        index += FIELD_1;
    }
    if !inserted {
        e.mem.set_u32(
            array.wrapping_add(written.wrapping_mul(STRIDE)),
            form.addr(),
        );
    }
    let old = e.mem.u32(SORTED_FORMS);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(old))
    );
    e.mem.set_u32(SORTED_FORM_COUNT, u32::from(new_count));
    e.mem.set_u32(SORTED_FORMS, array);
}

// Typed from 00462dc0
pub fn tesdatahandler_update_offset(
    e: &mut Engine,
    this: Ptr,
    buffer: Ptr,
    size: u32,
    components: Ptr,
    component_count: u32,
) -> u32 {
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    let read = e.mem.u32(this.addr() + FIELD_8);
    let count = e
        .call(
            read,
            &args![this, buffer, size, components, component_count],
        )
        .u32();
    let position = e.mem.u32(this.addr() + FIELD_4);
    e.mem
        .set_u32(this.addr() + FIELD_4, position.wrapping_add(count));
    count
}

// Typed from 00465010
pub fn tes_data_handler_get_compiled_file(e: &mut Engine, this: Ptr, index: i32) -> Ptr {
    const LAST_COMPILED_FILE: i32 = 0xfe;
    if !((0..=LAST_COMPILED_FILE).contains(&index)) {
        return Ptr::<()>::NULL;
    }
    Ptr::<()>::new(component_compiled_file(
        e,
        this,
        u32::from_ne_bytes(index.to_ne_bytes()),
    ))
}

// Typed from 00472150
pub fn tes_file_next_form(e: &mut Engine, this: Ptr, skip_flagged: u8) -> bool {
    const M_CURRENTFORM: u32 = 0x240;
    const RECORD_TAG: u32 = 0x0118_7020;
    const RECORD_TAG_2: u32 = 0x0118_73c8;
    const FLAGS: u32 = 8;
    const RECORD_FLAG_SKIPPED_BY_NEXT_FORM: u32 = 0x1000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3960,
        crate::forms::methods::tesfile_clear(e, crate::word_as(this))
    );
    let mut read = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_21d0, crate::forms::plugin_loading::advance_header(e, crate::word_as(this)); inline)).bool();
    let form = this.byte_add(M_CURRENTFORM);
    while (((read && (skip_flagged != 0)) && e.mem.u32(form.addr()) != e.mem.u32(RECORD_TAG))
        && e.mem.u32(form.addr()) != e.mem.u32(RECORD_TAG_2))
        && ((e.mem.u32(form.byte_add(FLAGS).addr()) & RECORD_FLAG_SKIPPED_BY_NEXT_FORM) != 0)
    {
        read = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_21d0, crate::forms::plugin_loading::advance_header(e, crate::word_as(this)); inline)).bool();
    }
    read
}

// Typed from 00474a00
pub fn query_argument(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x29;
    component_form_of_type(e, this, ARGUMENT)
}

// Typed from 00474a40
pub fn query_argument_2(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x55;
    component_form_of_type(e, this, ARGUMENT)
}

// Typed from 00475220
pub fn destruct(e: &mut Engine, this: Ptr) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    const FIELD_10: u32 = 0x10;
    let base = this.addr();
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(base + FIELD_4)) {
        let array = e.mem.u32(base + FIELD_8);
        let element = e.mem.u32(array.wrapping_add(index.wrapping_mul(STRIDE)));
        if element != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_52e0,
                crate::forms::destroy::run_scalar_deleting_destructor_3(
                    e,
                    crate::word_as(Ptr::<()>::new(element)),
                    1u32
                )
            );
        }
        index += FIELD_1;
    }
    let array = e.mem.u32(base + FIELD_8);
    engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(array))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_cbf0,
        crate::cell_refs::queue::task_pointer_release(e, crate::word_as(base + FIELD_10))
    );
}

// Typed from 00475a00
pub fn bgs_destructible_object_form_has_valid_stages(e: &mut Engine, this: Ptr) -> bool {
    const P_DATA: u32 = 4;
    const C_NUM_STAGES: u32 = 4;
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    const P_EXPLOSION: u32 = 8;
    const P_DEBRIS: u32 = 0xc;
    const FIELD_1: u32 = 1;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if data.is_null() {
        return false;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr())) {
        let stage = component_stage_at(e, data, index);
        if (!stage.is_null())
            && ((((!((Ptr::<()>::new(e.mem.u32(stage.byte_add(P_REPLACEMENT_MODEL).addr())))
                .is_null()))
                || (!((Ptr::<()>::new(e.mem.u32(stage.byte_add(P_EXPLOSION).addr()))).is_null())))
                || (!((Ptr::<()>::new(e.mem.u32(stage.byte_add(P_DEBRIS).addr()))).is_null())))
                || engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_5a90,
                    crate::forms::records::stage_disable_object_set(e, crate::word_as(stage))
                ))
        {
            return true;
        }
        index += FIELD_1;
    }
    false
}

// Typed from 00477640
pub fn bgs_destructible_object_form_queue_files(
    e: &mut Engine,
    this: Ptr,
    arg1: u32,
    arg2: u32,
    arg3: u32,
) {
    const P_DATA: u32 = 4;
    const C_NUM_STAGES: u32 = 4;
    const P_REPLACEMENT_MODEL: u32 = 0x14;
    const GLOBAL: u32 = 0x011c_3b3c;
    const P_EXPLOSION: u32 = 8;
    const FIELD_64: u32 = 0x64;
    const SLOT: u32 = 0x10;
    const P_DEBRIS: u32 = 0xc;
    const FIELD_18: u32 = 0x18;
    const FIELD_1: u32 = 1;
    let data = Ptr::<()>::new(e.mem.u32(this.byte_add(P_DATA).addr()));
    if data.is_null() {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u8(data.byte_add(C_NUM_STAGES).addr())) {
        let stage = component_stage_at(e, data, index);
        let model = Ptr::<()>::new(e.mem.u32(stage.byte_add(P_REPLACEMENT_MODEL).addr()));
        if !model.is_null() {
            let lod = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_c6b0,
                crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(arg1))
            );
            let queue = e.mem.u32(GLOBAL);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3d30, crate::cell_refs::reference_queries::model_loader_queue_model(e, crate::word_as(queue), crate::word_as(model), crate::word_as(arg2), crate::word_as(arg3), crate::word_as(lod), crate::word_as(1u32), crate::word_as(0u32), crate::word_as(0u32)); words queue, model, arg2, arg3, lod, 1u32, 0u32, 0u32);
        }
        let stage = component_stage_at(e, data, index);
        let explosion = Ptr::<()>::new(e.mem.u32(stage.byte_add(P_EXPLOSION).addr()));
        if !explosion.is_null() {
            e.vcall(explosion.addr() + FIELD_64, SLOT, &args![arg2, arg3]);
        }
        let stage = component_stage_at(e, data, index);
        let debris = Ptr::<()>::new(e.mem.u32(stage.byte_add(P_DEBRIS).addr()));
        if !debris.is_null() {
            e.vcall(debris.addr() + FIELD_18, SLOT, &args![arg2, arg3]);
        }
        index += FIELD_1;
    }
}

// Typed from 00477d10
pub fn bgsdestructibleobjectform_invoke_get_extra_list(e: &mut Engine, reference: Ptr) {
    const NO_HEALTH: u32 = 0x0101_a6b0;
    const SLOT: u32 = 0x1d0;
    const GLOBAL: u32 = 0x011d_df38;
    const SLOT_2: u32 = 0x1cc;
    const GLOBAL_2: u32 = 0x011d_ea10;
    const SLOT_3: u32 = 0xc;
    const SLOT_4: u32 = 0x10;
    const DESTRUCTIBLE_OBJECTS: u32 = 0x011c_4104;
    const GLOBAL_3: u32 = 0x011f_1958;
    if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_2370, crate::cell_refs::fields::tes_test_bit_24_at_8(e, crate::word_as(reference)); registers reference).u8() == 0 {
return;
}
    let form = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x007a_f430,
        engine_core::typed::leaf::word_at_20(e, reference)
    );
    let _component = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(Ptr::<()>::new(form))); inline))
        .ptr::<()>();
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let health = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b6b0,
        crate::extra_data::setters::object_health(e, crate::word_as(list))
    );
    let no_health = e.mem.f64(NO_HEALTH);
    if f64::from(health) == no_health {
        return;
    }
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_b7c0,
        crate::extra_data::setters::remove_object_health(e, crate::word_as(list))
    );
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0047_7ba0, crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference)); registers reference).u8() != 0 {
engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4650, crate::forms::tesform::set_flag_800000(e, crate::word_as(reference), false); words reference, 0u32);
}
    let list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let model_swap = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e250,
        crate::extra_data::more_setters::model_swap(e, crate::word_as(list))
    );
    if model_swap != 0 {
        let list = engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(reference)
            )
        );
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e280,
            crate::extra_data::more_setters::remove_model_swap(e, crate::word_as(list))
        );
        if e.vcall(reference.addr(), SLOT, &args![]).u32() != 0 {
            let swap_flags = e.mem.u32(GLOBAL);
            let saved = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_23f0, crate::forms::inventory_updates::tesdatahandler_clear(e, crate::word_as(swap_flags), crate::word_as(0u32)); words swap_flags, 0u32);
            e.vcall(reference.addr(), SLOT_2, &args![0u32, 1u32]);
            {
                let word_1 = u32::from(saved);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0046_23f0, crate::forms::inventory_updates::tesdatahandler_clear(e, crate::word_as(swap_flags), crate::word_as(word_1)); words swap_flags, word_1)
            };
            let word = engine_core::typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
            );
            let swap_object = e.mem.u32(GLOBAL_2);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1ef0, crate::cell_refs::scene::load_reference(e, crate::word_as(swap_object), crate::word_as(reference), crate::word_as(word), 0u32, 0u8); words swap_object, reference, word, 0u32, 0u32);
            if e.vcall(reference.addr(), SLOT, &args![]).u32() != 0 {
                let root = e.vcall(reference.addr(), SLOT, &args![]).u32();
                let container = if root != 0 {
                    e.vcall(root, SLOT_3, &args![]).u32()
                } else {
                    0u32
                };
                let collision = if container != 0 {
                    e.vcall(container, SLOT_4, &args![]).u32()
                } else {
                    0u32
                };
                if collision != 0 {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_6ab0,
                        crate::forms::operations::bgsdestructibleobjectform_update_offset(
                            e,
                            crate::word_as(Ptr::<()>::new(collision))
                        )
                    );
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_a270, crate::havok::display_streams::bhk_world_activate(e, crate::word_as(root), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(0u32)); words root, 1u32, 1u32, 0u32);
            }
        }
    } else {
        if e.vcall(reference.addr(), SLOT, &args![]).u32() != 0 {
            let node = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0043_fcd0,
                crate::dispatch::scene::reference_3d(e, crate::word_as(reference))
            )
            .addr();
            engine_core::typed_call!(crate::forms::FAMILY, 0x0047_6ec0, crate::forms::impact_records::bgs_destructible_object_form_update_damage_stage_nodes(e, crate::word_as(Ptr::<()>::new(node)), crate::word_as(0u8)); inline);
        }
    }
    if u8::from(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0044_0da0,
        engine_core::typed::leaf::form_flag_800(e, reference)
    )) != 0
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_3f40,
            crate::cell_refs::object_refr_p4::fn_00573f40(e, crate::word_as(reference))
        );
    }
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(DESTRUCTIBLE_OBJECTS),
            crate::word_as(reference)
        )
    );
    let threat_source = e.mem.u32(GLOBAL_3);
    let threat_map = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(threat_source))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009a_51e0,
        crate::ai::combat_threat_map::remove_threat(
            e,
            crate::word_as(threat_map),
            crate::word_as(reference)
        )
    );
}

// Typed from 00481190
pub fn tes_biped_model_form_get_icon_ov2(e: &mut Engine, this: Ptr, sex: u32) -> u32 {
    const MODEL_SIZE_SHIFT: u32 = 5;
    const FIRST_MODEL: u32 = 0x4c;
    const GET_ICON: u32 = 0x14;
    let mut sex = sex;
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(MODEL_SIZE_SHIFT))
        .wrapping_add(FIRST_MODEL);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0)
        && (sex == 1)
    {
        sex = 0;
    }
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(MODEL_SIZE_SHIFT))
        .wrapping_add(FIRST_MODEL);
    e.vcall(model, GET_ICON, &args![]).u32()
}

// Typed from 004811e0
pub fn tes_biped_model_form_get_biped_model(e: &mut Engine, this: Ptr, sex: u32) -> u32 {
    const STEP: u32 = 5;
    const STEP_2: u32 = 0xc;
    const SLOT: u32 = 0x14;
    let mut sex = sex;
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2);
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(model))
    ) == 0)
        && (sex == 1)
    {
        sex = 0;
    }
    let model = this
        .addr()
        .wrapping_add(sex.wrapping_shl(STEP))
        .wrapping_add(STEP_2);
    e.vcall(model, SLOT, &args![]).u32()
}

// Typed from 00481a90
pub fn tescontainer_update_in_order(e: &mut Engine, this: Ptr, source: Ptr) {
    if source.is_null() {
        return;
    }
    let item = component_new_container_object(e);
    e.inline_helper()
        .call(0x0048_1540, &args![Ptr::<()>::new(item), source]);
    component_add_to_list(e, this.addr(), item);
}

// Typed from 00488d70
pub fn tes_leveled_list_load_game(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_14: u32 = 0x14;
    const FRAME_BYTES_2: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const ARGUMENT: u32 = 2;
    const ARGUMENT_2: u32 = 4;
    const MINUS_ONE: u32 = 0x0101_a6b0;
    const ARGUMENT_3: u32 = 0xc;
    const SLOT: u32 = 4;
    const FIELD_1: u32 = 1;
    let ok = e.with_stack(FRAME_BYTES, |e, scratch| {
let object = engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_8110, crate::extra_data::classes::save_kind_to(e, crate::word_as(buffer), crate::word_as(scratch)));
engine_core::typed_call!(crate::extra_data::FAMILY, 0x0042_80f0, crate::extra_data::classes::has_any(e, crate::word_as(object), crate::word_as(RECORD)); registers object, RECORD).u8()
});
    if ok == 0 {
        return;
    }
    if (u8::from(engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0082_56d0,
        engine_core::typed::leaf::both_words_zero(e, this.addr() + FIELD_14)
    ))) == 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7980,
            crate::forms::leveled_list::remove_script_added(e, crate::word_as(this))
        );
    }
    let count = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    let mut index = 0u32;
    while index < count {
        e.with_stack(FRAME_BYTES_2, |e, locals| {
let first = locals.addr();
let second = locals.addr() + FIELD_4;
let value = locals.addr() + FIELD_8;
e.mem.set_u16(second, 0);
e.mem.set_u16(first, 0);
e.mem.set_u32(value, 0);
let id = engine_core::typed_call!(crate::save::FAMILY, 0x0086_48a0, crate::save::load_game_buffer::load_form_id(e, crate::word_as(buffer)));
let form = engine_core::typed_call!(crate::forms::FAMILY, 0x0048_39c0, crate::forms::tesform::form_by_id(e, crate::word_as(id)));
engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(first), crate::word_as(ARGUMENT)));
engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(second), crate::word_as(ARGUMENT)));
engine_core::typed_call!(crate::save::FAMILY, 0x0086_4980, crate::save::load_game_buffer::load_raw(e, crate::word_as(buffer), crate::word_as(value), crate::word_as(ARGUMENT_2)));
if form == 0 {
return;
}
let mut extra = 0u32;
let bits = e.mem.u32(value);
if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(bits))) != e.mem.f64(MINUS_ONE) {
let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_3))).addr();
extra = if block != 0 { engine_core::typed_call!(crate::forms::FAMILY, 0x0040_e690, crate::forms::container_item_extra::construct(e, crate::word_as(block))) } else { 0 };
engine_core::typed_call!(crate::forms::FAMILY, 0x0040_eb90, crate::forms::inventory_updates::container_item_extra_update_float_larger(e, crate::word_as(extra), crate::word_as(engine_core::x87::x87_quiet_bits(bits))));
}
let answer = e.vcall(buffer.addr(), SLOT, &args![]).u32();
let first = u32::from(e.mem.u16(first));
let second = u32::from(e.mem.u16(second));
engine_core::typed_call!(crate::forms::FAMILY, 0x0048_7a00, crate::forms::leveled_list::add_script_object(e, crate::word_as(this), crate::word_as(answer), crate::word_as(first), crate::word_as(second), crate::word_as(form), crate::word_as(extra)); words this, answer, first, second, form, extra);
});
        index += FIELD_1;
    }
}

// Typed from 00489540
pub fn tes_model_get_model_length(e: &mut Engine, form: u32) -> u32 {
    let model = component_model_of(e, form);
    if model != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(model))
        )
    } else {
        0
    }
}

// Typed from 004895b0
pub fn tes_model_get_model(e: &mut Engine, form: u32) -> u32 {
    const EMPTY_STRING: u32 = 0x0101_1584;
    let model = component_model_of(e, form);
    if model != 0 {
        component_model_name(e, model)
    } else {
        EMPTY_STRING
    }
}

// Typed from 004898f0
pub fn tesmodel_get_primary_table(e: &mut Engine, index: u32) -> u32 {
    const PRIMARY_TABLE: u32 = 0x011f_8190;
    const STRIDE: u32 = 4;
    const FALLBACK_TABLE: u32 = 0x011f_81b4;
    let primary = PRIMARY_TABLE.wrapping_add(index.wrapping_mul(STRIDE));
    let slot = if (engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, primary)
    )) != 0
    {
        PRIMARY_TABLE.wrapping_add(index.wrapping_mul(STRIDE))
    } else {
        FALLBACK_TABLE.wrapping_add(index.wrapping_mul(STRIDE))
    };
    engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, slot)
    )
}

// Typed from 0048d330
pub fn tes_spell_list_save(e: &mut Engine, this: Ptr) {
    let spells = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    component_save_list_ids(e, spells);
    let leveled = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    component_save_list_ids(e, leveled);
}

// Typed from 0048d630
pub fn tes_spell_list_copy_component(e: &mut Engine, this: Ptr, other: u32) {
    const TYPE_BASE_FORM_COMPONENT: u32 = 0x0118_3040;
    const TYPE_TES_SPELL_LIST: u32 = 0x0118_6ba4;
    let source = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(other),
            0u32,
            crate::word_as(TYPE_BASE_FORM_COMPONENT),
            crate::word_as(TYPE_TES_SPELL_LIST),
            0u32
        )
    );
    if source == 0 {
        return;
    }
    engine_core::typed_call!(crate::forms::FAMILY,0x0048_d0f0,crate::forms::spell_lists::clear(e,crate::word_as(this)); inline);
    let from = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(source))
    );
    let to = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    component_copy_items(e, from, to);
    let from = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(source))
    )
    .addr();
    let to = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    component_copy_items(e, from, to);
}

// Typed from 0048d830
pub fn tesspelllist_test_spell_list(e: &mut Engine, this: Ptr, spell: u32) -> bool {
    let node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(this))
    );
    component_list_holds(e, node, spell)
}

// Typed from 0048d880
pub fn tesspelllist_test(e: &mut Engine, this: Ptr, spell: u32) -> bool {
    let node = engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0048_d150,
        crate::animation::transform::rotate_of(e, crate::word_as(this))
    )
    .addr();
    component_list_holds(e, node, spell)
}

// Typed from 004a7cf0
pub fn bgssceneinfo_get_limit(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const LIMIT: i32 = 0x10;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 4;
    if (0..LIMIT).contains(&index) {
        e.mem
            .u32((this.addr() + FIELD_4) + ((u32::from_ne_bytes(index.to_ne_bytes())) * STEP))
    } else {
        0
    }
}

// Typed from 004a8f70
pub fn bgs_scene_info_query_scene_info_counter(e: &mut Engine, this: Ptr, index: i32) -> f32 {
    const COUNTER_ENTRY_COUNT: i32 = 0x10;
    const COUNTER_TABLE: u32 = 0x0118_8694;
    const COUNTER_ENTRY_SIZE: u32 = 0x14;
    const ENTRY_FACTOR_RECORD: u32 = 8;
    if !((0..COUNTER_ENTRY_COUNT).contains(&index)) {
        return 0.0f32;
    }
    let entry = COUNTER_TABLE + (u32::from_ne_bytes(index.to_ne_bytes()) * COUNTER_ENTRY_SIZE);
    if e.mem.u32(entry + ENTRY_FACTOR_RECORD) == 0 {
        return 0.0f32;
    }
    let count = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_7cf0,
        crate::forms::component_queries::bgssceneinfo_get_limit(
            e,
            crate::word_as(this),
            crate::word_as(index)
        )
    );
    let record = e.mem.u32(entry + ENTRY_FACTOR_RECORD);
    let factor = engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(record))
    );
    let factor = e.mem.f32(factor);
    crate::native::to_float(f64::from(factor) * f64::from(count))
}

// Typed from 004b1550
pub fn get_unclamped_z_angle_from_vector(e: &mut Engine, vector: Ptr) -> f32 {
    const Y: u32 = 4;
    const THREE_QUARTER_TURN: u32 = 0x0101_ff34;
    const QUARTER_TURN: u32 = 0x0101_ff38;
    const HALF_TURN: u32 = 0x0101_ff40;
    let x = e.mem.f32(vector.addr());
    let y = e.mem.f32(vector.byte_add(Y).addr());
    if y == 0.0f32 {
        let turn = if x.partial_cmp(&0.0f32) != Some(std::cmp::Ordering::Greater) {
            THREE_QUARTER_TURN
        } else {
            QUARTER_TURN
        };
        return e.mem.f32(turn);
    }
    let ratio = crate::native::to_float(f64::from(x) / f64::from(y));
    let mut angle = e.inline_helper().call(0x004b_1460, &args![ratio]).f32();
    if y < 0.0f32 {
        let half_turn = e.mem.f64(HALF_TURN);
        angle = crate::native::to_float(f64::from(angle) + half_turn);
    }
    angle
}

// Typed from 004b15e0
pub fn globalfunc_get_half_turn(e: &mut Engine, from: f32, to: f32, direction: Ptr) -> f32 {
    const HALF_TURN: u32 = 0x0101_ff40;
    const FULL_TURN: u32 = 0x0101_ff48;
    const NEGATIVE_HALF_TURN: u32 = 0x0101_ff58;
    const NEGATIVE_ONE: u32 = 0x0101_2054;
    let half_turn = e.mem.f64(HALF_TURN);
    let full_turn = e.mem.f64(FULL_TURN);
    let negative_half_turn = e.mem.f64(NEGATIVE_HALF_TURN);
    let negative_one = e.mem.f32(NEGATIVE_ONE);
    let mut difference = crate::native::to_float(f64::from(to) - f64::from(from));
    e.mem.set_f32(direction.addr(), 0.0f32);
    if difference != 0.0f32 {
        e.mem.set_f32(direction.addr(), 1.0f32);
        if difference.partial_cmp(&0.0f32) != Some(std::cmp::Ordering::Less) {
            if f64::from(difference) > half_turn {
                e.mem.set_f32(direction.addr(), negative_one);
                difference = crate::native::to_float(full_turn - f64::from(difference));
            }
        } else {
            if f64::from(difference) <= negative_half_turn {
                difference = crate::native::to_float(f64::from(difference) + full_turn);
            } else {
                e.mem.set_f32(direction.addr(), negative_one);
            }
        }
    }
    difference
}

// Typed from 004b6b20
pub fn globalfunc_update_offset(e: &mut Engine, object: Ptr, context: Ptr) {
    const FIELD_C: u32 = 0xc;
    if component_attached_word(e, object) != 0 {
        let count = e.mem.u32(context.addr() + FIELD_C);
        e.mem
            .set_u32(context.addr() + FIELD_C, count.wrapping_add(1));
    }
}

// Typed from 004b6bc0
pub fn globalfunc_update_offset_2(e: &mut Engine, object: Ptr, context: Ptr) {
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    let word = component_attached_word(e, object);
    if word != 0 {
        if word == (e.mem.u32(context.addr() + FIELD_10)) {
            let count = e.mem.u32(context.addr() + FIELD_C);
            e.mem.set_u32(context.addr() + FIELD_14, count);
        }
        let count = e.mem.u32(context.addr() + FIELD_C);
        e.mem
            .set_u32(context.addr() + FIELD_C, count.wrapping_add(1));
    }
}

// Typed from 004b6c70
pub fn globalfunc_update_offset_3(e: &mut Engine, object: Ptr, context: Ptr) {
    const FIELD_C: u32 = 0xc;
    const FIELD_14: u32 = 0x14;
    const FIELD_10: u32 = 0x10;
    let word = component_attached_word(e, object);
    if word != 0 {
        if (e.mem.u32(context.addr() + FIELD_C)) == (e.mem.u32(context.addr() + FIELD_14)) {
            e.mem.set_u32(context.addr() + FIELD_10, word);
        }
        let count = e.mem.u32(context.addr() + FIELD_C);
        e.mem
            .set_u32(context.addr() + FIELD_C, count.wrapping_add(1));
    }
    let count = e.mem.u32(context.addr() + FIELD_C);
    e.mem
        .set_u32(context.addr() + FIELD_C, count.wrapping_add(1));
}

// Typed from 004b75a0
pub fn bs_stristr(e: &mut Engine, haystack: Ptr, needle: Ptr) -> u32 {
    const FIELD_1: i32 = 1;
    let haystack_length = i32::from_ne_bytes(
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(haystack))
        )
        .to_ne_bytes(),
    );
    let needle_length = i32::from_ne_bytes(
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(needle))
        )
        .to_ne_bytes(),
    );
    let mut start = 0i32;
    while start < haystack_length.wrapping_sub(needle_length).wrapping_add(1) {
        let mut matched = 0i32;
        while matched < needle_length {
            let a = e.mem.i8(haystack
                .addr()
                .wrapping_add(u32::from_ne_bytes(start.to_ne_bytes()))
                .wrapping_add(u32::from_ne_bytes(matched.to_ne_bytes())));
            let b = e.mem.i8(needle
                .addr()
                .wrapping_add(u32::from_ne_bytes(matched.to_ne_bytes())));
            let lower_a = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_67aa,
                crate::crt::string::tolower(e, crate::word_as(i32::from(a)))
            ))
            .i32();
            let lower_b = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_67aa,
                crate::crt::string::tolower(e, crate::word_as(i32::from(b)))
            ))
            .i32();
            if lower_a != lower_b {
                break;
            }
            matched += FIELD_1;
        }
        if matched == needle_length {
            return haystack
                .addr()
                .wrapping_add(u32::from_ne_bytes(start.to_ne_bytes()));
        }
        start += FIELD_1;
    }
    0
}

// Typed from 004bc550
pub fn item_change_item_change(e: &mut Engine, this: Ptr, container_obj: Ptr, number: i32) -> Ptr {
    const P_CONTAINER_OBJ: u32 = 8;
    const I_NUMBER: u32 = 4;
    e.mem
        .set_u32(this.byte_add(P_CONTAINER_OBJ).addr(), container_obj.addr());
    let node = component_new_list_node(e);
    e.mem.set_u32(this.addr(), (Ptr::<()>::new(node)).addr());
    e.mem.set_i32(this.byte_add(I_NUMBER).addr(), number);
    this
}

// Typed from 004bcdb0
pub fn item_change_get_item_health(e: &mut Engine, this: Ptr, as_percent: bool) -> f32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_OBJECT_WEAP: u32 = 0x0118_3998;
    const SLOT: u32 = 0x10;
    const MOD_EFFECT_HEALTH: u32 = 0xa;
    const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
    const HUNDRED_FLOAT: u32 = 0x0101_6410;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let health_form = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_72e0,
        crate::forms::record_loaders::health_component(e, crate::word_as(form))
    );
    if health_form == 0 {
        return e.mem.f32(MINUS_ONE_FLOAT);
    }
    let weapon = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_OBJECT_WEAP),
            0u32
        )
    );
    let mut base_health = e.vcall(health_form, SLOT, &args![]).i32();
    if weapon != 0 {
        let mod_active = e
            .inline_helper()
            .call(
                0x004b_da70,
                &args![this, MOD_EFFECT_HEALTH.to_le_bytes()[0]],
            )
            .bool();
        base_health = e
            .inline_helper()
            .call(
                0x004b_cf00,
                &args![Ptr::<()>::new(weapon), u8::from(mod_active)],
            )
            .i32();
    }
    let extra = component_first_item(e, this);
    if extra != 0 {
        let health = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_86f0,
            crate::extra_data::access::health(e, crate::word_as(extra))
        );
        let none = e.mem.f64(MINUS_ONE_DOUBLE);
        if f64::from(health) != none {
            if !as_percent {
                return health;
            }
            let ratio = crate::native::to_float(f64::from(health) / f64::from(base_health));
            let cap = e.mem.f32(HUNDRED_FLOAT);
            let limited = engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(cap), crate::word_as(ratio))
            );
            let hundred = e.mem.f64(HUNDRED_DOUBLE);
            return (x87_step(f64::from(limited)) * hundred).single();
        }
    }
    if as_percent {
        e.mem.f32(HUNDRED_FLOAT)
    } else {
        crate::native::to_float(f64::from(base_health))
    }
}

// Typed from 004bd350
pub fn item_change_get_charge(e: &mut Engine, this: Ptr) -> f32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_ENCHANTABLE_FORM: u32 = 0x0118_39b4;
    const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
    const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let enchantable = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_ENCHANTABLE_FORM),
            0u32
        )
    );
    if enchantable == 0 {
        return e.mem.f32(MINUS_ONE_FLOAT);
    }
    let extra = component_first_item(e, this);
    if extra != 0 {
        let value = engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_87a0,
            crate::extra_data::access::charge(e, crate::word_as(extra))
        );
        let none = e.mem.f64(MINUS_ONE_DOUBLE);
        if f64::from(value) != none {
            return engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_87a0,
                crate::extra_data::access::charge(e, crate::word_as(extra))
            );
        }
    }
    f32::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004a_8ae0,
        crate::forms::actor_base_data::fatigue(e, crate::word_as(enchantable))
    ))
}

// Typed from 004bd740
pub fn item_change_get_item_ownership(e: &mut Engine, this: Ptr) -> u32 {
    let extra = component_first_item(e, this);
    if (extra != 0)
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(extra))
        ) != 0)
    {
        return engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8660,
            crate::extra_data::access::ownership(e, crate::word_as(extra))
        );
    }
    0
}

// Typed from 004bd7a0
pub fn item_change_get_hot_key(e: &mut Engine, this: Ptr) -> i32 {
    let mut hot_key = -1;
    let mut cursor = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, this)
    );
    while (hot_key < 0) && (cursor != 0) {
        let extra = crate::forms::tesform::list_item(e, cursor);
        if extra == 0 {
            break;
        }
        if i8::from_ne_bytes(
            engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_de90,
                crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
            )
            .to_ne_bytes(),
        ) >= 0
        {
            hot_key = i32::from(i8::from_ne_bytes(
                engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_de90,
                    crate::extra_data::more_setters::hot_key(e, crate::word_as(extra))
                )
                .to_ne_bytes(),
            ));
        }
        cursor = crate::forms::tesform::list_next(e, cursor);
    }
    hot_key
}

// Typed from 004bd8d0
pub fn item_change_has_mod_effect_active(
    e: &mut Engine,
    this: Ptr,
    effect: u8,
    value_out: Ptr,
) -> bool {
    const P_CONTAINER_OBJ: u32 = 8;
    const SLOT_BIT: u32 = 1;
    const SLOT_BIT_2: u32 = 2;
    const SLOT_BIT_3: u32 = 4;
    let extra = component_first_item(e, this);
    if extra == 0 {
        return false;
    }
    let weapon = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    for slot_bit in [SLOT_BIT, SLOT_BIT_2, SLOT_BIT_3] {
        if engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_8c00, crate::extra_data::access::weapon_mod_slot_active(e, crate::word_as(extra), crate::word_as(slot_bit)); words extra, slot_bit)
            && (e
                .inline_helper()
                .call(0x004b_d880, &args![Ptr::<()>::new(weapon), slot_bit])
                .u32()
                == u32::from(effect))
        {
            let value = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_d9d0, crate::forms::component_queries::inventorychanges_get_case(e, crate::word_as(Ptr::<()>::new(weapon)), crate::word_as(slot_bit), crate::word_as(0u8)); inline);
            e.mem.set_f32(value_out.addr(), value);
            return true;
        }
    }
    false
}

// Typed from 004bd9d0
pub fn inventorychanges_get_case(e: &mut Engine, this: Ptr, slot_bit: u32, variant: u8) -> f32 {
    const CASE: u32 = 2;
    const CASE_2: u32 = 4;
    const VALUE: u32 = 2;
    const WEAPON_MOD_ACTION_VALUE: u32 = 0x18c;
    const VALUE_2: u32 = 4;
    const WEAPON_MOD_ACTION_VALUE_TWO: u32 = 0x1ac;
    let index = match slot_bit {
        1 => 0u32,
        CASE => 1u32,
        CASE_2 => VALUE,
        _ => {
            return 0.0f32;
        }
    };
    match variant {
        0 => e
            .mem
            .f32((this.addr() + WEAPON_MOD_ACTION_VALUE) + (VALUE_2 * index)),
        1 => e
            .mem
            .f32((this.addr() + WEAPON_MOD_ACTION_VALUE_TWO) + (VALUE_2 * index)),
        _ => 0.0f32,
    }
}

// Typed from 004bdc70
pub fn item_change_remove_is_modding(e: &mut Engine, this: Ptr) {
    let extra = component_first_item(e, this);
    if extra != 0 {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_e6f0,
            crate::extra_data::more_setters::remove_is_modding(e, crate::word_as(extra))
        );
    }
}

// Typed from 004bdcc0
pub fn item_change_get_poison(e: &mut Engine, this: Ptr) -> u32 {
    let extra = component_first_item(e, this);
    if (extra != 0)
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_87d0,
            crate::extra_data::access::poison(e, crate::word_as(extra))
        ) != 0)
    {
        return engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_87d0,
            crate::extra_data::access::poison(e, crate::word_as(extra))
        );
    }
    0
}

// Typed from 004bdd20
pub fn inventorychanges_set_rank(e: &mut Engine, this: Ptr, value: u32) {
    let extra = component_first_item(e, this);
    if (extra != 0)
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_87d0,
            crate::extra_data::access::poison(e, crate::word_as(extra))
        ) == 0)
    {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_9d10,
            crate::extra_data::access::set_poison(e, crate::word_as(extra), crate::word_as(value))
        );
    }
}

// Typed from 004bdd80
pub fn inventorychanges_invoke_extra_get_poison(e: &mut Engine, this: Ptr) {
    let extra = component_first_item(e, this);
    if (extra != 0)
        && (engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_87d0,
            crate::extra_data::access::poison(e, crate::word_as(extra))
        ) != 0)
    {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_af30,
            crate::extra_data::setters::remove_poison(e, crate::word_as(extra))
        );
    }
}

// Typed from 004be200
pub fn item_change_get_icon_one(e: &mut Engine, this: Ptr, variant: u32) -> u32 {
    const P_CONTAINER_OBJ: u32 = 8;
    const TYPE_TES_BOUND_OBJECT: u32 = 0x0118_3108;
    const TYPE_TES_BIPED_MODEL_FORM: u32 = 0x0118_3978;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_TES_NPC: u32 = 0x0118_3a1c;
    const NO_ICON_STRING: u32 = 0x011d_33f0;
    let mut icon = 0u32;
    let owner = engine_core::typed_call!(crate::forms::FAMILY, 0x004b_d740, crate::forms::component_queries::item_change_get_item_ownership(e, crate::word_as(this)); inline);
    let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
    let biped = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_BOUND_OBJECT),
            crate::word_as(TYPE_TES_BIPED_MODEL_FORM),
            0u32
        )
    );
    if (owner != 0) && (biped != 0) {
        let npc = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(owner),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_NPC),
                0u32
            )
        );
        if npc != 0 {
            let sex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_0cc0,
                crate::forms::actor_base::get_sex(e, crate::word_as(npc))
            ))
            .u32();
            icon = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1230,
                crate::forms::component_members::icon_text(
                    e,
                    crate::word_as(biped),
                    crate::word_as(sex)
                )
            );
        }
    }
    if (icon == 0) || (e.mem.u8(icon) == 0) {
        let form = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_CONTAINER_OBJ).addr()))).addr();
        icon = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e730,
            crate::forms::component_parts::form_texture_path(
                e,
                crate::word_as(form),
                crate::word_as(variant)
            )
        );
    }
    if (icon == 0) || (e.mem.u8(icon) == 0) {
        return engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(NO_ICON_STRING))
        );
    }
    icon
}

// Typed from 004bf220
pub fn inventory_changes_get_inventory_changes(e: &mut Engine, reference: u32) -> u32 {
    const IS_ACTOR: u32 = 0xfc;
    const IS_CHARACTER: u32 = 0x100;
    const FRAME_BYTES: u32 = 4;
    const MEMORY_CONTEXT: u32 = 0x36;
    const SOURCE: u32 = 0x0102_0778;
    const SOURCE_LINE: u32 = 0x71d;
    const CHANGES_SIZE: u32 = 0x14;
    if e.vcall(reference, IS_ACTOR, &args![]).bool()
        && (!e.vcall(reference, IS_CHARACTER, &args![]).bool())
    {
        return 0;
    }
    let extra_list = engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(reference)
        )
    );
    let mut changes = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_8520,
        crate::extra_data::access::container_changes(e, crate::word_as(extra_list))
    );
    if changes == 0 {
        changes = e.with_stack(FRAME_BYTES, |e, guard_cell| {
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_cell), crate::word_as(MEMORY_CONTEXT), 1u8, crate::word_as(SOURCE), crate::word_as(SOURCE_LINE)); words guard_cell, MEMORY_CONTEXT, 1u32, SOURCE, SOURCE_LINE);
let memory = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(CHANGES_SIZE))).addr();
let created = if memory == 0 { 0u32 } else { e.inline_helper().call(0x004b_efb0, &args![Ptr::<()>::new(memory), Ptr::<()>::new(reference)]).ptr::<()>().addr() };
let extra_list = engine_core::typed_call!(crate::scripts::FAMILY, 0x005d_43c0, crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(reference)));
engine_core::typed_call!(crate::extra_data::FAMILY, 0x0041_9650, crate::extra_data::access::set_container_changes(e, crate::word_as(extra_list), crate::word_as(created)));
let guard_output = created;
engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_cell)));
guard_output
});
    }
    changes
}

// Typed from 004bfb30
pub fn inventorychanges_query_hot_key_table_entry(e: &mut Engine, this: u32, index: i32) -> u32 {
    const LIMIT: i32 = 8;
    const HOT_KEY_TABLE: u32 = 0xe3c;
    if !((0..=LIMIT).contains(&index)) {
        return 0;
    }
    let entry = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(
            e,
            crate::word_as(this + HOT_KEY_TABLE),
            crate::word_as(index)
        )
    );
    e.mem.u32(entry)
}

// Typed from 004c0c30
pub fn inventorychanges_get_weapon_type(e: &mut Engine, this: Ptr) -> bool {
    const WEAPON_TYPE: u32 = 0xf4;
    const FIRST: i8 = 3;
    const LIMIT: i8 = 0xd;
    (FIRST..=LIMIT).contains(&e.mem.i8(this.addr() + WEAPON_TYPE))
}

// Typed from 004c0c60
pub fn inventorychanges_get_weapon_type_2(e: &mut Engine, this: Ptr) -> bool {
    const WEAPON_TYPE: u32 = 0xf4;
    const FIRST: i8 = 3;
    const LIMIT: i8 = 9;
    (FIRST..=LIMIT).contains(&e.mem.i8(this.addr() + WEAPON_TYPE))
}

// Typed from 004cb4b0
pub fn inventory_changes_remove_gold(
    e: &mut Engine,
    this: Ptr,
    actor: u32,
    count: i32,
    target: u32,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    let container = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004b_ffb0, crate::dispatch::refs::container_of(e, this); inline);
    let mut node = if container != 0 {
        engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(container))
        )
    } else {
        0u32
    };
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let object = crate::forms::tesform::list_item(e, node);
        let form = e.mem.u32(object + FIELD_4);
        if (form != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1f10,
                crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
            )
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, crate::word_as(this), crate::word_as(actor), crate::word_as(form), crate::word_as(0u8), crate::word_as(count), crate::word_as(0u32), crate::word_as(0u8), crate::word_as(target), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u8), crate::word_as(0u8), crate::word_as(0u32)); inline);
            return;
        }
        node = crate::forms::tesform::list_next(e, node);
    }
    let mut node = (Ptr::<()>::new(e.mem.u32(this.addr()))).addr();
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item_slot = crate::forms::tesform::list_item(e, node);
        let form = e.mem.u32(item_slot + FIELD_8);
        if (form != 0)
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_1f10,
                crate::forms::methods::tes_container_is_gold(e, crate::word_as(form))
            )
        {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_37d0, crate::forms::actor_inventory::remove_items(e, crate::word_as(this), crate::word_as(actor), crate::word_as(form), crate::word_as(0u8), crate::word_as(count), crate::word_as(0u32), crate::word_as(0u8), crate::word_as(target), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u8), crate::word_as(0u8), crate::word_as(0u32)); inline);
            return;
        }
        node = crate::forms::tesform::list_next(e, node);
    }
}

// Typed from 004d7890
pub fn query_tree_callback(
    e: &mut Engine,
    parameter: u32,
    event: u32,
    key: u32,
    flags: u32,
) -> u32 {
    const TREE_CALLBACK: u32 = 0x011c_6f18;
    let callback = e.mem.u32(TREE_CALLBACK);
    if callback == 0 {
        return 0;
    }
    e.call(callback, &args![parameter, event, key, flags]).u32()
}

// Typed from 004d8690
pub fn update_item_text(e: &mut Engine, this: Ptr, parent: u32, manager: u32) {
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_4: u32 = 4;
    const TVI_LAST: u32 = 0xffff_0002;
    const FIELD_8: u32 = 8;
    const VALUE: u32 = 0x27;
    const FIELD_2C: u32 = 0x2c;
    const RECORD: u32 = 0x0102_0eec;
    const RECORD_2: u32 = 0x0102_0ed8;
    const FIELD_1: u32 = 1;
    const RECORD_3: u32 = 0x0102_0ec4;
    const FIELD_18: u32 = 0x18;
    let base = this.addr();
    if manager == 0 {
        return;
    }
    e.with_stack(FRAME_BYTES, |e, item| {
let item = item.addr();
e.mem.set_u32(item + FIELD_4, TVI_LAST);
e.mem.set_u32(item + FIELD_8, VALUE);
e.mem.set_u32(item + FIELD_2C, manager);
if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_7bd0, crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager))) != 0 {
let palette_item = component_insert_group(e, base, item, parent, RECORD);
let palette = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0053_7bd0, crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager)));
e.inline_helper().call(0x004d_8a40, &args![this, palette_item, palette]);
}
let active = component_insert_group(e, base, item, parent, RECORD_2);
let mut index = 0u32;
while index < engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5d00, crate::animation::controllers::sequence_count(e, crate::word_as(manager))) {
let sequence = engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_5d20, crate::game_update::cell_frame::manager_sequence_at(e, crate::word_as(manager), crate::word_as(index)));
if (sequence != 0) && (engine_core::typed_call!(crate::ai::FAMILY, 0x0080_41a0, crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))) != 0) {
e.inline_helper().call(0x004d_8b90, &args![this, active, sequence]);
}
index += FIELD_1;
};
let shown = engine_core::typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(RECORD_3)); words RECORD_3; unused 0u32);
e.mem.set_u32(item + FIELD_18, shown);
let inactive = super::file_records::component_insert_item(e, base, item);
let mut index = 0u32;
while index < engine_core::typed_call!(crate::animation::FAMILY, 0x0049_5d00, crate::animation::controllers::sequence_count(e, crate::word_as(manager))) {
let sequence = engine_core::typed_call!(crate::game_update::FAMILY, 0x0049_5d20, crate::game_update::cell_frame::manager_sequence_at(e, crate::word_as(manager), crate::word_as(index)));
if (sequence != 0) && (engine_core::typed_call!(crate::ai::FAMILY, 0x0080_41a0, crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))) == 0) {
e.inline_helper().call(0x004d_8b90, &args![this, inactive, sequence]);
}
index += FIELD_1;
};
});
}

// Typed from 004f93b0
pub fn bgs_constructible_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const CONSTRUCTIBLE_OBJECT_FORM_TYPE: u32 = 0x32;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a6a0,
        crate::forms::lifecycle::create_form_of_type_construct_22(e, crate::word_as(this))
    );
    component_set_constructible_object_vtables(e, this);
    e.call(0x004f_15a0, &args![this, CONSTRUCTIBLE_OBJECT_FORM_TYPE]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_9570,
        crate::forms::lifecycle::bgs_constructible_object_initialize_data(e, crate::word_as(this))
    );
    this
}

// Typed from 004f94b0
pub fn bgs_constructible_object_destruct(e: &mut Engine, this: Ptr) {
    component_set_constructible_object_vtables(e, this);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_a840,
        crate::forms::component_queries::destructor_vtables_0051_a840_destruct(
            e,
            crate::word_as(this)
        )
    );
}

// Typed from 004fe310
pub fn destruct_2(e: &mut Engine, this: Ptr) {
    const RECORD: u32 = 0x0102_535c;
    const FIELD_30: u32 = 0x30;
    const RECORD_2: u32 = 0x0102_5334;
    const FIELD_0: u32 = 0;
    e.mem.set_u32(this.addr(), RECORD);
    e.mem.set_u32(this.addr() + FIELD_30, RECORD_2);
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_d240,
            crate::forms::lifecycle::tesimagespacemodifier_invoke_tes_form_empty(
                e,
                crate::word_as(this.addr() + FIELD_0)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_a490,
            crate::forms::operations::tes_model_texture_swap_destruct(
                e,
                crate::word_as(this.addr() + FIELD_30)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_e9f0,
            crate::forms::object::bound_object_destruct(e, crate::word_as(this.addr() + FIELD_0))
        );
    };
}

// Typed from 00503280
pub fn tes_ammo_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const RECORD: u32 = 0x4c44_4f4d;
    const RECORD_2: u32 = 0x5444_4f4d;
    const RECORD_3: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const RECORD_4: u32 = 0x4e4f_4349;
    const FIELD_68: u32 = 0x68;
    const RECORD_5: u32 = 0x4f43_494d;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_88: u32 = 0x88;
    const FIELD_90: u32 = 0x90;
    const FIELD_A8: u32 = 0xa8;
    const ARGUMENT: u32 = 8;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_BC: u32 = 0xbc;
    const FIELD_B0: u32 = 0xb0;
    const RECORD_6: u32 = 0x3254_4144;
    const ARGUMENT_2: u32 = 0x14;
    const FIELD_C4: u32 = 0xc4;
    const TAG: u32 = 0x4d41_4e4f;
    const FIELD_CC: u32 = 0xcc;
    const TAG_2: u32 = 0x4d41_4e51;
    const RECORD_7: u32 = 0x4c49_4352;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(RECORD),
            crate::word_as(RECORD_2),
            crate::word_as(RECORD_3)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base + FIELD_5C),
            crate::word_as(RECORD_4)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(base + FIELD_68),
            crate::word_as(RECORD_5)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cca0,
        crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_9C))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_7f20,
        crate::forms::impact_records::bgs_destructible_object_form_save(
            e,
            crate::word_as(base + FIELD_88)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_b560,
        crate::forms::methods::bgs_pickup_putdown_sounds_save(e, crate::word_as(base + FIELD_90))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_A8))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_A8),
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
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_A8))
        );
    }
    let projectile = e.mem.u32(base + FIELD_B4);
    let consumed = e.mem.u32(base + FIELD_BC);
    let id = if e.mem.u32(base + FIELD_B4) != 0 {
        let form = e.mem.u32(base + FIELD_B4);
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        )
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_B4, id);
    let id = if e.mem.u32(base + FIELD_BC) != 0 {
        let form = e.mem.u32(base + FIELD_BC);
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        )
    } else {
        0u32
    };
    e.mem.set_u32(base + FIELD_BC, id);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3240,
            crate::forms::unplaced_a_004::ammo_swap_dat2(e, crate::word_as(base + FIELD_B0))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5990,
        crate::forms::tesform::add_chunk_data(
            e,
            crate::word_as(RECORD_6),
            crate::word_as(base + FIELD_B0),
            crate::word_as(ARGUMENT_2)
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
            0x0050_3240,
            crate::forms::unplaced_a_004::ammo_swap_dat2(e, crate::word_as(base + FIELD_B0))
        );
    }
    e.mem.set_u32(base + FIELD_B4, projectile);
    e.mem.set_u32(base + FIELD_BC, consumed);
    for (offset, tag) in [(FIELD_C4, TAG), (FIELD_CC, TAG_2)] {
        if engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(base + offset))
        ) != 0
        {
            let length = engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_48e0,
                crate::magic::methods::effectitem_query_offset(e, crate::word_as(base + offset))
            );
            let text = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, base + offset)
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_56f0,
                crate::forms::tesform::add_chunk_array(
                    e,
                    crate::word_as(tag),
                    crate::word_as(text),
                    crate::word_as(length.wrapping_add(1))
                )
            );
        }
    }
    let mut node = engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_3000,
        crate::ai::actor_step::member_at_d4(e, crate::word_as(this))
    );
    while node != 0 {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(data) == 0 {
            break;
        }
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let effect = e.mem.u32(data);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, effect)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(RECORD_7), crate::word_as(id))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00504710
pub fn tes_casino_save(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1E8: u32 = 0x1e8;
    const ARGUMENT: u32 = 0x38;
    const COUNT: u32 = 8;
    const FIELD_24: u32 = 0x24;
    const STEP: u32 = 0x20;
    const CHUNK_MODL: u32 = 0x4c44_4f4d;
    const CHUNK_MODT: u32 = 0x5444_4f4d;
    const CHUNK_MODS: u32 = 0x5344_4f4d;
    const FIELD_104: u32 = 0x104;
    const CHUNK_MOD2: u32 = 0x3244_4f4d;
    const FIELD_124: u32 = 0x124;
    const CHUNK_MOD3: u32 = 0x3344_4f4d;
    const FIELD_144: u32 = 0x144;
    const CHUNK_MOD4: u32 = 0x3444_4f4d;
    const COUNT_2: u32 = 7;
    const FIELD_164: u32 = 0x164;
    const STEP_2: u32 = 0xc;
    const CHUNK_ICON: u32 = 0x4e4f_4349;
    const FIRST: u32 = 7;
    const COUNT_3: u32 = 0xb;
    const CHUNK_ICO2: u32 = 0x324f_4349;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_18))
    );
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        e.inline_helper()
            .call(0x004f_aaa0, &args![Ptr::<()>::new(base + FIELD_1E8)]);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_1E8),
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
            .call(0x004f_aaa0, &args![Ptr::<()>::new(base + FIELD_1E8)]);
    }
    for index in 0..COUNT {
        let model = (base + FIELD_24) + index * STEP;
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(model))
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_a520,
                crate::forms::file_records::tes_model_texture_swap_save(
                    e,
                    crate::word_as(model),
                    crate::word_as(CHUNK_MODL),
                    crate::word_as(CHUNK_MODT),
                    crate::word_as(CHUNK_MODS)
                )
            );
        }
    }
    for (offset, chunk) in [
        (FIELD_104, CHUNK_MOD2),
        (FIELD_124, CHUNK_MOD3),
        (FIELD_144, CHUNK_MOD4),
    ] {
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(base + offset))
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_a520,
                crate::forms::file_records::tes_model_texture_swap_save(
                    e,
                    crate::word_as(base + offset),
                    crate::word_as(chunk),
                    crate::word_as(CHUNK_MODT),
                    crate::word_as(CHUNK_MODS)
                )
            );
        }
    }
    for index in 0..COUNT_2 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as((base + FIELD_164) + index * STEP_2),
                crate::word_as(CHUNK_ICON)
            )
        );
    }
    for index in FIRST..COUNT_3 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e370,
            crate::forms::methods::tes_texture_save(
                e,
                crate::word_as((base + FIELD_164) + index * STEP_2),
                crate::word_as(CHUNK_ICO2)
            )
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00509510
pub fn tes_furniture_is_sit_marker(_e: &mut Engine, marker: u32) -> bool {
    const FIRST: u32 = 0xa;
    const LIMIT: u32 = 0x14;
    const LIMIT_2: u32 = 0x1a;
    ((FIRST..=LIMIT).contains(&marker)) || (marker == LIMIT_2)
}

// Typed from 00509de0
pub fn get_zero_double(e: &mut Engine, this: Ptr, value: f32) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ARGUMENT: u32 = 0x54;
    const FLOAT_54_LIMIT: u32 = 0x0102_8338;
    let low = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    ))) >= e.mem.f64(ZERO_DOUBLE);
    component_set_bounded_float(e, this, value, ARGUMENT, low, FLOAT_54_LIMIT)
}

// Typed from 00509e20
pub fn get_zero_double_2(e: &mut Engine, this: Ptr, value: f32) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ARGUMENT: u32 = 0x58;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    let low = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    ))) >= e.mem.f64(ZERO_DOUBLE);
    component_set_bounded_float(e, this, value, ARGUMENT, low, ONE_DOUBLE)
}

// Typed from 00509e60
pub fn get_zero_double_3(e: &mut Engine, this: Ptr, value: f32) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ARGUMENT: u32 = 0x5c;
    const ONE_DOUBLE: u32 = 0x0101_2070;
    let low = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    ))) >= e.mem.f64(ZERO_DOUBLE);
    component_set_bounded_float(e, this, value, ARGUMENT, low, ONE_DOUBLE)
}

// Typed from 00509ea0
pub fn get_zero_double_4(e: &mut Engine, this: Ptr, value: f32) -> bool {
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const ARGUMENT: u32 = 0x60;
    const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
    let low = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        value.to_bits(),
    ))) > e.mem.f64(ZERO_DOUBLE);
    component_set_bounded_float(e, this, value, ARGUMENT, low, HUNDRED_DOUBLE)
}

// Typed from 0050b320
pub fn tes_form_test_record(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_9c10;
    component_differs_unless_cast(e, this, other, RECORD)
}

// Typed from 0050b840
pub fn tes_form_test_record_2(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_6f7c;
    component_differs_unless_cast(e, this, other, RECORD)
}

// Typed from 0050bd10
pub fn tes_form_test_record_3(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const RECORD: u32 = 0x0118_7818;
    component_differs_unless_cast(e, this, other, RECORD)
}

// Typed from 0050c870
pub fn component_destructors_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_8ee4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_8ecc;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_8ea8;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_8e88;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_8e74;
    const FIELD_78: u32 = 0x78;
    const VTABLE_6: u32 = 0x0102_8e60;
    const FIELD_84: u32 = 0x84;
    const VTABLE_7: u32 = 0x0102_8e4c;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_8: u32 = 0x0102_8e2c;
    const FIELD_94: u32 = 0x94;
    const VTABLE_9: u32 = 0x0102_8e18;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_78, VTABLE_6),
        (FIELD_84, VTABLE_7),
        (FIELD_8C, VTABLE_8),
        (FIELD_94, VTABLE_9),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(base + FIELD_94)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + FIELD_8C))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + FIELD_84))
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
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(base + FIELD_30)
            )
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00510770
pub fn tes_object_acti_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_5C: u32 = 0x5c;
    const FIELD_68: u32 = 0x68;
    const FIELD_3C: u32 = 0x3c;
    const FRAME_BYTES: u32 = 4;
    const FIELD_74: u32 = 0x74;
    const TARGET: u32 = 0x0118_32fc;
    const MESSAGE: u32 = 0x0102_a028;
    const FIELD_78: u32 = 0x78;
    const MESSAGE_2: u32 = 0x0102_9fd8;
    const FIELD_7C: u32 = 0x7c;
    const MESSAGE_3: u32 = 0x0102_9f88;
    const FIELD_80: u32 = 0x80;
    const TARGET_2: u32 = 0x0118_4118;
    const MESSAGE_4: u32 = 0x0102_9f40;
    const FIELD_84: u32 = 0x84;
    const TARGET_3: u32 = 0x0118_9e04;
    const MESSAGE_5: u32 = 0x0102_9ef0;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const LIMIT: u32 = 0x84;
    const SLOT: u32 = 0x130;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(base + FIELD_5C),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_8be0,
        crate::forms::impact_records::bgs_destructible_object_form_init_item(
            e,
            crate::word_as(base + FIELD_68),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(this)
        )
    );
    e.with_stack(FRAME_BYTES, |e, id_at| {
        for (offset, target, message) in [
            (FIELD_74, TARGET, MESSAGE),
            (FIELD_78, TARGET, MESSAGE_2),
            (FIELD_7C, TARGET, MESSAGE_3),
            (FIELD_80, TARGET_2, MESSAGE_4),
            (FIELD_84, TARGET_3, MESSAGE_5),
        ] {
            let id = e.mem.u32(base + offset);
            e.mem.set_u32(id_at.addr(), id);
            if id == 0 {
                continue;
            }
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
            let id = e.mem.u32(id_at.addr());
            let form = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            );
            let cast = engine_core::typed_call!(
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
            );
            e.mem.set_u32(base + offset, cast);
            let missing = if offset == LIMIT {
                let station = e.mem.u32(base + offset);
                (station == 0)
                    || (!engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_edc0,
                        crate::forms::lifecycle::bgstalkingactivator_query_form_call_4011_d0(
                            e,
                            crate::word_as(station)
                        )
                    ))
                    .bool())
            } else {
                e.mem.u32(base + offset) == 0
            };
            if missing {
                let form_id = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0084_e3a0,
                    engine_core::typed::leaf::word_at_c(e, this)
                );
                let name = e.vcall(base, SLOT, &args![]).u32();
                let id = e.mem.u32(id_at.addr());
                e.call(0x005b_5e40, &args![message, id, name, form_id]);
                if offset == LIMIT {
                    e.mem.set_u32(base + offset, 0);
                }
            }
        }
    });
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, true);
}

// Typed from 00511e40
pub fn tes_object_arma_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const ARGUMENT: u32 = 0x60;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_29f0,
        crate::forms::inventory_updates::create_form_of_type_construct(e, crate::word_as(this))
    );
    component_store_arma_vtables(e, this);
    e.call(0x004f_15a0, &args![this, ARGUMENT]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0051_2010,
        crate::dispatch::forward::forward_to_member_6(e, crate::word_as(this))
    );
    this
}

// Typed from 00511f60
pub fn tes_object_arma_destruct(e: &mut Engine, this: Ptr) {
    component_store_arma_vtables(e, this);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_2bd0,
        crate::forms::component_queries::component_destructors_destruct_2(e, crate::word_as(this))
    );
}

// Typed from 00512bd0
pub fn component_destructors_destruct_2(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_a62c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_a614;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_a600;
    const FIELD_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_a5e8;
    const FIELD_58: u32 = 0x58;
    const VTABLE_5: u32 = 0x0102_a5c8;
    const FIELD_60: u32 = 0x60;
    const VTABLE_6: u32 = 0x0102_a5b4;
    const FIELD_68: u32 = 0x68;
    const VTABLE_7: u32 = 0x0102_a59c;
    const FIELD_70: u32 = 0x70;
    const VTABLE_8: u32 = 0x0102_a588;
    const FIELD_14C: u32 = 0x14c;
    const VTABLE_9: u32 = 0x0102_a574;
    const FIELD_154: u32 = 0x154;
    const VTABLE_10: u32 = 0x0102_a560;
    const FIELD_15C: u32 = 0x15c;
    const VTABLE_11: u32 = 0x0102_a54c;
    const FIELD_164: u32 = 0x164;
    const VTABLE_12: u32 = 0x0102_a538;
    const FIELD_16C: u32 = 0x16c;
    const VTABLE_13: u32 = 0x0102_a524;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_48, VTABLE_4),
        (FIELD_58, VTABLE_5),
        (FIELD_60, VTABLE_6),
        (FIELD_68, VTABLE_7),
        (FIELD_70, VTABLE_8),
        (FIELD_14C, VTABLE_9),
        (FIELD_154, VTABLE_10),
        (FIELD_15C, VTABLE_11),
        (FIELD_164, VTABLE_12),
        (FIELD_16C, VTABLE_13),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b520,
            crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
                e,
                crate::word_as(base + FIELD_16C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_4d40,
            crate::forms::lifecycle::base_form_component_destruct(
                e,
                crate::word_as(base + FIELD_164)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b880,
            crate::forms::lifecycle::bgs_repair_item_list_destruct(
                e,
                crate::word_as(base + FIELD_15C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(base + FIELD_14C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0400,
            crate::forms::attributes::destruct_biped_model_form(e, crate::word_as(base + FIELD_70))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7200,
            crate::forms::form_components::destruct_health_form(e, crate::word_as(base + FIELD_68))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + FIELD_60))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + FIELD_58))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_1300,
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(base + FIELD_30)
            )
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 005146d0
pub fn component_destructors_destruct_3(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_a9c4;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_a9b0;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_a98c;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_a96c;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_a958;
    const FIELD_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_a940;
    const FIELD_84: u32 = 0x84;
    const VTABLE_7: u32 = 0x0102_a920;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_8: u32 = 0x0102_a90c;
    const FIELD_94: u32 = 0x94;
    const VTABLE_9: u32 = 0x0102_a8f4;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_10: u32 = 0x0102_a8e0;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE_11: u32 = 0x0102_a8cc;
    const FIELD_B4: u32 = 0xb4;
    const VTABLE_12: u32 = 0x0102_a8b8;
    let base = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_74, VTABLE_6),
        (FIELD_84, VTABLE_7),
        (FIELD_8C, VTABLE_8),
        (FIELD_94, VTABLE_9),
        (FIELD_9C, VTABLE_10),
        (FIELD_A4, VTABLE_11),
        (FIELD_B4, VTABLE_12),
    ] {
        e.mem.set_u32(base + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b520,
            crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
                e,
                crate::word_as(base + FIELD_B4)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a1a0,
            crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + FIELD_A4))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(base + FIELD_9C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(e, crate::word_as(base + FIELD_8C))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + FIELD_84))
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
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(base + FIELD_30)
            )
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 00514870
pub fn tes_object_book_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    const FIELD_74: u32 = 0x74;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C1: u32 = 0xc1;
    const ARGUMENT: u32 = 2;
    const FIRST: i32 = 0x20;
    const LIMIT: i32 = 0x2e;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cd90,
            crate::forms::inventory_updates::tes_scriptable_form_init_item(
                e,
                crate::word_as(base + FIELD_68),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_3210,
            crate::forms::record_streams::tesenchantableform_init_item(
                e,
                crate::word_as(base + FIELD_74),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_8be0,
            crate::forms::impact_records::bgs_destructible_object_form_init_item(
                e,
                crate::word_as(base + FIELD_9C),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_aa80,
            crate::forms::texture_swaps::resolve(
                e,
                crate::word_as(base + FIELD_3C),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b6a0,
            crate::forms::bgspickupputdownsounds::bgs_pickup_putdown_sounds_init_item(
                e,
                crate::word_as(base + FIELD_B4),
                crate::word_as(this)
            )
        );
    };
    if e.mem.i8(base + FIELD_C1) != (-1) {
        let skill = e.mem.u8(base + FIELD_C1);
        let value = engine_core::typed_call!(crate::forms::FAMILY, 0x0066_ec10, crate::forms::actorvalue::actor_value_to_actor_value(e, crate::word_as(ARGUMENT), crate::word_as(u32::from(skill))); words ARGUMENT, u32::from(skill));
        if !((FIRST..=LIMIT).contains(&value)) {
            e.mem.set_u8(base + FIELD_C1, u8::MAX);
        }
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, true);
}

// Typed from 00514de0
pub fn tes_object_book_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const SIG_MODL: u32 = 0x4c44_4f4d;
    const SIG_MODT: u32 = 0x5444_4f4d;
    const SIG_MODS: u32 = 0x5344_4f4d;
    const FIELD_5C: u32 = 0x5c;
    const SIG_ICON: u32 = 0x4e4f_4349;
    const FIELD_A4: u32 = 0xa4;
    const SIG_MICO: u32 = 0x4f43_494d;
    const FIELD_68: u32 = 0x68;
    const FIELD_74: u32 = 0x74;
    const FIELD_94: u32 = 0x94;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_B4: u32 = 0xb4;
    const FIELD_C0: u32 = 0xc0;
    const ARGUMENT: u32 = 2;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_30))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_a520,
        crate::forms::file_records::tes_model_texture_swap_save(
            e,
            crate::word_as(base + FIELD_3C),
            crate::word_as(SIG_MODL),
            crate::word_as(SIG_MODT),
            crate::word_as(SIG_MODS)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_e370,
        crate::forms::methods::tes_texture_save(
            e,
            crate::word_as(base + FIELD_5C),
            crate::word_as(SIG_ICON)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a240,
        crate::forms::methods::bgs_message_icon_save(
            e,
            crate::word_as(base + FIELD_A4),
            crate::word_as(SIG_MICO)
        )
    );
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cca0,
            crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_68))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_bd70,
            crate::forms::methods::tes_enchantable_form_save(e, crate::word_as(base + FIELD_74))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_2cb0,
            crate::forms::operations::tes_description_save(e, crate::word_as(base + FIELD_94))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_7f20,
            crate::forms::impact_records::bgs_destructible_object_form_save(
                e,
                crate::word_as(base + FIELD_9C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b560,
            crate::forms::methods::bgs_pickup_putdown_sounds_save(
                e,
                crate::word_as(base + FIELD_B4)
            )
        );
    };
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1500, crate::forms::fields::read_byte_order_flag(e); registers ).u32().to_le_bytes()[0]) != 0 {
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(base + FIELD_C0)));
}
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_C0),
            crate::word_as(ARGUMENT)
        )
    );
    if (engine_core::typed_call!(crate::forms::FAMILY, 0x0040_1500, crate::forms::fields::read_byte_order_flag(e); registers ).u32().to_le_bytes()[0]) != 0 {
engine_core::typed_call!(crate::dispatch::FAMILY, 0x0048_3710, crate::dispatch::refs::nothing_1(e, crate::word_as(base + FIELD_C0)));
}
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005155b0
pub fn destructor_vtables_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_ac0c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_abf8;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_abe4;
    const FIELD_48: u32 = 0x48;
    const VTABLE_4: u32 = 0x0102_abcc;
    const FIELD_58: u32 = 0x58;
    const VTABLE_5: u32 = 0x0102_abac;
    const FIELD_60: u32 = 0x60;
    const VTABLE_6: u32 = 0x0102_ab98;
    const FIELD_68: u32 = 0x68;
    const VTABLE_7: u32 = 0x0102_ab84;
    const FIELD_144: u32 = 0x144;
    const VTABLE_8: u32 = 0x0102_ab70;
    const FIELD_14C: u32 = 0x14c;
    const VTABLE_9: u32 = 0x0102_ab5c;
    let at = this.addr();
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_48, VTABLE_4),
        (FIELD_58, VTABLE_5),
        (FIELD_60, VTABLE_6),
        (FIELD_68, VTABLE_7),
        (FIELD_144, VTABLE_8),
        (FIELD_14C, VTABLE_9),
    ] {
        e.mem.set_u32(at + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(at + FIELD_144)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0400,
            crate::forms::attributes::destruct_biped_model_form(e, crate::word_as(at + FIELD_68))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(e, crate::word_as(at + FIELD_60))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(e, crate::word_as(at + FIELD_58))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_1300,
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(at + FIELD_30)
            )
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 005156d0
pub fn tes_object_clot_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_6C: u32 = 0x6c;
    const SLOT: u32 = 0x130;
    const NO_BIPED_SLOTS_MESSAGE: u32 = 0x0102_ad90;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_144: u32 = 0x144;
    const FIELD_68: u32 = 0x68;
    let base = this.addr();
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    if e.mem.u32(base + FIELD_6C) == 0 {
        let name = e.vcall(base, SLOT, &args![]).u32();
        e.call(0x005b_5e40, &args![NO_BIPED_SLOTS_MESSAGE, name]);
    }
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cd90,
            crate::forms::inventory_updates::tes_scriptable_form_init_item(
                e,
                crate::word_as(base + FIELD_3C),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_3210,
            crate::forms::record_streams::tesenchantableform_init_item(
                e,
                crate::word_as(base + FIELD_48),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_8be0,
            crate::forms::impact_records::bgs_destructible_object_form_init_item(
                e,
                crate::word_as(base + FIELD_144),
                crate::word_as(this)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0750,
            crate::forms::file_records::tes_biped_model_form_init_item(
                e,
                crate::word_as(base + FIELD_68),
                crate::word_as(this)
            )
        );
    };
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00515f40
pub fn tes_object_clot_save(e: &mut Engine, this: Ptr) {
    const FIELD_30: u32 = 0x30;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_48: u32 = 0x48;
    const FIELD_68: u32 = 0x68;
    const FIELD_144: u32 = 0x144;
    const FIELD_14C: u32 = 0x14c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7010,
            crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_30))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cca0,
            crate::forms::record_loaders::save_script(e, crate::word_as(base + FIELD_3C))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_bd70,
            crate::forms::methods::tes_enchantable_form_save(e, crate::word_as(base + FIELD_48))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_0610,
            crate::forms::biped::save_biped(e, crate::word_as(base + FIELD_68))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_7f20,
            crate::forms::impact_records::bgs_destructible_object_form_save(
                e,
                crate::word_as(base + FIELD_144)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_9350,
            crate::forms::bgs_equip_type::save(e, crate::word_as(base + FIELD_14C))
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e00,
        crate::forms::tesform::save_data(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00516370
pub fn tes_object_cont_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_68: u32 = 0x68;
    const FIELD_30: u32 = 0x30;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_48: u32 = 0x48;
    const ARGUMENT: u32 = 0x8c;
    const MISSING_OPEN_SOUND: u32 = 0x0102_b088;
    const ARGUMENT_2: u32 = 0x90;
    const ARGUMENT_3: u32 = 0x94;
    const MISSING_LOOPING_SOUND: u32 = 0x0102_b038;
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
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(base + FIELD_68),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_1bb0,
        crate::forms::actor_inventory::tes_container_init_item(
            e,
            crate::word_as(base + FIELD_30),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_8be0,
        crate::forms::impact_records::bgs_destructible_object_form_init_item(
            e,
            crate::word_as(base + FIELD_7C),
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_aa80,
        crate::forms::texture_swaps::resolve(
            e,
            crate::word_as(base + FIELD_48),
            crate::word_as(this)
        )
    );
    component_resolve_sound(e, this, ARGUMENT, MISSING_OPEN_SOUND);
    component_resolve_sound(e, this, ARGUMENT_2, MISSING_OPEN_SOUND);
    component_resolve_sound(e, this, ARGUMENT_3, MISSING_LOOPING_SOUND);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00519e70
pub fn destructor_vtables_00519_e70_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_b5ac;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_b594;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_b570;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_b550;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_b53c;
    const FIELD_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_b524;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_b504;
    const FIELD_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_b4f0;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_9: u32 = 0x0102_b4dc;
    const FIELD_94: u32 = 0x94;
    const VTABLE_10: u32 = 0x0102_b4c8;
    const FIELD_A4: u32 = 0xa4;
    const VTABLE_11: u32 = 0x0102_b4b4;
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_74, VTABLE_6),
        (FIELD_7C, VTABLE_7),
        (FIELD_84, VTABLE_8),
        (FIELD_8C, VTABLE_9),
        (FIELD_94, VTABLE_10),
        (FIELD_A4, VTABLE_11),
    ] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + FIELD_0))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b520,
            crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
                e,
                crate::word_as(this.addr() + FIELD_A4)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a1a0,
            crate::forms::lifecycle::bgs_message_icon_destruct(
                e,
                crate::word_as(this.addr() + FIELD_94)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_8C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_84)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_7C)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_2c40,
            crate::dispatch::forward::forward_texture_destruct(
                e,
                crate::word_as(this.addr() + FIELD_5C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_a490,
            crate::forms::operations::tes_model_texture_swap_destruct(
                e,
                crate::word_as(this.addr() + FIELD_3C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_1300,
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(this.addr() + FIELD_30)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_e9f0,
            crate::forms::object::bound_object_destruct(e, crate::word_as(this.addr() + FIELD_0))
        );
    };
}

// Typed from 0051a840
pub fn destructor_vtables_0051_a840_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_b844;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_b82c;
    const FIELD_3C: u32 = 0x3c;
    const VTABLE_3: u32 = 0x0102_b808;
    const FIELD_5C: u32 = 0x5c;
    const VTABLE_4: u32 = 0x0102_b7e8;
    const FIELD_68: u32 = 0x68;
    const VTABLE_5: u32 = 0x0102_b7d4;
    const FIELD_74: u32 = 0x74;
    const VTABLE_6: u32 = 0x0102_b7b4;
    const FIELD_7C: u32 = 0x7c;
    const VTABLE_7: u32 = 0x0102_b7a0;
    const FIELD_84: u32 = 0x84;
    const VTABLE_8: u32 = 0x0102_b78c;
    const FIELD_8C: u32 = 0x8c;
    const VTABLE_9: u32 = 0x0102_b778;
    const FIELD_9C: u32 = 0x9c;
    const VTABLE_10: u32 = 0x0102_b764;
    for (offset, vtable) in [
        (FIELD_0, VTABLE),
        (FIELD_30, VTABLE_2),
        (FIELD_3C, VTABLE_3),
        (FIELD_5C, VTABLE_4),
        (FIELD_68, VTABLE_5),
        (FIELD_74, VTABLE_6),
        (FIELD_7C, VTABLE_7),
        (FIELD_84, VTABLE_8),
        (FIELD_8C, VTABLE_9),
        (FIELD_9C, VTABLE_10),
    ] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + FIELD_0))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_b520,
            crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(
                e,
                crate::word_as(this.addr() + FIELD_9C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a1a0,
            crate::forms::lifecycle::bgs_message_icon_destruct(
                e,
                crate::word_as(this.addr() + FIELD_8C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_84)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_eaf0,
            crate::forms::component_parts::weight_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_7C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_e7d0,
            crate::forms::component_parts::value_form_destruct(
                e,
                crate::word_as(this.addr() + FIELD_74)
            )
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_2c40,
            crate::dispatch::forward::forward_texture_destruct(
                e,
                crate::word_as(this.addr() + FIELD_5C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_a490,
            crate::forms::operations::tes_model_texture_swap_destruct(
                e,
                crate::word_as(this.addr() + FIELD_3C)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_1300,
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(this.addr() + FIELD_30)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_e9f0,
            crate::forms::object::bound_object_destruct(e, crate::word_as(this.addr() + FIELD_0))
        );
    };
}

// Typed from 0051b200
pub fn destruct_3(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const VTABLE: u32 = 0x0102_ba2c;
    const FIELD_30: u32 = 0x30;
    const VTABLE_2: u32 = 0x0102_ba04;
    for (offset, vtable) in [(FIELD_0, VTABLE), (FIELD_30, VTABLE_2)] {
        e.mem.set_u32(this.addr() + offset, vtable);
    }
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this.addr() + FIELD_0))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_a490,
            crate::forms::operations::tes_model_texture_swap_destruct(
                e,
                crate::word_as(this.addr() + FIELD_30)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_e9f0,
            crate::forms::object::bound_object_destruct(e, crate::word_as(this.addr() + FIELD_0))
        );
    };
}

// Typed from 0051c220
pub fn cnam_test_memcmp(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const SLOT: u32 = 0x18c;
    const CNAM_OFFSET: u32 = 0x6c;
    const ARGUMENT: u32 = 0x20;
    const BNAM_OFFSET: u32 = 0x8c;
    const LIST_OFFSET: u32 = 0x5c;
    const FIELD_1: u32 = 1;
    let source = component_as_tree(e, other);
    if source == 0 {
        return true;
    }
    let data = e.vcall(source, SLOT, &args![]).u32();
    if (engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + CNAM_OFFSET),
            crate::word_as(data),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32())
        != 0
    {
        return true;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_c330,
        crate::forms::methods::tesobjecttree_test_pair_equals(
            e,
            crate::word_as(Ptr::<()>::new(this.addr() + BNAM_OFFSET)),
            crate::word_as(source + BNAM_OFFSET)
        )
    ) {
        return true;
    }
    let count = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(this.addr() + LIST_OFFSET)); registers this.addr() + LIST_OFFSET).u32();
    if count != engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_8930, crate::dispatch::scene::array_size(e, crate::word_as(source + LIST_OFFSET)); registers source + LIST_OFFSET).u32() {
return true;
}
    let mut index = 0u32;
    while index < count {
        let mine = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, this.addr() + LIST_OFFSET, index)
        );
        let theirs = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0087_7a30,
            engine_core::typed::leaf::array_element(e, source + LIST_OFFSET, index)
        );
        if e.mem.u32(mine) != e.mem.u32(theirs) {
            return true;
        }
        index += FIELD_1;
    }
    (engine_core::typed_call!(crate::forms::FAMILY, 0x0048_5270, crate::forms::tesform::compare_all_components(e, crate::word_as(this), crate::word_as(source)); registers this, source).u32().to_le_bytes()[0]) != 0
}

// Typed from 00522c80
pub fn tes_object_weap_get_combat_weapon_type(e: &mut Engine, this: Ptr) -> u32 {
    const CASE: u32 = 2;
    const VALUE: u32 = 2;
    const CASE_2: u32 = 3;
    const CASE_3: u32 = 9;
    const CASE_4: u32 = 0xd;
    const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE: u32 = 0x011c_f3f0;
    const SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS: u32 = 0x011c_ea74;
    const CASE_5: u32 = 0xa;
    const VALUE_2: u32 = 3;
    const CASE_6: u32 = 0xb;
    const CASE_7: u32 = 0xc;
    const VALUE_3: u32 = 4;
    const UNKNOWN_WEAPON_TYPE_MESSAGE: u32 = 0x0102_ca98;
    let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6390,
        crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(this))
    ))
    .u32();
    match weapon_type {
        0..=CASE => VALUE,
        CASE_2..=CASE_3 | CASE_4 => {
            let projectile = e.call(0x0052_5a90, &args![this, 0u32]).u32();
            if (projectile != 0)
                && (engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
                ) != 0)
            {
                let explosion = engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x004f_d3c0,
                    crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
                );
                let distance = engine_core::typed_call!(crate::pathing::FAMILY, 0x006a_78f0, crate::pathing::navmesh_search::center_radius(e, crate::word_as(explosion)); registers explosion).f64();
                let setting = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(SETTING_DANGEROUS_PROJECTILE_EXPLOSION_DAMAGE)
                    )
                );
                if (f64::from(e.mem.f32(setting))) < distance {
                    let explosion = engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x004f_d3c0,
                        crate::forms::fields::read_u32_at_84(e, crate::word_as(projectile))
                    );
                    let radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_7900,
                        crate::forms::inventory_updates::bgs_explosion_get_radius_bs_units(
                            e,
                            crate::word_as(explosion)
                        )
                    ))
                    .f64();
                    let setting = engine_core::typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3e20,
                        crate::game_update::readers::setting_float(
                            e,
                            crate::word_as(SETTING_DANGEROUS_PROJECTILE_EXPLOSION_RADIUS)
                        )
                    );
                    if (f64::from(e.mem.f32(setting))) < radius {
                        return 0;
                    }
                }
            }
            1
        }
        CASE_5 => VALUE_2,
        CASE_6 | CASE_7 => VALUE_3,
        _ => {
            let weapon_type = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(this))
            ))
            .u32();
            e.call(
                0x005b_5e40,
                &args![UNKNOWN_WEAPON_TYPE_MESSAGE, weapon_type],
            );
            VALUE
        }
    }
}

// Typed from 00524b80
pub fn tesobjectweap_query_data(e: &mut Engine, this: Ptr, with_mod: bool) -> f32 {
    const DATA: u32 = 0xf4;
    const F_MIN_SPREAD: u32 = 0x10;
    let value = e.mem.f32(this.byte_add(DATA).byte_add(F_MIN_SPREAD).addr());
    component_float_less_mod_effect(e, this, value, with_mod)
}

// Typed from 00524be0
pub fn tesobjectweap_query_data_2(e: &mut Engine, this: Ptr, with_mod: bool) -> f32 {
    const DATA: u32 = 0xf4;
    const F_SPREAD: u32 = 0x14;
    let value = e.mem.f32(this.byte_add(DATA).byte_add(F_SPREAD).addr());
    component_float_less_mod_effect(e, this, value, with_mod)
}

// Typed from 0052d3d0
pub fn tes_image_space_modifier_init_item(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x1c;
    const MISSING_INTRO_SOUND: u32 = 0x0102_dc30;
    const ARGUMENT_2: u32 = 0x18;
    const MISSING_OUTRO_SOUND: u32 = 0x0102_dbd8;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    component_resolve_sound_2(e, this, ARGUMENT, MISSING_INTRO_SOUND);
    component_resolve_sound_2(e, this, ARGUMENT_2, MISSING_OUTRO_SOUND);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0058cbc0
pub fn update_pointer_set(e: &mut Engine, this: Ptr, target: u32) {
    const FIELD_60: u32 = 0x60;
    const FIELD_68: u32 = 0x68;
    const FRAME_BYTES: u32 = 0x24;
    const TARGET_CHANGED: u32 = 0x011e_07c3;
    let at = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_ccd0,
        crate::forms::fields::test_bit_0_at_44_1(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(at + FIELD_60),
                crate::word_as(target)
            )
        );
    } else {
        if target != 0 {
            let node = component_new_node(e);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(at + FIELD_60),
                    crate::word_as(node)
                )
            );
            let reference = e.mem.u32(at + FIELD_68);
            if reference != 0 {
                e.with_stack(FRAME_BYTES, |e, block| {
                    let orientation = engine_core::typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0056_fa00,
                        crate::refr_3d::collision::tes_object_refr_get_orientation(
                            e,
                            crate::word_as(reference),
                            crate::word_as(block)
                        )
                    )
                    .addr();
                    let node = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x0055_9450,
                        engine_core::typed::leaf::word_at_0(e, at + FIELD_60)
                    );
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_fa80,
                        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                            e,
                            crate::word_as(node),
                            crate::word_as(orientation)
                        )
                    );
                });
            }
            let position = engine_core::typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(target))
            );
            let node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0055_9450,
                engine_core::typed::leaf::word_at_0(e, at + FIELD_60)
            );
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x004f_00e0,
                crate::animation::bip::copy_bip_point(
                    e,
                    crate::word_as(node),
                    crate::word_as(position)
                )
            );
        }
    }
    e.mem.set_u8(TARGET_CHANGED, 1);
}

// Typed from 0058ccf0
pub fn update_pointer_set_2(e: &mut Engine, this: Ptr, target: u32) {
    const FIELD_64: u32 = 0x64;
    const FIELD_70: u32 = 0x70;
    const SLOT: u32 = 0x10;
    const TARGET_CHANGED: u32 = 0x011e_07c3;
    let at = this.addr();
    if target == 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(at + FIELD_64),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(at + FIELD_70),
                engine_core::Ptr::new(0)
            )
        );
        return;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_ce30,
        crate::forms::fields::test_bit_1_at_44(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(at + FIELD_64),
                crate::word_as(target)
            )
        );
    } else {
        let node = component_new_node(e);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(at + FIELD_64),
                crate::word_as(node)
            )
        );
        let position = engine_core::typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(target))
        );
        let node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0055_9450,
            engine_core::typed::leaf::word_at_0(e, at + FIELD_64)
        );
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x004f_00e0,
            crate::animation::bip::copy_bip_point(
                e,
                crate::word_as(node),
                crate::word_as(position)
            )
        );
    }
    let mut object = target;
    while (object != 0) && (e.vcall(object, SLOT, &args![]).u32() == 0) {
        object = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(object))
        );
    }
    let chosen = if object != 0 { object } else { target };
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(at + FIELD_70),
            crate::word_as(chosen)
        )
    );
    e.mem.set_u8(TARGET_CHANGED, 1);
}

// Typed from 0058e560
pub fn bgs_impact_data_init_item(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x48;
    const TEXTURE_SET_TYPE: u32 = 0x0118_7788;
    const MISSING_TEXTURE_SET: u32 = 0x0103_30f0;
    const ARGUMENT_2: u32 = 0x4c;
    const SOUND_TYPE: u32 = 0x0118_32fc;
    const MISSING_SOUND: u32 = 0x0103_30a8;
    const ARGUMENT_3: u32 = 0x50;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    component_resolve_member(e, this, ARGUMENT, TEXTURE_SET_TYPE, MISSING_TEXTURE_SET);
    component_resolve_member(e, this, ARGUMENT_2, SOUND_TYPE, MISSING_SOUND);
    component_resolve_member(e, this, ARGUMENT_3, SOUND_TYPE, MISSING_SOUND);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_e730,
        crate::forms::methods::bgsimpactdata_invoke_offset(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 005906f0
pub fn bgs_message_init_item(e: &mut Engine, this: Ptr) {
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_FORM: u32 = 0x0118_3028;
    const TYPE_MENU_ICON: u32 = 0x0118_63f0;
    const SLOT: u32 = 0x130;
    const MISSING_ICON_FORMAT: u32 = 0x0103_38fc;
    const STEP: u32 = 8;
    const ITEM_CONDITIONS_FORMAT: u32 = 0x0102_5a98;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let icon = engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
    );
    if icon != 0 {
        let id = e.with_stack(FRAME_BYTES, |e, slot| {
            e.mem.set_u32(slot.addr(), icon);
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
                    crate::word_as(slot),
                    crate::word_as(file)
                )
            );
            e.mem.u32(slot.addr())
        });
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let cast = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_MENU_ICON),
                0u32
            )
        );
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0086_cf00,
            crate::main_unit::unit::fn_0086cf00(e, crate::word_as(this), crate::word_as(cast))
        );
        if engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
        ) == 0
        {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let name = e.vcall(this.addr(), SLOT, &args![]).u32();
            e.call(0x005b_5e40, &args![MISSING_ICON_FORMAT, id, name, form_id]);
        }
    }
    let mut node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    let mut index = 0u32;
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(slot);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a20,
            crate::scripts::condition::condition_init_item(
                e,
                crate::word_as(item.wrapping_add(STEP)),
                crate::word_as(this)
            )
        );
        let before = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8a0,
            crate::forms::inventory_updates::tesdatahandler_get_offset(e)
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8); words 1u32);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ffe0,
            crate::forms::terminal::set_thread_word(e, crate::word_as(0u32))
        );
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8); words 0u32);
        let after = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_e8a0,
            crate::forms::inventory_updates::tesdatahandler_get_offset(e)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ffe0,
            crate::forms::terminal::set_thread_word(e, crate::word_as(before))
        );
        if after != 0 {
            let form_id = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0084_e3a0,
                engine_core::typed::leaf::word_at_c(e, this)
            );
            let name = e.vcall(this.addr(), SLOT, &args![]).u32();
            e.call(
                0x005b_5e40,
                &args![ITEM_CONDITIONS_FORMAT, index, name, form_id],
            );
        }
        index = index.wrapping_add(1);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 00592220
pub fn bgs_radiation_stage_find_stage_for_rad_level(e: &mut Engine, rad_level: f32) -> u32 {
    const STAGE_COUNT: u32 = 0x011c_a87c;
    const FIELD_1: u32 = 1;
    let mut found = 0u32;
    let mut index = 0u32;
    while (index < e.mem.u32(STAGE_COUNT)) && (found == 0) {
        let stage = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_22a0,
            crate::forms::components::bgsradiation_get_stage_count(e, crate::word_as(index))
        );
        if stage != 0 {
            let threshold = engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(stage))
            );
            if f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
                rad_level.to_bits(),
            ))) >= f64::from(threshold)
            {
                found = stage;
            }
        }
        index += FIELD_1;
    }
    found
}

// Typed from 00592d20
pub fn bgs_texture_set_create_shader_texture_set(e: &mut Engine, this: Ptr) -> u32 {
    const ARGUMENT: u32 = 0x38;
    const FRAME_BYTES: u32 = 0x104;
    const COUNT: u32 = 6;
    const FIELD_30: u32 = 0x30;
    const SLOT: u32 = 0x8c;
    const ARGUMENT_2: u32 = 0x104;
    const TEXTURES_DIRECTORY: u32 = 0x0103_3e9c;
    const SLOT_2: u32 = 0x94;
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(ARGUMENT))
    );
    let set = if block != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0051_d0d0,
            crate::forms::operations::bs_shader_texture_set_bs_shader_texture_set(
                e,
                crate::word_as(block)
            )
        )
        .addr()
    } else {
        0u32
    };
    e.with_stack(FRAME_BYTES, |e, path| {
        for index in 0..COUNT {
            let text = e.vcall(this.addr() + FIELD_30, SLOT, &args![index]).u32();
            if (text == 0) || (e.mem.u8(text) == 0) {
                continue;
            }
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(ARGUMENT_2),
                    crate::word_as(TEXTURES_DIRECTORY)
                )
            );
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(path),
                    crate::word_as(ARGUMENT_2),
                    crate::word_as(text)
                )
            );
            e.vcall(set, SLOT_2, &args![index, path]);
        }
    });
    set
}

// Typed from 00598a70
pub fn media_set_init_item(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xbc;
    const ARGUMENT_2: u32 = 0xc0;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    component_resolve_sound_3(e, this, ARGUMENT);
    component_resolve_sound_3(e, this, ARGUMENT_2);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 0059acd0
pub fn tescaravan_test_form_compare_all_components(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A8: u32 = 0xa8;
    const FIELD_B4: u32 = 0xb4;
    const ARGUMENT: u32 = 8;
    let source = component_cast_caravan_card(e, other);
    if source == 0 {
        return true;
    }
    let at = this.addr();
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    ) != 0
    {
        return true;
    }
    {
        {
            let texture = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_d100,
                crate::forms::fields::teslight_member_address_at_9c(e, crate::word_as(source))
            );
            let theirs = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
            );
            let mine = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(at + FIELD_9C)
                )
            );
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
        {
            let texture = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3650,
                crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(source))
            )
            .addr();
            let theirs = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(texture))
            );
            let mine = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(at + FIELD_A8)
                )
            );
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
    };
    let pair = engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006a_b360,
        crate::pathing::point::member_b4(e, crate::word_as(source))
    )
    .addr();
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(at + FIELD_B4),
            crate::word_as(pair),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32()
        != 0
}

// Typed from 005a6b70
pub fn tesloadscreen_update_tes_form_get_file(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_4: u32 = 4;
    const FIELD_34: u32 = 0x34;
    const FRAME_BYTES: u32 = 4;
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let mut node = this.addr() + FIELD_2C;
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let item_slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let item = e.mem.u32(item_slot);
        if e.mem.u32(item) != 0 {
            let compile_file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(item),
                    crate::word_as(compile_file)
                )
            );
        }
        if e.mem.u32(item + FIELD_4) != 0 {
            let compile_file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(item + FIELD_4),
                    crate::word_as(compile_file)
                )
            );
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    if (e.mem.u32(this.addr() + FIELD_34)) != 0 {
        let id = e.with_stack(FRAME_BYTES, |e, local| {
            let id = e.mem.u32(this.addr() + FIELD_34);
            e.mem.set_u32(local.addr(), id);
            let compile_file = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(e, crate::word_as(this), crate::word_as(u32::MAX))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(
                    e,
                    crate::word_as(local),
                    crate::word_as(compile_file)
                )
            );
            e.mem.u32(local.addr())
        });
        let handler = e.mem.u32(DATA_HANDLER);
        let form = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_1660,
            crate::forms::components::tesdatahandler_query_load_screen_type_type_descriptor(
                e,
                crate::word_as(handler),
                crate::word_as(id)
            )
        )
        .addr();
        e.mem.set_u32(this.addr() + FIELD_34, form);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 005e2b50
pub fn tessound_get_limit(e: &mut Engine, index: i32) -> u32 {
    const LIMIT: i32 = 0xa;
    const NAME_TABLE: u32 = 0x0119_6d40;
    const STEP: u32 = 4;
    if (0..LIMIT).contains(&index) {
        e.mem
            .u32(NAME_TABLE + (u32::from_ne_bytes(index.to_ne_bytes()) * STEP))
    } else {
        0
    }
}

// Typed from 005e9880
pub fn bgs_quest_perk_entry_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const TYPE_TES_QUEST: u32 = 0x0118_6500;
    const NO_QUEST_NAMED: u32 = 0x0104_6c00;
    const NO_QUEST_ID: u32 = 0x0104_6bc0;
    component_resolve_entry_form(e, this, owner, TYPE_TES_QUEST, NO_QUEST_NAMED, NO_QUEST_ID);
}

// Typed from 005e9c00
pub fn bgs_ability_perk_entry_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const TYPE_SPELL_ITEM: u32 = 0x0118_3060;
    const NO_ABILITY_NAMED: u32 = 0x0104_6cc8;
    const NO_ABILITY_ID: u32 = 0x0104_6c80;
    component_resolve_entry_form(
        e,
        this,
        owner,
        TYPE_SPELL_ITEM,
        NO_ABILITY_NAMED,
        NO_ABILITY_ID,
    );
}

// Typed from 005eb900
pub fn bgsperk_query_entry_rank(e: &mut Engine, this: Ptr, rank: u8) -> u32 {
    const FIELD_48: u32 = 0x48;
    const FIELD_1: u32 = 1;
    let mut found = 0u32;
    let mut node = this.addr().wrapping_add(FIELD_48);
    while (found == 0) && (node != 0) {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        let entry_rank = u32::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(entry))
        ));
        if (entry_rank + FIELD_1) == u32::from(rank) {
            let slot = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0068_15c0,
                engine_core::typed::leaf::same_word(e, node)
            );
            found = e.mem.u32(slot);
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    found
}

// Typed from 005ed4f0
pub fn test_offset(e: &mut Engine, this: Ptr, other: u32) -> bool {
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const FIELD_E: u32 = 0xe;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 0x14;
    const ARGUMENT_2: u32 = 0x1c;
    const FIELD_12: u32 = 0x12;
    const ARGUMENT_3: u32 = 0x20;
    const ARGUMENT_4: u32 = 0x18;
    let base = this.addr();
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0050_1c90, crate::forms::methods::query(e, crate::word_as(base + FIELD_4), crate::word_as(other + FIELD_4), 1u8); words base + FIELD_4, other + FIELD_4, 1u32)).u32() != 0 {
return true;
}
    if e.mem.u8(base) != e.mem.u8(other) {
        return true;
    }
    for offset in [FIELD_C, FIELD_E, FIELD_10] {
        if e.mem.i16(base + offset) != e.mem.i16(other + offset) {
            return true;
        }
    }
    if component_float_differs(e, base, other, ARGUMENT)
        || component_float_differs(e, base, other, ARGUMENT_2)
    {
        return true;
    }
    if e.mem.u8(base + FIELD_12) != e.mem.u8(other + FIELD_12) {
        return true;
    }
    component_float_differs(e, base, other, ARGUMENT_3)
        || component_float_differs(e, base, other, ARGUMENT_4)
}

// Typed from 005ee380
pub fn bgsragdoll_invoke_argument(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0xf;
    component_swap_words(e, this.addr(), ARGUMENT);
}

// Typed from 005ee510
pub fn data_invoke_argument(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 4;
    component_swap_shorts(e, this.addr(), ARGUMENT);
}

// Typed from 005ee580
pub fn raps_invoke_argument(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 3;
    const FIELD_8: u32 = 8;
    const ARGUMENT_2: u32 = 4;
    component_swap_shorts(e, this.addr(), ARGUMENT);
    component_swap_words(e, this.addr() + FIELD_8, ARGUMENT_2);
}

// Typed from 005eea20
pub fn bgs_ragdoll_init_item(e: &mut Engine, this: Ptr) {
    const ARGUMENT: u32 = 0x140;
    const TYPE_BGS_BODY_PART_DATA: u32 = 0x0118_61bc;
    const NO_BODY_PART_DATA_FORMAT: u32 = 0x0104_7280;
    const ARGUMENT_2: u32 = 0x144;
    const TYPE_TES_ACTOR_BASE: u32 = 0x0118_46e8;
    const NO_PREVIEW_ACTOR_FORMAT: u32 = 0x0104_7230;
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_13e0, crate::dispatch::form_words::flag_8(e, crate::word_as(this)); registers this).u8() != 0 {
return;
}
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    component_resolve(
        e,
        this,
        ARGUMENT,
        TYPE_BGS_BODY_PART_DATA,
        NO_BODY_PART_DATA_FORMAT,
    );
    component_resolve(
        e,
        this,
        ARGUMENT_2,
        TYPE_TES_ACTOR_BASE,
        NO_PREVIEW_ACTOR_FORMAT,
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 005f5080
pub fn tes_challenge_init_item(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const ARGUMENT: u32 = 0x74;
    const ARGUMENT_2: u32 = 0x78;
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cd90,
        crate::forms::inventory_updates::tes_scriptable_form_init_item(
            e,
            crate::word_as(this.addr() + FIELD_2C),
            crate::word_as(this)
        )
    );
    component_resolve_form(e, this, ARGUMENT);
    component_resolve_form(e, this, ARGUMENT_2);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0048_4ab0, crate::forms::tesform::set_flag_8(e, crate::word_as(this), true); words this, 1u32);
}

// Typed from 005f5480
pub fn teschallenge_invoke_offset(e: &mut Engine, this: Ptr) {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_12: u32 = 0x12;
    const FIELD_14: u32 = 0x14;
    let at = this.addr();
    {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at + FIELD_0), 0u32)
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at + FIELD_4), 0u32)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(at + FIELD_8), 0u32)
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, crate::word_as(at + FIELD_C), 0u32)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(at + FIELD_10), 0u32)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(at + FIELD_12), 0u32)
        );
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_7a90,
            crate::magic::effect_setting::swap_half(e, crate::word_as(at + FIELD_14), 0u32)
        );
    };
}

// Typed from 005f5840
pub fn invoke_list_clear(e: &mut Engine) {
    const KINDS: u32 = 0xe;
    const ACTIVE_LISTS: u32 = 0x011c_b3e0;
    const STEP: u32 = 8;
    const OTHER_LISTS: u32 = 0x011c_b450;
    for kind in 0..KINDS {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(ACTIVE_LISTS + kind * STEP))
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(OTHER_LISTS + kind * STEP))
        );
    }
}

// Typed from 005f5880
pub fn initialize_globals(e: &mut Engine) {
    const FORM_LIST_OWNER: u32 = 0x011c_3f2c;
    const ACTIVE_LISTS: u32 = 0x011c_b3e0;
    const OTHER_LISTS: u32 = 0x011c_b450;
    engine_core::typed_call!(crate::forms::FAMILY, 0x005f_5840, crate::forms::component_queries::invoke_list_clear(e); inline);
    let owner = e.mem.u32(FORM_LIST_OWNER);
    let mut node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_1150,
        crate::forms::unplaced_members::member_98(e, crate::word_as(owner))
    );
    while node != 0 {
        let data = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let form = e.mem.u32(data);
        let active = ((form != 0)
            && (engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_6150,
                crate::forms::globals::flag_2(e, crate::word_as(form))
            ) == 0))
            && ((engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_5930,
                crate::forms::methods::get_offset_13(e, crate::word_as(Ptr::<()>::new(form)))
            ) == 0)
                || (engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_60d0,
                    crate::scripts::conditions_p2b::fn_005a60d0(e, crate::word_as(form))
                ) != 0));
        if active {
            component_add_to_kind_list(e, ACTIVE_LISTS, form);
        } else {
            if form != 0 {
                component_add_to_kind_list(e, OTHER_LISTS, form);
            }
        }
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
}

// Typed from 005f77b0
pub fn tes_actor_base_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_104: u32 = 0x104;
    const FIELD_DC: u32 = 0xdc;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_90: u32 = 0x90;
    const FIELD_7C: u32 = 0x7c;
    const FIELD_64: u32 = 0x64;
    const FIELD_30: u32 = 0x30;
    let base = this.addr();
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_5380,
            crate::forms::lifecycle::bgs_destructible_object_form_destruct(
                e,
                crate::word_as(base + FIELD_104)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_9070,
            crate::forms::operations::tes_model_destruct(e, crate::word_as(base + FIELD_DC))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0059_1300,
            crate::forms::fallout_shared::destruct_music_component(
                e,
                crate::word_as(base + FIELD_D0)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_f9f0,
            crate::forms::animation::destruct(e, crate::word_as(base + FIELD_C4))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_ffa0,
            crate::forms::component_members::destruct_attributes(
                e,
                crate::word_as(base + FIELD_B8)
            )
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_7200,
            crate::forms::form_components::destruct_health_form(e, crate::word_as(base + FIELD_B0))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_ecb0,
            crate::forms::ai_form::destruct(e, crate::word_as(base + FIELD_90))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_d060,
            crate::forms::component_parts::spell_list_destruct(e, crate::word_as(base + FIELD_7C))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_1680,
            crate::forms::operations::tescontainer_destruct(e, crate::word_as(base + FIELD_64))
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_c880,
            crate::forms::actor_base_data::destructor(e, crate::word_as(base + FIELD_30))
        );
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_f740,
        crate::forms::object::bound_anim_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 005fc9d0
pub fn tes_form_invoke_rank_list(e: &mut Engine, this: Ptr) {
    const FIELD_18: u32 = 0x18;
    const FIELD_24: u32 = 0x24;
    const FIELD_34: u32 = 0x34;
    const ARGUMENT: u32 = 4;
    const SIG_RNAM: u32 = 0x4d41_4e52;
    const FIELD_0: u32 = 0;
    const SIG_MNAM: u32 = 0x4d41_4e4d;
    const FIELD_8: u32 = 8;
    const SIG_FNAM: u32 = 0x4d41_4e46;
    const FIELD_10: u32 = 0x10;
    const SIG_INAM: u32 = 0x4d41_4e49;
    const FIELD_38: u32 = 0x38;
    const SIG_WMI1: u32 = 0x3149_4d57;
    let base = this.addr();
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_7010,
        crate::forms::methods::tes_full_name_save(e, crate::word_as(base + FIELD_18))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_bb70,
        crate::forms::reactions::save_records(e, Ptr::new(base + FIELD_24))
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
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_34))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(
            e,
            crate::word_as(this),
            crate::word_as(base + FIELD_34),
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
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(base + FIELD_34))
        );
    }
    let mut index = 0u32;
    let mut node = engine_core::typed_call!(
        crate::multibound::FAMILY,
        0x005a_8080,
        crate::multibound::getters::address_3c(e, crate::word_as(this))
    );
    while (node != 0)
        && (!(engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0082_56d0,
            engine_core::typed::leaf::both_words_zero(e, node)
        )))
    {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let rank = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(SIG_RNAM),
                crate::word_as(index)
            )
        );
        for (offset, chunk) in [(FIELD_0, SIG_MNAM), (FIELD_8, SIG_FNAM)] {
            if engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_48e0,
                crate::magic::methods::effectitem_query_offset(e, crate::word_as(rank + offset))
            ) != 0
            {
                let size = engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_48e0,
                    crate::magic::methods::effectitem_query_offset(
                        e,
                        crate::word_as(rank + offset)
                    )
                )
                .wrapping_add(1);
                let text = engine_core::typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x0055_9450,
                    engine_core::typed::leaf::word_at_0(e, rank + offset)
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_56f0,
                    crate::forms::tesform::add_chunk_array(
                        e,
                        crate::word_as(chunk),
                        crate::word_as(text),
                        crate::word_as(size)
                    )
                );
            }
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(rank + FIELD_10))
        ) != 0
        {
            let size = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_cee0,
                crate::forms::component_parts::string_part_length(
                    e,
                    crate::word_as(rank + FIELD_10)
                )
            )
            .wrapping_add(1);
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(rank + FIELD_10)
                )
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_56f0,
                crate::forms::tesform::add_chunk_array(
                    e,
                    crate::word_as(SIG_INAM),
                    crate::word_as(text),
                    crate::word_as(size)
                )
            );
        }
        index = index.wrapping_add(1);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
    }
    let reputation = e.mem.u32(base + FIELD_38);
    if reputation != 0 {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, reputation)
        );
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(e, crate::word_as(SIG_WMI1), crate::word_as(id))
        );
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 00603280
pub fn bs_simple_array_update_get_form_type(e: &mut Engine, race: Ptr, sex: i32, list: Ptr) {
    const DATA_HANDLER: u32 = 0x011c_3f2c;
    const LIMIT: u32 = 0x2a;
    const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
    const ARGUMENT: u32 = 4;
    const PLAYER_SINGLETON: u32 = 0x011d_ea3c;
    const FRAME_BYTES: u32 = 4;
    const ARGUMENT_2: u32 = 0x0060_3220;
    if list.is_null() {
        return;
    }
    let mut require_flag = true;
    loop {
        let handler = e.mem.u32(DATA_HANDLER);
        let objects = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, handler)
        );
        let mut node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, objects)
        );
        while node != 0 {
            let kind = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(node));
                registers node
            )
            .u32();
            if kind == LIMIT {
                let matches = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_c110,
                    crate::cell_refs::methods::tes_race_address_of_offset(e, crate::word_as(node))
                ) == race.addr()
                    && engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005f_0cc0,
                        crate::forms::actor_base::get_sex(e, crate::word_as(node))
                    ) == sex
                    && (!require_flag
                        || engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0046_1580,
                            crate::forms::methods::tesdatahandler_get_offset(
                                e,
                                crate::word_as(node + COMPONENT_ACTOR_BASE_DATA),
                                crate::word_as(ARGUMENT)
                            )
                        ));
                if matches {
                    let player = e.mem.u32(PLAYER_SINGLETON);
                    let player_base = engine_core::typed_call!(
                        engine_core::typed::leaf::FAMILY,
                        0x007a_f430,
                        engine_core::typed::leaf::word_at_20(e, player)
                    );
                    if node != player_base {
                        e.with_stack(FRAME_BYTES, |e, slot| {
                            e.mem.set_u32(slot.addr(), node);
                            engine_core::typed_call!(
                                crate::ai::FAMILY,
                                0x007c_b2e0,
                                crate::ai::components::hitdata_update_array_reserve_slot(
                                    e,
                                    crate::word_as(list),
                                    crate::word_as(slot)
                                )
                            );
                        });
                    }
                }
            }
            node = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, node)
            );
        }
        if engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(list))
        ) && require_flag
        {
            require_flag = false;
        } else {
            break;
        }
    }
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0072_9970,
        crate::interface::lifecycle::recipemenu_invoke_qsort(
            e,
            crate::word_as(list),
            crate::word_as(ARGUMENT_2)
        )
    );
}

// Typed from 00605410
pub fn tesnpc_clone_3d(e: &mut Engine, this: Ptr, reference: Ptr) -> Ptr {
    const COMPONENT_ACTOR_BASE_DATA: u32 = 0x30;
    const SLOT: u32 = 0x178;
    const SLOT_2: u32 = 0x1e8;
    const ROOT_NODE_NAME: u32 = 0x0101_e460;
    const ARGUMENT: u32 = 0x2b4;
    const SLOT_3: u32 = 0x1f0;
    let base = this.addr();
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_cdb0,
        crate::forms::actor_base_data::has_actor_template_again(
            e,
            crate::word_as(base + COMPONENT_ACTOR_BASE_DATA)
        )
    ) && (!reference.is_null()))
        && (!(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_afc0,
            crate::cell_refs::refr_members::has_leveled_creature(e, crate::word_as(reference))
        ) != 0))
    {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_ce10,
            crate::forms::actor_base_data::apply_template(
                e,
                crate::word_as(base + COMPONENT_ACTOR_BASE_DATA),
                crate::word_as(reference)
            )
        );
        let base_form = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x007a_f430,
            engine_core::typed::leaf::word_at_20(e, reference)
        );
        return e.vcall(base_form, SLOT, &args![reference]).ptr::<()>();
    }
    let mut model: u32 = 0;
    if !reference.is_null() {
        let mut biped = e.vcall(reference.addr(), SLOT_2, &args![]).u32();
        model = engine_core::typed_call!(crate::forms::FAMILY, 0x0050_ee50, crate::forms::object::bound_object_clone_3d(e, crate::word_as(this), crate::word_as(reference), 0u8); words this, reference, 0u32);
        if biped != 0 {
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(model),
                    crate::word_as(ROOT_NODE_NAME)
                )
            )
            .addr()
                != 0
            {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_ad00,
                    crate::cell_refs::biped_anim::biped_anim_init_root(
                        e,
                        crate::word_as(biped),
                        crate::word_as(model)
                    )
                );
                component_update_model_properties(e, model);
            }
        } else {
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004a_ae30,
                crate::dispatch::forward::bipedanim_forward_find_object_by_name(
                    e,
                    crate::word_as(model),
                    crate::word_as(ROOT_NODE_NAME)
                )
            )
            .addr()
                != 0
            {
                let memory = engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT))
                )
                .addr();
                biped = if memory != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_aca0,
                        crate::cell_refs::components::biped_anim_biped_anim(
                            e,
                            crate::word_as(memory),
                            crate::word_as(reference),
                            crate::word_as(model)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                e.vcall(reference.addr(), SLOT_3, &args![biped]);
                component_update_model_properties(e, model);
            }
        }
    }
    Ptr::<()>::new(model)
}

// Typed from 00607420
pub fn tesnpc_invoke_log_message(
    e: &mut Engine,
    this: Ptr,
    actor: Ptr,
    biped: Ptr,
    head_a: Ptr,
    head_b: Ptr,
) {
    const SLOT: u32 = 0xc;
    const FRAME_BYTES: u32 = 0x24;
    const SLOT_2: u32 = 0x1e4;
    const RECORD: u32 = 0x0104_a860;
    const SLOT_3: u32 = 0x100;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const SLOT_4: u32 = 0xd8;
    const SLOT_5: u32 = 0xd0;
    const SLOT_6: u32 = 0x114;
    const SLOT_7: u32 = 0x11c;
    const RECORD_2: u32 = 0x011f_426c;
    const RECORD_3: u32 = 0x011a_9448;
    const SLOT_8: u32 = 0xdc;
    const SLOT_9: u32 = 0x128;
    const SLOT_10: u32 = 0xb4;
    const FIELD_AC: u32 = 0xac;
    const FRAME_BYTES_2: u32 = 0xc;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_1C4: u32 = 0x1c4;
    const FIELD_1C8: u32 = 0x1c8;
    let base = this.addr();
    let (head_a, head_b) = (head_a.addr(), head_b.addr());
    let node = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(actor))
    )
    .addr();
    let mut root = 0u32;
    if node != 0 {
        root = e.vcall(node, SLOT, &args![]).u32();
    }
    let attach = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_b230,
        crate::cell_refs::reference_lifecycle::bipedanim_address_of_bones_offset(
            e,
            crate::word_as(biped),
            crate::word_as(0u32)
        )
    ))
    .u32();
    e.with_stack(FRAME_BYTES, |e, scratch| {
        engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, scratch)
        );
    });
    let mut palette = 0u32;
    if e.vcall(actor.addr(), SLOT_2, &args![]).u32() != 0 {
        let a = e.vcall(actor.addr(), SLOT_2, &args![]).u32();
        if engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0049_6940,
            crate::animation::helpers::manager_of(e, crate::word_as(a))
        ) != 0
        {
            let a = e.vcall(actor.addr(), SLOT_2, &args![]).u32();
            let b = engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                crate::animation::helpers::manager_of(e, crate::word_as(a))
            );
            palette = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_7bd0,
                crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(b))
            );
        }
    }
    if (attach == 0) || (root == 0) {
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, this)
        );
        e.call(0x005b_5e40, &args![RECORD, id]);
    } else {
        if head_a != 0 {
            if e.vcall(head_a, SLOT_3, &args![]).u32() != 0 {
                let scale = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ad0,
                    crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(
                        e,
                        crate::word_as(actor)
                    )
                );
                if f64::from(scale) <= e.mem.f64(ZERO_DOUBLE) {
                    let property = e.vcall(head_a, SLOT_3, &args![]).u32();
                    e.vcall(property, SLOT_4, &args![1u32, 1u32]);
                    let property = e.vcall(head_a, SLOT_3, &args![]).u32();
                    e.vcall(property, SLOT_5, &args![1u32]);
                }
            }
            e.vcall(head_a, SLOT_6, &args![1u32]);
            e.vcall(head_a, SLOT_7, &args![1u32]);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(head_a),
                    crate::word_as(RECORD_2)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(head_a),
                    crate::word_as(RECORD_3)
                )
            );
            e.vcall(attach, SLOT_8, &args![head_a, 1u32]);
            {
                let arg0 = head_a;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
        }
        if head_b != 0 {
            let no_a = head_a == 0;
            e.vcall(head_b, SLOT_6, &args![no_a]);
            e.vcall(head_b, SLOT_7, &args![no_a]);
            engine_core::typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(head_b),
                    crate::word_as(RECORD_2)
                )
            );
            e.vcall(root, SLOT_8, &args![head_b, 1u32]);
            {
                let arg0 = head_b;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            e.vcall(head_b, SLOT_9, &args![root, 1u32]);
        }
        let mut target = if head_a != 0 {
            e.vcall(head_a, SLOT_3, &args![]).u32()
        } else {
            0u32
        };
        if target == 0 {
            target = if head_b != 0 {
                e.vcall(head_b, SLOT_3, &args![]).u32()
            } else {
                0
            };
        }
        if target != 0 {
            e.vcall(
                target,
                SLOT_10,
                &args![0.0f32, 1u32, 1u32, 1u32, 1u32, 0u32],
            );
            if e.vcall(actor.addr(), SLOT_3, &args![]).bool() {
                let table = e.mem.u32(actor.addr() + FIELD_AC);
                if table != 0 {
                    e.with_stack(FRAME_BYTES_2, |e, values| {
                        let (first, second, third) = (
                            values.addr(),
                            values.addr() + FIELD_4,
                            values.addr() + FIELD_8,
                        );
                        engine_core::typed_call!(
                            crate::facegen::FAMILY,
                            0x0064_9f00,
                            crate::facegen::animation::track_eye_xy_min_max(
                                e,
                                crate::word_as(first),
                                crate::word_as(second)
                            )
                        );
                        engine_core::typed_call!(
                            crate::facegen::FAMILY,
                            0x0064_9f70,
                            crate::facegen::animation::track_eye_z_min_max(
                                e,
                                crate::word_as(first),
                                crate::word_as(third)
                            )
                        );
                        let value = e.mem.f32(third);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x0060_7830,
                            crate::forms::fields::tesnpc_write_f32_at_1a8(
                                e,
                                crate::word_as(Ptr::<()>::new(table)),
                                crate::word_as(value)
                            )
                        );
                        let value = e.mem.f32(second);
                        e.inline_helper()
                            .call(0x0060_7810, &args![Ptr::<()>::new(table), 0u32, value]);
                        engine_core::typed_call!(
                            crate::facegen::FAMILY,
                            0x0064_9fe0,
                            crate::facegen::animation::track_dead_zone_xy_min_max(
                                e,
                                crate::word_as(first),
                                crate::word_as(second)
                            )
                        );
                        engine_core::typed_call!(
                            crate::facegen::FAMILY,
                            0x0064_a070,
                            crate::facegen::animation::track_dead_zone_z_min_max(
                                e,
                                crate::word_as(first),
                                crate::word_as(third)
                            )
                        );
                        let (low, high) = (e.mem.f32(second), e.mem.f32(third));
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00c7_48d0,
                            crate::havok::components::initialize_stride(
                                e,
                                crate::word_as(table),
                                0u32,
                                crate::word_as(low),
                                crate::word_as(high)
                            )
                        );
                    });
                }
            }
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_1C4),
                crate::word_as(head_a)
            )
        );
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + FIELD_1C8),
                crate::word_as(head_b)
            )
        );
        component_refresh_properties_and_update(e, root);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0060_62e0, crate::forms::actor_inventory::update_face_visibility(e, crate::word_as(this), crate::word_as(actor), crate::word_as(Ptr::<()>::NULL)); inline);
}

// Typed from 0060e6a0
pub fn update_mask(e: &mut Engine, this: Ptr, flags: u32) {
    const MASK: u32 = 0x8000_0000;
    const FIELD_60: u32 = 0x60;
    const MASK_2: u32 = 0x4000_0000;
    const SCRIPT_LOCALS: u32 = 0x5c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), crate::word_as(flags))
    );
    if (flags & MASK) != 0 {
        component_clear_stage_items(e, this);
        e.mem.set_u8(base + FIELD_60, 0);
    }
    if ((flags & MASK_2) != 0) && (e.mem.u32(base + SCRIPT_LOCALS) != 0) {
        let locals = e.mem.u32(base + SCRIPT_LOCALS);
        engine_core::typed_call!(
            crate::scripts::FAMILY,
            0x005a_9d00,
            crate::scripts::tesscript::fn_005a9d00(e, crate::word_as(locals))
        );
    }
}

// Typed from 0060e7c0
pub fn invoke_buffer_call(e: &mut Engine, this: Ptr, buffer: Ptr) {
    const RECORD: u32 = 0x4000_0000;
    const SCRIPT_LOCALS: u32 = 0x5c;
    if component_change_flags_have(e, buffer, RECORD)
        && ((e.mem.u32(this.addr() + SCRIPT_LOCALS)) == 0)
    {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_21f0,
            crate::cell_refs::operations::tesobjectrefr_invoke_offset(
                e,
                crate::word_as(buffer),
                crate::word_as(RECORD)
            )
        );
    }
}

// Typed from 00610c70
pub fn tesrace_initialize(e: &mut Engine, this: Ptr, index: i32, voice: u32) {
    const GLOBAL: u32 = 0x011c_b298;
    const GLOBAL_2: u32 = 0x011c_b29c;
    if voice == 0 {
        if index == 0 {
            let default = e.mem.u32(GLOBAL);
            e.mem.set_u32(component_at(this, index), default);
        }
        if index == 1 {
            let default = e.mem.u32(GLOBAL_2);
            e.mem.set_u32(component_at(this, index), default);
        }
    } else {
        e.mem.set_u32(component_at(this, index), voice);
    }
}

// Typed from 006137b0
pub fn tesrace_query_hair_list(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let list = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    );
    component_find_by_form_id(e, list, id)
}

// Typed from 00613810
pub fn tesrace_update_hair_list(e: &mut Engine, this: Ptr, hair: u32) {
    if hair == 0 {
        return;
    }
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, hair)
    );
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0061_37b0, crate::forms::component_queries::tesrace_query_hair_list(e, crate::word_as(this), crate::word_as(id)); inline)
        != 0
    {
        return;
    }
    let list = engine_core::typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(this))
    );
    component_add_form(e, list, hair);
}

// Typed from 006138b0
pub fn tesrace_query_eye_list(e: &mut Engine, this: Ptr, id: u32) -> u32 {
    let list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(this))
    )
    .addr();
    component_find_by_form_id(e, list, id)
}

// Typed from 00613910
pub fn tesrace_update_eye_list(e: &mut Engine, this: Ptr, eyes: u32) {
    if eyes == 0 {
        return;
    }
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, eyes)
    );
    if engine_core::typed_call!(crate::forms::FAMILY, 0x0061_38b0, crate::forms::component_queries::tesrace_query_eye_list(e, crate::word_as(this), crate::word_as(id)); inline)
        != 0
    {
        return;
    }
    let list = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_3650,
        crate::forms::fields::tesammo_member_address_at_a8(e, crate::word_as(this))
    )
    .addr();
    component_add_form(e, list, eyes);
}

// Typed from 00613970
pub fn tesrace_get_ptr(_e: &mut Engine, this: Ptr, sex: i32, part: i32) -> Ptr {
    const ARGUMENT: u32 = 0xb0;
    const ARGUMENT_2: u32 = 0xc0;
    const ARGUMENT_3: u32 = 0x18;
    const ARGUMENT_4: i32 = 8;
    component_part_address(
        this, ARGUMENT, ARGUMENT_2, ARGUMENT_3, ARGUMENT_4, sex, part,
    )
}

// Typed from 00613a20
pub fn tesrace_get_ptr_2(_e: &mut Engine, this: Ptr, sex: i32, part: i32) -> Ptr {
    const ARGUMENT: u32 = 0x338;
    const ARGUMENT_2: u32 = 0x48;
    const ARGUMENT_3: u32 = 0x18;
    const ARGUMENT_4: i32 = 3;
    component_part_address(
        this, ARGUMENT, ARGUMENT_2, ARGUMENT_3, ARGUMENT_4, sex, part,
    )
}

// Typed from 00613b20
pub fn tesrace_get_ptr_3(_e: &mut Engine, this: Ptr, sex: i32, part: i32) -> Ptr {
    const ARGUMENT: u32 = 0x230;
    const ARGUMENT_2: u32 = 0x60;
    const ARGUMENT_3: u32 = 0xc;
    const ARGUMENT_4: i32 = 8;
    component_part_address(
        this, ARGUMENT, ARGUMENT_2, ARGUMENT_3, ARGUMENT_4, sex, part,
    )
}

// Typed from 00613b60
pub fn tesrace_set_sound_file(e: &mut Engine, this: Ptr, sex: i32, part: i32, name: u32) {
    const LIMIT: i32 = 8;
    const LIMIT_2: i32 = 2;
    const STRIDE: u32 = 0x60;
    const STEP: u32 = 0x230;
    const STRIDE_2: u32 = 0xc;
    if (!((0..LIMIT).contains(&part))) || (!((0..=LIMIT_2).contains(&sex))) {
        return;
    }
    let texture = this
        .addr()
        .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
        .wrapping_add((u32::from_ne_bytes(part.to_ne_bytes())).wrapping_mul(STRIDE_2));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(texture),
            crate::word_as(name)
        )
    );
}

// Typed from 00613bb0
pub fn tesrace_get_limit(_e: &mut Engine, this: Ptr, sex: i32, part: i32) -> u32 {
    const LIMIT: i32 = 2;
    const LIMIT_2: i32 = 3;
    const STRIDE: u32 = 0x24;
    const STEP: u32 = 0x2f0;
    const STRIDE_2: u32 = 0xc;
    if (!((0..LIMIT).contains(&sex))) || (!((0..LIMIT_2).contains(&part))) {
        return 0;
    }
    this.addr()
        .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
        .wrapping_add((u32::from_ne_bytes(part.to_ne_bytes())).wrapping_mul(STRIDE_2))
}

// Typed from 00613c00
pub fn tesrace_invoke_set_texture_name(e: &mut Engine, this: Ptr, sex: i32, part: i32, name: u32) {
    const LIMIT: i32 = 2;
    const LIMIT_2: i32 = 3;
    const STRIDE: u32 = 0x24;
    const STEP: u32 = 0x2f0;
    const STRIDE_2: u32 = 0xc;
    if (!((0..LIMIT).contains(&sex))) || (!((0..LIMIT_2).contains(&part))) {
        return;
    }
    let texture = this
        .addr()
        .wrapping_add((u32::from_ne_bytes(sex.to_ne_bytes())).wrapping_mul(STRIDE))
        .wrapping_add(STEP)
        .wrapping_add((u32::from_ne_bytes(part.to_ne_bytes())).wrapping_mul(STRIDE_2));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_9100,
        crate::forms::lifecycle::tessoundfile_set_sound_file(
            e,
            crate::word_as(texture),
            crate::word_as(name)
        )
    );
}

// Typed from 00614640
pub fn tesrace_test_get_sex(e: &mut Engine, this: Ptr, npc: u32, part: u32, path: Ptr) -> bool {
    const LIMIT: i32 = 3;
    const LIMIT_2: i32 = 2;
    const ARGUMENT: u32 = 0x104;
    const TEXTURES_PREFIX: u32 = 0x0101_d7fc;
    const PLAYER: u32 = 0x011d_ea3c;
    const ARGUMENT_2: u32 = 0x2e;
    const RECORD: u32 = 0x0104_b8c0;
    let mut index = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_5300,
        crate::forms::component_queries::get_step(e, crate::word_as(part))
    );
    if !((0..LIMIT).contains(&index)) {
        return false;
    }
    let sex = if npc != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_0cc0,
            crate::forms::actor_base::get_sex(e, crate::word_as(npc))
        ))
        .u32()
    } else {
        0u32
    };
    if (engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(
            e,
            crate::word_as(component_texture(this, sex, index))
        )
    ) == 0)
        && (index == LIMIT_2)
    {
        index = 1;
    }
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(
            e,
            crate::word_as(component_texture(this, sex, index))
        )
    ) == 0
    {
        return false;
    }
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(path),
            crate::word_as(ARGUMENT),
            crate::word_as(TEXTURES_PREFIX)
        )
    );
    let text = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(
            e,
            crate::word_as(component_texture(this, sex, index))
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
    if npc != 0 {
        let player = e.mem.u32(PLAYER);
        if (npc
            == (engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x007a_f430,
                engine_core::typed::leaf::word_at_20(e, player)
            )))
            && ((index == 1) || (index == LIMIT_2))
        {
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(
                    e,
                    crate::word_as(component_texture(this, sex, index))
                )
            );
            let extension = (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6e30,
                crate::crt::unplaced_b_g5::strrchr(
                    e,
                    crate::word_as(text),
                    crate::word_as(ARGUMENT_2)
                )
            ))
            .addr();
            let dot = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_ab30,
                crate::dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    crate::word_as(path),
                    crate::word_as(ARGUMENT_2)
                )
            )
            .addr();
            if (dot != 0) && (extension != 0) {
                e.mem.set_u8(dot, 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(ARGUMENT),
                        crate::word_as(RECORD)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(ARGUMENT),
                        crate::word_as(extension)
                    )
                );
            }
        }
    }
    true
}

// Typed from 006148f0
pub fn tes_race_get_body_mod_texture_file_name(
    e: &mut Engine,
    _this: Ptr,
    npc: u32,
    name: Ptr,
    path: Ptr,
) -> bool {
    const RECORD: u32 = 0x0104_a714;
    const ARGUMENT: u32 = 6;
    const RECORD_2: u32 = 0x0104_a704;
    const ARGUMENT_2: u32 = 0x104;
    const RECORD_3: u32 = 0x0104_b8ec;
    let template = component_last_template(e, npc);
    let master = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_4ee0,
        crate::forms::tesform::get_owner_master(e, crate::word_as(template))
    );
    if master == 0 {
        return false;
    }
    let file_name = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(master))
    );
    let is_update = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_64f0,
        crate::game_update::tes_helpers::strnicmp(
            e,
            crate::word_as(file_name),
            crate::word_as(RECORD),
            crate::word_as(ARGUMENT)
        )
    ))
    .u32()
        == 0;
    let directory = if is_update {
        RECORD_2
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(master))
        )
    };
    e.call(
        0x0040_6d00,
        &args![path, ARGUMENT_2, RECORD_3, directory, name],
    );
    true
}

// Typed from 00615300
pub fn get_step(_e: &mut Engine, part: i32) -> i32 {
    const STEP: i32 = 2;
    const LIMIT: i32 = 3;
    let index = part.wrapping_sub(STEP);
    if !((0..LIMIT).contains(&index)) {
        -1
    } else {
        index
    }
}

// Typed from 00615580
pub fn object_set(e: &mut Engine, this: Ptr, which: i32, value: f32) {
    const VALUE: u32 = 0x44;
    const VALUE_2: u32 = 0x48;
    const SLOT: u32 = 0x48;
    const ARGUMENT: u32 = 2;
    let field = this.addr() + (if which == 1 { VALUE } else { VALUE_2 });
    e.mem
        .set_u32(field, engine_core::x87::x87_quiet_bits(value.to_bits()));
    e.vcall(this.addr(), SLOT, &args![ARGUMENT]);
}

// Typed from 006155c0
pub fn get_f64(e: &mut Engine, this: Ptr, which: i32) -> f64 {
    const VALUE: u32 = 0x44;
    const VALUE_2: u32 = 0x48;
    let at = if which == 1 { VALUE } else { VALUE_2 };
    f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(this.addr() + at),
    )))
}

// Typed from 00616950
pub fn tes_reputation_query_in_order(e: &mut Engine, this: Ptr, positive: i32) -> u8 {
    const THRESHOLD_ONE: u32 = 0x011c_ba7c;
    const THRESHOLD_TWO: u32 = 0x011c_bc70;
    const THRESHOLD_THREE: u32 = 0x011c_bd68;
    const VALUE: u8 = 2;
    const VALUE_2: u8 = 3;
    let fraction = if positive == 1 {
        e.inline_helper().call(0x0061_6a20, &args![this]).f32()
    } else {
        e.inline_helper().call(0x0061_6a40, &args![this]).f32()
    };
    let fraction = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        fraction.to_bits(),
    )));
    if (component_setting_float(e, THRESHOLD_ONE) <= fraction)
        && (component_setting_float(e, THRESHOLD_TWO) > fraction)
    {
        return 1;
    }
    if (component_setting_float(e, THRESHOLD_TWO) <= fraction)
        && (component_setting_float(e, THRESHOLD_THREE) > fraction)
    {
        return VALUE;
    }
    if component_setting_float(e, THRESHOLD_THREE) <= fraction {
        return VALUE_2;
    }
    0
}

// Typed from 006189c0
pub fn tes_test_topic_quest_list(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    const SLOT: u32 = 0x2c;
    const TES: u32 = 0x011c_3f2c;
    const FIELD_1: u32 = 1;
    e.vcall(this.addr(), SLOT, &args![]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_2fe0,
        crate::forms::components::tes_file_add_tes_form(
            e,
            crate::word_as(file),
            crate::word_as(this)
        )
    );
    let tes = e.mem.u32(TES);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_00f0,
        crate::forms::lifecycle::tesdatahandler_get_b_master_save(e, crate::word_as(tes))
    );
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(this))
    );
    while node != 0 {
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, node)
        );
        let entry = e.mem.u32(slot);
        node = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0072_6070,
            engine_core::typed::leaf::word_at_4(e, node)
        );
        let infos = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
        );
        let count = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, infos)
        );
        let mut index = 0u32;
        while index < count {
            let at = engine_core::typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0087_7a30,
                engine_core::typed::leaf::array_element(e, infos, index)
            );
            let info = e.mem.u32(at);
            if info != 0 {
                let byte = u32::from(engine_core::typed_call!(crate::forms::FAMILY, 0x0047_1c20, crate::forms::operations::tes_file_get_master(e, crate::word_as(file)); registers file).u8());
                let tes = e.mem.u32(TES);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0046_0270, crate::forms::methods::tes_data_handler_save_form(e, crate::word_as(tes), crate::word_as(info), crate::word_as(byte)); words tes, info, byte);
            }
            index += FIELD_1;
        }
    }
    true
}

// Typed from 00646800
pub fn combat_formulas_get_body_part_condition(
    e: &mut Engine,
    owner: Ptr,
    index: i32,
    keep_value: bool,
) -> f32 {
    const FIRST: i32 = 0x19;
    const LIMIT: i32 = 0x1f;
    const SLOT: u32 = 0xc;
    const HUNDRED_FLOAT: u32 = 0x0101_6410;
    const ZERO_DOUBLE: u32 = 0x0101_2060;
    const MASK: u8 = 0x41;
    let mut condition = 1.0f32;
    if (FIRST..=LIMIT).contains(&index) {
        let value = e.vcall(owner.addr(), SLOT, &args![index]).f32();
        let hundred = e.mem.f32(HUNDRED_FLOAT);
        condition = engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_ebd0,
            crate::draw_f::helpers::float_min(
                e,
                crate::word_as(hundred),
                crate::word_as(engine_core::x87::x87_quiet(value))
            )
        );
        if !keep_value {
            let zero = e.mem.f64(ZERO_DOUBLE);
            condition = if (component_x87_compare(f64::from(condition), zero) & MASK) != 0 {
                0.0f32
            } else {
                1.0f32
            };
        }
    }
    condition
}

// Typed from 006482f0
#[allow(clippy::too_many_arguments)]
pub fn gameplayformulas_update_float_pair(
    e: &mut Engine,
    first_out: Ptr,
    second_out: Ptr,
    third: f32,
    fourth: f32,
    mode: u32,
    flag: bool,
    first_factor: f32,
    second_factor: f32,
    third_factor: f32,
    other_flag: bool,
) {
    const ONE: u32 = 0x0101_2070;
    const RECORD: u32 = 0x011d_198c;
    const RECORD_2: u32 = 0x011d_00e4;
    const RECORD_3: u32 = 0x011d_1998;
    const RECORD_4: u32 = 0x011d_06b8;
    const RECORD_5: u32 = 0x011d_0568;
    const RECORD_6: u32 = 0x011d_02b0;
    const RECORD_7: u32 = 0x011d_009c;
    const CASE: u32 = 2;
    const CASE_2: u32 = 3;
    const RECORD_8: u32 = 0x011d_022c;
    const CASE_3: u32 = 4;
    let one = e.mem.f64(ONE);
    let (a, b) = (first_out.addr(), second_out.addr());
    let (f1, f2, f3) = (
        first_factor.to_bits(),
        second_factor.to_bits(),
        third_factor.to_bits(),
    );
    let base = component_setting_bits(e, RECORD);
    let inverse = crate::native::to_float(
        (crate::native::Main24::narrow(1.0f64)
            / crate::native::Main24::narrow(
                (crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(base),
                ))) + crate::native::Main24::narrow(one))
                .wide(),
            ))
        .wide(),
    )
    .to_bits();
    let scale = component_setting_bits(e, RECORD_2);
    let value = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(fourth.to_bits()),
    ))) * crate::native::Main24::narrow(engine_core::x87::x87_m32(scale)))
    .wide();
    let value = crate::native::to_float(
        (crate::native::Main24::narrow(value)
            / crate::native::Main24::narrow(engine_core::x87::x87_m32(third.to_bits())))
        .wide(),
    )
    .to_bits();
    let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x004d_d130, crate::dispatch::forward::renderer_forward_powf(e, crate::word_as(engine_core::x87::x87_quiet_bits(value)), crate::word_as(engine_core::x87::x87_quiet_bits(inverse))); registers engine_core::x87::x87_quiet_bits(value), engine_core::x87::x87_quiet_bits(inverse)).f64();
    e.mem.set_u32(a, crate::native::to_float(result).to_bits());
    let scale = component_setting_bits(e, RECORD_2);
    let ratio = (crate::native::Main24::narrow(f64::from(f32::from_bits(
        engine_core::x87::x87_quiet_bits(e.mem.u32(a)),
    ))) / crate::native::Main24::narrow(engine_core::x87::x87_m32(scale)))
    .wide();
    let divisor = component_setting_bits(e, RECORD_3);
    e.mem.set_u32(
        b,
        crate::native::to_float(
            (crate::native::Main24::narrow(ratio)
                / crate::native::Main24::narrow(f64::from(f32::from_bits(
                    engine_core::x87::x87_quiet_bits(divisor),
                ))))
            .wide(),
        )
        .to_bits(),
    );
    let mut third_case = false;
    match mode.wrapping_sub(1) {
        0 | 1 => {
            if ((mode == 1) && (!flag)) && (!other_flag) {
                component_grow_factor_first(e, a, f1, RECORD_4);
                component_grow_factor_first(e, b, f1, RECORD_5);
            }
            if flag && (!other_flag) {
                component_grow_factor_first(e, a, f2, RECORD_6);
                component_grow_factor_first(e, b, f2, RECORD_7);
            }
        }
        CASE => third_case = true,
        CASE_2 => {
            if (!flag) && (!other_flag) {
                let first = component_scaled_term(e, a, f1, RECORD_4);
                let second = component_scaled_term(e, b, f3, RECORD_8);
                component_add_terms(e, a, first, second);
                let first = component_scaled_term(e, b, f1, RECORD_5);
                let second = component_scaled_term(e, b, f3, RECORD_8);
                component_add_terms(e, b, first, second);
            } else {
                component_grow_factor_first(e, a, f3, RECORD_8);
                component_grow_factor_first(e, b, f3, RECORD_8);
            }
        }
        CASE_3 => {
            if flag && (!other_flag) {
                let first = component_factor_term(e, a, f2, RECORD_6);
                let second = component_factor_term(e, a, f3, RECORD_8);
                component_add_terms(e, a, first, second);
                let first = component_factor_term(e, b, f2, RECORD_7);
                let second = component_factor_term(e, b, f3, RECORD_8);
                component_add_terms(e, b, first, second);
            } else {
                component_grow_factor_first(e, a, f3, RECORD_8);
                component_grow_factor_first(e, b, f3, RECORD_8);
            }
            third_case = true;
        }
        _ => {}
    };
    if third_case {
        component_grow_factor_first(e, a, f3, RECORD_8);
        component_grow_factor_first(e, b, f3, RECORD_8);
    }
}

// Typed from 0066de80
pub fn get_first(_e: &mut Engine, value: i32) -> bool {
    const FIRST: i32 = 7;
    const LIMIT: i32 = 8;
    (FIRST..=LIMIT).contains(&value)
}

// Typed from 0066e010
pub fn construct(e: &mut Engine, this: Ptr, reference: u32) -> Ptr {
    component_construct(e, this, reference)
}

// Typed from 0066e920
pub fn actor_value_info_by_index(e: &mut Engine, index: i32) -> u32 {
    const ACTOR_VALUE_COUNT: i32 = 0x4d;
    const ACTOR_VALUE_INFOS: u32 = 0x011d_61c8;
    const POINTER_SIZE: u32 = 4;
    if (0..ACTOR_VALUE_COUNT).contains(&index) {
        e.mem
            .u32(ACTOR_VALUE_INFOS + (POINTER_SIZE * u32::from_ne_bytes(index.to_ne_bytes())))
    } else {
        0
    }
}

// Typed from 00670670
pub fn experiencepoints_query_stride(e: &mut Engine, level: i32, table: u32, count: i32) -> i32 {
    const STRIDE: u32 = 8;
    const FIELD_4: u32 = 4;
    let mut chosen = -1;
    let mut fallback = 0i32;
    let mut index = 0i32;
    while (index < count) && (chosen < 0) {
        let pair =
            table.wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE));
        let threshold_object = e.mem.u32(pair);
        let threshold = component_object_value(e, threshold_object);
        let value_object = e.mem.u32(pair + FIELD_4);
        if level > threshold {
            fallback = component_object_value(e, value_object);
        } else {
            chosen = component_object_value(e, value_object);
        }
        index = index.wrapping_add(1);
    }
    if chosen < 0 {
        fallback
    } else {
        chosen
    }
}

// Typed from 0067f760
pub fn package_location_init_item(e: &mut Engine, this: Ptr, owner: Ptr) {
    const LOC_TYPE_OBJECT_TYPE: i32 = 5;
    const P_OBJECT: u32 = 8;
    const FRAME_BYTES: u32 = 4;
    const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
    const RECORD: u32 = 0x0106_8d90;
    const RECORD_2: u32 = 0x0106_8d38;
    const TYPE_TES_OBJECT_CELL: u32 = 0x0118_3fb4;
    const RECORD_3: u32 = 0x0106_8ee0;
    const RECORD_4: u32 = 0x0106_8e90;
    const CASE: i8 = 4;
    const RECORD_5: u32 = 0x0106_8e40;
    const RECORD_6: u32 = 0x0106_8de8;
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_8ca0,
        crate::forms::records::package_location_get_loc_type(e, crate::word_as(this))
    ) == LOC_TYPE_OBJECT_TYPE
    {
        return;
    }
    let stored = (Ptr::<()>::new(e.mem.u32(this.byte_add(P_OBJECT).addr()))).addr();
    let id = e.with_stack(FRAME_BYTES, |e, id_slot| {
        e.mem.set_u32(id_slot.addr(), stored);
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
        e.mem.u32(id_slot.addr())
    });
    match e.mem.i8(this.addr()) {
        0 => {
            let reference = component_lookup_and_cast(e, id, TYPE_TES_OBJECT_REFR);
            if !reference.is_null() {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3c0,
                    crate::forms::lifecycle::package_location_set_loc_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference)
                    )
                );
            } else {
                component_report_missing(e, owner, id, RECORD, RECORD_2);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f3c0,
                    crate::forms::lifecycle::package_location_set_loc_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::NULL)
                    )
                );
            }
        }
        1 => {
            let cell = component_lookup_and_cast(e, id, TYPE_TES_OBJECT_CELL);
            if !cell.is_null() {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f410,
                    crate::forms::lifecycle::package_location_set_loc_cell(
                        e,
                        crate::word_as(this),
                        crate::word_as(cell)
                    )
                );
            } else {
                component_report_missing(e, owner, id, RECORD_3, RECORD_4);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f410,
                    crate::forms::lifecycle::package_location_set_loc_cell(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::NULL)
                    )
                );
            }
        }
        CASE => {
            let object = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_39c0,
                crate::forms::tesform::form_by_id(e, crate::word_as(id))
            ))
            .ptr::<()>();
            if !object.is_null() {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f460,
                    crate::forms::lifecycle::packagelocation_initialize_loc_type_object(
                        e,
                        crate::word_as(this),
                        crate::word_as(object)
                    )
                );
            } else {
                component_report_missing(e, owner, id, RECORD_5, RECORD_6);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0067_f460,
                    crate::forms::lifecycle::packagelocation_initialize_loc_type_object(
                        e,
                        crate::word_as(this),
                        crate::word_as(Ptr::<()>::NULL)
                    )
                );
            }
        }
        _ => {}
    };
}

// Typed from 00858730
pub fn tessaveloadgame_test_section_enter(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    const LOAD_SECTION: u32 = 0x011d_e494;
    const MSG_LOAD_FORM_SECTION: u32 = 0x0108_07fc;
    const M_P_BUFFER: u32 = 0x14;
    const FRAME: u32 = 0x140;
    const SAVE_LOAD_GAME: u32 = 0x011d_e45c;
    const SOURCE: u32 = 0;
    const ARGUMENT: u32 = 4;
    const FIELD_2: u32 = 2;
    const FORM_TYPE_NAME_TABLE: u32 = 0x0118_7004;
    const STEP: u32 = 0xc;
    const TEXT: u32 = 0x20;
    const FORMAT_LOAD_ERROR: u32 = 0x0108_0780;
    const FIELD_3: u32 = 3;
    const HEADER: u32 = 0x10;
    const SLOT: u32 = 0x60;
    const M_P_INIT_ARRAY: u32 = 0x20;
    const ARGUMENT_2: u32 = 0x18;
    const ARGUMENT_3: u32 = 0x32;
    const ARGUMENT_4: u32 = 0x10;
    const SLOT_2: u32 = 0x130;
    const M_I_QUEUED_REMOVE_CHANGES: u32 = 0x54;
    if !component_game_unavailable(e, this) {
        return false;
    }
    let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
    let change_data = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_5130,
        crate::forms::operations::change_data_query(
            e,
            crate::word_as(changes),
            crate::word_as(form)
        )
    ))
    .ptr::<()>();
    if change_data.is_null() {
        return false;
    }
    let buffer = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0072_6070,
        engine_core::typed::leaf::word_at_4(e, change_data)
    );
    if buffer == 0 {
        return false;
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(LOAD_SECTION),
            crate::word_as(MSG_LOAD_FORM_SECTION)
        )
    );
    e.mem.set_u32(
        this.byte_add(M_P_BUFFER).addr(),
        (Ptr::<()>::new(buffer)).addr(),
    );
    let frame = e.mem.alloc(FRAME);
    let game = Ptr::<()>::new(e.mem.u32(SAVE_LOAD_GAME));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(game),
            crate::word_as(Ptr::<()>::new(frame + SOURCE)),
            crate::word_as(ARGUMENT)
        )
    );
    let saved_type = e.mem.u8((frame + SOURCE) + FIELD_2);
    let form_type = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32();
    if form_type != u32::from(saved_type) {
        let current_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_0e30,
            crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                e,
                crate::word_as(form)
            )
        );
        let saved_name = e
            .mem
            .u32(FORM_TYPE_NAME_TABLE + u32::from(saved_type) * STEP);
        let id = engine_core::typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0084_e3a0,
            engine_core::typed::leaf::word_at_c(e, form)
        );
        e.call(
            0x00ec_623a,
            &args![
                frame + TEXT,
                FORMAT_LOAD_ERROR,
                id,
                saved_name,
                current_name
            ],
        );
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_51f0, crate::forms::operations::tessaveloadgame_test(e, crate::word_as(changes), crate::word_as(form), crate::word_as(1u8)); words changes, form, 1u8);
        e.mem
            .set_u32(this.byte_add(M_P_BUFFER).addr(), (Ptr::<()>::NULL).addr());
        engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(LOAD_SECTION))
        );
        e.mem.free(frame);
        return false;
    }
    let size = u32::from(e.mem.u16(frame + SOURCE));
    let flags = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0055_9450,
        engine_core::typed::leaf::word_at_0(e, change_data)
    );
    let flags = e
        .inline_helper()
        .call(0x0085_9120, &args![this, form, flags])
        .u32();
    let version = e.mem.u8((frame + SOURCE) + FIELD_3);
    {
        let word_1 = u32::from(version);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0086_1ee0, crate::forms::record_streams::tessaveloadgame_update_log_error(e, crate::word_as(this), crate::word_as(word_1)); words this, word_1)
    };
    let id = engine_core::typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0084_e3a0,
        engine_core::typed::leaf::word_at_c(e, form)
    );
    let header = Ptr::<()>::new(frame + HEADER);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_8aa0,
        crate::forms::lifecycle::tessaveloadgame_initialize_i_flags_2(
            e,
            crate::word_as(header),
            crate::word_as(Ptr::<()>::new(frame + SOURCE)),
            crate::word_as(id),
            crate::word_as(flags)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b090,
        crate::forms::bgs_explosion::set_word_84(e, crate::word_as(this), crate::word_as(header))
    );
    let was_set = component_game_unavailable(e, this);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), 1u32)
    );
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(form), 1u8); words form, 1u32);
    engine_core::typed_call!(
        super::FAMILY,
        0x0085_ac30,
        super::initial_data::load_initial(e, this, form, flags)
    );
    e.vcall(form.addr(), SLOT, &args![flags, 0u32]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, crate::word_as(this), u32::from(was_set))
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_b090,
        crate::forms::bgs_explosion::set_word_84(e, crate::word_as(this), 0u32)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_6850,
        crate::forms::lifecycle::set_m_c_minor_version(e, crate::word_as(this))
    );
    if (Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_INIT_ARRAY).addr()))).is_null() {
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_2))
        )
        .addr();
        let array = if block != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0086_3e00,
                crate::forms::operations::tessaveloadgame_construct_7(
                    e,
                    crate::word_as(block),
                    crate::word_as(ARGUMENT_3),
                    crate::word_as(ARGUMENT_3)
                )
            ))
            .ptr::<()>()
        } else {
            Ptr::<()>::NULL
        };
        e.mem
            .set_u32(this.byte_add(M_P_INIT_ARRAY).addr(), array.addr());
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(ARGUMENT_4))
    )
    .addr();
    let record = if block != 0 {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0085_7280, crate::forms::lifecycle::tessaveloadgame_initialize_i_flags(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(form), crate::word_as(flags), 0u32, crate::word_as(version)); words Ptr::<()>::new(block), form, flags, 0u32, version).addr()
    } else {
        0u32
    };
    e.mem.set_u32(frame + SLOT_2, record);
    let array = Ptr::<()>::new(e.mem.u32(this.byte_add(M_P_INIT_ARRAY).addr()));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0086_3d90,
        crate::forms::lifecycle::tessaveloadgame_query_array_add_at(
            e,
            crate::word_as(array),
            crate::word_as(frame + SLOT_2)
        )
    );
    let _ = size;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0085_8700,
        crate::forms::components::tessaveloadgame_clear(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(buffer))
        )
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
            e,
            crate::word_as(change_data),
            0u32
        )
    );
    let queued = e.mem.u32(this.byte_add(M_I_QUEUED_REMOVE_CHANGES).addr());
    if queued != 0 {
        let changes = Ptr::<()>::new(e.mem.u32(this.addr()));
        engine_core::typed_call!(super::FAMILY,0x0085_5150,super::save_maps::clear_flags(e,changes, form, queued);inline);
        e.mem
            .set_u32(this.byte_add(M_I_QUEUED_REMOVE_CHANGES).addr(), 0);
    }
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(LOAD_SECTION))
    );
    e.mem.free(frame);
    true
}

// Typed from 00863bc0
pub fn tessaveloadgame_initialize_offset(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    key_out: Ptr,
    value_out: Ptr,
) {
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const M_UI_HASH_SIZE: u32 = 4;
    const M_PPK_HASH_TABLE: u32 = 8;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    let item = e.mem.u32(position.addr());
    let key = e.mem.u8(item + FIELD_4);
    e.mem.set_u8(key_out.addr(), key);
    let value = e.mem.u32(item + FIELD_8);
    e.mem.set_u32(value_out.addr(), value);
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let mut index = e
        .vcall(this.addr(), SLOT, &args![u32::from(key)])
        .u32()
        .wrapping_add(1);
    while index < e.mem.u32(this.byte_add(M_UI_HASH_SIZE).addr()) {
        let table = e.mem.u32(this.byte_add(M_PPK_HASH_TABLE).addr());
        let entry = e.mem.u32(table.wrapping_add(index.wrapping_mul(STRIDE)));
        if entry != 0 {
            e.mem.set_u32(position.addr(), entry);
            return;
        }
        index += FIELD_1;
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00863db0
pub fn tessaveloadgame_release(e: &mut Engine, this: Ptr) {
    const M_P_BASE: u32 = 4;
    const M_UI_SIZE: u32 = 0xc;
    const STRIDE: u32 = 4;
    const FIELD_1: u32 = 1;
    const M_UI_E_SIZE: u32 = 0x10;
    let base = e.mem.u32(this.byte_add(M_P_BASE).addr());
    let mut index = 0u32;
    while index < e.mem.u32(this.byte_add(M_UI_SIZE).addr()) {
        e.mem
            .set_u32(base.wrapping_add(index.wrapping_mul(STRIDE)), 0);
        index += FIELD_1;
    }
    e.mem.set_u32(this.byte_add(M_UI_SIZE).addr(), 0);
    e.mem.set_u32(this.byte_add(M_UI_E_SIZE).addr(), 0);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_16a0, update_allocate_pointer_array(Ptr)),
        entry!(0x0046_2dc0, tesdatahandler_update_offset(Ptr, Ptr, u32, Ptr, u32) -> u32),
        entry!(0x0046_5010, tes_data_handler_get_compiled_file(Ptr, i32) -> Ptr),
        entry!(0x0047_2150, tes_file_next_form(Ptr, u8) -> bool),
        entry!(0x0047_4a00, query_argument(Ptr) -> u32),
        entry!(0x0047_4a40, query_argument_2(Ptr) -> u32),
        entry!(0x0047_5220, destruct(Ptr)),
        entry!(0x0047_5a00, bgs_destructible_object_form_has_valid_stages(Ptr) -> bool),
        entry!(
            0x0047_7640,
            bgs_destructible_object_form_queue_files(Ptr, u32, u32, u32)
        ),
        entry!(
            0x0047_7d10,
            bgsdestructibleobjectform_invoke_get_extra_list(Ptr)
        ),
        entry!(0x0048_1190, tes_biped_model_form_get_icon_ov2(Ptr, u32) -> u32),
        entry!(0x0048_11e0, tes_biped_model_form_get_biped_model(Ptr, u32) -> u32),
        entry!(0x0048_1a90, tescontainer_update_in_order(Ptr, Ptr)),
        entry!(0x0048_8d70, tes_leveled_list_load_game(Ptr, Ptr)),
        entry!(0x0048_9540, tes_model_get_model_length(u32) -> u32),
        entry!(0x0048_95b0, tes_model_get_model(u32) -> u32),
        entry!(0x0048_98f0, tesmodel_get_primary_table(u32) -> u32),
        entry!(0x0048_d330, tes_spell_list_save(Ptr)),
        entry!(0x0048_d630, tes_spell_list_copy_component(Ptr, u32)),
        entry!(0x0048_d830, tesspelllist_test_spell_list(Ptr, u32) -> bool),
        entry!(0x0048_d880, tesspelllist_test(Ptr, u32) -> bool),
        entry!(0x004a_7cf0, bgssceneinfo_get_limit(Ptr, i32) -> u32),
        entry!(0x004a_8f70, bgs_scene_info_query_scene_info_counter(Ptr, i32) -> f32),
        entry!(0x004b_1550, get_unclamped_z_angle_from_vector(Ptr) -> f32),
        entry!(0x004b_15e0, globalfunc_get_half_turn(f32, f32, Ptr) -> f32),
        entry!(0x004b_6b20, globalfunc_update_offset(Ptr, Ptr)),
        entry!(0x004b_6bc0, globalfunc_update_offset_2(Ptr, Ptr)),
        entry!(0x004b_6c70, globalfunc_update_offset_3(Ptr, Ptr)),
        entry!(0x004b_75a0, bs_stristr(Ptr, Ptr) -> u32),
        entry!(0x004b_c550, item_change_item_change(Ptr, Ptr, i32) -> Ptr),
        entry!(0x004b_cdb0, item_change_get_item_health(Ptr, bool) -> f32),
        entry!(0x004b_d350, item_change_get_charge(Ptr) -> f32),
        entry!(0x004b_d740, item_change_get_item_ownership(Ptr) -> u32),
        entry!(0x004b_d7a0, item_change_get_hot_key(Ptr) -> i32),
        entry!(0x004b_d8d0, item_change_has_mod_effect_active(Ptr, u8, Ptr) -> bool),
        entry!(0x004b_d9d0, inventorychanges_get_case(Ptr, u32, u8) -> f32),
        entry!(0x004b_dc70, item_change_remove_is_modding(Ptr)),
        entry!(0x004b_dcc0, item_change_get_poison(Ptr) -> u32),
        entry!(0x004b_dd20, inventorychanges_set_rank(Ptr, u32)),
        entry!(0x004b_dd80, inventorychanges_invoke_extra_get_poison(Ptr)),
        entry!(0x004b_e200, item_change_get_icon_one(Ptr, u32) -> u32),
        entry!(0x004b_f220, inventory_changes_get_inventory_changes(u32) -> u32),
        entry!(0x004b_fb30, inventorychanges_query_hot_key_table_entry(u32, i32) -> u32),
        entry!(0x004c_0c30, inventorychanges_get_weapon_type(Ptr) -> bool),
        entry!(0x004c_0c60, inventorychanges_get_weapon_type_2(Ptr) -> bool),
        entry!(
            0x004c_b4b0,
            inventory_changes_remove_gold(Ptr, u32, i32, u32)
        ),
        entry!(0x004d_7890, query_tree_callback(u32, u32, u32, u32) -> u32),
        entry!(0x004d_8690, update_item_text(Ptr, u32, u32)),
        entry!(0x004f_93b0, bgs_constructible_object_construct(Ptr) -> Ptr),
        entry!(0x004f_94b0, bgs_constructible_object_destruct(Ptr)),
        entry!(0x004f_e310, destruct_2(Ptr)),
        entry!(0x0050_3280, tes_ammo_save(Ptr)),
        entry!(0x0050_4710, tes_casino_save(Ptr)),
        entry!(0x0050_9510, tes_furniture_is_sit_marker(u32) -> bool),
        entry!(0x0050_9de0, get_zero_double(Ptr, f32) -> bool),
        entry!(0x0050_9e20, get_zero_double_2(Ptr, f32) -> bool),
        entry!(0x0050_9e60, get_zero_double_3(Ptr, f32) -> bool),
        entry!(0x0050_9ea0, get_zero_double_4(Ptr, f32) -> bool),
        entry!(0x0050_b320, tes_form_test_record(Ptr, u32) -> bool),
        entry!(0x0050_b840, tes_form_test_record_2(Ptr, u32) -> bool),
        entry!(0x0050_bd10, tes_form_test_record_3(Ptr, u32) -> bool),
        entry!(0x0050_c870, component_destructors_destruct(Ptr)),
        entry!(0x0051_0770, tes_object_acti_init_item(Ptr)),
        entry!(0x0051_1e40, tes_object_arma_construct(Ptr) -> Ptr),
        entry!(0x0051_1f60, tes_object_arma_destruct(Ptr)),
        entry!(0x0051_2bd0, component_destructors_destruct_2(Ptr)),
        entry!(0x0051_46d0, component_destructors_destruct_3(Ptr)),
        entry!(0x0051_4870, tes_object_book_init_item(Ptr)),
        entry!(0x0051_4de0, tes_object_book_save(Ptr)),
        entry!(0x0051_55b0, destructor_vtables_destruct(Ptr)),
        entry!(0x0051_56d0, tes_object_clot_init_item(Ptr)),
        entry!(0x0051_5f40, tes_object_clot_save(Ptr)),
        entry!(0x0051_6370, tes_object_cont_init_item(Ptr)),
        entry!(0x0051_9e70, destructor_vtables_00519_e70_destruct(Ptr)),
        entry!(0x0051_a840, destructor_vtables_0051_a840_destruct(Ptr)),
        entry!(0x0051_b200, destruct_3(Ptr)),
        entry!(0x0051_c220, cnam_test_memcmp(Ptr, u32) -> bool),
        entry!(0x0052_2c80, tes_object_weap_get_combat_weapon_type(Ptr) -> u32),
        entry!(0x0052_4b80, tesobjectweap_query_data(Ptr, bool) -> f32),
        entry!(0x0052_4be0, tesobjectweap_query_data_2(Ptr, bool) -> f32),
        entry!(0x0052_d3d0, tes_image_space_modifier_init_item(Ptr)),
        entry!(0x0058_cbc0, update_pointer_set(Ptr, u32)),
        entry!(0x0058_ccf0, update_pointer_set_2(Ptr, u32)),
        entry!(0x0058_e560, bgs_impact_data_init_item(Ptr)),
        entry!(0x0059_06f0, bgs_message_init_item(Ptr)),
        entry!(0x0059_2220, bgs_radiation_stage_find_stage_for_rad_level(f32) -> u32),
        entry!(0x0059_2d20, bgs_texture_set_create_shader_texture_set(Ptr) -> u32),
        entry!(0x0059_8a70, media_set_init_item(Ptr)),
        entry!(0x0059_acd0, tescaravan_test_form_compare_all_components(Ptr, Ptr) -> bool),
        entry!(0x005a_6b70, tesloadscreen_update_tes_form_get_file(Ptr)),
        entry!(0x005e_2b50, tessound_get_limit(i32) -> u32),
        entry!(0x005e_9880, bgs_quest_perk_entry_init_item(Ptr, Ptr)),
        entry!(0x005e_9c00, bgs_ability_perk_entry_init_item(Ptr, Ptr)),
        entry!(0x005e_b900, bgsperk_query_entry_rank(Ptr, u8) -> u32),
        entry!(0x005e_d4f0, test_offset(Ptr, u32) -> bool),
        entry!(0x005e_e380, bgsragdoll_invoke_argument(Ptr)),
        entry!(0x005e_e510, data_invoke_argument(Ptr)),
        entry!(0x005e_e580, raps_invoke_argument(Ptr)),
        entry!(0x005e_ea20, bgs_ragdoll_init_item(Ptr)),
        entry!(0x005f_5080, tes_challenge_init_item(Ptr)),
        entry!(0x005f_5480, teschallenge_invoke_offset(Ptr)),
        entry!(0x005f_5840, invoke_list_clear()),
        entry!(0x005f_5880, initialize_globals()),
        entry!(0x005f_77b0, tes_actor_base_destruct(Ptr)),
        entry!(0x005f_c9d0, tes_form_invoke_rank_list(Ptr)),
        entry!(
            0x0060_3280,
            bs_simple_array_update_get_form_type(Ptr, i32, Ptr)
        ),
        entry!(0x0060_5410, tesnpc_clone_3d(Ptr, Ptr) -> Ptr),
        entry!(
            0x0060_7420,
            tesnpc_invoke_log_message(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0060_e6a0, update_mask(Ptr, u32)),
        entry!(0x0060_e7c0, invoke_buffer_call(Ptr, Ptr)),
        entry!(0x0061_0c70, tesrace_initialize(Ptr, i32, u32)),
        entry!(0x0061_37b0, tesrace_query_hair_list(Ptr, u32) -> u32),
        entry!(0x0061_3810, tesrace_update_hair_list(Ptr, u32)),
        entry!(0x0061_38b0, tesrace_query_eye_list(Ptr, u32) -> u32),
        entry!(0x0061_3910, tesrace_update_eye_list(Ptr, u32)),
        entry!(0x0061_3970, tesrace_get_ptr(Ptr, i32, i32) -> Ptr),
        entry!(0x0061_3a20, tesrace_get_ptr_2(Ptr, i32, i32) -> Ptr),
        entry!(0x0061_3b20, tesrace_get_ptr_3(Ptr, i32, i32) -> Ptr),
        entry!(0x0061_3b60, tesrace_set_sound_file(Ptr, i32, i32, u32)),
        entry!(0x0061_3bb0, tesrace_get_limit(Ptr, i32, i32) -> u32),
        entry!(
            0x0061_3c00,
            tesrace_invoke_set_texture_name(Ptr, i32, i32, u32)
        ),
        entry!(0x0061_4640, tesrace_test_get_sex(Ptr, u32, u32, Ptr) -> bool),
        entry!(0x0061_48f0, tes_race_get_body_mod_texture_file_name(Ptr, u32, Ptr, Ptr) -> bool),
        entry!(0x0061_5300, get_step(i32) -> i32),
        entry!(0x0061_5580, object_set(Ptr, i32, f32)),
        entry!(0x0061_55c0, get_f64(Ptr, i32) -> f64),
        entry!(0x0061_6950, tes_reputation_query_in_order(Ptr, i32) -> u8),
        entry!(0x0061_89c0, tes_test_topic_quest_list(Ptr, Ptr) -> bool),
        entry!(0x0064_6800, combat_formulas_get_body_part_condition(Ptr, i32, bool) -> f32),
        entry!(
            0x0064_82f0,
            gameplayformulas_update_float_pair(Ptr, Ptr, f32, f32, u32, bool, f32, f32, f32, bool)
        ),
        entry!(0x0066_de80, get_first(i32) -> bool),
        entry!(0x0066_e010, construct(Ptr, u32) -> Ptr),
        entry!(0x0066_e920, actor_value_info_by_index(i32) -> u32),
        entry!(0x0067_0670, experiencepoints_query_stride(i32, u32, i32) -> i32),
        entry!(0x0067_f760, package_location_init_item(Ptr, Ptr)),
        entry!(0x0085_8730, tessaveloadgame_test_section_enter(Ptr, Ptr) -> bool),
        entry!(
            0x0086_3bc0,
            tessaveloadgame_initialize_offset(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x0086_3db0, tessaveloadgame_release(Ptr)),
    ]
}
