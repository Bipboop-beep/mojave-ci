use engine_core::prelude::*;

// Typed from 00e05370
pub fn hkp_packfile_data_call_destructors(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x30) != 0 && e.mem.i32(base + 0x20) > 0 {
        let mask = e.mem.i32(base + 0x18);
        let mut index = 0i32;
        if mask >= 0 {
            let mut entry = e.mem.u32(base + 0x10);
            loop {
                if e.mem.u32(entry) != 0xffff_ffff {
                    break;
                }
                index += 1;
                entry = entry.wrapping_add(8);
                if index > mask {
                    break;
                }
            }
        }
        if index <= mask {
            loop {
                let entries = e.mem.u32(base + 0x10);
                let value = e
                    .mem
                    .u32(entries.wrapping_add((index as u32).wrapping_mul(8)) + 4);
                let record = engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_7800, crate::havok::data_containers::hk_cached_hash_map_get_with_default(e,crate::word_as(base + 0x1c),crate::word_as(value),crate::word_as(0u32)); registers base + 0x1c, value, 0u32)
                    .u32();
                if record != 0 {
                    let function = e.mem.u32(record + 8);
                    if function != 0 {
                        let entries = e.mem.u32(base + 0x10);
                        let key = e
                            .mem
                            .u32(entries.wrapping_add((index as u32).wrapping_mul(8)));
                        e.call(function, &args![key]);
                    }
                }
                let mask = e.mem.i32(base + 0x18);
                let mut next = index + 1;
                if next <= mask {
                    let mut entry = e
                        .mem
                        .u32(base + 0x10)
                        .wrapping_add((next as u32).wrapping_mul(8));
                    loop {
                        if e.mem.u32(entry) != 0xffff_ffff {
                            break;
                        }
                        next += 1;
                        entry = entry.wrapping_add(8);
                        if next > mask {
                            break;
                        }
                    }
                }
                index = next;
                if index > mask {
                    break;
                }
            }
        }
    }
    e.mem.set_u32(base + 8, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(base + 0x10)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_7760,
        crate::havok::strings_and_transforms::hkstringmap_record::hk_cached_hash_map_clear(
            e,
            crate::word_as(Ptr::<()>::new(base + 0x1c))
        )
    );
}

// Typed from 00e05950
pub fn finds_the_first_used_entry(e: &mut Engine, this: Ptr) -> i32 {
    let mask = e.mem.i32(this.addr() + 8);
    let mut index = 0;
    if mask >= 0 {
        let mut entry = e.mem.u32(this.addr());
        loop {
            if e.mem.u32(entry) != 0xffff_ffff {
                break;
            }
            index += 1;
            entry = entry.wrapping_add(8);
            if index > mask {
                break;
            }
        }
    }
    index
}
