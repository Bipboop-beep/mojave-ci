//! Biped model selection, attachment and record output.
use super::{
    component_parts, components, fields, file_records, inventory_updates, methods, tesform, FAMILY,
};
use crate::{ai, animation, cell_refs, crt, dispatch, magic, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_0610, save_biped(Ptr)),
        entry!(0x0048_0af0,fills_slot(Ptr,u32,u8,Ptr)->bool),
        entry!(0x0048_0bd0, attach_model(Ptr, u32, u32, u32)),
        entry!(0x0048_0db0,model_of(Ptr)->Ptr),
    ]
}

fn swap_if_needed(e: &mut Engine, data: Ptr) {
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_3210,
            crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(data))
        );
    }
}

fn save_swap(e: &mut Engine, model: Ptr, tags: [u32; 3]) {
    typed_call!(
        FAMILY,
        0x0048_a520,
        file_records::tes_model_texture_swap_save(e, model, tags[0], tags[1], tags[2])
    );
}

// Typed from 00480610
pub fn save_biped(e: &mut Engine, biped: Ptr) {
    let data = biped.byte_add(4);
    swap_if_needed(e, data);
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, 0x5444_4d42u32, data.addr(), 8u32)
    );
    swap_if_needed(e, data);
    for (offset, body, flags, world, texture, icon) in [
        (
            0u32,
            [0x4c44_4f4d, 0x5444_4f4d, 0x5344_4f4d],
            0x4444_4f4du32,
            [0x3244_4f4d, 0x5432_4f4d, 0x5332_4f4d],
            0x4e4f_4349u32,
            0x4f43_494du32,
        ),
        (
            1,
            [0x3344_4f4d, 0x5433_4f4d, 0x5333_4f4d],
            0x4453_4f4d,
            [0x3444_4f4d, 0x5434_4f4d, 0x5334_4f4d],
            0x324f_4349,
            0x3243_494d,
        ),
    ] {
        let model = biped.byte_add(0xc + 32 * offset);
        save_swap(e, model, body);
        typed_call!(
            FAMILY,
            0x0048_9240,
            methods::tes_model_save_flags(e, model, flags)
        );
        save_swap(e, biped.byte_add(0x4c + 32 * offset), world);
        typed_call!(
            FAMILY,
            0x0048_e370,
            methods::tes_texture_save(e, biped.byte_add(0x8c + 12 * offset), texture)
        );
        typed_call!(
            FAMILY,
            0x0047_a240,
            methods::bgs_message_icon_save(e, biped.byte_add(0xa4 + 16 * offset), icon)
        );
    }
    typed_call!(
        FAMILY,
        0x0048_91d0,
        components::tes_model_save(e, biped.byte_add(0xc4), 0x5443_4d42u32, 0u32)
    );
}

// Typed from 00480db0
pub fn model_of(e: &mut Engine, form: Ptr) -> Ptr {
    if form.is_null() {
        return Ptr::NULL;
    }
    let kind=typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,form); registers form).u32();
    match kind {
        0x18 | 0x60 => form.byte_add(0x70),
        0x1a => form.byte_add(0x68),
        _ => Ptr::NULL,
    }
}

// Typed from 00480af0
pub fn fills_slot(e: &mut Engine, model: Ptr, slot: u32, flag: u8, container: Ptr) -> bool {
    let mask = e.mem.u32(model.addr().wrapping_add(4));
    if flag != 0 && slot == 1 && mask & 1 != 0 {
        return false;
    }
    if mask & 1u32.wrapping_shl(slot) != 0 {
        return true;
    }
    if container.is_null() {
        return false;
    }
    let head = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, container));
    if head == 0 {
        return false;
    }
    let mut node = typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(head))
    );
    let mut filled = false;
    while !filled
        && node != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
    {
        let form = super::actor_base_data::node_item(e, node);
        let part = typed_call!(FAMILY, 0x0048_0db0, model_of(e, Ptr::new(form)));
        if !part.is_null() {
            filled = typed_call!(
                FAMILY,
                0x0048_0af0,
                fills_slot(e, part, slot, flag, Ptr::NULL)
            );
        }
        node = super::actor_base_data::node_next(e, node);
    }
    filled
}

fn has_path(e: &mut Engine, model: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0048_cee0,
        component_parts::string_part_length(e, model.addr())
    ) != 0
}

// Typed from 00480bd0
pub fn attach_model(e: &mut Engine, model: Ptr, biped: u32, sex: u32, slot: u32) {
    let variant = if sex == 1 && !has_path(e, model.byte_add(0x2c)) {
        0
    } else {
        sex
    };
    let path = model
        .addr()
        .wrapping_add(variant.wrapping_shl(5))
        .wrapping_add(12);
    let form = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, model.addr(), 0u32, 0x0118_3978u32, 0x0118_3028u32, 0u32)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_bad0,
        crate::cell_refs::biped_anim::fn_004abad0(
            e,
            crate::word_as(biped),
            crate::word_as(form),
            crate::word_as(path),
            crate::word_as(slot)
        )
    );
    if !has_path(e, model.byte_add(0xc4)) {
        return;
    }
    let name = typed_call!(FAMILY,0x0048_0ce0,inventory_updates::tes_biped_model_form_constraint_template_name(e,model); inline);
    e.with_stack(4, |e, pointer| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, pointer, Ptr::NULL)
        );
        let loader = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            cell_refs::FAMILY,
            0x0044_72a0,
            cell_refs::model_requests::model_loader_find_model(e, Ptr::new(loader), name, pointer)
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
            let found = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            let object = typed_call!(
                dispatch::FAMILY,
                0x0043_b230,
                dispatch::scene::first_controller(e, Ptr::new(found))
            );
            let actor = typed_call!(
                cell_refs::FAMILY,
                0x0043_f010,
                cell_refs::fields::modelloader_read_u32_at_2b0(e, Ptr::new(biped))
            );
            typed_call!(
                ai::FAMILY,
                0x008b_bc40,
                ai::actor_p6::apply_constr_template(e, actor, object.addr())
            );
        }
        typed_call!(
            magic::FAMILY,
            0x0040_c110,
            magic::operations::invoke_2(e, pointer)
        );
    });
}
