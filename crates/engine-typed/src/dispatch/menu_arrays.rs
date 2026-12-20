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

// Typed from 00a0cf60
pub fn move_traits(e: &mut Engine, _this: u32, dst: u32, src: u32, count: u32) {
    move_items(e, dst, src, count, 4);
}

fn move_items(e: &mut Engine, dst: u32, src: u32, count: u32, stride: u32) {
    if dst == src {
        return;
    }
    for step in 0..count {
        let index = if dst < src { step } else { count - 1 - step };
        let offset = index.wrapping_mul(stride);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7230,
            crate::crt::mem::memmove(
                e,
                dst.wrapping_add(offset),
                src.wrapping_add(offset),
                stride
            )
        );
    }
}

fn replace_buffer(e: &mut Engine, array: u32, fresh: u32) {
    let old = e.mem.u32(array + 4);
    e.vcall(array, 8, &args![old]);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 4, fresh);
}

// Typed from 00a0d0c0
pub fn resize_traits(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    let array = this.addr();
    let buffer = e.mem.u32(array + 4);
    if buffer == 0 {
        let fresh = e.vcall(array, 4, &args![capacity]).u32();
        e.mem.set_u32(array + 4, fresh);
        e.mem.set_u32(array + 12, capacity);
    } else if count == e.mem.u32(array + 12) {
        let moved = e.vcall(array, 12, &args![buffer, capacity]).u32();
        e.mem.set_u32(array + 4, moved);
    } else {
        let fresh = e.vcall(array, 4, &args![capacity]).u32();
        typed_call!(
            FAMILY,
            0x00a0_cf60,
            move_traits(e, array, fresh, buffer, count)
        );
        replace_buffer(e, array, fresh);
    }
}

fn next_trait_capacity(capacity: u32) -> u32 {
    capacity.wrapping_add(capacity.min(8))
}

// Typed from 00a0d000
pub fn reserve_trait(e: &mut Engine, this: Ptr) -> u32 {
    let array = this.addr();
    let size = e.mem.u32(array + 8);
    let capacity = e.mem.u32(array + 12);
    if capacity == size {
        if capacity == 0 {
            let buffer = e.vcall(array, 4, &args![4u32]).u32();
            e.mem.set_u32(array + 4, buffer);
            e.mem.set_u32(array + 12, 4);
        } else {
            let grown = next_trait_capacity(capacity);
            typed_call!(FAMILY, 0x00a0_d0c0, resize_traits(e, this, grown, size));
            e.mem.set_u32(array + 12, grown);
        }
    }
    let index = e.mem.u32(array + 8);
    e.mem.set_u32(array + 8, index.wrapping_add(1));
    index
}

fn write_pointer(e: &mut Engine, array: u32, index: u32, item: u32) {
    let base = e.mem.u32(array + 4);
    let value = e.mem.u32(item);
    e.mem.set_u32(base.wrapping_add(4 * index), value);
}

// Typed from 00a0cf00
pub fn append_trait(e: &mut Engine, this: Ptr, item: u32) -> u32 {
    let index = typed_call!(FAMILY, 0x00a0_d000, reserve_trait(e, this));
    write_pointer(e, this.addr(), index, item);
    index
}

// Typed from 00a0cd50
pub fn insert_trait(e: &mut Engine, this: Ptr, index: u32, item: u32) {
    let array = this.addr();
    let size = e.mem.u32(array + 8);
    if index == size {
        typed_call!(FAMILY, 0x00a0_cf00, append_trait(e, this, item));
        return;
    }
    let capacity = e.mem.u32(array + 12);
    let offset = index.wrapping_mul(4);
    if size == capacity {
        let grown = next_trait_capacity(capacity);
        let fresh = e.vcall(array, 4, &args![grown]).u32();
        let old = e.mem.u32(array + 4);
        typed_call!(
            FAMILY,
            0x00a0_cf60,
            move_traits(e, array, fresh, old, index)
        );
        typed_call!(
            FAMILY,
            0x00a0_cf60,
            move_traits(e, array, fresh + offset + 4, old + offset, size - index)
        );
        replace_buffer(e, array, fresh);
        e.mem.set_u32(array + 12, grown);
    } else {
        let at = e.mem.u32(array + 4) + offset;
        typed_call!(
            FAMILY,
            0x00a0_cf60,
            move_traits(e, array, at + 4, at, size - index)
        );
    }
    let size = e.mem.u32(array + 8);
    e.mem.set_u32(array + 8, size.wrapping_add(1));
    write_pointer(e, array, index, item);
}

const ICONS: u32 = 0x0109_527c;
const PRINTS: u32 = 0x0109_504c;

// Typed from 00a11cd0
pub fn init_prints(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), PRINTS);
    typed_call!(
        crate::archives::FAMILY,
        0x00af_cde0,
        crate::archives::finder::array_construct(e, this, 0u32, 0u32)
    );
    this
}

// Typed from 00a11d20
pub fn append_pointer(e: &mut Engine, this: Ptr, item: Ptr) -> u32 {
    let index = typed_call!(
        FAMILY,
        0x00a1_1ee0,
        super::methods::bs_simple_array_update_array_resize(e, this)
    );
    write_pointer(e, this.addr(), index, item.addr());
    index
}

// Typed from 00a1bef0
pub fn init_icons(e: &mut Engine, this: Ptr) -> Ptr {
    let array = this.addr();
    e.mem.set_u32(array, ICONS);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0);
    e.mem.set_u32(array + 12, 0);
    e.mem.set_u32(array + 8, 0);
    this
}

fn destroy_array(e: &mut Engine, this: Ptr, table: u32) {
    e.mem.set_u32(this.addr(), table);
    typed_call!(FAMILY, 0x00a1_bfa0, clear_icons(e, this, 1u8));
}

// Typed from 00a11d00
pub fn destroy_prints(e: &mut Engine, this: Ptr) {
    destroy_array(e, this, PRINTS);
}

// Typed from 00a1bf80
pub fn destroy_icons(e: &mut Engine, this: Ptr) {
    destroy_array(e, this, ICONS);
}

// Typed from 00a1bfa0
pub fn clear_icons(e: &mut Engine, this: Ptr, free: u8) {
    let array = this.addr();
    if e.mem.u32(array + 4) == 0 {
        return;
    }
    if free != 0 {
        replace_buffer(e, array, 0);
        e.mem.set_u32(array + 12, 0);
    }
    e.mem.set_u32(array + 8, 0);
}

// Typed from 00a1c130
pub fn reserve_icon(e: &mut Engine, this: Ptr) -> u32 {
    super::methods::grow_array(e, this, |e, this, grown, size| {
        typed_call!(FAMILY, 0x00a1_c340, resize_icons(e, this, grown, size));
    })
}

// Typed from 00a1c1f0
pub fn reset_icons(e: &mut Engine, _this: Ptr, items: u32, count: u32) {
    for i in 0..count {
        let icon = items.wrapping_add(i << 5);
        if icon != 0 {
            for offset in [16, 20, 24, 28] {
                e.mem.set_u32(icon.wrapping_add(offset), 0);
            }
        }
    }
}

// Typed from 00a1c340
pub fn resize_icons(e: &mut Engine, this: Ptr, capacity: u32, count: u32) {
    let array = this.addr();
    if e.mem.u32(array + 4) == 0 {
        let fresh = e.vcall(array, 4, &args![capacity]).u32();
        e.mem.set_u32(array + 4, fresh);
        e.mem.set_u32(array + 12, capacity);
    } else if count == e.mem.u32(array + 12) {
        let old = e.mem.u32(array + 4);
        let moved = e.vcall(array, 12, &args![old, capacity]).u32();
        e.mem.set_u32(array + 4, moved);
    } else {
        let fresh = e.vcall(array, 4, &args![capacity]).u32();
        // Unlike the trait array, this variant reads the source after allocation.
        let old = e.mem.u32(array + 4);
        typed_call!(FAMILY, 0x00a1_c400, move_icons(e, this, fresh, old, count));
        replace_buffer(e, array, fresh);
    }
}

// Typed from 00a1c400
pub fn move_icons(e: &mut Engine, _this: Ptr, dst: u32, src: u32, count: u32) {
    move_items(e, dst, src, count, 32);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_1cd0, init_prints(Ptr) -> Ptr),
        entry!(0x00a1_1d00, destroy_prints(Ptr)),
        entry!(0x00a1_1d20, append_pointer(Ptr,Ptr) -> u32),
        entry!(0x00a1_bef0, init_icons(Ptr) -> Ptr),
        entry!(0x00a1_bf80, destroy_icons(Ptr)),
        entry!(0x00a1_bfa0, clear_icons(Ptr, u8)),
        entry!(0x00a1_c130, reserve_icon(Ptr) -> u32),
        entry!(0x00a1_c1f0, reset_icons(Ptr, u32, u32)),
        entry!(0x00a1_c340, resize_icons(Ptr, u32, u32)),
        entry!(0x00a1_c400, move_icons(Ptr, u32, u32, u32)),
        entry!(0x00a0_cf60, move_traits(u32, u32, u32, u32)),
        entry!(0x00a0_d0c0, resize_traits(Ptr, u32, u32)),
        entry!(0x00a0_d000, reserve_trait(Ptr) -> u32),
        entry!(0x00a0_cf00, append_trait(Ptr, u32) -> u32),
        entry!(0x00a0_cd50, insert_trait(Ptr, u32, u32)),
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
