//! BSShader: rendered group.
use engine_core::prelude::*;

const NULL_TARGET_MESSAGE: u32 = 0x010a_e590;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

// Typed from 00b6b2a0
pub fn begin(e: &mut Engine, this: Ptr, group: u32, clear_mode: u32) -> u8 {
    let state = e.mem.u32(this.addr().wrapping_add(0x200));
    if (state != 1 && state != 2) || e.mem.u8(this.addr().wrapping_add(0x208)) != 0 {
        return 0;
    }
    if group == 0 {
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words NULL_TARGET_MESSAGE);
        return 0;
    }
    let section = this.addr().wrapping_add(0x80);
    e.call(ENTER_CRITICAL_SECTION, &args![section]);
    let result = e.vcall(this.addr(), 0x194, &args![group, clear_mode]).u8();
    if result != 0 {
        e.mem.set_u8(this.addr().wrapping_add(0x208), 1);
        return result;
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![section]);
    result
}
