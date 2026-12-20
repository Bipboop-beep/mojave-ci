use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e315a0
pub fn steps_over_the_selected_fields(
    e: &mut Engine,
    flags: u8,
    count: i32,
    wide: u32,
    cursor: Ptr,
) {
    if flags == 0 {
        return;
    }
    let at = e.mem.u32(cursor.addr());
    e.mem
        .set_u32(cursor.addr(), at.wrapping_add(3) & 0xffff_fffc);
    let mut counted: i32 = 0;
    let mut bit: u32 = 1;
    for _ in 0..3 {
        if u32::from(flags) & bit.rotate_left(4) != 0 {
            typed_call!(
                FAMILY,
                0x00e3_1510,
                crate::havok::allocator_tables::initialize_case(e, 4, cursor); inline
            );
            typed_call!(
                FAMILY,
                0x00e3_1510,
                crate::havok::allocator_tables::initialize_case(e, 4, cursor); inline
            );
            counted += 1;
        } else if u32::from(flags) & bit != 0 {
            typed_call!(
                FAMILY,
                0x00e3_1510,
                crate::havok::allocator_tables::initialize_case(e, 4, cursor); inline
            );
        }
        bit = bit.rotate_left(1);
    }
    if counted == 0 {
        return;
    }
    let size = u32::from(wide != 0) + 1;
    if count < 0 {
        return;
    }
    let mut passes = count.wrapping_add(1);
    loop {
        // The exe re-tests the counter here; it is positive at this point, so the branch that
        // skips the inner loop is unreachable.
        if counted > 0 {
            for _ in 0..counted {
                typed_call!(
                    FAMILY,
                    0x00e3_1510,
                    crate::havok::allocator_tables::initialize_case(e, size, cursor); inline
                );
            }
        }
        passes = passes.wrapping_sub(1);
        if passes == 0 {
            break;
        }
    }
}
