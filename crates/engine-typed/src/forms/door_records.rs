//! Container inventory and door teleport records.
use super::{
    actor_base_data::node_next,
    ammunition::cast_form,
    factions::occupied,
    fields, impact_records, inventory_updates,
    land_records::{compiled_form, remove_head},
    object_records::{
        load_object_parts, local_id, record_kind, save_object_parts, save_reference, ObjectLayout,
        STANDARD,
    },
    operations,
    record_loaders::{convert_endian, read_sized},
    tesform, texture_swaps,
    unplaced_members::item,
    FAMILY,
};
use crate::{ai, crt, dispatch, interface, magic, main_unit};
use engine_core::prelude::*;
use engine_core::typed::leaf;

const CONTAINER: ObjectLayout = ObjectLayout {
    name: 0x3c,
    model: 0x48,
    script: 0x68,
    destructible: 0x7c,
    inventory: Some(0x30),
    aligned: false,
};
const PENDING: u32 = 0x011c_9348;
const DOOR_TYPE: u32 = 0x0118_6530;

fn inventory_chunk(e: &mut Engine, form: Ptr, file: Ptr) {
    let tag = typed_call!(
        FAMILY,
        0x0047_26b0,
        operations::tes_file_get_tes_chunk(e, file)
    );
    match &tag.to_le_bytes() {
        b"COED" => super::creature_load::load_pending_extra(e, file, PENDING),
        b"CNTO" => {
            let local = e.mem.alloc(8);
            let slot = Ptr::new(local);
            typed_call!(
                crt::FAMILY,
                0x0040_3d30,
                crt::mem::memset_wrapper(e, slot, 0i32, 8u32)
            );
            read_sized(e, file, slot, 8);
            if convert_endian(e, file) {
                typed_call!(
                    FAMILY,
                    0x0046_2230,
                    super::lifecycle::tesdatahandler_invoke_swap_word(e, slot)
                );
            }
            let entry = typed_call!(
                FAMILY,
                0x0048_17f0,
                super::actor_inventory::add_record_item(e, Ptr::new(form.addr() + 0x30), slot)
            );
            e.set_global(PENDING, entry.addr());
            e.mem.free(local);
        }
        _ => {}
    }
}
// Typed from 00516580
pub fn load_container_record(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x1b {
        return false;
    }
    load_object_parts(e, form, file, CONTAINER, |e, tag| match tag {
        b"COED" | b"CNTO" => inventory_chunk(e, form, file),
        b"DATA" => {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), form.addr() + 0x98, 1u16)
            );
        }
        b"SNAM" => {
            let id = local_id(e, file);
            typed_call!(
                ai::FAMILY,
                0x008c_c6d0,
                ai::run_008caa70::set_word_8c(e, form, id)
            );
        }
        b"QNAM" => {
            let id = local_id(e, file);
            typed_call!(
                FAMILY,
                0x004f_b0b0,
                super::bgs_explosion::set_word_90(e, form, id)
            );
        }
        b"RNAM" => {
            let id = local_id(e, file);
            typed_call!(
                FAMILY,
                0x004f_ebf0,
                fields::bgstalkingactivator_write_u32_at_94(e, form, id)
            );
        }
        _ => {}
    });
    true
}
fn swap_container_data(e: &mut Engine, at: u32) {
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, at)
        );
    }
}
// Typed from 00516a20
pub fn save_container_record(e: &mut Engine, form: Ptr) {
    save_object_parts(e, form, CONTAINER);
    let data = form.addr() + 0x98;
    swap_container_data(e, data);
    typed_call!(
        FAMILY,
        0x0048_5e20,
        tesform::save_data_chunk(e, form.addr(), data, 1u32)
    );
    swap_container_data(e, data);
    for (offset, tag) in [(0x8c, b"SNAM"), (0x90, b"QNAM"), (0x94, b"RNAM")] {
        save_reference(e, form, offset, tag);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, form.addr()));
}
pub(super) fn destinations(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        main_unit::FAMILY,
        0x0087_1a30,
        main_unit::main_p2::fn_00871a30(e, form)
    )
    .addr()
}
// Typed from 005176b0
pub fn init_door(e: &mut Engine, form: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, form)
    ) {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_cd90,
        inventory_updates::tes_scriptable_form_init_item(e, form.byte_add(0x5c), form)
    );
    typed_call!(
        FAMILY,
        0x0047_8be0,
        impact_records::bgs_destructible_object_form_init_item(
            e,
            Ptr::new(form.addr() + 0x68),
            form
        )
    );
    typed_call!(
        FAMILY,
        0x0048_aa80,
        texture_swaps::resolve(e, form.byte_add(0x3c), form)
    );
    let mut node = destinations(e, form);
    let mut previous = 0;
    while occupied(e, node) {
        e.with_stack(12, |e, slot| {
            let loaded = item(e, node);
            e.mem.set_u32(slot.addr(), loaded);
            let file = typed_call!(
                FAMILY,
                0x0048_4e60,
                tesform::get_file(e, form.addr(), -1i32)
            );
            let (id, resolved) = compiled_form(e, slot, file);
            e.mem.set_u32(slot.addr() + 4, resolved);
            if resolved != 0 {
                typed_call!(
                    interface::FAMILY,
                    0x0072_6c60,
                    interface::small_units::fn_00726c60(e, Ptr::new(node), slot.addr() + 4)
                );
                previous = node;
                node = node_next(e, node);
                return;
            }
            let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let name = e.vcall(form.addr(), 0x130, &[]).u32();
            e.call(0x005b_5e40, &args![0x0102_b380u32, id, name, owner]);
            if previous == 0 {
                remove_head(e, node);
            } else {
                e.mem.set_u32(slot.addr() + 8, id);
                typed_call!(
                    ai::FAMILY,
                    0x0090_5330,
                    ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        Ptr::new(previous),
                        slot.byte_add(8)
                    )
                );
                node = node_next(e, previous);
            }
        });
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form.addr(), true)
    );
}
fn door_sound(e: &mut Engine, file: Ptr, at: u32) {
    let slot = e.mem.alloc(4);
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, Ptr::new(slot))
    );
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, slot, file.addr())
    );
    let id = e.mem.u32(slot);
    e.mem.free(slot);
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    let sound = cast_form(e, form, 0x0118_32fc);
    e.mem.set_u32(at, sound);
}
// Typed from 005177f0
pub fn load_door(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x1c {
        return false;
    }
    let base = form.addr();
    load_object_parts(e, form, file, STANDARD, |e, tag| match tag {
        b"SNAM" => door_sound(e, file, base + 0x78),
        b"ANAM" => door_sound(e, file, base + 0x7c),
        b"BNAM" => door_sound(e, file, base + 0x80),
        b"FNAM" => {
            read_sized(e, file, form.byte_add(0x84), 1);
        }
        b"TNAM" => {
            let id = local_id(e, file);
            let copy = e.mem.alloc(4);
            e.mem.set_u32(copy, id);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(base + 0x88),
                    crate::word_as(copy)
                )
            );
            e.mem.free(copy);
        }
        _ => {}
    });
    true
}
// Typed from 00517c30
pub fn save_door(e: &mut Engine, form: Ptr) {
    save_object_parts(e, form, STANDARD);
    for (offset, tag) in [(0x78, b"SNAM"), (0x7c, b"ANAM"), (0x80, b"BNAM")] {
        save_reference(e, form, offset, tag);
    }
    let flags = u32::from(e.mem.u8(form.addr() + 0x84));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, u32::from_le_bytes(*b"FNAM"), flags)
    );
    let mut node = destinations(e, form);
    while occupied(e, node) {
        let target = item(e, node);
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, u32::from_le_bytes(*b"TNAM"), id)
        );
        node = node_next(e, node);
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, form.addr()));
}
fn sound_at(e: &mut Engine, source: u32, offset: u32) -> u32 {
    match offset {
        0x78 => typed_call!(
            magic::FAMILY,
            0x0040_7820,
            magic::effect_setting::effect_shader(e, Ptr::new(source))
        ),
        0x7c => typed_call!(
            magic::FAMILY,
            0x0040_7840,
            magic::effect_setting::enchant_effect(e, Ptr::new(source))
        ),
        _ => typed_call!(
            FAMILY,
            0x004f_b070,
            super::bgs_explosion::word_at_80(e, Ptr::new(source))
        ),
    }
}
// Typed from 00517d70
pub fn copy_door(e: &mut Engine, form: Ptr, other: u32) {
    let source = cast_form(e, other, DOOR_TYPE);
    if source == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0051_9550,
        super::lifecycle::call_member_callee(e, form)
    );
    let mut node = destinations(e, Ptr::new(source));
    let mut tail = destinations(e, form);
    while occupied(e, node) {
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        typed_call!(
            ai::FAMILY,
            0x0090_5820,
            ai::actor_state::highprocess_update_operator_new(e, Ptr::new(tail), Ptr::new(entry))
        );
        if node_next(e, tail) != 0 {
            tail = node_next(e, tail);
        }
        node = node_next(e, node);
    }
    let flags = e.mem.u8(source + 0x84);
    e.mem.set_u8(form.addr() + 0x84, flags);
    for offset in [0x78, 0x7c, 0x80] {
        let sound = sound_at(e, source, offset);
        e.mem.set_u32(form.addr() + offset, sound);
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, form.addr(), other)
    );
}
// Typed from 00517e70
pub fn door_differs(e: &mut Engine, form: Ptr, other: u32) -> bool {
    let source = cast_form(e, other, DOOR_TYPE);
    if source == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, form.addr(), source)
        ) != 0
    {
        return true;
    }
    for offset in [0x78, 0x7c, 0x80] {
        let sound = sound_at(e, source, offset);
        if e.mem.u32(form.addr() + offset) != sound {
            return true;
        }
    }
    if e.mem.u8(form.addr() + 0x84) != e.mem.u8(source + 0x84) {
        return true;
    }
    let mut node = destinations(e, Ptr::new(source));
    let list = destinations(e, form);
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    if count
        != engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(node))
        ))
        .u32()
    {
        return true;
    }
    while occupied(e, node) {
        let entry = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let list = destinations(e, form);
        if !typed_call!(
            FAMILY,
            0x005f_65d0,
            super::record_values::get_offset(e, Ptr::new(list), Ptr::new(entry))
        ) {
            return true;
        }
        node = node_next(e, node);
    }
    false
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_6580,load_container_record(Ptr,Ptr)->bool),
        entry!(0x0051_6a20, save_container_record(Ptr)),
        entry!(0x0051_76b0, init_door(Ptr)),
        entry!(0x0051_77f0,load_door(Ptr,Ptr)->bool),
        entry!(0x0051_7c30, save_door(Ptr)),
        entry!(0x0051_7d70, copy_door(Ptr, u32)),
        entry!(0x0051_7e70,door_differs(Ptr,u32)->bool),
    ]
}
