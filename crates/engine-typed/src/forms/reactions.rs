//! Faction and race reaction lists. Each entry holds a form, modifier and reaction type.
use super::{
    actor_base_data::{node_item, node_next},
    models::{allocate, free},
    record_loaders::location_id,
    tesform, FAMILY,
};
use crate::{ai, sky};
use engine_core::{prelude::*, typed::leaf};
pub(super) fn list(e: &mut Engine, owner: Ptr) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(owner))
    )
}
fn find(e: &mut Engine, owner: Ptr, form: u32) -> Option<u32> {
    let mut node = list(e, owner);
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        if e.mem.u32(item) == form {
            return Some(item);
        }
        node = node_next(e, node);
    }
    None
}
fn insert(e: &mut Engine, owner: Ptr, slot: Ptr) {
    let head = Ptr::new(list(e, owner));
    typed_call!(
        ai::FAMILY,
        0x0090_5820,
        ai::actor_state::highprocess_update_operator_new(e, head, slot)
    );
}
fn remove(e: &mut Engine, head: Ptr, slot: Ptr) {
    typed_call!(
        ai::FAMILY,
        0x0090_5330,
        ai::combat_behavior::remove_list_item_by_pointer(e, head, slot)
    );
    let item = e.mem.u32(slot.addr());
    free(e, item);
}
fn add(e: &mut Engine, owner: Ptr, form: u32, modifier: u32, kind: Option<u32>) {
    let item = allocate(e, 12);
    e.mem.set_u32(item, form);
    e.mem.set_u32(item + 4, modifier);
    if let Some(kind) = kind {
        e.mem.set_u32(item + 8, kind)
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), item);
        insert(e, owner, slot)
    });
}
fn swap_record(e: &mut Engine, record: Ptr) {
    if typed_call!(FAMILY, 0x0040_1500, super::fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            FAMILY,
            0x005a_6b10,
            super::actor_forms::tesloadscreen_call_member_swap_word_in_place(e, record)
        );
    }
}
// Typed from 0048bb70
pub fn save_records(e: &mut Engine, owner: Ptr) {
    let mut node = list(e, owner);
    e.with_stack(12, |e, record| {
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            let form = e.mem.u32(item);
            if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, form)) {
                let form = e.mem.u32(item);
                let id = location_id(e, form);
                e.mem.set_u32(record.addr(), id);
                for offset in [4, 8] {
                    e.mem
                        .set_u32(record.addr() + offset, e.mem.u32(item + offset));
                }
                swap_record(e, record);
                typed_call!(
                    FAMILY,
                    0x0048_5990,
                    tesform::add_chunk_data(e, u32::from_le_bytes(*b"XNAM"), record.addr(), 12u32)
                );
                swap_record(e, record);
            }
            node = node_next(e, node);
        }
    });
}
// Typed from 0048bc30
pub fn resolve(e: &mut Engine, component: Ptr, owner: Ptr) {
    let mut node = list(e, component);
    let file = if owner.is_null() {
        0
    } else {
        typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner.addr(), -1))
    };
    e.with_stack(8, |e, slot| {
        while node != 0 && node_item(e, node) != 0 {
            let item = node_item(e, node);
            e.mem.set_u32(slot.addr() + 4, item);
            e.mem.set_u32(slot.addr(), e.mem.u32(item));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            let id = e.mem.u32(slot.addr());
            let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
            e.mem.set_u32(item, form);
            if form != 0 {
                node = node_next(e, node);
                continue;
            }
            let name = e.vcall(owner.addr(), 0x130, &[]).u32();
            let owner_id = location_id(e, owner.addr());
            let id = e.mem.u32(slot.addr());
            e.call(0x005b_5e40, &args![0x0101_d480u32, id, owner_id, name]);
            // The original probes the successor even though it always removes in place.
            node_next(e, node);
            typed_call!(
                sky::FAMILY,
                0x0063_f7b0,
                sky::runs::pop_first_node(e, Ptr::new(node))
            );
            let freed = e.mem.u32(slot.addr() + 4);
            free(e, freed);
        }
    });
}
// Typed from 0048bf50
pub fn modifier(e: &mut Engine, owner: Ptr, form: u32) -> u32 {
    if form == 0 {
        return 0;
    }
    find(e, owner, form).map_or(0, |item| e.mem.u32(item + 4))
}
// Typed from 0048bfc0
pub fn set_modifier(e: &mut Engine, owner: Ptr, form: u32, value: u32) {
    if form == 0 {
        return;
    }
    if let Some(item) = find(e, owner, form) {
        if value == 0 && e.mem.u32(item + 8) == 0 {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                remove(e, owner.byte_add(4), slot)
            });
        } else {
            e.mem.set_u32(item + 4, value)
        }
    } else if value != 0 {
        add(e, owner, form, value, None)
    }
}
// Typed from 0048c0b0
pub fn adjust(e: &mut Engine, owner: Ptr, form: u32, delta: u32) {
    if form == 0 || delta == 0 {
        return;
    }
    let found = find(e, owner, form);
    e.with_stack(4, |e, slot| {
        if let Some(item) = found {
            e.mem.set_u32(slot.addr(), item);
            let sum = e.mem.u32(item + 4).wrapping_add(delta);
            e.mem.set_u32(item + 4, sum);
            if sum == 0 {
                let head = Ptr::new(list(e, owner));
                remove(e, head, slot)
            }
        } else {
            let item = allocate(e, 12);
            e.mem.set_u32(slot.addr(), item);
            e.mem.set_u32(item, form);
            e.mem.set_u32(item + 4, delta);
            insert(e, owner, slot)
        }
    });
}
// Typed from 0048c220
pub fn set_kind(e: &mut Engine, owner: Ptr, form: u32, kind: u32) {
    if form == 0 {
        return;
    }
    if let Some(item) = find(e, owner, form) {
        e.mem.set_u32(item + 8, kind)
    } else if kind != 0 {
        add(e, owner, form, 0, Some(kind))
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_bb70, save_records(Ptr)),
        entry!(0x0048_bc30, resolve(Ptr, Ptr)),
        entry!(0x0048_bf50,modifier(Ptr,u32)->u32),
        entry!(0x0048_bfc0, set_modifier(Ptr, u32, u32)),
        entry!(0x0048_c0b0, adjust(Ptr, u32, u32)),
        entry!(0x0048_c220, set_kind(Ptr, u32, u32)),
    ]
}
