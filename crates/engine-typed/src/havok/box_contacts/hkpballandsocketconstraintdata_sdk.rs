use engine_core::prelude::*;
const BALL_AND_SOCKET_VTABLE: u32 = 0x010d_0cd4;

const DEFAULT_MAX_LINEAR_IMPULSE: u32 = 0x0104_da48;

// Typed from 00d54290
pub fn hkp_ball_and_socket_constraint_data_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0xc`, one push): 0x10 bytes from a
    // 16-byte boundary, the 1.0 at +0xc (00d5429e).
    e.with_stack(0x10 + 0x10, |e, raw| {
        let one = ((raw.addr() + 0xf) & !0xf) + 0xc;
        e.mem.set_f32(one, 1.0);
        e.mem.set_u16(base + 6, 1);
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base, BALL_AND_SOCKET_VTABLE);
        e.mem.set_u16(base + 0x10, 3);
        e.mem.set_u8(base + 0x42, 0);
        e.mem.set_u16(base + 0x40, 5);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(base + 0x43),
                crate::word_as(one)
            )
        );
    });
    let impulse = x87_quiet(e.mem.f32(DEFAULT_MAX_LINEAR_IMPULSE));
    e.mem.set_f32(base + 0x44, impulse);
    for offset in [0x20, 0x30] {
        for lane in 0..4 {
            e.mem.set_u32(base + offset + 4 * lane, 0);
        }
    }
    this
}
