use super::copy16;
use engine_core::prelude::*;

// Typed from 00c757b0
pub fn bhk_ragdoll_controller_get_eye_offset(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let base = this.addr();
    if e.mem.u8(base + 0x190) == 0 {
        return false;
    }
    let owner = e.mem.u32(base + 0xf0);
    let source = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e,crate::word_as(owner),crate::word_as(1u32)); registers owner, 1u32).u32();
    e.with_stack(0x10, |e, vector| {
        copy16(e, source, vector.addr());
        let index = i32::from(e.mem.i16(base + 0x144)) as u32;
        let skeleton = e.mem.u32(base + 0x88);
        let flags = e.mem.u32(skeleton + 0x1c);
        let bone = if e.mem.u8(flags.wrapping_add(index.wrapping_mul(4))) & 2 == 0 {
            let records = e.mem.u32(skeleton + 0x10);
            index.wrapping_mul(0x30).wrapping_add(records)
        } else {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e,crate::word_as(skeleton),crate::word_as(index)); registers skeleton, index).u32()
        };
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f7a0, crate::havok::vector_geometry::rotate_scaled_vector(e,crate::word_as(vector),crate::word_as(bone),crate::word_as(vector)));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f7a0, crate::havok::vector_geometry::rotate_scaled_vector(e,crate::word_as(vector),crate::word_as(base + 0x10),crate::word_as(vector)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e,crate::word_as(out),crate::word_as(vector)));
    });
    true
}
