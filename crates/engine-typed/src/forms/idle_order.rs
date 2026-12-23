//! Idle form resolution and ordering in animation groups.
use super::{methods, records, tesform, FAMILY};
use crate::{ai, crt, dispatch, magic, multibound, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_eb90, initialize_idle(Ptr)),
        entry!(0x005f_edb0,insert_idle(Ptr)->bool),
        entry!(0x005f_efa0, order_successors(Ptr, u32)),
    ]
}
fn as_idle(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form, 0u32, 0x0118_3028u32, 0x0118_6a18u32, 0u32)
    )
}
fn describe_warning(e: &mut Engine, idle: Ptr, format: u32, id: Option<u32>) {
    e.with_stack(8, |e, label| {
        typed_call!(
            magic::FAMILY,
            0x0040_37b0,
            magic::lifecycle::calendar_get_date_string(e, label)
        );
        e.vcall(idle.addr(), 0x90, &args![label]);
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, label));
        if let Some(id) = id {
            e.call(0x005b_5e40, &args![format, id, text]);
        } else {
            e.call(0x005b_5e40, &args![format, text]);
        }
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, label)
        );
    });
}
fn warn_named(e: &mut Engine, idle: Ptr, format: u32) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, idle));
    let name = e.vcall(idle.addr(), 0x130, &[]);
    e.call(0x005b_5e40, &args![format, name.u32(), id]);
}
fn resolve_link(e: &mut Engine, idle: Ptr, offset: u32, format: u32) {
    let id = e.mem.u32(idle.addr() + offset);
    if id == 0 {
        return;
    }
    let (found, compiled) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        let file = typed_call!(
            FAMILY,
            0x0048_4e60,
            tesform::get_file(e, idle.addr(), -1i32)
        );
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, slot.addr(), file)
        );
        let compiled = e.mem.u32(slot.addr());
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, compiled));
        (as_idle(e, form), compiled)
    });
    if found == 0 {
        describe_warning(e, idle, format, Some(compiled));
    }
    if offset == 0x44 {
        typed_call!(
            ai::FAMILY,
            0x008d_8040,
            ai::records::low_process_set_generic_location(e, idle, Ptr::new(found))
        );
    } else {
        typed_call!(
            ai::FAMILY,
            0x0067_3400,
            ai::fields::low_process_set_second_generic_location(e, idle, Ptr::new(found))
        );
    }
}
// Typed from 005feb90
pub fn initialize_idle(e: &mut Engine, idle: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, idle)
    ) {
        return;
    }
    let conditions = typed_call!(
        dispatch::FAMILY,
        0x0043_6aa0,
        dispatch::refs::position(e, idle)
    );
    typed_call!(
        scripts::FAMILY,
        0x0068_0a20,
        scripts::condition::condition_init_item(e, conditions, idle.addr())
    );
    let section = typed_call!(
        FAMILY,
        0x005f_f160,
        methods::tes_idle_form_get_idle_anim_group_section(e, idle)
    ) as i32;
    if section >= 8 && !matches!(section, 20 | 21) {
        warn_named(e, idle, 0x0104_9ed8);
        typed_call!(
            FAMILY,
            0x005f_f190,
            methods::tesidleform_initialize_c_anim_data(e, idle, 7u32)
        );
    }
    resolve_link(e, idle, 0x44, 0x0104_9ea0);
    resolve_link(e, idle, 0x48, 0x0104_9e68);
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, idle.addr(), true)
    );
}
fn root(e: &mut Engine, idle: Ptr) -> u32 {
    let manager = e.mem.u32(0x011c_b6a0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_04f0,
        crate::forms::idle_manager::add_root_idle_array_of_model(
            e,
            crate::word_as(manager),
            crate::word_as(idle)
        )
    )
}
fn loose(e: &mut Engine, idle: Ptr) -> u32 {
    let manager = e.mem.u32(0x011c_b6a0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0690,
        crate::forms::idle_manager::loose_idle_array_of_model(
            e,
            crate::word_as(manager),
            crate::word_as(idle)
        )
    )
}
fn array_count(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array))
}
// Typed from 005fedb0
pub fn insert_idle(e: &mut Engine, idle: Ptr) -> bool {
    let parent = e.mem.u32(idle.addr() + 0x44);
    let previous = e.mem.u32(idle.addr() + 0x48);
    if typed_call!(
        FAMILY,
        0x005f_f200,
        records::tes_idle_form_c_anim_data_bit_6_set(e, idle)
    ) {
        let mut list = loose(e, idle);
        if list == 0 {
            root(e, idle);
            list = loose(e, idle);
        }
        if list == 0 {
            warn_named(e, idle, 0x0104_9f6c);
            return false;
        }
        let count = array_count(e, list);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_bc10,
            crate::forms::unplaced_a_006::large_array_insert(
                e,
                crate::word_as(list),
                crate::word_as(count),
                crate::word_as(idle)
            )
        );
        return true;
    }
    let list = if parent == 0 {
        root(e, idle)
    } else {
        typed_call!(
            FAMILY,
            0x005f_e770,
            methods::update_allocate(e, Ptr::new(parent))
        )
    };
    if list == 0 {
        describe_warning(e, idle, 0x0104_9f3c, None);
        return false;
    }
    let mut index = if previous == 0 {
        0
    } else {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_6100,
            crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
                e,
                crate::word_as(list),
                crate::word_as(previous)
            )
        ))
        .u32()
        .saturating_add(1)
    };
    if index == u32::MAX || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, idle)) {
        index = array_count(e, list).wrapping_add(1);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bc10,
        crate::forms::unplaced_a_006::large_array_insert(
            e,
            crate::word_as(list),
            crate::word_as(index),
            crate::word_as(idle)
        )
    );
    typed_call!(FAMILY, 0x005f_efa0, order_successors(e, idle, list));
    true
}
// Typed from 005fefa0
pub fn order_successors(e: &mut Engine, current: Ptr, list: u32) {
    if list == 0 {
        return;
    }
    let mut own = None;
    let mut next = None;
    let mut skipped = 0u32;
    for index in 0..array_count(e, list) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let form = e.mem.u32(slot);
        let candidate = as_idle(e, form);
        if candidate == 0 {
            skipped += 1;
        } else if candidate == current.addr() {
            own = Some(index);
        } else if typed_call!(
            multibound::FAMILY,
            0x0067_33e0,
            multibound::getters::word_at_48(e, Ptr::new(candidate))
        ) == current.addr()
        {
            if next.is_some() {
                describe_warning(e, current, 0x0104_9f9c, None);
            } else {
                next = Some((index, candidate));
            }
        }
    }
    let (Some(position), Some((index, successor))) = (own, next) else {
        return;
    };
    if index == position.wrapping_add(1) {
        return;
    }
    e.with_stack(4, |e, removed| {
        e.mem.set_u32(removed.addr(), 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_bd20,
            crate::forms::unplaced_a_006::large_array_set_at(
                e,
                crate::word_as(list),
                crate::word_as(index),
                crate::word_as(removed)
            )
        );
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bdc0,
        crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(list))
    );
    skipped = skipped.wrapping_add(u32::from(index < position));
    let insert = position.wrapping_sub(skipped).wrapping_add(1);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bc10,
        crate::forms::unplaced_a_006::large_array_insert(
            e,
            crate::word_as(list),
            crate::word_as(insert),
            crate::word_as(successor)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bdc0,
        crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(list))
    );
    typed_call!(
        FAMILY,
        0x005f_efa0,
        order_successors(e, Ptr::new(successor), list)
    );
}
