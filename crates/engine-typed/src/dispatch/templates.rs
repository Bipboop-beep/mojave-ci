//! Tile template items, their spare pool and the templates owned while building a menu.
use super::{
    tile::{allocate, deallocate},
    FAMILY,
};
use crate::shader::{
    dx9_renderer::{release_fixed_string, EMPTY_FIXED_STRING},
    program_factory::{free_mm_if_deleting, pointer_list_remove_head},
};
use engine_core::prelude::*;

const POOL: u32 = 0x011f_329c;
const POOL_COUNT: u32 = 0x011f_32dc;

pub(super) fn clear_text(e: &mut Engine, slot: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(e, Ptr::new(slot), Ptr::NULL, 0u32)
    );
}

fn discard_item(e: &mut Engine, item: u32) {
    if item != 0 {
        clear_text(e, item + 8);
        deallocate(e, item);
    }
}

// Typed from 00a0b8d0
pub fn recycle_item(e: &mut Engine, item: Ptr) {
    let count = e.mem.u32(POOL_COUNT);
    if count < 10 {
        e.mem.set_u32(POOL + count * 4, item.addr());
        e.mem.set_u32(POOL_COUNT, count + 1);
    } else {
        discard_item(e, item.addr());
    }
}

// Typed from 00a0ba50
pub fn drain_items(e: &mut Engine) {
    loop {
        let count = e.mem.u32(POOL_COUNT);
        e.mem.set_u32(POOL_COUNT, count.wrapping_sub(1));
        if count == 0 {
            break;
        }
        let item = e.mem.u32(POOL + 4 * (count - 1));
        discard_item(e, item);
    }
    e.mem.set_u32(POOL_COUNT, 0);
}

// Typed from 00a0bb50
pub fn clear_atlas_entry(e: &mut Engine, this: Ptr) {
    for offset in [16, 8, 0] {
        clear_text(e, this.addr() + offset);
    }
}

// Typed from 00a0beb0
pub fn init_atlas_entry(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for at in [base, base + 8, base + 16] {
        e.mem.set_u32(at, 0);
        e.mem.set_u16(at + 4, 0);
        e.mem.set_u16(at + 6, 0);
    }
    for at in [24, 28, 32, 36] {
        e.mem.set_f32(base + at, 0.0);
    }
    this
}

// Typed from 00a0bb00
pub fn is_user_name(e: &mut Engine, name: Ptr) -> bool {
    if name.is_null() || e.mem.u8(name.addr()) == 0 {
        return false;
    }
    e.mem.u8(name.addr()) == b'_'
        || typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(e, name.addr(), 0x0109_3f80, 2u32)
        ) == 0
}

// Typed from 00a0baf0
pub fn finish_tile_update(e: &mut Engine, _this: Ptr) {
    typed_call!(FAMILY, 0x00a0_4500, super::tile::unlock(e));
}

// Typed from 00a0be70
pub fn destroy_xml(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        deallocate(e, data);
    }
    e.mem.set_u32(this.addr() + 4, 0);
}

// Typed from 00a0be10
pub fn delete_xml(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a0_be70, destroy_xml(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

fn make_template(e: &mut Engine, storage: Ptr, name: u32) -> Ptr {
    let block = allocate(e, 20);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00a0_c0c0,
        init_template(e, Ptr::new(block), name, storage)
    )
}

fn free_template(e: &mut Engine, template: u32) {
    if template != 0 {
        typed_call!(FAMILY, 0x00a0_c190, destroy_template(e, Ptr::new(template)));
        deallocate(e, template);
    }
}

// Typed from 00a0c0c0
pub fn init_template(e: &mut Engine, this: Ptr, name: u32, storage: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, e.mem.u32(EMPTY_FIXED_STRING));
    e.mem.set_u32(base + 16, 0);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 12, 0);
    if e.mem.u32(base) != name {
        let old = e.mem.u32(base);
        let handle = e.call(0x00a5_b690, &args![name]).u32();
        e.mem.set_u32(base, handle);
        release_fixed_string(e, old);
    }
    e.mem.set_u32(base + 4, storage.addr());
    this
}

// Typed from 00a0ac80
pub fn init_build(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
    let template = make_template(e, this, 0x0109_4d90);
    e.mem.set_u32(base, template.addr());
    e.mem.set_u32(base + 12, 0);
    e.mem.set_u8(base + 16, 1);
    this
}

// Typed from 00a0ae70
pub fn add_template(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let template = make_template(e, this, name.addr());
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), template.addr());
        typed_call!(
            FAMILY,
            0x00af_25b0,
            super::platform::add_tail(e, Ptr::new(this.addr() + 4), slot.addr())
        );
        Ptr::new(e.mem.u32(slot.addr()))
    })
}

// Typed from 00a0af10
pub fn find_template(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    let target = if name.is_null() {
        e.mem.u32(EMPTY_FIXED_STRING)
    } else {
        e.call(0x00a5_b690, &args![name]).u32()
    };
    let mut node = this.addr() + 4;
    let mut found = Ptr::NULL;
    while node != 0 && e.mem.u32(node) != 0 {
        let template = e.mem.u32(node);
        let other = e.mem.u32(template);
        if target == other
            || (other != 0
                && target != 0
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6da0,
                    crate::crt::string::strcmp(e, target, other)
                ) == 0)
        {
            found = Ptr::new(template);
            break;
        }
        node = e.mem.u32(node + 4);
    }
    release_fixed_string(e, target);
    found
}

// Typed from 00a0ab70
pub fn clear_template(e: &mut Engine, this: Ptr) {
    drain_list(e, this.addr() + 8, discard_item);
}

fn drain_list(e: &mut Engine, list: u32, discard: fn(&mut Engine, u32)) {
    while e.mem.u32(list + 8) != 0 {
        let item = typed_call!(
            crate::shader::FAMILY,
            0x00ae_7f90,
            pointer_list_remove_head(e, Ptr::new(list))
        );
        discard(e, item);
    }
}

// Typed from 00a0c190
pub fn destroy_template(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00a0_ab70, clear_template(e, this));
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_8370, crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(this.addr() + 8)); registers this.addr() + 8);
    let name = e.mem.u32(this.addr());
    release_fixed_string(e, name);
}

// Typed from 00a1e1d0
pub fn replace_template(e: &mut Engine, this: Ptr, template: Ptr) {
    let old = e.mem.u32(this.addr());
    free_template(e, old);
    e.mem.set_u32(this.addr(), template.addr());
}

// Typed from 00a0ad40
pub fn destroy_build(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let main = e.mem.u32(base);
    free_template(e, main);
    e.mem.set_u32(base + 12, 0);
    let list = base + 4;
    if e.mem.u8(base + 16) != 0 {
        let mut node = list;
        while node != 0 {
            let template = e.mem.u32(node);
            free_template(e, template);
            node = e.mem.u32(node + 4);
        }
    }
    for _ in 0..2 {
        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_83e0, crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(list)); registers list);
    }
}

pub(super) fn reset_list(e: &mut Engine, list: u32) {
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
}

fn free_text_node(e: &mut Engine, node: u32) {
    e.mem.set_u32(node + 8, 0);
    deallocate(e, node);
}

// Typed from 00a1b940
pub fn init_text_list(e: &mut Engine, this: Ptr) -> Ptr {
    reset_list(e, this.addr());
    this
}

// Typed from 00a1c2d0
pub fn clear_text_nodes(e: &mut Engine, this: Ptr) {
    let list = this.addr();
    let mut node = e.mem.u32(list);
    while node != 0 {
        let next = e.mem.u32(node);
        free_text_node(e, node);
        node = next;
    }
    reset_list(e, list);
}

// Typed from 00a1c270
pub fn prepend_text_node(e: &mut Engine, this: Ptr, node: Ptr) {
    crate::forms::inventory_updates::link_list_head(e, this, node);
}

// Typed from 00a11c00
pub fn append_text_item(e: &mut Engine, this: Ptr, slot: Ptr) {
    let node = allocate(e, 12);
    let value = e.mem.u32(slot.addr());
    e.mem.set_u32(node + 8, value);
    typed_call!(
        crate::shader::FAMILY,
        0x00a1_1db0,
        crate::shader::d3d_renderer_misc::pointer_list_add_node_tail(e, this, Ptr::new(node))
    );
}

// Typed from 00a1c080
pub fn pop_text_head(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr();
    let node = e.mem.u32(list);
    e.mem.set_u32(list, e.mem.u32(node));
    let head = e.mem.u32(list);
    if head == 0 {
        e.mem.set_u32(list + 4, 0);
    } else {
        e.mem.set_u32(head + 4, 0);
    }
    let value = e.mem.u32(node + 8);
    free_text_node(e, node);
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count.wrapping_sub(1));
    value
}

// Typed from 00a11c40
pub fn remove_text_item(e: &mut Engine, this: Ptr, slot: Ptr) -> u32 {
    let value = e.mem.u32(slot.addr());
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let next = e.mem.u32(node);
        if e.mem.u32(node + 8) == value {
            return e.with_stack(4, |e, position| {
                e.mem.set_u32(position.addr(), node);
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_1e10,
                    crate::dispatch::unplaced_b_g2::pointer_list_remove_pos(
                        e,
                        crate::word_as(this),
                        crate::word_as(position)
                    )
                )
            });
        }
        node = next;
    }
    value
}

// Typed from 00a1b970
pub fn destroy_glyph(e: &mut Engine, this: Ptr) {
    clear_text(e, this.addr() + 0x1c);
}

// Typed from 00a1bb10
pub fn destroy_text_line(e: &mut Engine, this: Ptr) {
    drain_list(e, this.addr(), |e, value| {
        if value != 0 {
            clear_text(e, value + 0x1c);
            deallocate(e, value);
        }
    });
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_8370, crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(this)); registers this);
}

// Typed from 00a1ba50
pub fn destroy_text_page(e: &mut Engine, this: Ptr) {
    drain_list(e, this.addr(), |e, value| {
        if value != 0 {
            typed_call!(FAMILY, 0x00a1_bb10, destroy_text_line(e, Ptr::new(value)));
            deallocate(e, value);
        }
    });
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_8370, crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(this)); registers this);
}

// Typed from 00a1b990
pub fn destroy_text_doc(e: &mut Engine, this: Ptr) {
    drain_list(e, this.addr(), |e, value| {
        if value != 0 {
            typed_call!(FAMILY, 0x00a1_ba50, destroy_text_page(e, Ptr::new(value)));
            deallocate(e, value);
        }
    });
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_8370, crate::bs_audio::bsaudiomanager::fn_00ae8370(e, crate::word_as(this)); registers this);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a1_b940, init_text_list(Ptr) -> Ptr),
        entry!(0x00a1_c2d0, clear_text_nodes(Ptr)),
        entry!(0x00a1_c270, prepend_text_node(Ptr, Ptr)),
        entry!(0x00a1_1c00, append_text_item(Ptr, Ptr)),
        entry!(0x00a1_c080, pop_text_head(Ptr) -> u32),
        entry!(0x00a1_1c40, remove_text_item(Ptr, Ptr) -> u32),
        entry!(0x00a1_b970, destroy_glyph(Ptr)),
        entry!(0x00a1_bb10, destroy_text_line(Ptr)),
        entry!(0x00a1_ba50, destroy_text_page(Ptr)),
        entry!(0x00a1_b990, destroy_text_doc(Ptr)),
        entry!(0x00a0_b8d0, recycle_item(Ptr)),
        entry!(0x00a0_ba50, drain_items()),
        entry!(0x00a0_bb50, clear_atlas_entry(Ptr)),
        entry!(0x00a0_beb0, init_atlas_entry(Ptr) -> Ptr),
        entry!(0x00a0_bb00, is_user_name(Ptr) -> bool),
        entry!(0x00a0_baf0, finish_tile_update(Ptr)),
        entry!(0x00a0_be70, destroy_xml(Ptr)),
        entry!(0x00a0_be10, delete_xml(Ptr, u32) -> Ptr),
        entry!(0x00a0_c0c0, init_template(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00a0_ac80, init_build(Ptr) -> Ptr),
        entry!(0x00a0_ae70, add_template(Ptr, Ptr) -> Ptr),
        entry!(0x00a0_af10, find_template(Ptr, Ptr) -> Ptr),
        entry!(0x00a0_ab70, clear_template(Ptr)),
        entry!(0x00a0_c190, destroy_template(Ptr)),
        entry!(0x00a1_e1d0, replace_template(Ptr, Ptr)),
        entry!(0x00a0_ad40, destroy_build(Ptr)),
    ]
}
