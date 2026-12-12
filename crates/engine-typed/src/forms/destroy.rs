//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004012a0
pub fn scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_12d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449d10
pub fn scalar_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9c50;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449e70
pub fn scalar_deleting_destructor_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9d60;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449f20
pub fn scalar_deleting_destructor_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9ec0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df10
pub fn tes_object_list_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_0110;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df40
pub fn tes_idle_manager_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_fb60;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df70
pub fn bgs_camera_path_manager_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b7d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004601a0
pub fn tesdatahandler_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_09f0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00474820
pub fn run_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_4760;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00474850
pub fn run_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_3f00;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004752e0
pub fn run_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_5310;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004753a0
pub fn bgsdestructibleobjectform_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_5220;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00479160
pub fn bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_9140;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004791c0
pub fn ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_9260;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004792f0
pub fn ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_92c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048a440
pub fn tes_model_texture_swap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_a490;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048b3b0
pub fn bs_map_int_tex_swap_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_b460;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048b530
pub fn bs_map_base_int_tex_swap_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_b4c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a4ba0
pub fn scalar_deleting_destructor_10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_4bd0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004aa650
pub fn scalar_deleting_destructor_11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_a680;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0160
pub fn scalar_deleting_destructor_12(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_fc20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0190
pub fn scalar_deleting_destructor_13(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_de20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0850
pub fn scalar_deleting_destructor_14(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_07b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b08e0
pub fn scalar_deleting_destructor_15(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0cf0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0f40
pub fn scalar_deleting_destructor_16(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0de0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b5160
pub fn bhk_serializable_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    const DESTRUCTOR: u32 = 0x00c8_77b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004b5230
pub fn bhk_mouse_spring_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    const DESTRUCTOR: u32 = 0x00c8_6cb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004b9900
pub fn globalfunc_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_81b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b9980
pub fn ni_t_map_vertex_dist_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_9cd0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b9db0
pub fn ni_t_map_base_vertex_dist_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_9d30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d4e10
pub fn ni_tmap_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_4eb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d4f40
pub fn ni_tmap_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_4f10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d5dd0
pub fn miscstats_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_5c20;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d8fd0
pub fn scalar_deleting_destructor_17(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_9070;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d9130
pub fn scalar_deleting_destructor_18(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_90d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d9160
pub fn scalar_deleting_destructor_19(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_9190;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d91e0
pub fn scalar_deleting_destructor_20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_91b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004f9240
pub fn bgs_addon_node_sound_handle_extra_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x18;
    const DESTRUCTOR: u32 = 0x004f_9270;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004f9480
pub fn bgs_constructible_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_94b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004f9d60
pub fn scalar_deleting_destructor_21(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_9db0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004f9ec0
pub fn scalar_deleting_destructor_22(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_9ef0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fc170
pub fn scalar_deleting_destructor_23(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_bac0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fc240
pub fn bgsplaceablewater_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_c270;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fcf50
pub fn bgsprojectile_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_cf80;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fe2e0
pub fn scalar_deleting_destructor_24(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_e310;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fe6e0
pub fn scalar_deleting_destructor_25(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_e710;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004ffb70
pub fn scalar_deleting_destructor_26(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_fba0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005010c0
pub fn bgsterminal_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_10f0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00502850
pub fn tes_ammo_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_2880;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00503d10
pub fn scalar_deleting_destructor_27(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_3d40;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00504540
pub fn tescasinochips_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_4570;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00505080
pub fn scalar_deleting_destructor_28(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_50b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00508dc0
pub fn scalar_deleting_destructor_29(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_8510;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00508eb0
pub fn scalar_deleting_destructor_30(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_8ee0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00509c90
pub fn scalar_deleting_destructor_31(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_9cc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050a670
pub fn scalar_deleting_destructor_32(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_a6a0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050a820
pub fn scalar_deleting_destructor_33(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_a850;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050aea0
pub fn scalar_deleting_destructor_34(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_aed0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050b490
pub fn scalar_deleting_destructor_35(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_b4c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050b980
pub fn scalar_deleting_destructor_36(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_b9b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050c840
pub fn scalar_deleting_destructor_37(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_c870;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005105f0
pub fn scalar_deleting_destructor_38(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_0640;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005119e0
pub fn scalar_deleting_destructor_39(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_1a10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00511f30
pub fn scalar_deleting_destructor_40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_1f60;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00512ba0
pub fn scalar_deleting_destructor_41(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_2bd0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005146a0
pub fn scalar_deleting_destructor_42(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_46d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00515580
pub fn run_scalar_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_55b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00516210
pub fn tesobjectcont_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_6240;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005174d0
pub fn scalar_deleting_destructor_43(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_7500;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519b50
pub fn ni_t_pointer_map_int_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9bf0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519c80
pub fn ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9c50;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519e40
pub fn scalar_deleting_destructor_44(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9e70;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051a810
pub fn scalar_deleting_destructor_45(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_a840;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051b1d0
pub fn scalar_deleting_destructor_46(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_b200;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051cfa0
pub fn ni_billboard_node_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xb4;
    const DESTRUCTOR: u32 = 0x0051_cfe0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0051d160
pub fn bs_shader_texture_set_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const OBJECT_BYTES: u32 = 0x38;
    const DESTRUCTOR: u32 = 0x0051_d1c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0051d220
pub fn bs_texture_set_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 8;
    const DESTRUCTOR: u32 = 0x004a_7090;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0052b380
pub fn tesimagespace_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_b3b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0052baa0
pub fn tesimagespacemodifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_bbd0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00540ce0
pub fn teslandtexture_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_0d10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0057ede0
pub fn teswaterform_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0057_ee10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005808b0
pub fn scalar_deleting_destructor_47(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_08e0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00582e00
pub fn scalar_deleting_destructor_48(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_2e30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00589930
pub fn scalar_deleting_destructor_49(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_9960;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058b420
pub fn scalar_deleting_destructor_50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b450;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058bc60
pub fn scalar_deleting_destructor_51(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_bc00;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058bc90
pub fn scalar_deleting_destructor_52(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b830;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058dbe0
pub fn scalar_deleting_destructor_53(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_dc10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058f850
pub fn bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_f900;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058f9a0
pub fn bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_f960;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058fa60
pub fn bgslistform_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_fa90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005902a0
pub fn bgsmenuicon_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_02d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005905e0
pub fn scalar_deleting_destructor_54(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_0610;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00592380
pub fn bgstextureset_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xa0;
    const DESTRUCTOR: u32 = 0x0059_23c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0059af90
pub fn tescaravan_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_afc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0059b910
pub fn scalar_deleting_destructor_55(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_b940;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005a67b0
pub fn tesloadscreen_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005a_67e0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e2c70
pub fn tessound_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_2ca0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e64e0
pub fn bgsentrypointfunction_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_6490;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e65d0
pub fn bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_6600;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e9fd0
pub fn bgs_entry_point_perk_entry_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_a000;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005eab80
pub fn bgsperk_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_abb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ec110
pub fn bgs_quest_objective_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_c140;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005edac0
pub fn scalar_deleting_destructor_56(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_dc30;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef560
pub fn bs_simple_array_char_const_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_ee10;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef590
pub fn bs_simple_array_short_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_ee60;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef5c0
pub fn bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_eff0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef5f0
pub fn bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_f1d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef620
pub fn bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_f3b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005f66e0
pub fn scalar_deleting_destructor_57(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_6710;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005f78b0
pub fn tescreature_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_77b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc0f0
pub fn teseyes_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c120;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc730
pub fn scalar_deleting_destructor_58(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c760;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc8d0
pub fn scalar_deleting_destructor_59(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c900;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fdb60
pub fn scalar_deleting_destructor_60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_db90;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fe130
pub fn scalar_deleting_destructor_61(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_e180;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fff90
pub fn idle_anim_root_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_ffc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bc60
pub fn tesnpc_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_b9b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bc90
pub fn tesnpc_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_13a0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bcc0
pub fn bs_simple_array_bgs_head_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_bac0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bcf0
pub fn bs_scrap_array_bgs_head_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_bae0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00615480
pub fn tes_reputation_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_54b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00617e50
pub fn scalar_deleting_destructor_62(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_7f40;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006186a0
pub fn run_scalar_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_86d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00618890
pub fn run_scalar_deleting_destructor_6(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_88c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006197f0
pub fn testopic_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_8920;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061c0f0
pub fn testopic_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_bf50;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061cb30
pub fn testopicinfo_scalar_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_6dc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061ce10
pub fn testopicinfo_scalar_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_ceb0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061d110
pub fn testopicinfo_scalar_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_c190;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670880
pub fn run_scalar_deleting_destructor_7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_08b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670b30
pub fn package_location_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_f110;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670b60
pub fn scalar_deleting_destructor_63(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_97c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067ad90
pub fn tes_ambush_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_adc0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067b1e0
pub fn tes_dialogue_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_b280;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067b980
pub fn tes_eat_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_b9b0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067bc30
pub fn tes_escort_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_bca0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067c010
pub fn tes_follow_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_c080;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067c7a0
pub fn tes_use_item_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_c7d0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067cb40
pub fn tes_use_weapon_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_ccd0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067d990
pub fn packagedatauseweapon_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_d9c0;
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0067_d9c0,
        crate::forms::lifecycle::packagedatauseweapon_destruct(e, crate::word_as(this))
    );
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_12a0, scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0044_9d10, scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
        entry!(0x0044_9e70, scalar_deleting_destructor_6(Ptr, u32) -> Ptr),
        entry!(0x0044_9f20, scalar_deleting_destructor_7(Ptr, u32) -> Ptr),
        entry!(0x0045_df10, tes_object_list_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0045_df40, tes_idle_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0045_df70, bgs_camera_path_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0046_01a0, tesdatahandler_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_4820, run_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0047_4850, run_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0047_52e0, run_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0047_53a0, bgsdestructibleobjectform_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_9160, bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_91c0, ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_92f0, ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_a440, tes_model_texture_swap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_b3b0, bs_map_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_b530, bs_map_base_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_4ba0, scalar_deleting_destructor_10(Ptr, u32) -> Ptr),
        entry!(0x004a_a650, scalar_deleting_destructor_11(Ptr, u32) -> Ptr),
        entry!(0x004b_0160, scalar_deleting_destructor_12(Ptr, u32) -> Ptr),
        entry!(0x004b_0190, scalar_deleting_destructor_13(Ptr, u32) -> Ptr),
        entry!(0x004b_0850, scalar_deleting_destructor_14(Ptr, u32) -> Ptr),
        entry!(0x004b_08e0, scalar_deleting_destructor_15(Ptr, u32) -> Ptr),
        entry!(0x004b_0f40, scalar_deleting_destructor_16(Ptr, u32) -> Ptr),
        entry!(0x004b_5160, bhk_serializable_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_5230, bhk_mouse_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_9900, globalfunc_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_9980, ni_t_map_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_9db0, ni_t_map_base_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_4e10, ni_tmap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_4f40, ni_tmap_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_5dd0, miscstats_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_8fd0, scalar_deleting_destructor_17(Ptr, u32) -> Ptr),
        entry!(0x004d_9130, scalar_deleting_destructor_18(Ptr, u32) -> Ptr),
        entry!(0x004d_9160, scalar_deleting_destructor_19(Ptr, u32) -> Ptr),
        entry!(0x004d_91e0, scalar_deleting_destructor_20(Ptr, u32) -> Ptr),
        entry!(0x004f_9240, bgs_addon_node_sound_handle_extra_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_9480, bgs_constructible_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_9d60, scalar_deleting_destructor_21(Ptr, u32) -> Ptr),
        entry!(0x004f_9ec0, scalar_deleting_destructor_22(Ptr, u32) -> Ptr),
        entry!(0x004f_c170, scalar_deleting_destructor_23(Ptr, u32) -> Ptr),
        entry!(0x004f_c240, bgsplaceablewater_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_cf50, bgsprojectile_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_e2e0, scalar_deleting_destructor_24(Ptr, u32) -> Ptr),
        entry!(0x004f_e6e0, scalar_deleting_destructor_25(Ptr, u32) -> Ptr),
        entry!(0x004f_fb70, scalar_deleting_destructor_26(Ptr, u32) -> Ptr),
        entry!(0x0050_10c0, bgsterminal_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0050_2850, tes_ammo_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0050_3d10, scalar_deleting_destructor_27(Ptr, u32) -> Ptr),
        entry!(0x0050_4540, tescasinochips_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0050_5080, scalar_deleting_destructor_28(Ptr, u32) -> Ptr),
        entry!(0x0050_8dc0, scalar_deleting_destructor_29(Ptr, u32) -> Ptr),
        entry!(0x0050_8eb0, scalar_deleting_destructor_30(Ptr, u32) -> Ptr),
        entry!(0x0050_9c90, scalar_deleting_destructor_31(Ptr, u32) -> Ptr),
        entry!(0x0050_a670, scalar_deleting_destructor_32(Ptr, u32) -> Ptr),
        entry!(0x0050_a820, scalar_deleting_destructor_33(Ptr, u32) -> Ptr),
        entry!(0x0050_aea0, scalar_deleting_destructor_34(Ptr, u32) -> Ptr),
        entry!(0x0050_b490, scalar_deleting_destructor_35(Ptr, u32) -> Ptr),
        entry!(0x0050_b980, scalar_deleting_destructor_36(Ptr, u32) -> Ptr),
        entry!(0x0050_c840, scalar_deleting_destructor_37(Ptr, u32) -> Ptr),
        entry!(0x0051_05f0, scalar_deleting_destructor_38(Ptr, u32) -> Ptr),
        entry!(0x0051_19e0, scalar_deleting_destructor_39(Ptr, u32) -> Ptr),
        entry!(0x0051_1f30, scalar_deleting_destructor_40(Ptr, u32) -> Ptr),
        entry!(0x0051_2ba0, scalar_deleting_destructor_41(Ptr, u32) -> Ptr),
        entry!(0x0051_46a0, scalar_deleting_destructor_42(Ptr, u32) -> Ptr),
        entry!(0x0051_5580, run_scalar_deleting_destructor_4(Ptr, u32) -> Ptr),
        entry!(0x0051_6210, tesobjectcont_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_74d0, scalar_deleting_destructor_43(Ptr, u32) -> Ptr),
        entry!(0x0051_9b50, ni_t_pointer_map_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_9c80, ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_9e40, scalar_deleting_destructor_44(Ptr, u32) -> Ptr),
        entry!(0x0051_a810, scalar_deleting_destructor_45(Ptr, u32) -> Ptr),
        entry!(0x0051_b1d0, scalar_deleting_destructor_46(Ptr, u32) -> Ptr),
        entry!(0x0051_cfa0, ni_billboard_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_d160, bs_shader_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_d220, bs_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_b380, tesimagespace_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_baa0, tesimagespacemodifier_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0054_0ce0, teslandtexture_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0057_ede0, teswaterform_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_08b0, scalar_deleting_destructor_47(Ptr, u32) -> Ptr),
        entry!(0x0058_2e00, scalar_deleting_destructor_48(Ptr, u32) -> Ptr),
        entry!(0x0058_9930, scalar_deleting_destructor_49(Ptr, u32) -> Ptr),
        entry!(0x0058_b420, scalar_deleting_destructor_50(Ptr, u32) -> Ptr),
        entry!(0x0058_bc60, scalar_deleting_destructor_51(Ptr, u32) -> Ptr),
        entry!(0x0058_bc90, scalar_deleting_destructor_52(Ptr, u32) -> Ptr),
        entry!(0x0058_dbe0, scalar_deleting_destructor_53(Ptr, u32) -> Ptr),
        entry!(0x0058_f850, bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_f9a0, bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_fa60, bgslistform_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_02a0, bgsmenuicon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_05e0, scalar_deleting_destructor_54(Ptr, u32) -> Ptr),
        entry!(0x0059_2380, bgstextureset_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_af90, tescaravan_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0059_b910, scalar_deleting_destructor_55(Ptr, u32) -> Ptr),
        entry!(0x005a_67b0, tesloadscreen_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_2c70, tessound_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_64e0, bgsentrypointfunction_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_65d0, bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_9fd0, bgs_entry_point_perk_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_ab80, bgsperk_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_c110, bgs_quest_objective_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_dac0, scalar_deleting_destructor_56(Ptr, u32) -> Ptr),
        entry!(0x005e_f560, bs_simple_array_char_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f590, bs_simple_array_short_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f5c0, bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f5f0, bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f620, bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_66e0, scalar_deleting_destructor_57(Ptr, u32) -> Ptr),
        entry!(0x005f_78b0, tescreature_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_c0f0, teseyes_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_c730, scalar_deleting_destructor_58(Ptr, u32) -> Ptr),
        entry!(0x005f_c8d0, scalar_deleting_destructor_59(Ptr, u32) -> Ptr),
        entry!(0x005f_db60, scalar_deleting_destructor_60(Ptr, u32) -> Ptr),
        entry!(0x005f_e130, scalar_deleting_destructor_61(Ptr, u32) -> Ptr),
        entry!(0x005f_ff90, idle_anim_root_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_bc60, tesnpc_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0060_bc90, tesnpc_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0060_bcc0, bs_simple_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_bcf0, bs_scrap_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0061_5480, tes_reputation_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0061_7e50, scalar_deleting_destructor_62(Ptr, u32) -> Ptr),
        entry!(0x0061_86a0, run_scalar_deleting_destructor_5(Ptr, u32) -> Ptr),
        entry!(0x0061_8890, run_scalar_deleting_destructor_6(Ptr, u32) -> Ptr),
        entry!(0x0061_97f0, testopic_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0061_c0f0, testopic_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0061_cb30, testopicinfo_scalar_deleting_destructor_1(Ptr, u32) -> Ptr),
        entry!(0x0061_ce10, testopicinfo_scalar_deleting_destructor_2(Ptr, u32) -> Ptr),
        entry!(0x0061_d110, testopicinfo_scalar_deleting_destructor_3(Ptr, u32) -> Ptr),
        entry!(0x0067_0880, run_scalar_deleting_destructor_7(Ptr, u32) -> Ptr),
        entry!(0x0067_0b30, package_location_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_0b60, scalar_deleting_destructor_63(Ptr, u32) -> Ptr),
        entry!(0x0067_ad90, tes_ambush_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_b1e0, tes_dialogue_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_b980, tes_eat_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_bc30, tes_escort_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_c010, tes_follow_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_c7a0, tes_use_item_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_cb40, tes_use_weapon_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_d990, packagedatauseweapon_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
