use engine_core::prelude::*;
const ORTHONORMAL_TOLERANCE: u32 = 0x0101_7d00;

// Typed from 00cb9020
pub fn hkp_limited_hinge_constraint_data_is_valid(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    let me = this.addr();
    let tolerance = x87_quiet_bits(e.global::<u32>(ORTHONORMAL_TOLERANCE));
    let valid = e.with_stack(4, |e, flags| {
        let first = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(Ptr::<()>::new(me + 0x20)),crate::word_as(flags.addr() + 2),crate::word_as(f32::from_bits(tolerance))); registers Ptr::<()>::new(me + 0x20),
                    flags.addr() + 2,
                    f32::from_bits(tolerance))
            .u32();
        if e.mem.u8(first) == 0 {
            return false;
        }
        let second = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2e70, crate::havok::world_utilities::hkrotation_state::hk_rotation_is_orthonormal(e,crate::word_as(Ptr::<()>::new(me + 0x60)),crate::word_as(flags.addr() + 3),crate::word_as(f32::from_bits(tolerance))); registers Ptr::<()>::new(me + 0x60),
                    flags.addr() + 3,
                    f32::from_bits(tolerance))
            .u32();
        if e.mem.u8(second) == 0 {
            return false;
        }
        e.mem.u8(me + 0xa2) == 0 || e.mem.u8(me + 0xc2) != 0
    });
    e.mem.set_u8(result.addr(), u8::from(valid));
    result
}
