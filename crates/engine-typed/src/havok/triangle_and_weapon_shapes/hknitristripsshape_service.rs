use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn assign_empty(e: &mut Engine, entry: u32) {
    e.with_stack(8, |e, empty| {
        e.mem.set_u32(empty.addr(), 0);
        e.mem.set_u32(empty.addr() + 4, 0);
        crate::havok::world_shapes::assign_strip_entry(e, entry, empty.addr());
    });
}

fn entry_is_empty(e: &Engine, entry: u32) -> bool {
    e.mem.u32(entry) == 0 && e.mem.u32(entry + 4) == 0
}

// Typed from 00ca47f0
pub fn ni_t_large_array_hk_ni_tri_strips_data_set_size(e: &mut Engine, this: u32, new_size: u32) {
    if new_size == e.mem.u32(this + 8) {
        return;
    }
    if new_size < e.mem.u32(this + 0xc) {
        let mut index = new_size;
        loop {
            let entry = e.mem.u32(this + 4).wrapping_add(index.wrapping_mul(8));
            if !entry_is_empty(e, entry) {
                e.with_stack(8, |e, empty| {
                    e.mem.set_u32(empty.addr(), 0);
                    e.mem.set_u32(empty.addr() + 4, 0);
                    e.inline_helper()
                        .call(0x00ca_47a0, &args![entry, empty.addr()]);
                });
                let count = e.mem.u32(this + 0x10).wrapping_sub(1);
                e.mem.set_u32(this + 0x10, count);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u32(this + 0xc) {
                break;
            }
        }
        e.mem.set_u32(this + 0xc, new_size);
    }
    let old = e.mem.u32(this + 4);
    e.mem.set_u32(this + 8, new_size);
    if new_size == 0 {
        e.mem.set_u32(this + 4, 0);
    } else {
        let fresh = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e,crate::word_as(new_size.wrapping_mul(8))); registers new_size.wrapping_mul(8)).u32();
        e.mem.set_u32(this + 4, fresh);
        if e.mem.u32(this + 0xc) != 0 {
            let mut index = 0u32;
            loop {
                let destination = e.mem.u32(this + 4).wrapping_add(index * 8);
                crate::havok::world_shapes::assign_strip_entry(
                    e,
                    destination,
                    old.wrapping_add(index * 8),
                );
                index += 1;
                if index >= e.mem.u32(this + 0xc) {
                    break;
                }
            }
        }
        let mut index = e.mem.u32(this + 0xc);
        if index < e.mem.u32(this + 8) {
            loop {
                let entry = e.mem.u32(this + 4).wrapping_add(index.wrapping_mul(8));
                assign_empty(e, entry);
                index += 1;
                if index >= e.mem.u32(this + 8) {
                    break;
                }
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00ca4ac0
pub fn the_next_valid_triangle_skips_degenerate_ones(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let mut key = key;
    loop {
        let table = e.mem.u32(this.addr() + 0x88);
        key = key.wrapping_add(1);
        let data_index = key >> 20;
        let data = e.mem.u32(table + data_index * 8);
        let count = i32::from(e.mem.u16(data + 0x40));
        if ((key & 0xfffff) as i32) >= count {
            key = (data_index + 1) << 20;
        }
        if ((key >> 20) as i32) >= e.mem.i32(this.addr() + 0x90) {
            return u32::MAX;
        }
        let degenerate = typed_call!(FAMILY,0x00ca_4520, crate::havok::triangle_and_weapon_shapes::hknitristripsshape_dispatch::a_triangle_is_degenerate_when_two_indices_match(e, Ptr::<()>::new(this.addr().wrapping_sub(0x10)), key));
        if !degenerate {
            return key;
        }
    }
}
