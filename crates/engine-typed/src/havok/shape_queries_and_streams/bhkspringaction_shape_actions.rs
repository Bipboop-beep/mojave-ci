use engine_core::prelude::*;
use engine_core::x87::x87_step;

fn scale_float(e: &mut Engine, address: u32, scale: f64) {
    let value = f64::from(x87_quiet(e.mem.f32(address)));
    e.mem.set_f32(address, (x87_step(value) * scale).single());
}

pub(in crate::havok) fn swap_cinfo_words(e: &mut Engine, info: u32) {
    for index in 0..11 {
        let word = e.mem.u32(info + 0x10 + 4 * index);
        e.mem.set_u32(info + 0x10 + 4 * index, word.swap_bytes());
    }
}

// Typed from 00cc2d20
pub fn bhk_spring_action_copy_members(e: &mut Engine, this: Ptr, clone: u32, process_info: u32) {
    let info = e
        .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
        .u32();
    let scale = f64::from(x87_quiet(e.mem.f32(process_info + 0x10)));
    if scale != 1.0 {
        for offset in 0..8 {
            scale_float(e, info + 0x10 + 4 * offset, scale);
        }
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a850,
        crate::havok::actions::bhk_binary_action_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process_info)
        )
    );
}

// Typed from 00cc2dc0
pub fn bhk_spring_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a7a0,
        crate::havok::actions::bhk_binary_action_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e5) != 1 {
        let info = e
            .with_stack(4, |e, created| e.vcall(this.addr(), 0xb4, &args![created]))
            .u32();
        swap_cinfo_words(e, info);
    }
}
