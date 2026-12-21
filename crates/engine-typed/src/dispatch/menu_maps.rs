//! The menu's tile, XML and template maps. Each base clears the map under its own vtable.
use super::FAMILY;
use crate::shader::program_factory::{
    copy_cstr, free_mm_if_deleting, ni_alloc_bytes, ni_free_bytes,
};
use engine_core::prelude::*;

fn init_map(e: &mut Engine, this: Ptr, buckets: u32, table: u32) -> Ptr {
    let map = this.addr();
    e.mem.set_u32(map, table);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 12, 0);
    let bytes = e.mem.u32(map + 4) << 2;
    let slots = ni_alloc_bytes(e, bytes);
    e.mem.set_u32(map + 8, slots);
    let bytes = e.mem.u32(map + 4) << 2;
    let slots = e.mem.u32(map + 8);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, slots, 0u32, bytes)
    );
    this
}

pub(crate) fn drop_map(e: &mut Engine, map: u32, tables: &[u32]) {
    for &table in tables {
        e.mem.set_u32(map, table);
        engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_91f0, crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(map)); registers map);
    }
    let buckets = e.mem.u32(map + 8);
    ni_free_bytes(e, buckets);
}

// Typed from 00a0d5f0
pub fn init_tile_map(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    init_map(e, this, count, 0x0109_4e1c)
}

// Typed from 00a0d390
pub fn destroy_tile_base(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_4e1c]);
}

// Typed from 00a0d3c0
pub fn destroy_tile_pointers(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_4dfc);
    engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ae_91f0, crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(this)); registers this);
    typed_call!(FAMILY, 0x00a0_d390, destroy_tile_base(e, this); inline);
}

// Typed from 00a0d4d0
pub fn delete_tile_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a0_d390, destroy_tile_base(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d520
pub fn delete_tile_pointers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a0_d3c0, destroy_tile_pointers(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d2a0
pub fn destroy_tile_strings(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_4ddc);
    crate::scene::string_maps::free_owned_keys(e, this.addr());
    typed_call!(FAMILY, 0x00a0_d3c0, destroy_tile_pointers(e, this); inline);
}

// Typed from 00a0d710
pub fn init_integer_map(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    init_map(e, this, count, 0x0109_4e5c)
}

// Typed from 00a0d790
pub fn destroy_integer_base(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_4e5c]);
}

// Typed from 00a0d7f0
pub fn delete_integer_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a0_d790, destroy_integer_base(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d670
pub fn delete_integer_pointers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_4e3c, 0x0109_4e5c]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d8e0
pub fn init_reaction_map(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    init_map(e, this, count, 0x0109_4e9c)
}

// Typed from 00a0d960
pub fn destroy_reaction_base(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_4e9c]);
}

// Typed from 00a0d990
pub fn delete_reaction_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00a0_d960, destroy_reaction_base(e, this); inline);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d840
pub fn delete_reaction_pointers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_4e7c, 0x0109_4e9c]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1eaa0
pub fn init_xml_map(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    init_map(e, this, count, 0x0109_55e4)
}

// Typed from 00a1e880
pub fn destroy_xml_base(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_55e4]);
}

// Typed from 00a1e9f0
pub fn destroy_xml_pointers(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_55c4, 0x0109_55e4]);
}

// Typed from 00a1e8b0
pub fn delete_xml_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_55e4]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1e7e0
pub fn delete_xml_pointers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_55c4, 0x0109_55e4]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1e900
pub fn destroy_xml_strings(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_55a4);
    crate::scene::string_maps::free_owned_keys(e, this.addr());
    drop_map(e, this.addr(), &[0x0109_55c4, 0x0109_55e4]);
}

// Typed from 00a1ede0
pub fn init_build_map(e: &mut Engine, this: Ptr, count: u32) -> Ptr {
    init_map(e, this, count, 0x0109_5664)
}

// Typed from 00a1ebc0
pub fn destroy_build_base(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_5664]);
}

// Typed from 00a1ed60
pub fn destroy_build_pointers(e: &mut Engine, this: Ptr) {
    drop_map(e, this.addr(), &[0x0109_5644, 0x0109_5664]);
}

// Typed from 00a1ebf0
pub fn delete_build_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_5664]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1eb20
pub fn delete_build_pointers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    drop_map(e, this.addr(), &[0x0109_5644, 0x0109_5664]);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1ec70
pub fn destroy_build_strings(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0109_5624);
    crate::scene::string_maps::free_owned_keys(e, this.addr());
    drop_map(e, this.addr(), &[0x0109_5644, 0x0109_5664]);
}

// Typed from 00a0d220
pub fn delete_menu_strings(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0109_4d9c);
    typed_call!(FAMILY, 0x00a0_d2a0, destroy_tile_strings(e, this));
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a1ee60
pub fn delete_tile_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0109_568c);
    let items = e.mem.u32(this.addr() + 4);
    ni_free_bytes(e, items);
    free_mm_if_deleting(e, this, flags)
}

// Typed from 00a0d440
pub fn hash_tile_key(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    hash_key(e, this, key)
}

pub(crate) fn hash_key(e: &mut Engine, this: Ptr, key: Ptr) -> u32 {
    let mut hash = 0u32;
    let mut at = key.addr();
    while e.mem.u8(at) != 0 {
        let byte = i8::from_le_bytes([e.mem.u8(at)]);
        hash = hash.wrapping_mul(33).wrapping_add_signed(i32::from(byte));
        at = at.wrapping_add(1);
    }
    hash % e.mem.u32(this.addr() + 4)
}

// Typed from 00a0d4a0
pub fn clear_tile_key(e: &mut Engine, this: Ptr, node: u32) {
    if e.mem.u8(this.addr() + 16) != 0 {
        let key = e.mem.u32(node + 4);
        ni_free_bytes(e, key);
    }
}

// Typed from 00a1e770
pub fn set_xml_key(e: &mut Engine, this: Ptr, node: u32, key: u32, value: u32) {
    store_key(e, this, node, key, value)
}

pub(crate) fn store_key(e: &mut Engine, this: Ptr, node: u32, key: u32, value: u32) {
    if e.mem.u8(this.addr() + 16) != 0 {
        let size = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, key)
        )
        .wrapping_add(1);
        let copy = ni_alloc_bytes(e, size);
        e.mem.set_u32(node + 4, copy);
        let destination = e.mem.u32(node + 4);
        copy_cstr(e, destination, size, key);
    } else {
        e.mem.set_u32(node + 4, key);
    }
    e.mem.set_u32(node + 8, value);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a0_d5f0, init_tile_map(Ptr, u32) -> Ptr),
        entry!(0x00a0_d390, destroy_tile_base(Ptr)),
        entry!(0x00a0_d3c0, destroy_tile_pointers(Ptr)),
        entry!(0x00a0_d4d0, delete_tile_base(Ptr, u32) -> Ptr),
        entry!(0x00a0_d520, delete_tile_pointers(Ptr, u32) -> Ptr),
        entry!(0x00a0_d2a0, destroy_tile_strings(Ptr)),
        entry!(0x00a0_d710, init_integer_map(Ptr, u32) -> Ptr),
        entry!(0x00a0_d790, destroy_integer_base(Ptr)),
        entry!(0x00a0_d7f0, delete_integer_base(Ptr, u32) -> Ptr),
        entry!(0x00a0_d670, delete_integer_pointers(Ptr, u32) -> Ptr),
        entry!(0x00a0_d8e0, init_reaction_map(Ptr, u32) -> Ptr),
        entry!(0x00a0_d960, destroy_reaction_base(Ptr)),
        entry!(0x00a0_d990, delete_reaction_base(Ptr, u32) -> Ptr),
        entry!(0x00a0_d840, delete_reaction_pointers(Ptr, u32) -> Ptr),
        entry!(0x00a1_eaa0, init_xml_map(Ptr, u32) -> Ptr),
        entry!(0x00a1_e880, destroy_xml_base(Ptr)),
        entry!(0x00a1_e9f0, destroy_xml_pointers(Ptr)),
        entry!(0x00a1_e8b0, delete_xml_base(Ptr, u32) -> Ptr),
        entry!(0x00a1_e7e0, delete_xml_pointers(Ptr, u32) -> Ptr),
        entry!(0x00a1_e900, destroy_xml_strings(Ptr)),
        entry!(0x00a1_ede0, init_build_map(Ptr, u32) -> Ptr),
        entry!(0x00a1_ebc0, destroy_build_base(Ptr)),
        entry!(0x00a1_ed60, destroy_build_pointers(Ptr)),
        entry!(0x00a1_ebf0, delete_build_base(Ptr, u32) -> Ptr),
        entry!(0x00a1_eb20, delete_build_pointers(Ptr, u32) -> Ptr),
        entry!(0x00a1_ec70, destroy_build_strings(Ptr)),
        entry!(0x00a0_d220, delete_menu_strings(Ptr, u32) -> Ptr),
        entry!(0x00a1_ee60, delete_tile_array(Ptr, u32) -> Ptr),
        entry!(0x00a0_d440, hash_tile_key(Ptr, Ptr) -> u32),
        entry!(0x00a0_d4a0, clear_tile_key(Ptr, u32)),
        entry!(0x00a1_e770, set_xml_key(Ptr, u32, u32, u32)),
    ]
}
