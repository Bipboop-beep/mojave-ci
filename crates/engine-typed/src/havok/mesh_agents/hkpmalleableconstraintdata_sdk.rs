use engine_core::prelude::*;

// Typed from 00cdf7c0
pub fn hkp_malleable_constraint_data_build_jacobian(
    e: &mut Engine,
    this: Ptr,
    parameters: Ptr,
    word: u32,
) {
    let strength = x87_quiet(e.mem.f32(this.addr() + 0x1c));
    let wrapped = e.mem.u32(this.addr() + 0xc);
    e.with_stack(0xa8, |e, frame| {
        let info = frame.addr() + 0x10;
        let copy = frame.addr() + 0x28;
        for offset in 0..0x20 {
            let source = e.mem.u32(parameters.addr() + 4 * offset);
            e.mem.set_u32(copy + 4 * offset, source);
        }
        let scaled = (strength as f64) * (x87_quiet(e.mem.f32(copy + 0x24)) as f64);
        e.mem.set_f32(copy + 0x24, crate::native::to_float(scaled));
        e.vcall(wrapped, 0x3c, &args![info]);
        let atoms = e.mem.u32(info + 0x10);
        if e.mem.u16(atoms) == 0x16 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_2190, crate::havok::simple_contacts::hkpsimplecontactconstraintinfo_link::hk_simple_contact_constraint_data_build_jacobian(e,crate::word_as(atoms),crate::word_as(copy),crate::word_as(1u32),crate::word_as(word)));
        } else {
            let size = e.mem.u32(info + 0x14);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_f460, crate::havok::collision_builders::hkpbuildjacobianfromatoms_link::hk_solver_build_jacobian_from_atoms_not_contact(e,crate::word_as(atoms),crate::word_as(size),crate::word_as(copy),crate::word_as(word)));
        }
    });
}
