use engine_core::prelude::*;
// Typed from 00cb0fa0
pub fn hk_string_str_cmp(e: &mut Engine, left: Ptr, right: Ptr) -> i32 {
    let mut a = left.addr();
    let mut b = right.addr();
    loop {
        let first = e.mem.u8(a);
        let other = e.mem.u8(b);
        if first != other {
            return if first < other { -1 } else { 1 };
        }
        if first == 0 {
            return 0;
        }
        let first = e.mem.u8(a.wrapping_add(1));
        let other = e.mem.u8(b.wrapping_add(1));
        if first != other {
            return if first < other { -1 } else { 1 };
        }
        a = a.wrapping_add(2);
        b = b.wrapping_add(2);
        if first == 0 {
            return 0;
        }
    }
}

// Typed from 00cb10d0
pub fn hk_string_str_len(e: &mut Engine, string: Ptr) -> i32 {
    let mut length = 0u32;
    while e.mem.u8(string.addr().wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length as i32
}
