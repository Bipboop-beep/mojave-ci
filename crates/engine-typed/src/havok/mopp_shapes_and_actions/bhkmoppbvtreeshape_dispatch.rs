use crate::havok::actions::enter_scope;
use engine_core::prelude::*;

// Typed from 00cca360
pub fn builds_the_code_and_runs_init_with_a_stack_cinfo(e: &mut Engine, this: Ptr, shape: u32) {
    let (word, saved) = enter_scope(e);
    // The exe's frame (`AND ESP,0xfffffff0`, exception record, `SUB ESP,0x58`, four pushes):
    // 0x74 bytes up to the 16-byte boundary. The cinfo at +0x14 (00cca418), the build settings
    // at +0x24 (00cca3d6).
    e.with_stack(0x74 + 0x10, |e, raw| {
        let frame = ((raw.addr() + 4 + 0xf) & !0xf) - 4;
        let child = e.mem.u32(shape + 8);
        let info = frame + 0x14;
        e.mem.set_u32(info, 0);
        e.mem.set_u32(info + 4, child);
        e.mem.set_u32(info + 0xc, 1.0f32.to_bits());
        let config = frame + 0x24;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_4de0,
            crate::havok::unplaced_b_g5::init_mopp_settings(e, crate::word_as(config))
        );
        if e.mem.u32(child + 0xc) == 0xe {
            e.mem.set_u8(config + 0x1e, 1);
        }
        let data = if child != 0 { child + 0x10 } else { 0 };
        let code = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_4cd0,
            crate::havok::unplaced_b_g5::build_mopp_code(
                e,
                crate::word_as(data),
                crate::word_as(config),
                crate::word_as(0u32)
            )
        );
        e.mem.set_u32(info + 8, code);
        e.vcall(this.addr(), 0xb0, &args![info]);
    });
    e.mem.set_u32(word, saved);
}
