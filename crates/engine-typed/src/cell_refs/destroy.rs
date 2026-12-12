//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 00439290
pub fn ni_property_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x18;
    const DESTRUCTOR: u32 = 0x0043_92c0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004392f0
pub fn ni_alpha_property_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x1c;
    const DESTRUCTOR: u32 = 0x0043_9320;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0043be30
pub fn queued_texture_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_bf80;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043c800
pub fn queued_model_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_c830;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043d150
pub fn bs_stream_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_d090;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043d580
pub fn queued_tree_billboard_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_d5b0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043d640
pub fn modelloader_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_d400;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043d8c0
pub fn queued_tree_model_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_d8f0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043e180
pub fn modelloader_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_e1b0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043e600
pub fn queued_anim_idle_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_e630;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043e8f0
pub fn modelloader_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_e920;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043eb80
pub fn queued_head_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_ebb0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043f030
pub fn queued_helmet_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_f080;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0043fe10
pub fn modelloader_scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_fe40;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00440610
pub fn modelloader_scalar_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_0640;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00440680
pub fn attach_distant_3d_task_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_06b0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00440e80
pub fn modelloader_scalar_deleting_destructor_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_0eb0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004414c0
pub fn modelloader_scalar_deleting_destructor_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_14f0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00441950
pub fn modelloader_scalar_deleting_destructor_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_1980;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00441b50
pub fn modelloader_scalar_deleting_destructor_9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_1b80;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00441cf0
pub fn queued_file_load_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_1d20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00442010
pub fn queued_face_gen_file_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_2040;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00442290
pub fn background_clone_thread_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_22c0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004431f0
pub fn modelloader_scalar_deleting_destructor_10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_ab70;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00443240
pub fn modelloader_scalar_deleting_destructor_11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_b750;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004459e0
pub fn modelloader_scalar_deleting_destructor_12(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_c5f0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00446a10
pub fn queued_replacement_kf_list_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_dc50;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0044b1f0
pub fn modelloader_scalar_deleting_destructor_13(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    const DESTRUCTOR: u32 = 0x0043_bb80;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0044d740
pub fn lock_free_queue_queued_reference_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_d770;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0044d810
pub fn lock_free_queue_attach_distant_3d_task_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_d840;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0044f4c0
pub fn setting_t_ini_setting_collection_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_f4f0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0044f6d0
pub fn modelloader_scalar_deleting_destructor_14(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_f650;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00450630
pub fn bs_temp_node_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0xb0;
    const DESTRUCTOR: u32 = 0x00c4_4e20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 00450b90
pub fn tes_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_2aa0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00450bc0
pub fn tes_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x00c4_4b70;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00450bf0
pub fn tes_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0085_6870;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00450c20
pub fn tes_scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0045_d970;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00450d50
pub fn tes_scalar_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004e_19c0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0049ed40
pub fn ni_stencil_property_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x24;
    const DESTRUCTOR: u32 = 0x0049_ed70;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0049f880
pub fn nested_point3_array_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0049_f670;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0049ffc0
pub fn scalar_deleting_destructor_8(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0049_fe20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a0490
pub fn bgsdecalmanager_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_2cf0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a3b90
pub fn bgsdecalmanager_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_3bc0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a4410
pub fn scalar_deleting_destructor_9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x00c4_ed40;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a6110
pub fn bs_occlusion_plane_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xfc;
    const DESTRUCTOR: u32 = 0x004a_7090;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004a62d0
pub fn bs_portal_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x108;
    const DESTRUCTOR: u32 = 0x004a_6310;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004a7060
pub fn bs_multi_bound_aabb_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x24;
    const DESTRUCTOR: u32 = 0x004a_7c20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004a7100
pub fn bs_multi_bound_obb_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x48;
    const DESTRUCTOR: u32 = 0x004a_7130;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004a71f0
pub fn bgsprimitive_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_7220;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a7bf0
pub fn bs_multi_bound_sphere_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x1c;
    const DESTRUCTOR: u32 = 0x004a_7c20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004afbc0
pub fn ni_t_pointer_map_object_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_ffa0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004afbf0
pub fn ni_t_pointer_map_object_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_00a0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b01c0
pub fn ni_t_map_base_object_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0000;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b01f0
pub fn ni_t_map_base_object_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0100;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d5850
pub fn lip_synch_anim_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_5080;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004de3f0
pub fn setting_t_ini_pref_setting_collection_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_e420;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004deae0
pub fn bs_splatter_extra_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x1c;
    const DESTRUCTOR: u32 = 0x004d_eb10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004e52c0
pub fn teswater_scalar_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_d3e0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004ebb00
pub fn image_space_effect_param_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_ba90;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004ed830
pub fn ni_t_pointer_map_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_d9d0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004ed860
pub fn ni_t_pointer_map_tes_water_form_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_dad0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004ed890
pub fn ni_t_pointer_map_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_dbd0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004edd20
pub fn ni_t_map_base_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_da30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004edd50
pub fn ni_t_map_base_tes_water_form_p_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_db30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 004edd80
pub fn ni_t_map_base_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    const DESTRUCTOR: u32 = 0x004e_dc30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, Ptr::new(this), flags, Storage::Operator).addr()
}

// Typed from 00527c40
pub fn exteriorcellloader_scalar_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_7c70;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00527f90
pub fn exteriorcellloader_scalar_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_7e50;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00539fd0
pub fn ni_binary_extra_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x14;
    const DESTRUCTOR: u32 = 0x0053_a000;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 005407d0
pub fn ni_t_pointer_map_grass_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_09b0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00540a40
pub fn tesland_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_0800;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00540aa0
pub fn ni_t_map_base_grass_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_0a10;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005417e0
pub fn tesobjectcell_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_1810;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00541a30
pub fn tesobjectcell_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_1a60;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005451d0
pub fn tesobjectcell_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_5200;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0054ab30
pub fn check_within_multi_bound_task_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_ab60;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00558df0
pub fn tesobjectcell_scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0055_8f20;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0055a3d0
pub fn tesobjectrefr_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0055_a430;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0057a8a0
pub fn extra_anim_note_receiver_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0057_a8d0;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0057cac0
pub fn ni_t_map_base_u32_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0057_ca30;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_ca30,
        crate::cell_refs::lifecycle::tesobjectrefr_destruct_3(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_9290, ni_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_92f0, ni_alpha_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_be30, queued_texture_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_c800, queued_model_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_d150, bs_stream_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_d580, queued_tree_billboard_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_d640, modelloader_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0043_d8c0, queued_tree_model_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_e180, modelloader_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0043_e600, queued_anim_idle_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_e8f0, modelloader_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0043_eb80, queued_head_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_f030, queued_helmet_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0043_fe10, modelloader_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0044_0610, modelloader_scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
        entry!(0x0044_0680, attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_0e80, modelloader_scalar_deleting_destructor_6(Ptr, u32) -> Ptr),
        entry!(0x0044_14c0, modelloader_scalar_deleting_destructor_7(Ptr, u32) -> Ptr),
        entry!(0x0044_1950, modelloader_scalar_deleting_destructor_8(Ptr, u32) -> Ptr),
        entry!(0x0044_1b50, modelloader_scalar_deleting_destructor_9(Ptr, u32) -> Ptr),
        entry!(0x0044_1cf0, queued_file_load_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_2010, queued_face_gen_file_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_2290, background_clone_thread_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_31f0, modelloader_scalar_deleting_destructor_10(Ptr, u32) -> Ptr),
        entry!(0x0044_3240, modelloader_scalar_deleting_destructor_11(Ptr, u32) -> Ptr),
        entry!(0x0044_59e0, modelloader_scalar_deleting_destructor_12(Ptr, u32) -> Ptr),
        entry!(0x0044_6a10, queued_replacement_kf_list_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_b1f0, modelloader_scalar_deleting_destructor_13(Ptr, u32) -> Ptr),
        entry!(0x0044_d740, lock_free_queue_queued_reference_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_d810, lock_free_queue_attach_distant_3d_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_f4c0, setting_t_ini_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0044_f6d0, modelloader_scalar_deleting_destructor_14(Ptr, u32) -> Ptr),
        entry!(0x0045_0630, bs_temp_node_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0045_0b90, tes_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0045_0bc0, tes_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0045_0bf0, tes_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0045_0c20, tes_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0045_0d50, tes_scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
        entry!(0x0049_ed40, ni_stencil_property_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0049_f880, nested_point3_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0049_ffc0, scalar_deleting_destructor_8(Ptr, u32) -> Ptr),
        entry!(0x004a_0490, bgsdecalmanager_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x004a_3b90, bgsdecalmanager_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x004a_4410, scalar_deleting_destructor_9(Ptr, u32) -> Ptr),
        entry!(0x004a_6110, bs_occlusion_plane_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_62d0, bs_portal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_7060, bs_multi_bound_aabb_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_7100, bs_multi_bound_obb_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_71f0, bgsprimitive_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_7bf0, bs_multi_bound_sphere_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_fbc0, ni_t_pointer_map_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_fbf0, ni_t_pointer_map_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_01c0, ni_t_map_base_object_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_01f0, ni_t_map_base_object_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_5850, lip_synch_anim_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_e3f0, setting_t_ini_pref_setting_collection_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_eae0, bs_splatter_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004e_52c0, teswater_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_bb00, image_space_effect_param_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_d830, ni_t_pointer_map_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_d860, ni_t_pointer_map_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_d890, ni_t_pointer_map_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_dd20, ni_t_map_base_tes_object_refr_p_tes_object_refr_p_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_dd50, ni_t_map_base_tes_water_form_p_bool_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x004e_dd80, ni_t_map_base_tes_object_refr_p_wading_water_data_p_scalar_deleting_destructor(u32, u32) -> u32),
        entry!(0x0052_7c40, exteriorcellloader_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0052_7f90, exteriorcellloader_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0053_9fd0, ni_binary_extra_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0054_07d0, ni_t_pointer_map_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0054_0a40, tesland_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0054_0aa0, ni_t_map_base_grass_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0054_17e0, tesobjectcell_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0054_1a30, tesobjectcell_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0054_51d0, tesobjectcell_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0054_ab30, check_within_multi_bound_task_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0055_8df0, tesobjectcell_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0055_a3d0, tesobjectrefr_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_a8a0, extra_anim_note_receiver_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_cac0, ni_t_map_base_u32_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
