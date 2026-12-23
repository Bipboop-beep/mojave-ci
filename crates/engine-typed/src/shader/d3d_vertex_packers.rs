//! Vertex stream packers (`run_00e76c30` 12 functions, excl. `00e76c30`/`00e77950` in
//! `geometry/pack.rs`) and default packer table installer (`run_00e78560`, 1 function)
//! (`gamebryo-061`, 13 functions).

use crate::geometry::layout::PackerEntry;
use crate::geometry::pack::{fill_vertices, indexed, vertex_count};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const OUTER_TABLE_GLOBAL: u32 = 0x0126_f550;
const DEFAULT_HANDLER: u32 = 0x00e7_cd40;

const FOURTH_GROUP_CASES: [u8; 32] = [
    0, 0, 1, 1, 2, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 5, 6, 6, 6, 6, 7, 7, 7, 7, 1, 1, 1, 1,
];
const FOURTH_GROUP_HANDLERS: [u32; 8] = [
    0x00e7_cd40,
    0x00e7_9d00,
    0x00e7_8880,
    0x00e7_8880,
    0x00e7_8910,
    0x00e7_8a70,
    0x00e7_9f40,
    0x00e7_a0a0,
];
const FIFTH_GROUP_HANDLERS: [u32; 8] = [
    0x00e7_7950,
    0x00e7_7b50,
    0x00e7_7d00,
    0x00e7_7eb0,
    0x00e7_8060,
    0x00e7_8210,
    0x00e7_83b0,
    0x00e7_cd40,
];
const SIXTH_GROUP_HANDLERS: [u32; 8] = [
    0x00e7_6c30,
    0x00e7_6e30,
    0x00e7_7010,
    0x00e7_71f0,
    0x00e7_73b0,
    0x00e7_7590,
    0x00e7_7770,
    0x00e7_cd40,
];
const FIRST_GROUP_HANDLERS: [u32; 8] = [
    0,
    0x00e7_9160,
    0x00e7_9370,
    0x00e7_9540,
    0x00e7_9760,
    0x00e7_9920,
    0x00e7_9b40,
    0x00e7_8e30,
];

fn crt_memset(e: &mut Engine, dst: u32, value: u32, count: u32) {
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, dst, value, count)
    );
}

fn crt_memcpy(e: &mut Engine, dst: u32, src: u32, count: u32) {
    let _: u32 = typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, dst, src, count)
    );
}

fn pack_elements(
    e: &mut Engine,
    descriptor: Ptr,
    mut pack_element: impl FnMut(&mut Engine, u32, u32),
) -> u32 {
    let entry: Ptr<PackerEntry> = descriptor.cast();
    let source = e.get(entry, PackerEntry::pSource);
    if source == 0 {
        return fill_vertices(e, entry, 0);
    }
    let index = e.get(entry, PackerEntry::pusIndex);
    let mut destination = e.get(entry, PackerEntry::pDestination);
    let mut total = 0u32;
    let mut i = 0u16;
    if index != 0 {
        while i < vertex_count(e, entry) {
            let from = indexed(e, entry, index, source, i);
            pack_element(e, from, destination);
            total = total.wrapping_add(e.get(entry, PackerEntry::uiWriteSize));
            destination = destination.wrapping_add(e.get(entry, PackerEntry::uiDestinationStride));
            i = i.wrapping_add(1);
        }
    } else {
        let mut from = source;
        while i < vertex_count(e, entry) {
            pack_element(e, from, destination);
            total = total.wrapping_add(e.get(entry, PackerEntry::uiWriteSize));
            from = from.wrapping_add(e.get(entry, PackerEntry::uiSourceStride));
            destination = destination.wrapping_add(e.get(entry, PackerEntry::uiDestinationStride));
            i = i.wrapping_add(1);
        }
    }
    total
}

fn short_counts(e: &Engine, d: u32, skip: u16) -> (u16, u16) {
    let components = e.mem.u16(d.wrapping_add(4)).wrapping_sub(skip);
    let width: u16 = if e.mem.u32(d) != 6 { 4 } else { 2 };
    (components.min(width), width)
}

fn pad_shorts(e: &mut Engine, at: u32, written: u16, width: u16) {
    if written < width {
        for k in 0..u32::from(width - written) {
            e.mem.set_u16(at.wrapping_add(k * 2), 0);
        }
    }
}

fn pack_shorts(
    e: &mut Engine,
    descriptor: Ptr,
    skip: u16,
    step: u32,
    read_short: fn(&Engine, u32) -> u16,
) -> u32 {
    let d = descriptor.addr();
    if e.mem.u32(d.wrapping_add(0x10)) == 0 {
        return fill_vertices(e, descriptor.cast(), 0);
    }
    let (n, width) = short_counts(e, d, skip);
    pack_elements(e, descriptor, |e, from, to| {
        for k in 0..u32::from(n) {
            let value = read_short(e, from.wrapping_add(k * step));
            e.mem.set_u16(to.wrapping_add(k * 2), value);
        }
        pad_shorts(e, to.wrapping_add(u32::from(n) * 2), n, width);
    })
}

fn pack_bytes(e: &mut Engine, descriptor: Ptr, skip: u16, step: u32) -> u32 {
    let d = descriptor.addr();
    if e.mem.u32(d.wrapping_add(0x10)) == 0 {
        return fill_vertices(e, descriptor.cast(), 0);
    }
    let n = e.mem.u16(d.wrapping_add(4)).wrapping_sub(skip).min(4);
    pack_elements(e, descriptor, |e, from, to| {
        for k in 0..u32::from(n) {
            let value = e.mem.u8(from.wrapping_add(k * step));
            e.mem.set_u8(to.wrapping_add(k), value);
        }
        if n < 4 {
            crt_memset(e, to.wrapping_add(u32::from(n)), 0, u32::from(4 - n));
        }
    })
}

fn read_low_short(e: &Engine, at: u32) -> u16 {
    e.mem.u16(at)
}

fn read_signed_byte_short(e: &Engine, at: u32) -> u16 {
    let signed = i16::from(i8::from_le_bytes([e.mem.u8(at)]));
    u16::from_le_bytes(signed.to_le_bytes())
}

fn read_unsigned_byte_short(e: &Engine, at: u32) -> u16 {
    u16::from(e.mem.u8(at))
}

// Typed from 00e76e30
pub fn pack_i32_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_shorts(e, descriptor, 4, 4, read_low_short)
}

// Typed from 00e77010
pub fn pack_u32_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_shorts(e, descriptor, 8, 4, read_low_short)
}

// Typed from 00e771f0
pub fn pack_i16_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    let d = descriptor.addr();
    if e.mem.u32(d.wrapping_add(0x10)) == 0 {
        return fill_vertices(e, descriptor.cast(), 0);
    }
    let (n, width) = short_counts(e, d, 0xc);
    let bytes = u32::from(n) * 2;
    pack_elements(e, descriptor, |e, from, to| {
        crt_memcpy(e, to, from, bytes);
        pad_shorts(e, to.wrapping_add(bytes), n, width);
    })
}

// Typed from 00e773b0
pub fn pack_u16_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_shorts(e, descriptor, 0x10, 2, read_low_short)
}

// Typed from 00e77590
pub fn pack_i8_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_shorts(e, descriptor, 0x14, 1, read_signed_byte_short)
}

// Typed from 00e77770
pub fn pack_u8_to_shorts(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_shorts(e, descriptor, 0x18, 1, read_unsigned_byte_short)
}

// Typed from 00e77b50
pub fn pack_i32_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_bytes(e, descriptor, 4, 4)
}

// Typed from 00e77d00
pub fn pack_u32_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_bytes(e, descriptor, 8, 4)
}

// Typed from 00e77eb0
pub fn pack_i16_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_bytes(e, descriptor, 0xc, 2)
}

// Typed from 00e78060
pub fn pack_u16_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_bytes(e, descriptor, 0x10, 2)
}

// Typed from 00e78210
pub fn pack_i8_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    pack_bytes(e, descriptor, 0x14, 1)
}

// Typed from 00e783b0
pub fn pack_u8_to_bytes(e: &mut Engine, descriptor: Ptr) -> u32 {
    let d = descriptor.addr();
    if e.mem.u32(d.wrapping_add(0x10)) == 0 {
        return fill_vertices(e, descriptor.cast(), 0);
    }
    let kind = e.mem.u16(d.wrapping_add(4)).wrapping_sub(0x18);
    let n: u16 = if kind > 4 { 4 } else { kind };
    pack_elements(e, descriptor, |e, from, to| {
        crt_memcpy(e, to, from, u32::from(n));
        if n < 4 {
            crt_memset(e, to.wrapping_add(u32::from(n)), 0, u32::from(4 - n));
        }
    })
}

fn handler_for(first: u32, second: u32) -> u32 {
    let key = second.wrapping_sub(1);
    if key > 0x1f {
        return 0;
    }
    let case = usize::try_from(key >> 2).unwrap_or(0);
    if first <= 3 {
        if case == 0 {
            return if key == first {
                0x00e7_8f80
            } else if key < first {
                0x00e7_8e30
            } else {
                0x00e7_8d50
            };
        }
        FIRST_GROUP_HANDLERS[case]
    } else if first == 4 {
        let key_idx = usize::try_from(key).unwrap_or(0);
        FOURTH_GROUP_HANDLERS[usize::from(FOURTH_GROUP_CASES[key_idx])]
    } else if first == 5 {
        FIFTH_GROUP_HANDLERS[case]
    } else if first == 6 || first == 7 {
        SIXTH_GROUP_HANDLERS[case]
    } else {
        0
    }
}

// Typed from 00e78560
pub fn set_packer_handler(e: &mut Engine, first: u32, second: u32) {
    let table = e.mem.u32(OUTER_TABLE_GLOBAL);
    let array = e.mem.u32(table + 4);
    let entry = e.mem.u32(array.wrapping_add(first.wrapping_mul(4)));
    let handler = if second == 0 {
        DEFAULT_HANDLER
    } else {
        handler_for(first, second)
    };
    if second != 0 && handler == 0 {
        return;
    }
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), handler);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, Ptr::new(entry + 4), second, local)
        );
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_6e30, pack_i32_to_shorts(Ptr) -> u32),
        entry!(0x00e7_7010, pack_u32_to_shorts(Ptr) -> u32),
        entry!(0x00e7_71f0, pack_i16_to_shorts(Ptr) -> u32),
        entry!(0x00e7_73b0, pack_u16_to_shorts(Ptr) -> u32),
        entry!(0x00e7_7590, pack_i8_to_shorts(Ptr) -> u32),
        entry!(0x00e7_7770, pack_u8_to_shorts(Ptr) -> u32),
        entry!(0x00e7_7b50, pack_i32_to_bytes(Ptr) -> u32),
        entry!(0x00e7_7d00, pack_u32_to_bytes(Ptr) -> u32),
        entry!(0x00e7_7eb0, pack_i16_to_bytes(Ptr) -> u32),
        entry!(0x00e7_8060, pack_u16_to_bytes(Ptr) -> u32),
        entry!(0x00e7_8210, pack_i8_to_bytes(Ptr) -> u32),
        entry!(0x00e7_83b0, pack_u8_to_bytes(Ptr) -> u32),
        entry!(0x00e7_8560, set_packer_handler(u32, u32)),
    ]
}
