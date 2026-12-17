use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn contact_point_properties(e: &Engine, this: u32, id: u32) -> u32 {
    let slot = e.mem.u32(this + 0x20).wrapping_add(id);
    let index = e.mem.u8(slot);
    if index == 0xff {
        return 0;
    }
    let atom = e.mem.u32(this + 0x3c);
    let stride = u32::from(e.mem.u8(atom + 10));
    let scaled = stride.wrapping_mul(u32::from(index));
    let header = u32::from(e.mem.u16(atom + 6)) << 5;
    header
        .wrapping_add(0x30)
        .wrapping_add(scaled)
        .wrapping_add(atom)
}

// Typed from 00cfce80
#[allow(clippy::too_many_arguments)]
pub fn hkp_simple_constraint_contact_mgr_add_toi_impl(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    float_5: f32,
    word_6: u32,
    word_7: u32,
    float_pointer: Ptr,
    word_9: u32,
) -> u32 {
    let base = this.addr();
    let body_a = typed_call!(FAMILY,0x00cf_d800, crate::havok::collision_manifolds::hkp_simple_constraint_contact_mgr_set_contact_point_properties(e, this, word_1, word_2, 7u32 as i32, Ptr::new(word_9)));
    let body_b = e.mem.u32(base + 0x5c) ^ e.mem.u32(base + 0x58) ^ body_a;
    e.with_stack(0x34, |e, event| {
        let at = event.addr();
        e.mem.set_u32(at, word_1);
        e.mem.set_u32(at + 4, word_2);
        e.mem.set_u32(at + 8, 0);
        e.mem.set_u32(at + 0x10, word_6);
        e.mem.set_u32(at + 0x14, word_7);
        let float_bits = x87_quiet_bits(e.mem.u32(float_pointer.addr()));
        e.mem.set_u32(at + 0x1c, float_bits);
        e.mem.set_u32(at + 0x28, word_3);
        e.mem.set_u32(at + 0x30, x87_quiet(float_5).to_bits());
        e.mem.set_u32(at + 0x20, 0);
        let world = e.mem.u32(base + 0xc);
        e.mem.set_u32(at + 0x18, word_9);
        e.mem.set_u32(at + 0x24, base);
        e.mem.set_u32(at + 0x2c, word_4);
        typed_call!(
            FAMILY,
            0x00d0_1850,
            crate::havok::listeners::world_contact_point_added(e, Ptr::new(world), event.addr())
        );
        if e.mem.u16(body_a + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                crate::havok::listeners::entity_contact_point_added(
                    e,
                    Ptr::new(body_a),
                    event.addr()
                )
            );
        }
        if e.mem.u16(body_b + 0x204) != 0 {
            typed_call!(
                FAMILY,
                0x00d0_0110,
                crate::havok::listeners::entity_contact_point_added(
                    e,
                    Ptr::new(body_b),
                    event.addr()
                )
            );
        }
        let result = e.mem.u32(at + 0x20);
        if result == 1 {
            let target = e.mem.u32(word_4 + 4);
            e.vcall(base, 0x20, &args![target, word_9]);
            e.mem.u32(at + 0x20)
        } else {
            let back = x87_quiet_bits(e.mem.u32(at + 0x1c));
            e.mem.set_u32(float_pointer.addr(), back);
            result
        }
    })
}

// Typed from 00cfd410
pub fn hkp_simple_constraint_contact_mgr_get_contact_point_properties(
    e: &mut Engine,
    this: Ptr,
    id: u16,
) -> u32 {
    contact_point_properties(e, this.addr(), u32::from(id))
}
