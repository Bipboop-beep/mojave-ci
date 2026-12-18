//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00c6c410
pub fn bhk_ni_collision_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_c290,
        crate::havok::components::bhknicollisionobject_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00c7a570
pub fn ni_t_map_pose_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_5d90,
        crate::havok::components::bhkragdollcontroller_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00c7a590
pub fn ni_t_map_ragdoll_share_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_5ed0,
        crate::havok::components::bhkragdollcontroller_destruct_4(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00c7a5b0
pub fn ni_t_map_ni_av_object_short_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_5fa0,
        crate::havok::components::bhkragdollcontroller_destruct_6(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00c7a690
pub fn bs_simple_array_bone_transf_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_a630, crate::havok::ragdoll_look_at::bhkragdollcontroller_viewer::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array(e,crate::word_as(this)));
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00c7a6e0
pub fn bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_a660, crate::havok::ragdoll_look_at::bhkragdollcontroller_viewer::simple_array_destructors_free_the_data_through_the_vtable_slot_and_clear_the_array_ov2(e,crate::word_as(this)));
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00ca0d70
pub fn bs_simple_array_constrained_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_0d40, crate::havok::rigid_body_serialization::bhkragdollpenetrationutil_dispatch::the_array_destructor_frees_the_buffer_through_the_static_slot(e,crate::word_as(this)));
    release_after_destruction(e, this, u32::from(flags), Storage::Manager)
}

// Typed from 00cba030
pub fn bhk_cinfo_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9fd0, crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::frees_the_buffer_of_a_cinfo_array(e,crate::word_as(this)));
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00cba080
pub fn bhk_type_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_a000, crate::havok::ragdoll_templates::bhkragdolltemplate_dispatch::frees_the_buffer_of_a_type_array(e,crate::word_as(this)));
    release_after_destruction(e, this, flags, Storage::Manager)
}

// Typed from 00cbc8b0
pub fn ni_t_map_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_c720,
        crate::havok::lifecycle::bhkliquidaction_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, u32::from(flags), Storage::Manager)
}

// Typed from 00cbd4e0
pub fn ni_t_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_c740,
        crate::havok::lifecycle::bhkliquidaction_destruct_2(e, crate::word_as(this))
    );
    release_after_destruction(e, this, u32::from(flags), Storage::Manager)
}

// Typed from 00cc9dd0
pub fn bhk_mopp_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_9c60,
        crate::havok::lifecycle::bhk_mopp_bv_tree_shape_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_c410, bhk_ni_collision_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_a570, ni_t_map_pose_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_a590, ni_t_map_ragdoll_share_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_a5b0, ni_t_map_ni_av_object_short_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_a690, bs_simple_array_bone_transf_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00c7_a6e0, bs_simple_array_bhk_skeleton_bone_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ca_0d70, bs_simple_array_constrained_system_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cb_a030, bhk_cinfo_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_a080, bhk_type_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_c8b0, ni_t_map_base_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cb_d4e0, ni_t_map_scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00cc_9dd0, bhk_mopp_bv_tree_shape_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
