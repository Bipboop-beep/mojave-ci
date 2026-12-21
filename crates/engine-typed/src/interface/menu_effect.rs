//! Menu transitions control image-space effect 15 through the manager's effect array.
use engine_core::{prelude::*, typed_call, x87::x87_quiet};

fn menu_effect(e: &mut Engine, manager: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(e, manager.addr(), 15u32)
    ))
}

// Typed from 007123a0
pub fn enable(e: &mut Engine, manager: Ptr, flag: u8) {
    let effect = menu_effect(e, manager);
    typed_call!(super::FAMILY,0x0071_23d0,set_flag(e,effect,flag); inline);
}

// Typed from 007123d0
pub fn set_flag(e: &mut Engine, effect: Ptr, flag: u8) {
    e.mem.set_u8(effect.addr() + 0x60, flag);
}

// Typed from 007123f0
pub fn update(e: &mut Engine, manager: Ptr, value: f32) {
    let effect = menu_effect(e, manager);
    typed_call!(super::FAMILY,0x0071_2420,set_value(e,effect,x87_quiet(value)); inline);
}

// Typed from 00712420
pub fn set_value(e: &mut Engine, effect: Ptr, value: f32) {
    if e.mem.u8(effect.addr() + 0x60) != 0 {
        e.mem
            .set_u32(effect.addr() + 0x5c, x87_quiet(value).to_bits());
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0071_23a0, enable(Ptr, u8)),
        entry!(0x0071_23d0, set_flag(Ptr, u8)),
        entry!(0x0071_23f0, update(Ptr, f32)),
        entry!(0x0071_2420, set_value(Ptr, f32)),
    ]
}
