//! Interface state, cursor scaling and wheel movement.
use engine_core::prelude::*;

// Typed from 0070ec00
pub fn menu_open(e: &mut Engine) -> u32 {
    u32::from(e.global::<u32>(0x011d_8950) != 0)
}

// Typed from 0070ec70
pub fn wheel(e: &mut Engine, manager: Ptr) -> i32 {
    let value = x87_load32(e.mem.u32(manager.addr() + 0x44));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ) as i32
}

// Typed from 0070ecb0
pub fn cursor_scale(e: &mut Engine) -> f32 {
    let height =
        typed_call!(super::FAMILY,0x0070_6e20,super::interface_cpp_p2::fn_00706e20(e); registers)
            .f64();
    let screen = e.call(0x0071_5da0, &[]).f64();
    f32::from_bits(x87_store32(x87_div(height, screen)))
}

// Typed from 0070ecf0
pub fn console_flag(e: &mut Engine, manager: Ptr) -> bool {
    e.mem.u32(manager.addr().wrapping_add(0x14c)) & 4 != 0
}

// Typed from 0070ed10
pub fn pending_flag(e: &mut Engine) -> u8 {
    e.global::<u8>(0x011d_ea2f)
}

// Typed from 0070ed20
pub fn set_pending_flag(e: &mut Engine, value: u8) {
    e.set_global(0x011d_ea2f, value);
}

// Typed from 0070ed80
pub fn stats_limb_mode(e: &mut Engine) -> bool {
    let stats = e.global::<u32>(0x011d_ace0);
    stats != 0 && e.mem.u8(stats + 0x2a0) != 0
}

// Typed from 0070ede0
pub fn start_menu_class(_e: &mut Engine) -> u32 {
    0x3f5
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0070_ec00,menu_open()->u32),
        entry!(0x0070_ec70,wheel(Ptr)->i32),
        entry!(0x0070_ecb0,cursor_scale()->f32),
        entry!(0x0070_ecf0,console_flag(Ptr)->bool),
        entry!(0x0070_ed10,pending_flag()->u8),
        entry!(0x0070_ed20, set_pending_flag(u8)),
        entry!(0x0070_ed80,stats_limb_mode()->bool),
        entry!(0x0070_ede0,start_menu_class()->u32),
    ]
}
