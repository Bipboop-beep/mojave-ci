//! Scalar deleting destructors.
use crate::draw_f::memory::{release_after_destruction, Storage};
use engine_core::{args, entry, AbiFn, Engine, Ptr};

// Typed from 004012a0
pub fn destroy_004012a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0040_12d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449d10
pub fn destroy_00449d10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9c50;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449e70
pub fn destroy_00449e70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9d60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00449f20
pub fn destroy_00449f20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0044_9ec0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df10
pub fn destroy_0045df10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_0110;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df40
pub fn destroy_0045df40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_fb60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0045df70
pub fn destroy_0045df70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b7d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004601a0
pub fn destroy_004601a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_09f0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00474820
pub fn destroy_00474820(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_4760;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00474850
pub fn destroy_00474850(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_3f00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004752e0
pub fn destroy_004752e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_5310;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004753a0
pub fn destroy_004753a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_5220;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00479160
pub fn bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_9140;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004791c0
pub fn ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_9260;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004792f0
pub fn ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_92c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048a440
pub fn tes_model_texture_swap_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_a490;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048b3b0
pub fn bs_map_int_tex_swap_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_b460;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0048b530
pub fn bs_map_base_int_tex_swap_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0048_b4c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004a4ba0
pub fn destroy_004a4ba0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_4bd0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004aa650
pub fn destroy_004aa650(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_a680;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0160
pub fn destroy_004b0160(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_fc20;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0190
pub fn destroy_004b0190(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004a_de20;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0850
pub fn destroy_004b0850(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_07b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b08e0
pub fn destroy_004b08e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0cf0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b0f40
pub fn destroy_004b0f40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_0de0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b5160
pub fn bhk_serializable_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0x10;
    const DESTRUCTOR: u32 = 0x00c8_77b0;
    e.call(DESTRUCTOR, &args![this]);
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
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004b9900
pub fn destroy_004b9900(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0043_81b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b9980
pub fn ni_t_map_vertex_dist_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_9cd0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004b9db0
pub fn ni_t_map_base_vertex_dist_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004b_9d30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d4e10
pub fn ni_tmap_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_4eb0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d4f40
pub fn ni_tmap_base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_4f10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d5dd0
pub fn destroy_004d5dd0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_5c20;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d8fd0
pub fn destroy_004d8fd0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_9070;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d9130
pub fn destroy_004d9130(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_90d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d9160
pub fn destroy_004d9160(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_9190;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004d91e0
pub fn destroy_004d91e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004d_91b0;
    e.call(DESTRUCTOR, &args![this]);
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
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 004f9480
pub fn bgs_constructible_object_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_94b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004f9d60
pub fn destroy_004f9d60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_9db0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004f9ec0
pub fn destroy_004f9ec0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_9ef0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fc170
pub fn destroy_004fc170(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_bac0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fc240
pub fn destroy_004fc240(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_c270;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fcf50
pub fn destroy_004fcf50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_cf80;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fe2e0
pub fn destroy_004fe2e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_e310;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004fe6e0
pub fn destroy_004fe6e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_e710;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 004ffb70
pub fn destroy_004ffb70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x004f_fba0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005010c0
pub fn destroy_005010c0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_10f0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00502850
pub fn destroy_00502850(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_2880;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00503d10
pub fn destroy_00503d10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_3d40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00504540
pub fn destroy_00504540(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_4570;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00505080
pub fn destroy_00505080(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_50b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00508dc0
pub fn destroy_00508dc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_8510;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00508eb0
pub fn destroy_00508eb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_8ee0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00509c90
pub fn destroy_00509c90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_9cc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050a670
pub fn destroy_0050a670(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_a6a0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050a820
pub fn destroy_0050a820(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_a850;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050aea0
pub fn destroy_0050aea0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_aed0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050b490
pub fn destroy_0050b490(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_b4c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050b980
pub fn destroy_0050b980(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_b9b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0050c840
pub fn destroy_0050c840(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0050_c870;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005105f0
pub fn destroy_005105f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_0640;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005119e0
pub fn destroy_005119e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_1a10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00511f30
pub fn destroy_00511f30(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_1f60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00512ba0
pub fn destroy_00512ba0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_2bd0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005146a0
pub fn destroy_005146a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_46d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00515580
pub fn destroy_00515580(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_55b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00516210
pub fn destroy_00516210(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_6240;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005174d0
pub fn destroy_005174d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_7500;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519b50
pub fn ni_t_pointer_map_int_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9bf0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519c80
pub fn ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9c50;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00519e40
pub fn destroy_00519e40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_9e70;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051a810
pub fn destroy_0051a810(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_a840;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051b1d0
pub fn destroy_0051b1d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0051_b200;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0051cfa0
pub fn ni_billboard_node_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xb4;
    const DESTRUCTOR: u32 = 0x0051_cfe0;
    e.call(DESTRUCTOR, &args![this]);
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
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0051d220
pub fn bs_texture_set_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 8;
    const DESTRUCTOR: u32 = 0x004a_7090;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0052b380
pub fn destroy_0052b380(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_b3b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0052baa0
pub fn destroy_0052baa0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0052_bbd0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00540ce0
pub fn destroy_00540ce0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0054_0d10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0057ede0
pub fn destroy_0057ede0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0057_ee10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005808b0
pub fn destroy_005808b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_08e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00582e00
pub fn destroy_00582e00(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_2e30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00589930
pub fn destroy_00589930(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_9960;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058b420
pub fn destroy_0058b420(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b450;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058bc60
pub fn destroy_0058bc60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_bc00;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058bc90
pub fn destroy_0058bc90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_b830;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058dbe0
pub fn destroy_0058dbe0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_dc10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058f850
pub fn bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_f900;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058f9a0
pub fn bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_f960;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0058fa60
pub fn destroy_0058fa60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0058_fa90;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005902a0
pub fn destroy_005902a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_02d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005905e0
pub fn destroy_005905e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_0610;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00592380
pub fn destroy_00592380(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OBJECT_BYTES: u32 = 0xa0;
    const DESTRUCTOR: u32 = 0x0059_23c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Sized(OBJECT_BYTES))
}

// Typed from 0059af90
pub fn destroy_0059af90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_afc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0059b910
pub fn destroy_0059b910(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0059_b940;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005a67b0
pub fn destroy_005a67b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005a_67e0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e2c70
pub fn destroy_005e2c70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_2ca0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e64e0
pub fn destroy_005e64e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_6490;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e65d0
pub fn bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_6600;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005e9fd0
pub fn bgs_entry_point_perk_entry_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_a000;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005eab80
pub fn destroy_005eab80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_abb0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ec110
pub fn bgs_quest_objective_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_c140;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005edac0
pub fn destroy_005edac0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_dc30;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef560
pub fn bs_simple_array_char_const_p_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_ee10;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef590
pub fn bs_simple_array_short_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_ee60;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef5c0
pub fn bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_eff0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef5f0
pub fn bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_f1d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005ef620
pub fn bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x005e_f3b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005f66e0
pub fn destroy_005f66e0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_6710;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005f78b0
pub fn destroy_005f78b0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_77b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc0f0
pub fn destroy_005fc0f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c120;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc730
pub fn destroy_005fc730(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c760;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fc8d0
pub fn destroy_005fc8d0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_c900;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fdb60
pub fn destroy_005fdb60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_db90;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fe130
pub fn destroy_005fe130(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_e180;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 005fff90
pub fn destroy_005fff90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x005f_ffc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bc60
pub fn destroy_0060bc60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_b9b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bc90
pub fn destroy_0060bc90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_13a0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bcc0
pub fn bs_simple_array_bgs_head_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_bac0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0060bcf0
pub fn bs_scrap_array_bgs_head_part_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0060_bae0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00615480
pub fn destroy_00615480(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_54b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00617e50
pub fn destroy_00617e50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_7f40;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006186a0
pub fn destroy_006186a0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_86d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00618890
pub fn destroy_00618890(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_88c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 006197f0
pub fn destroy_006197f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_8920;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061c0f0
pub fn destroy_0061c0f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_bf50;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061cb30
pub fn destroy_0061cb30(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_6dc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061ce10
pub fn destroy_0061ce10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_ceb0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0061d110
pub fn destroy_0061d110(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0061_c190;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670880
pub fn destroy_00670880(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_08b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670b30
pub fn package_location_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_f110;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 00670b60
pub fn destroy_00670b60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0047_97c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067ad90
pub fn tes_ambush_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_adc0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067b1e0
pub fn tes_dialogue_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_b280;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067b980
pub fn tes_eat_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_b9b0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067bc30
pub fn tes_escort_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_bca0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067c010
pub fn tes_follow_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_c080;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067c7a0
pub fn tes_use_item_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_c7d0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067cb40
pub fn tes_use_weapon_package_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_ccd0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

// Typed from 0067d990
pub fn destroy_0067d990(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const DESTRUCTOR: u32 = 0x0067_d9c0;
    e.call(DESTRUCTOR, &args![this]);
    release_after_destruction(e, this, flags, Storage::Operator)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_12a0, destroy_004012a0(Ptr, u32) -> Ptr),
        entry!(0x0044_9d10, destroy_00449d10(Ptr, u32) -> Ptr),
        entry!(0x0044_9e70, destroy_00449e70(Ptr, u32) -> Ptr),
        entry!(0x0044_9f20, destroy_00449f20(Ptr, u32) -> Ptr),
        entry!(0x0045_df10, destroy_0045df10(Ptr, u32) -> Ptr),
        entry!(0x0045_df40, destroy_0045df40(Ptr, u32) -> Ptr),
        entry!(0x0045_df70, destroy_0045df70(Ptr, u32) -> Ptr),
        entry!(0x0046_01a0, destroy_004601a0(Ptr, u32) -> Ptr),
        entry!(0x0047_4820, destroy_00474820(Ptr, u32) -> Ptr),
        entry!(0x0047_4850, destroy_00474850(Ptr, u32) -> Ptr),
        entry!(0x0047_52e0, destroy_004752e0(Ptr, u32) -> Ptr),
        entry!(0x0047_53a0, destroy_004753a0(Ptr, u32) -> Ptr),
        entry!(0x0047_9160, bs_simple_array_ni_node_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_91c0, ni_t_map_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0047_92f0, ni_t_map_base_tes_object_refr_p_unsigned_int_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_a440, tes_model_texture_swap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_b3b0, bs_map_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0048_b530, bs_map_base_int_tex_swap_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004a_4ba0, destroy_004a4ba0(Ptr, u32) -> Ptr),
        entry!(0x004a_a650, destroy_004aa650(Ptr, u32) -> Ptr),
        entry!(0x004b_0160, destroy_004b0160(Ptr, u32) -> Ptr),
        entry!(0x004b_0190, destroy_004b0190(Ptr, u32) -> Ptr),
        entry!(0x004b_0850, destroy_004b0850(Ptr, u32) -> Ptr),
        entry!(0x004b_08e0, destroy_004b08e0(Ptr, u32) -> Ptr),
        entry!(0x004b_0f40, destroy_004b0f40(Ptr, u32) -> Ptr),
        entry!(0x004b_5160, bhk_serializable_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_5230, bhk_mouse_spring_action_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_9900, destroy_004b9900(Ptr, u32) -> Ptr),
        entry!(0x004b_9980, ni_t_map_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004b_9db0, ni_t_map_base_vertex_dist_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_4e10, ni_tmap_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_4f40, ni_tmap_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004d_5dd0, destroy_004d5dd0(Ptr, u32) -> Ptr),
        entry!(0x004d_8fd0, destroy_004d8fd0(Ptr, u32) -> Ptr),
        entry!(0x004d_9130, destroy_004d9130(Ptr, u32) -> Ptr),
        entry!(0x004d_9160, destroy_004d9160(Ptr, u32) -> Ptr),
        entry!(0x004d_91e0, destroy_004d91e0(Ptr, u32) -> Ptr),
        entry!(0x004f_9240, bgs_addon_node_sound_handle_extra_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_9480, bgs_constructible_object_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x004f_9d60, destroy_004f9d60(Ptr, u32) -> Ptr),
        entry!(0x004f_9ec0, destroy_004f9ec0(Ptr, u32) -> Ptr),
        entry!(0x004f_c170, destroy_004fc170(Ptr, u32) -> Ptr),
        entry!(0x004f_c240, destroy_004fc240(Ptr, u32) -> Ptr),
        entry!(0x004f_cf50, destroy_004fcf50(Ptr, u32) -> Ptr),
        entry!(0x004f_e2e0, destroy_004fe2e0(Ptr, u32) -> Ptr),
        entry!(0x004f_e6e0, destroy_004fe6e0(Ptr, u32) -> Ptr),
        entry!(0x004f_fb70, destroy_004ffb70(Ptr, u32) -> Ptr),
        entry!(0x0050_10c0, destroy_005010c0(Ptr, u32) -> Ptr),
        entry!(0x0050_2850, destroy_00502850(Ptr, u32) -> Ptr),
        entry!(0x0050_3d10, destroy_00503d10(Ptr, u32) -> Ptr),
        entry!(0x0050_4540, destroy_00504540(Ptr, u32) -> Ptr),
        entry!(0x0050_5080, destroy_00505080(Ptr, u32) -> Ptr),
        entry!(0x0050_8dc0, destroy_00508dc0(Ptr, u32) -> Ptr),
        entry!(0x0050_8eb0, destroy_00508eb0(Ptr, u32) -> Ptr),
        entry!(0x0050_9c90, destroy_00509c90(Ptr, u32) -> Ptr),
        entry!(0x0050_a670, destroy_0050a670(Ptr, u32) -> Ptr),
        entry!(0x0050_a820, destroy_0050a820(Ptr, u32) -> Ptr),
        entry!(0x0050_aea0, destroy_0050aea0(Ptr, u32) -> Ptr),
        entry!(0x0050_b490, destroy_0050b490(Ptr, u32) -> Ptr),
        entry!(0x0050_b980, destroy_0050b980(Ptr, u32) -> Ptr),
        entry!(0x0050_c840, destroy_0050c840(Ptr, u32) -> Ptr),
        entry!(0x0051_05f0, destroy_005105f0(Ptr, u32) -> Ptr),
        entry!(0x0051_19e0, destroy_005119e0(Ptr, u32) -> Ptr),
        entry!(0x0051_1f30, destroy_00511f30(Ptr, u32) -> Ptr),
        entry!(0x0051_2ba0, destroy_00512ba0(Ptr, u32) -> Ptr),
        entry!(0x0051_46a0, destroy_005146a0(Ptr, u32) -> Ptr),
        entry!(0x0051_5580, destroy_00515580(Ptr, u32) -> Ptr),
        entry!(0x0051_6210, destroy_00516210(Ptr, u32) -> Ptr),
        entry!(0x0051_74d0, destroy_005174d0(Ptr, u32) -> Ptr),
        entry!(0x0051_9b50, ni_t_pointer_map_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_9c80, ni_t_map_base_ni_t_pointer_allocator_unsigned_int_int_bool_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_9e40, destroy_00519e40(Ptr, u32) -> Ptr),
        entry!(0x0051_a810, destroy_0051a810(Ptr, u32) -> Ptr),
        entry!(0x0051_b1d0, destroy_0051b1d0(Ptr, u32) -> Ptr),
        entry!(0x0051_cfa0, ni_billboard_node_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_d160, bs_shader_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0051_d220, bs_texture_set_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0052_b380, destroy_0052b380(Ptr, u32) -> Ptr),
        entry!(0x0052_baa0, destroy_0052baa0(Ptr, u32) -> Ptr),
        entry!(0x0054_0ce0, destroy_00540ce0(Ptr, u32) -> Ptr),
        entry!(0x0057_ede0, destroy_0057ede0(Ptr, u32) -> Ptr),
        entry!(0x0058_08b0, destroy_005808b0(Ptr, u32) -> Ptr),
        entry!(0x0058_2e00, destroy_00582e00(Ptr, u32) -> Ptr),
        entry!(0x0058_9930, destroy_00589930(Ptr, u32) -> Ptr),
        entry!(0x0058_b420, destroy_0058b420(Ptr, u32) -> Ptr),
        entry!(0x0058_bc60, destroy_0058bc60(Ptr, u32) -> Ptr),
        entry!(0x0058_bc90, destroy_0058bc90(Ptr, u32) -> Ptr),
        entry!(0x0058_dbe0, destroy_0058dbe0(Ptr, u32) -> Ptr),
        entry!(0x0058_f850, bs_map_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_f9a0, bs_map_base_bgs_impact_data_p_bgs_impact_data_p_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0058_fa60, destroy_0058fa60(Ptr, u32) -> Ptr),
        entry!(0x0059_02a0, destroy_005902a0(Ptr, u32) -> Ptr),
        entry!(0x0059_05e0, destroy_005905e0(Ptr, u32) -> Ptr),
        entry!(0x0059_2380, destroy_00592380(Ptr, u32) -> Ptr),
        entry!(0x0059_af90, destroy_0059af90(Ptr, u32) -> Ptr),
        entry!(0x0059_b910, destroy_0059b910(Ptr, u32) -> Ptr),
        entry!(0x005a_67b0, destroy_005a67b0(Ptr, u32) -> Ptr),
        entry!(0x005e_2c70, destroy_005e2c70(Ptr, u32) -> Ptr),
        entry!(0x005e_64e0, destroy_005e64e0(Ptr, u32) -> Ptr),
        entry!(0x005e_65d0, bgs_entry_point_function_data_activate_choice_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_9fd0, bgs_entry_point_perk_entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_ab80, destroy_005eab80(Ptr, u32) -> Ptr),
        entry!(0x005e_c110, bgs_quest_objective_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_dac0, destroy_005edac0(Ptr, u32) -> Ptr),
        entry!(0x005e_f560, bs_simple_array_char_const_p_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f590, bs_simple_array_short_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f5c0, bs_simple_array_foot_ik_leg_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f5f0, bs_simple_array_look_ik_head_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005e_f620, bs_simple_array_grab_ik_arm_data_1024_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x005f_66e0, destroy_005f66e0(Ptr, u32) -> Ptr),
        entry!(0x005f_78b0, destroy_005f78b0(Ptr, u32) -> Ptr),
        entry!(0x005f_c0f0, destroy_005fc0f0(Ptr, u32) -> Ptr),
        entry!(0x005f_c730, destroy_005fc730(Ptr, u32) -> Ptr),
        entry!(0x005f_c8d0, destroy_005fc8d0(Ptr, u32) -> Ptr),
        entry!(0x005f_db60, destroy_005fdb60(Ptr, u32) -> Ptr),
        entry!(0x005f_e130, destroy_005fe130(Ptr, u32) -> Ptr),
        entry!(0x005f_ff90, destroy_005fff90(Ptr, u32) -> Ptr),
        entry!(0x0060_bc60, destroy_0060bc60(Ptr, u32) -> Ptr),
        entry!(0x0060_bc90, destroy_0060bc90(Ptr, u32) -> Ptr),
        entry!(0x0060_bcc0, bs_simple_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0060_bcf0, bs_scrap_array_bgs_head_part_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0061_5480, destroy_00615480(Ptr, u32) -> Ptr),
        entry!(0x0061_7e50, destroy_00617e50(Ptr, u32) -> Ptr),
        entry!(0x0061_86a0, destroy_006186a0(Ptr, u32) -> Ptr),
        entry!(0x0061_8890, destroy_00618890(Ptr, u32) -> Ptr),
        entry!(0x0061_97f0, destroy_006197f0(Ptr, u32) -> Ptr),
        entry!(0x0061_c0f0, destroy_0061c0f0(Ptr, u32) -> Ptr),
        entry!(0x0061_cb30, destroy_0061cb30(Ptr, u32) -> Ptr),
        entry!(0x0061_ce10, destroy_0061ce10(Ptr, u32) -> Ptr),
        entry!(0x0061_d110, destroy_0061d110(Ptr, u32) -> Ptr),
        entry!(0x0067_0880, destroy_00670880(Ptr, u32) -> Ptr),
        entry!(0x0067_0b30, package_location_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_0b60, destroy_00670b60(Ptr, u32) -> Ptr),
        entry!(0x0067_ad90, tes_ambush_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_b1e0, tes_dialogue_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_b980, tes_eat_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_bc30, tes_escort_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_c010, tes_follow_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_c7a0, tes_use_item_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_cb40, tes_use_weapon_package_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0067_d990, destroy_0067d990(Ptr, u32) -> Ptr),
    ]
}
