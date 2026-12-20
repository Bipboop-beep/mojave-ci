use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d401d0
pub fn builds_the_agent_when_both_scaled_radii_exceed_the_tolerance(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    manager: u32,
) -> u32 {
    let tolerance = x87_load32(e.mem.u32(input + 8));
    let scale: f64 = e.global(0x010c_f200);
    let shape_a = e.mem.u32(body_a);
    let radius_a = x87_load32(e.mem.u32(shape_a + 0x2c));
    let first = x87_store32(x87_mul(radius_a, scale));
    if x87_load32(first) <= tolerance {
        return typed_call!(
            FAMILY,
            0x00da_cc00,
            crate::havok::operations::hkpgskfagent_update_memory_router(
                e, body_a, body_b, input, manager
            )
        );
    }
    let shape_b = e.mem.u32(body_b);
    let radius_b = x87_load32(e.mem.u32(shape_b + 0x2c));
    let second = x87_store32(x87_mul(scale, radius_b));
    if x87_load32(second) <= tolerance {
        return typed_call!(
            FAMILY,
            0x00da_cc00,
            crate::havok::operations::hkpgskfagent_update_memory_router(
                e, body_a, body_b, input, manager
            )
        );
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    e.mem.set_u16(block + 6, 1);
    e.mem.set_u32(block + 8, manager);
    e.mem.set_u32(block, 0x010c_f1c4);
    typed_call!(
        FAMILY,
        0x00db_0920,
        crate::havok::data_containers::hkpboxboxmanifold_clear_offset(e, Ptr::new(block + 0x10))
    );
    block
}

pub(in crate::havok) fn rounded(v: f64) -> f64 {
    x87_round(v)
}
