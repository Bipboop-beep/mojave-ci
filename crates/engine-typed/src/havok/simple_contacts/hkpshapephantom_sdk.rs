use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const ADD_REFERENCE: u32 = 0x00c9_0510;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00c9e830
pub fn hkp_shape_phantom_set_shape(e: &mut Engine, this: Ptr, shape: u32) -> bool {
    let base = this.addr();
    let world = e.mem.u32(base + 8);
    if world != 0 {
        if e.mem.u32(world + 0x94) != 0 {
            e.with_stack(0xc, |e, operation| {
                e.mem.set_u8(operation.addr(), 5);
                e.mem.set_u32(operation.addr() + 4, base);
                e.mem.set_u32(operation.addr() + 8, shape);
                typed_call!(
                    FAMILY,
                    0x00c9_1160,
                    crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world), operation)
                );
            });
            return false;
        }
        // The exe tests the world pointer a second time here; it is still non-zero.
        let locks = e.mem.u32(world + 0x94).wrapping_add(1);
        e.mem.set_u32(world + 0x94, locks);
        let world = e.mem.u32(base + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_5d00,
            crate::havok::world_simulation::remove_phantom_bp(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
    }
    e.call(ADD_REFERENCE, &args![shape]);
    let old_shape = e.mem.u32(base + 0x10);
    if old_shape != 0 {
        e.call(REMOVE_REFERENCE, &args![old_shape]);
    }
    let world = e.mem.u32(base + 8);
    e.mem.set_u32(base + 0x10, shape);
    if world != 0 {
        typed_call!(
            FAMILY,
            0x00d0_08c0,
            crate::havok::listeners::world_phantom_shape_set(e, Ptr::new(world), this.addr())
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7bd0,
        crate::havok::physics_context::hkpphantom_service::hkp_phantom_fire_phantom_shape_set(
            e,
            crate::word_as(this)
        )
    );
    let world = e.mem.u32(base + 8);
    if world != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_5b10,
            crate::havok::world_simulation::add_phantom_bp(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
        let world = e.mem.u32(base + 8);
        let locks = e.mem.u32(world + 0x94).wrapping_sub(1);
        e.mem.set_u32(world + 0x94, locks);
        if locks == 0 && e.mem.u8(world + 0x9c) == 0 {
            if e.mem.u32(world + 0x8c) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1120,
                    crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
                );
            }
            if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
                typed_call!(
                    FAMILY,
                    0x00c9_1140,
                    crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
                );
            }
        }
    }
    true
}
