use engine_core::prelude::*;
// Typed from 00d22030
pub fn the_ignore_modifier_subtracts_the_sizes_of_the_atom_it_ends_on(
    e: &mut Engine,
    this: Ptr,
    info: Ptr,
) -> u32 {
    let mut atom = this.addr();
    let mut word = 0u32;
    if e.mem.u16(atom) >= 0x17 {
        loop {
            word = u32::from(e.mem.u16(atom + 0x12));
            atom = e.mem.u32(atom + 0x14);
            if e.mem.u16(atom) < 0x17 {
                break;
            }
        }
    }
    let kind = e.mem.u16(atom);
    if kind != 0x16 && kind != 1 {
        e.with_stack(0x18, |e, local| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_1a60, crate::havok::constraint_tools::hkpconstraintdata_scene::hkp_constraint_data_get_constraint_info_util(e,crate::word_as(atom),crate::word_as(word),crate::word_as(local)));
            for offset in [0xc, 8, 4] {
                let value = e.mem.u32(info.addr() + offset);
                let taken = e.mem.u32(local.addr() + offset);
                e.mem
                    .set_u32(info.addr() + offset, value.wrapping_sub(taken));
            }
        });
    }
    0
}
