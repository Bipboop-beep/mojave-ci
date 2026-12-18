//! `NiPick` and `NiPick::Results`: construction, destruction, object picking, and result sorting.

use super::query_helpers::mm_free;
use crate::nimain::helpers::{low_u16, ni_alloc, ni_free, release_ref};
use engine_core::prelude::*;
use engine_core::typed_call;

const VTABLE_TARRAY: u32 = 0x010f_16dc;
const VTABLE_PRIMITIVE_ARRAY: u32 = 0x010f_16e4;
const VTABLE_RESULTS: u32 = 0x010f_16ec;
const PICK_TRAVERSE: u32 = 0x00e9_c490;

const PICK_TYPE: u32 = 0x00;
const PICK_SORT_TYPE: u32 = 0x04;
const PICK_INTERSECT_TYPE: u32 = 0x08;
const PICK_COORD_TYPE: u32 = 0x0c;
const PICK_FRONT_ONLY: u32 = 0x10;
const PICK_OBSERVE_CULL: u32 = 0x11;
const PICK_ROOT: u32 = 0x14;
const PICK_RESULTS: u32 = 0x18;
const PICK_VALID_RESULTS: u32 = 0x28;
const PICK_LAST_RECORD: u32 = 0x2c;
const PICK_RETURN_FLAGS: u32 = 0x30;

const ARR_DATA: u32 = 0x04;
const ARR_MAX_SIZE: u32 = 0x08;
const ARR_SIZE: u32 = 0x0a;
const ARR_ESIZE: u32 = 0x0c;
const ARR_GROW_BY: u32 = 0x0e;
const ARR_VALID_RESULTS: u32 = 0x10;

const RECORD_OBJECT: u32 = 0x00;
const RECORD_PROXY_PARENT: u32 = 0x04;
const RECORD_DISTANCE: u32 = 0x14;

fn count_element(e: &mut Engine, base: u32) {
    let count = e.mem.u16(base + ARR_ESIZE);
    e.mem.set_u16(base + ARR_ESIZE, count.wrapping_add(1));
}

// Typed from 00e98b40
pub fn results_sort_by_distance(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut outer = 0u32;
    if e.mem.u32(base + ARR_VALID_RESULTS) <= outer {
        return;
    }
    loop {
        let mut current = e.mem.u32(e.mem.u32(base + ARR_DATA) + outer * 4);
        let next = outer + 1;
        let mut inner = next;
        if inner < e.mem.u32(base + ARR_VALID_RESULTS) {
            loop {
                let data = e.mem.u32(base + ARR_DATA);
                let candidate = e.mem.u32(data + inner * 4);
                let candidate_distance = f32::from_bits(e.mem.u32(candidate + RECORD_DISTANCE));
                let current_distance = f32::from_bits(e.mem.u32(current + RECORD_DISTANCE));
                if current_distance > candidate_distance {
                    if inner >= u32::from(e.mem.u16(base + ARR_SIZE)) {
                        e.mem
                            .set_u16(base + ARR_SIZE, low_u16(inner.wrapping_add(1)));
                        count_element(e, base);
                    } else if candidate == 0 {
                        count_element(e, base);
                    }
                    e.mem.set_u32(data + inner * 4, current);
                    if outer >= u32::from(e.mem.u16(base + ARR_SIZE)) {
                        e.mem
                            .set_u16(base + ARR_SIZE, low_u16(outer.wrapping_add(1)));
                        count_element(e, base);
                    } else {
                        let data = e.mem.u32(base + ARR_DATA);
                        if e.mem.u32(data + outer * 4) == 0 {
                            count_element(e, base);
                        }
                    }
                    let data = e.mem.u32(base + ARR_DATA);
                    e.mem.set_u32(data + outer * 4, candidate);
                    current = candidate;
                }
                inner += 1;
                if inner >= e.mem.u32(base + ARR_VALID_RESULTS) {
                    break;
                }
            }
        }
        outer = next;
        if outer >= e.mem.u32(base + ARR_VALID_RESULTS) {
            break;
        }
    }
}

// Typed from 00e98be0
pub fn results_keep_nearest(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let valid = e.mem.u32(base + ARR_VALID_RESULTS);
    if valid == 0 {
        return;
    }
    let data = e.mem.u32(base + ARR_DATA);
    let first = e.mem.u32(data);
    let mut best = first;
    let mut best_index = 0u32;
    let mut index = 1u32;
    if valid > index {
        loop {
            let candidate = e.mem.u32(data.wrapping_add(index * 4));
            let candidate_distance =
                f32::from_bits(e.mem.u32(candidate.wrapping_add(RECORD_DISTANCE)));
            let best_distance = f32::from_bits(e.mem.u32(best.wrapping_add(RECORD_DISTANCE)));
            if best_distance > candidate_distance {
                best = candidate;
                best_index = index;
            }
            index += 1;
            if index >= e.mem.u32(base + ARR_VALID_RESULTS) {
                break;
            }
        }
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), first);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(e, this, best_index, slot)
        );
    });
    if e.mem.u16(base + ARR_SIZE) == 0 {
        e.mem.set_u16(base + ARR_SIZE, 1);
        if best != 0 {
            count_element(e, base);
        }
    } else if best != 0 {
        let data = e.mem.u32(base + ARR_DATA);
        if e.mem.u32(data) == 0 {
            count_element(e, base);
        }
    } else {
        let data = e.mem.u32(base + ARR_DATA);
        if e.mem.u32(data) != 0 {
            let count = e.mem.u16(base + ARR_ESIZE);
            e.mem.set_u16(base + ARR_ESIZE, count.wrapping_add(0xffff));
        }
    }
    let data = e.mem.u32(base + ARR_DATA);
    e.mem.set_u32(data, best);
    e.mem.set_u32(base + ARR_VALID_RESULTS, 1);
}

// Typed from 00e98db0
pub fn record_array_construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + ARR_GROW_BY, grow_by);
    e.mem.set_u32(base, VTABLE_TARRAY);
    e.mem.set_u16(base + ARR_MAX_SIZE, max_size);
    e.mem.set_u16(base + ARR_SIZE, 0);
    e.mem.set_u16(base + ARR_ESIZE, 0);
    let block = if max_size != 0 {
        ni_alloc(e, u32::from(max_size) * 4)
    } else {
        0
    };
    e.mem.set_u32(base + ARR_DATA, block);
    e.mem.set_u32(base, VTABLE_PRIMITIVE_ARRAY);
    this
}

// Typed from 00e98e20
pub fn pick_objects(e: &mut Engine, this: Ptr, first: u32, second: u32, append: bool) -> bool {
    let base = this.addr();
    if !append {
        e.mem.set_u32(base + PICK_VALID_RESULTS, 0);
    }
    let root = e.mem.u32(base + PICK_ROOT);
    let picked = e
        .call(PICK_TRAVERSE, &args![first, second, base, root])
        .bool();
    if !picked {
        return false;
    }
    let valid = e.mem.u32(base + PICK_VALID_RESULTS);
    if valid == 0 {
        return false;
    }
    if e.mem.u32(base + PICK_SORT_TYPE) != 1
        && e.mem.u32(base + PICK_INTERSECT_TYPE) != 0
        && valid > 1
    {
        let results = Ptr::new(base + PICK_RESULTS);
        if e.mem.u32(base + PICK_TYPE) == 0 {
            typed_call!(
                super::FAMILY,
                0x00e9_8b40,
                results_sort_by_distance(e, results)
            );
            return true;
        }
        typed_call!(super::FAMILY, 0x00e9_8be0, results_keep_nearest(e, results));
    }
    true
}

// Typed from 00e98e90
pub fn results_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_RESULTS);
    let mut index = 0u32;
    if e.mem.u16(base + ARR_SIZE) != 0 {
        loop {
            let record = e.mem.u32(e.mem.u32(base + ARR_DATA) + index * 4);
            if record != 0 {
                let proxy_parent = e.mem.u32(record + RECORD_PROXY_PARENT);
                if proxy_parent != 0 {
                    release_ref(e, proxy_parent);
                }
                let object = e.mem.u32(record + RECORD_OBJECT);
                if object != 0 {
                    release_ref(e, object);
                }
                mm_free(e, record);
            }
            index += 1;
            if index >= u32::from(e.mem.u16(base + ARR_SIZE)) {
                break;
            }
        }
    }
    let data = e.mem.u32(base + ARR_DATA);
    e.mem.set_u32(base, VTABLE_TARRAY);
    ni_free(e, data);
}

// Typed from 00e98f20
pub fn pick_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base + PICK_ROOT, 0);
    typed_call!(
        super::FAMILY,
        0x00e9_8db0,
        record_array_construct(
            e,
            Ptr::new(base + PICK_RESULTS),
            low_u16(first),
            low_u16(second),
        );
        words base + PICK_RESULTS, first, second
    );
    e.mem.set_u32(base + PICK_RESULTS, VTABLE_RESULTS);
    e.mem.set_u32(base + PICK_VALID_RESULTS, 0);
    e.mem.set_u32(base + PICK_TYPE, 0);
    e.mem.set_u32(base + PICK_SORT_TYPE, 0);
    e.mem.set_u32(base + PICK_INTERSECT_TYPE, 1);
    e.mem.set_u32(base + PICK_COORD_TYPE, 1);
    e.mem.set_u8(base + PICK_FRONT_ONLY, 1);
    e.mem.set_u8(base + PICK_OBSERVE_CULL, 0);
    let root = e.mem.u32(base + PICK_ROOT);
    if root != 0 {
        release_ref(e, root);
        e.mem.set_u32(base + PICK_ROOT, 0);
    }
    for offset in 0..4u32 {
        e.mem.set_u8(base + PICK_RETURN_FLAGS + offset, 0);
    }
    e.mem.set_u32(base + PICK_LAST_RECORD, 0);
    this
}

// Typed from 00e98fa0
pub fn pick_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00e9_8e90,
        results_destruct(e, Ptr::new(base + PICK_RESULTS))
    );
    let root = e.mem.u32(base + PICK_ROOT);
    if root != 0 {
        release_ref(e, root);
    }
}

// Typed from 00e98fd0
pub fn results_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e9_8e90, results_destruct(e, this));
    if flags & 1 != 0 {
        mm_free(e, this.addr());
    }
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_8b40, results_sort_by_distance(Ptr)),
        entry!(0x00e9_8be0, results_keep_nearest(Ptr)),
        entry!(0x00e9_8db0, record_array_construct(Ptr, u16, u16) -> Ptr),
        entry!(0x00e9_8e20, pick_objects(Ptr, u32, u32, bool) -> bool),
        entry!(0x00e9_8e90, results_destruct(Ptr)),
        entry!(0x00e9_8f20, pick_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00e9_8fa0, pick_destruct(Ptr)),
        entry!(0x00e9_8fd0, results_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
