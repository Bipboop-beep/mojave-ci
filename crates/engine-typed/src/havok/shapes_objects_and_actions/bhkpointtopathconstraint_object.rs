use crate::havok::actions::enter_scope;
use crate::havok::hinge_constraints::bhklimitedhingeconstraint_object::allocate_sized;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DATA_SIZE: u32 = 0xb0;

// Typed from 00d86300
pub fn hk_point_to_path_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    info: u32,
) {
    let (word, saved) = enter_scope(e);
    let data = e.mem.u32(this.addr() + 4);
    let mut target = target;
    if target == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        target = typed_call!(
            FAMILY,
            0x00de_e750,
            crate::havok::geometry_vectors::point_to_path_construct(e, Ptr::new(block))
        )
        .addr();
    }
    let gain = x87_quiet_bits(e.mem.u32(data + 0x1c));
    e.mem.set_u32(target + 0x1c, gain);
    let flag = e.mem.u8(data + 0x20);
    e.mem.set_u8(target + 0x20, flag);
    for block in 3..11u32 {
        let bytes = e.mem.bytes(data + block * 0x10, 0x10);
        e.mem.write(target + block * 0x10, &bytes);
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(info + 0x10)));
    if scale != 1.0 {
        for block in [0x60, 0xa0] {
            for lane in 0..4 {
                let address = target + block + 4 * lane;
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(target), crate::word_as(info)); words this, target, info);
    e.mem.set_u32(word, saved);
}
