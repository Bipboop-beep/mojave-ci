use super::{components, conditions, fallout_shared, methods, operations, tesform, FAMILY};
use crate::{ai, dispatch, extra_data, magic, multibound, scene};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_e180, destroy(Ptr)),
        entry!(0x005f_e600,copy_for_reference(Ptr,u8,u32)->u32),
    ]
}

fn set_parent(e: &mut Engine, idle: Ptr, parent: u32) {
    typed_call!(
        ai::FAMILY,
        0x008d_8040,
        ai::records::low_process_set_generic_location(e, idle, Ptr::new(parent))
    );
}
fn set_previous(e: &mut Engine, idle: Ptr, previous: u32) {
    typed_call!(
        ai::FAMILY,
        0x0067_3400,
        ai::fields::low_process_set_second_generic_location(e, idle, Ptr::new(previous))
    );
}
fn unlink_idle(e: &mut Engine, array: u32, idle: Ptr, root: bool) {
    if array == 0 {
        return;
    }
    let index = e.call(0x004d_6100, &args![array, idle]).u32();
    if index == u32::MAX {
        return;
    }
    if root {
        let next = typed_call!(
            ai::FAMILY,
            0x004d_6170,
            ai::actor_update::form_array_at(e, Ptr::new(array), index.wrapping_add(1))
        );
        if next != 0 {
            let previous = typed_call!(
                multibound::FAMILY,
                0x0067_33e0,
                multibound::getters::word_at_48(e, idle)
            );
            set_previous(e, Ptr::new(next), previous);
        }
    }
    typed_call!(
        scene::FAMILY,
        0x0048_6b80,
        scene::containers::words_remove_at(e, Ptr::new(array), index)
    );
    e.call(0x0061_bdc0, &args![array]);
}

// Typed from 005fe180
/// Detach the idle unless the holder is clearing all forms, then release its children.
pub fn destroy(e: &mut Engine, idle: Ptr) {
    let base = idle.addr();
    e.mem.set_u32(base, 0x0104_9d0c);
    e.mem.set_u32(base + 0x18, 0x0104_9ce8);
    typed_call!(FAMILY, 0x005f_e400, methods::invoke_holder(e, idle));
    let holder = e.mem.u32(0x011c_3f2c);
    if typed_call!(
        extra_data::FAMILY,
        0x0042_26e0,
        extra_data::followers::clearing_data(e, holder)
    ) == 0
    {
        if typed_call!(
            ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, idle)
        ) != 0
        {
            let parent = typed_call!(
                ai::FAMILY,
                0x0080_41a0,
                ai::actor_frame::generic_location(e, idle)
            );
            typed_call!(
                FAMILY,
                0x005f_f5d0,
                operations::invoke_offset(e, Ptr::new(parent), base)
            );
        } else {
            for (getter, root) in [(0x0060_05c0, true), (0x0060_0690, false)] {
                let manager = e.mem.u32(0x011c_b6a0);
                let array = e.call(getter, &args![manager, idle]).u32();
                unlink_idle(e, array, idle, root);
            }
        }
    }
    if e.mem.u32(base + 0x40) != 0 {
        let count = typed_call!(FAMILY, 0x005f_f4a0, methods::get_offset_16(e, idle));
        for index in 0..count {
            let child = typed_call!(
                FAMILY,
                0x005f_f4d0,
                methods::ni_form_array_query_form_at(e, idle, index)
            );
            set_parent(e, Ptr::new(child), 0);
            if child != 0 {
                e.vcall(child, 0x10, &args![1u32]);
            }
        }
        let children = e.mem.u32(base + 0x40);
        if children != 0 {
            e.vcall(children, 0, &args![1u32]);
        }
    }
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, idle.byte_add(0x4c))
    );
    typed_call!(FAMILY, 0x0068_08b0, conditions::destruct(e, base + 0x30));
    typed_call!(
        FAMILY,
        0x0051_b950,
        fallout_shared::destroy_member_30(e, base + 0x18)
    );
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

fn remap(e: &mut Engine, map: u32, field: u32) -> u32 {
    e.with_stack(4, |e, out| {
        let key = e.mem.u32(field);
        let ok = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(map), key, out.cast())
        );
        let value = e.mem.u32(out.addr());
        if ok != 0 && value != 0 {
            value
        } else {
            e.mem.u32(field)
        }
    })
}

// Typed from 005fe600
/// Map the two relationships separately and copy children in their original order.
pub fn copy_for_reference(e: &mut Engine, idle: Ptr, flag: u8, reference: u32) -> u32 {
    let base = idle.addr();
    let flag = u32::from(flag);
    let made = typed_call!(
        FAMILY,
        0x0048_67a0,
        tesform::copy_form(e, base, flag, reference)
    );
    let copy = components::component_checked_cast(e, made, 0x0118_3028, 0x0118_6a18);
    let parent = remap(e, reference, base + 0x44);
    set_parent(e, Ptr::new(copy), parent);
    let previous = remap(e, reference, base + 0x48);
    set_previous(e, Ptr::new(copy), previous);
    let array = e.mem.u32(base + 0x40);
    if array != 0 {
        e.call(0x0061_bdc0, &args![array]);
        let array = e.mem.u32(base + 0x40);
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
        let target = typed_call!(
            FAMILY,
            0x005f_e770,
            methods::update_allocate(e, Ptr::new(copy))
        );
        e.call(0x0086_4280, &args![target, count]);
        for index in 0..count {
            let current = e.mem.u32(base + 0x40);
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, current, index)
            );
            let element = e.mem.u32(slot);
            let value = e.vcall(element, 0x40, &args![flag, reference]).u32();
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), value);
                e.call(0x0061_bd20, &args![target, index, local]);
            });
        }
    }
    copy
}
