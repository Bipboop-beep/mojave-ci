//! Menu lists and arrays use raw pointers. A slot does not retain its target.
use super::FAMILY;
use crate::{
    misc_arrays::arrays,
    process::array,
    shader::program_factory::{free_mm_if_deleting, ni_alloc_bytes, ni_free_bytes},
};
use engine_core::prelude::*;

const MENU_LIST: u32 = 0x011f_3508;
const XML_TABLE: u32 = 0x0109_5524;

fn allocate_slots(e: &mut Engine, count: u32) -> u32 {
    ni_alloc_bytes(e, count * 4)
}

// Typed from 00a1e450
pub fn init_xml_array(e: &mut Engine, this: Ptr, max: u16, grow: u16) -> Ptr {
    arrays::construct_array(
        e,
        this.cast(),
        u32::from(max),
        u32::from(grow),
        XML_TABLE,
        allocate_slots,
    )
    .cast()
}

// Typed from 00a1eeb0
pub fn init_tile_array(e: &mut Engine, this: Ptr, max: u32, grow: u32) -> Ptr {
    arrays::construct_array(e, this.cast(), max, grow, 0x0109_568c, allocate_slots).cast()
}

// Typed from 00a1e1a0
pub fn destroy_xml_array(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), XML_TABLE);
    let buffer = e.mem.u32(this.addr() + 4);
    ni_free_bytes(e, buffer);
}

// Typed from 00a1e400
pub fn delete_xml_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a1_e1a0, destroy_xml_array(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1e520
pub fn resize_xml_array(e: &mut Engine, this: Ptr, size: u32) {
    arrays::resize_slots(e, this.cast(), size, allocate_slots, ni_free_bytes);
}

// Typed from 00a1e680
pub fn set_menu_entry(e: &mut Engine, this: Ptr, index: u32, value: Ptr) {
    let pointer = e.mem.u32(value.addr());
    array::count_pointer(e, this.addr(), index, pointer);
    let slot = array::element_address(e, this.addr(), index);
    e.mem.set_u32(slot, e.mem.u32(value.addr()));
}

// Typed from 00a1e4d0
pub fn grow_and_set(e: &mut Engine, this: Ptr, index: u32, value: Ptr) -> u32 {
    if index >= u32::from(e.mem.u16(this.addr() + 8)) {
        let growth = u32::from(e.mem.u16(this.addr() + 14));
        typed_call!(
            FAMILY,
            0x00a1_e520,
            resize_xml_array(e, this, index.wrapping_add(growth))
        );
    }
    typed_call!(FAMILY, 0x00a1_e680, set_menu_entry(e, this, index, value));
    index
}

// Typed from 00a1e130
pub fn set_menu_tile_by_id(e: &mut Engine, id: i32, tile: u32) {
    let index = id.wrapping_sub(1001);
    if index < 0 || index >= i32::from(e.mem.u16(MENU_LIST + 8)) {
        return;
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), tile);
        typed_call!(
            FAMILY,
            0x00a1_e680,
            set_menu_entry(e, Ptr::new(MENU_LIST), index as u32, value)
        );
    });
}

// Typed from 00a1e740
pub fn xml_keys_equal(e: &mut Engine, _this: Ptr, a: u32, b: u32) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, a, b)
    ) == 0
}

// Typed from 00a0c7c0
pub fn prepend_item(e: &mut Engine, this: Ptr, item: Ptr) {
    let value = e.mem.u32(item.addr());
    if value == 0 {
        return;
    }
    let list = this.addr();
    if e.mem.u32(list) != 0 {
        let node = super::tile::allocate(e, 8);
        e.mem.set_u32(node, e.mem.u32(list));
        e.mem.set_u32(node + 4, 0);
        e.mem.set_u32(node + 4, e.mem.u32(list + 4));
        e.mem.set_u32(list + 4, node);
    }
    e.mem.set_u32(list, value);
}

// Typed from 00a1dd80
pub fn prepend_template(e: &mut Engine, this: Ptr, template: Ptr) {
    if !template.is_null() {
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), template.addr());
            typed_call!(
                FAMILY,
                0x00a0_c7c0,
                prepend_item(e, Ptr::new(this.addr() + 8), item)
            );
        });
    }
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_e450, init_xml_array(Ptr, u16, u16) -> Ptr),
        entry!(0x00a1_eeb0, init_tile_array(Ptr, u32, u32) -> Ptr),
        entry!(0x00a1_e1a0, destroy_xml_array(Ptr)),
        entry!(0x00a1_e400, delete_xml_array(Ptr, u32) -> Ptr),
        entry!(0x00a1_e520, resize_xml_array(Ptr, u32)),
        entry!(0x00a1_e680, set_menu_entry(Ptr, u32, Ptr)),
        entry!(0x00a1_e4d0, grow_and_set(Ptr, u32, Ptr) -> u32),
        entry!(0x00a1_e130, set_menu_tile_by_id(i32, u32)),
        entry!(0x00a1_e740, xml_keys_equal(Ptr, u32, u32) -> bool),
        entry!(0x00a0_c7c0, prepend_item(Ptr, Ptr)),
        entry!(0x00a1_dd80, prepend_template(Ptr, Ptr)),
    ]
}
