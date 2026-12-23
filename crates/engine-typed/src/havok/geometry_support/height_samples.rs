use super::shared::fcom_status;
use super::shared::load_vec;
use super::shared::rounded;
use super::shared::store_array_vtables;
use super::shared::store_float;
use super::shared::store_vec;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const RANGE_DIVISOR: u32 = 0x0102_17d0;

const RANGE_MAXIMUM_START: u32 = 0x0104_e148;

const RANGE_MINIMUM_START: u32 = 0x0104_da48;

fn fistp_truncate_i32(value: f64) -> i32 {
    engine_core::x87::fistp_chop(value)
}

fn source_height(e: &mut Engine, source: u32, x: i32, y: i32) -> u32 {
    let height = e.vcall(source, 0x34, &args![x, y]).f64();
    store_float(height)
}

const ADD_REFERENCE: u32 = 0x00c9_0510;

pub(in crate::havok) fn reserve_block(
    e: &mut Engine,
    allocator: u32,
    array: u32,
    count: i32,
    size: i32,
) {
    let flags = e.mem.u32(array.wrapping_add(8));
    let capacity = flags & 0x3fff_ffff;
    if (capacity as i32) >= count {
        return;
    }
    if (flags as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            FREE_SLOT,
            &args![data, (capacity as i32).wrapping_mul(size)],
        );
    }
    let bytes = count.wrapping_mul(size);
    let granted = e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        e.mem.set_i32(slot, bytes);
        let block = e.vcall(allocator, ALLOCATE_SLOT, &args![slot]).u32();
        e.mem.set_u32(array, block);
        e.mem.i32(slot)
    });
    e.mem.set_i32(array.wrapping_add(8), granted / size);
}

const ALLOCATE_SLOT: u32 = 0xc;

const FREE_SLOT: u32 = 0x10;

// Typed from 00e499d0
pub fn heights_are_quantised_to_16_bits_by_truncation(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    let array = this.wrapping_add(0x60);
    e.mem.set_u16(this.wrapping_add(6), 1);
    e.mem.set_u32(this.wrapping_add(8), 0);
    e.mem.set_u32(this.wrapping_add(0xc), 0xd);
    e.mem.set_u32(this, 0x010e_901c);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array.wrapping_add(4), 0);
    e.mem.set_u32(array.wrapping_add(8), 0x8000_0000);
    e.mem.set_u8(this.wrapping_add(0x1d), 1);
    let width = e.mem.u32(source.wrapping_add(0x10));
    e.mem.set_u32(this.wrapping_add(0x10), width);
    let height = e.mem.u32(source.wrapping_add(0x14));
    e.mem.set_u32(this.wrapping_add(0x14), height);
    let flag = e.with_stack(0x10, |e, local| {
        e.vcall(source, 0x38, &args![local]);
        e.mem.u8(local.addr())
    });
    e.mem.set_u8(this.wrapping_add(0x6c), flag);
    let spacing = x87_quiet_bits(e.mem.u32(source.wrapping_add(0x18)));
    e.mem.set_u32(this.wrapping_add(0x18), spacing);
    for row in 0..4u32 {
        let value = load_vec(e, source.wrapping_add(0x20 + 16 * row));
        store_vec(e, this.wrapping_add(0x20 + 16 * row), value);
    }
    let cells = e
        .mem
        .i32(this.wrapping_add(0x14))
        .wrapping_mul(e.mem.i32(this.wrapping_add(0x10)));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = (e.mem.u32(array.wrapping_add(8)) & 0x3fff_ffff) as i32;
    if capacity < cells {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if cells < doubled { doubled } else { cells };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                2u32 as i32
            )
        );
    }
    e.mem.set_i32(array.wrapping_add(4), cells);
    let mut minimum = x87_quiet_bits(e.mem.u32(RANGE_MINIMUM_START));
    let mut maximum = x87_quiet_bits(e.mem.u32(RANGE_MAXIMUM_START));
    let mut row = 0i32;
    if e.mem.i32(this.wrapping_add(0x14)) > 0 {
        loop {
            let mut column = 0i32;
            if e.mem.i32(this.wrapping_add(0x10)) > column {
                loop {
                    let value = x87_load32(source_height(e, source, column, row));
                    // FCOMP of the minimum with the value, `TEST AH, 0x41`: a smaller value only.
                    if fcom_status(x87_load32(minimum), value) & 0x41 == 0 {
                        minimum = store_float(value);
                    }
                    // FCOMP of the maximum with the value, `TEST AH, 5` and `JP`: C0 set, C2
                    // clear, a larger value only.
                    if fcom_status(x87_load32(maximum), value) & 0x05 == 0x01 {
                        maximum = store_float(value);
                    }
                    column += 1;
                    if column >= e.mem.i32(this.wrapping_add(0x10)) {
                        break;
                    }
                }
            }
            row += 1;
            if row >= e.mem.i32(this.wrapping_add(0x14)) {
                break;
            }
        }
    }
    let minimum_value = x87_load32(minimum);
    e.mem
        .set_u32(this.wrapping_add(0x70), store_float(minimum_value));
    let range = rounded((x87_step(x87_m32(maximum)) - minimum_value).value());
    let scale = rounded((x87_step(range) / e.mem.f64(RANGE_DIVISOR)).value());
    e.mem.set_u32(this.wrapping_add(0x74), store_float(scale));
    let mut row = 0i32;
    if e.mem.i32(this.wrapping_add(0x14)) > 0 {
        loop {
            let mut column = 0i32;
            if e.mem.i32(this.wrapping_add(0x10)) > column {
                loop {
                    let value = x87_load32(source_height(e, source, column, row));
                    let offset = rounded(
                        (x87_step(value) - x87_m32(e.mem.u32(this.wrapping_add(0x70)))).value(),
                    );
                    let width = e.mem.i32(this.wrapping_add(0x10));
                    let quantised = rounded(offset / x87_m32(e.mem.u32(this.wrapping_add(0x74))));
                    let index = width.wrapping_mul(row).wrapping_add(column);
                    column += 1;
                    let integer = fistp_truncate_i32(quantised);
                    let data = e.mem.u32(array);
                    e.mem.set_u16(
                        data.wrapping_add((index as u32).wrapping_mul(2)),
                        u16::from_le_bytes([integer.to_le_bytes()[0], integer.to_le_bytes()[1]]),
                    );
                    if column >= e.mem.i32(this.wrapping_add(0x10)) {
                        break;
                    }
                }
            }
            row += 1;
            if row >= e.mem.i32(this.wrapping_add(0x14)) {
                break;
            }
        }
    }
    this
}

// Typed from 00e49e50
pub fn array_constructor_copies_the_pointers_and_references_them(
    e: &mut Engine,
    this: Ptr,
    source: u32,
) -> u32 {
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(this))
    );
    store_array_vtables(e, this);
    e.mem.set_u32(this.wrapping_add(0x30), 0);
    e.mem.set_u32(this.wrapping_add(0x34), 0);
    e.mem.set_u32(this.wrapping_add(0x38), 0x8000_0000);
    e.mem.set_u32(this.wrapping_add(0x20), 3);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let count = e.mem.i32(source.wrapping_add(4));
    reserve_block(e, allocator, this.wrapping_add(0x30), count, 4);
    let count = e.mem.i32(source.wrapping_add(4));
    let target = e.mem.u32(this.wrapping_add(0x30));
    e.mem.set_i32(this.wrapping_add(0x34), count);
    let data = e.mem.u32(source);
    for index in 0..count.max(0) as u32 {
        let value = e.mem.u32(data.wrapping_add(4 * index));
        e.mem.set_u32(target.wrapping_add(4 * index), value);
    }
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(this.wrapping_add(0x34)) {
        let objects = e.mem.u32(this.wrapping_add(0x30));
        let object = e.mem.u32(objects.wrapping_add(4 * index));
        e.call(ADD_REFERENCE, &args![object]);
        index += 1;
    }
    this
}
