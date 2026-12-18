use engine_core::prelude::*;
const COLORS_READY: u32 = 0x0126_efb8;
// Typed from 00e52fa0
pub fn compute_packed_nurbs_offsets(
    e: &mut Engine,
    base: u32,
    table: Ptr,
    row: u32,
    offset: u32,
) -> u32 {
    if e.mem.u8(COLORS_READY) == 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_3c60, crate::havok::animation_and_ragdoll::hkaprocessflyingcolors_geometry::hka_process_flying_colors(e,crate::word_as(COLORS_READY)));
        if e.mem.u8(COLORS_READY) == 0 {
            return 0;
        }
    }
    e.mem
        .u32(table.addr().wrapping_add(row.wrapping_mul(4)))
        .wrapping_add(offset & 0x7fff_ffff)
        .wrapping_add(base)
}
