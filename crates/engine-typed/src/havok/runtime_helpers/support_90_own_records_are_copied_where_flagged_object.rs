use crate::havok::ragdoll::copy_vec as copy_vector;
use engine_core::prelude::*;

fn copy_flagged_records(e: &mut Engine, object: u32, from_base: u32, to_base: u32) {
    let count = e.mem.i32(object + 0x1c);
    let mut index = 0u32;
    if count > 0 {
        let mut offset = 0u32;
        loop {
            let flags = e.mem.u32(object + 0x18);
            if e.mem.u8(flags.wrapping_add(index * 8 + 4)) != 0 {
                copy_vector(
                    e,
                    from_base.wrapping_add(offset),
                    to_base.wrapping_add(offset),
                );
            }
            index += 1;
            offset = offset.wrapping_add(0x30);
            if index as i32 >= count {
                break;
            }
        }
    }
}

// Typed from 00cdd2d0
pub fn own_records_are_copied_where_flagged(e: &mut Engine, object: Ptr, destination: Ptr) {
    let object = object.addr();
    let count = e.mem.i32(object + 0x1c);
    let mut index = 0u32;
    if count > 0 {
        let mut offset = 0u32;
        loop {
            let flags = e.mem.u32(object + 0x18);
            if e.mem.u8(flags.wrapping_add(index * 8 + 4)) != 0 {
                let records = e.mem.u32(object + 0x24);
                copy_vector(
                    e,
                    records.wrapping_add(offset),
                    destination.addr().wrapping_add(offset),
                );
            }
            index += 1;
            offset = offset.wrapping_add(0x30);
            if index as i32 >= count {
                break;
            }
        }
    }
}

// Typed from 00cdd320
pub fn explicit_source_records_are_copied_where_flagged(
    e: &mut Engine,
    object: Ptr,
    source: Ptr,
    destination: Ptr,
) {
    copy_flagged_records(e, object.addr(), source.addr(), destination.addr());
}
