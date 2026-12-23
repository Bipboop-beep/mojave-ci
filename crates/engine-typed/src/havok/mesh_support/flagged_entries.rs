use engine_core::prelude::*;
// Typed from 00e31900
pub fn does_nothing_without_a_flag_or_entries(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x80) == 0 {
        return;
    }
    if (e.mem.u32(base + 0x2c) as i32) <= 0 {
        return;
    }
    e.with_stack(4, |e, cursor| {
        let mut entry: i32 = 0;
        loop {
            let table = e.mem.u32(base + 0x44);
            let offset = e
                .mem
                .u32(table.wrapping_add((entry as u32).wrapping_mul(4)));
            let mut at = offset.wrapping_add(e.mem.u32(base + 0x74));
            let start = at.wrapping_add(e.mem.u32(base + 0x34));
            e.mem.set_u32(cursor.addr(), start);
            if (e.mem.u32(base + 0x10) as i32) > 0 {
                let mut record: i32 = 0;
                loop {
                    let packed = e.mem.u8(at);
                    let first = e.mem.u8(at.wrapping_add(1));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1740,
                        crate::havok::methods::update_step_3(
                            e,
                            crate::word_as(first),
                            crate::word_as(u32::from(packed & 3)),
                            crate::word_as(cursor)
                        )
                    );
                    let second = e.mem.u8(at.wrapping_add(2));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1780,
                        crate::havok::methods::update_step_4(
                            e,
                            crate::word_as(second),
                            crate::word_as(u32::from((packed >> 2) & 0xf)),
                            crate::word_as(cursor)
                        )
                    );
                    let third = e.mem.u8(at.wrapping_add(3));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1740,
                        crate::havok::methods::update_step_3(
                            e,
                            crate::word_as(third),
                            crate::word_as(u32::from(packed >> 6)),
                            crate::word_as(cursor)
                        )
                    );
                    record = record.wrapping_add(1);
                    at = at.wrapping_add(4);
                    if record >= e.mem.u32(base + 0x10) as i32 {
                        break;
                    }
                }
            }
            if (e.mem.u32(base + 0x14) as i32) > 0 {
                let mut record: i32 = 0;
                loop {
                    let packed = e.mem.u8(at);
                    at = at.wrapping_add(1);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1740,
                        crate::havok::methods::update_step_3(
                            e,
                            crate::word_as(packed & 0xf9),
                            crate::word_as(u32::from((packed >> 1) & 3)),
                            crate::word_as(cursor)
                        )
                    );
                    record = record.wrapping_add(1);
                    if record >= e.mem.u32(base + 0x14) as i32 {
                        break;
                    }
                }
            }
            entry = entry.wrapping_add(1);
            if entry >= e.mem.u32(base + 0x2c) as i32 {
                break;
            }
        }
    });
}
