//! `NiMainSDM`: module start-up initializer and constructor (`00a89cc0`, `00a8a5f0`).

use super::{
    alpha_property, culling_property, fog_property, image_converter, material_property,
    old_screen_space, shader_constant_map, stencil_property, texture_effect, texturing_property,
};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Global start-up flags, point copy slots and hook pointers.
const INITIALIZED: u32 = 0x011f_5b80;
const CONSTRUCTED_COUNT: u32 = 0x011f_5b84;
const INITIALIZER_ADDRESS: u32 = 0x00a8_9cc0;
const HOOK_SHUTDOWN_ADDRESS: u32 = 0x00a8_a280;
const SHARED_POINT: u32 = 0x011f_426c;
const COPIED_POINT: u32 = 0x011f_4288;

/// Unconverted start-up step callees and `NiStream::RegisterLoader`.
const REGISTER_LOADER: u32 = 0x00a6_4900;
const EARLY_STEPS: [u32; 2] = [0x00a5_b630, 0x00a8_13c0];
const STEP_BEFORE_STENCIL: u32 = 0x00a9_ba80;
const STEP_IMAGE_AFTER_CONVERTER: u32 = 0x00a6_60a0;

/// The 76 `NiStream::RegisterLoader` `(class_name, creator)` pairs in exact registration order.
const LOADERS: [(u32, u32); 76] = [
    (0x0109_df08, 0x00a7_f740),
    (0x0109_d378, 0x00a7_3e20),
    (0x0109_f220, 0x00a9_b4b0),
    (0x0109_b4e0, 0x00a5_ceb0),
    (0x0109_f210, 0x00a9_b330),
    (0x0109_f1fc, 0x00a8_f580),
    (0x0109_f1e4, 0x00a9_b150),
    (0x0109_f1c8, 0x00a9_6600),
    (0x0109_dec4, 0x00a7_e770),
    (0x0109_df58, 0x00a7_f8e0),
    (0x0109_f1b4, 0x00a9_af90),
    (0x0109_f1a8, 0x00a9_aea0),
    (0x0109_cd04, 0x00a7_1430),
    (0x0109_f190, 0x00a9_b4b0),
    (0x0109_b0f8, 0x00a5_f030),
    (0x0109_ed6c, 0x00a8_9490),
    (0x0109_ca34, 0x00a6_f000),
    (0x0109_d890, 0x00a7_5d50),
    (0x0109_f17c, 0x00a9_a640),
    (0x0109_dab0, 0x00a7_b380),
    (0x0109_f168, 0x00a9_a480),
    (0x0109_ecb0, 0x00a8_9190),
    (0x0109_f158, 0x00a9_9fd0),
    (0x0109_f144, 0x00a9_9cd0),
    (0x0109_f130, 0x00a9_9a10),
    (0x0109_f124, 0x00a9_9710),
    (0x0109_d64c, 0x00a7_4750),
    (0x0109_f118, 0x00a8_a700),
    (0x0109_d79c, 0x00a7_56d0),
    (0x0109_b6b8, 0x00a5_f030),
    (0x0109_f10c, 0x00a8_b220),
    (0x0109_f0f8, 0x00a9_8e70),
    (0x0109_f0e0, 0x00a9_8d30),
    (0x0109_f0d4, 0x00a9_b150),
    (0x0109_f0c4, 0x00a9_6600),
    (0x0109_f0a0, 0x00a9_82d0),
    (0x0109_dc94, 0x00a7_c3f0),
    (0x0109_de0c, 0x00a7_d6e0),
    (0x0109_f090, 0x00a9_7c00),
    (0x0109_f07c, 0x00a9_b150),
    (0x0109_f064, 0x00a9_6660),
    (0x0109_f054, 0x00a9_5f20),
    (0x0109_ea78, 0x00a8_77a0),
    (0x0109_ebd4, 0x00a8_7920),
    (0x0109_f044, 0x00a9_58b0),
    (0x0109_e314, 0x00a8_14e0),
    (0x0109_e6a0, 0x00a8_4d30),
    (0x0109_e6ec, 0x00a8_66f0),
    (0x0109_c808, 0x00a6_c8a0),
    (0x0109_e560, 0x00a8_1fb0),
    (0x0109_f030, 0x00a9_52a0),
    (0x0109_baa4, 0x00a6_0070),
    (0x0109_bb6c, 0x00a6_0f30),
    (0x0109_f01c, 0x00a9_5160),
    (0x0109_f010, 0x00a9_4e20),
    (0x0109_cb84, 0x00a6_f410),
    (0x0109_d43c, 0x00a7_4230),
    (0x0109_effc, 0x00a9_4930),
    (0x0109_efec, 0x00a9_4550),
    (0x0109_efd4, 0x00a9_3870),
    (0x0109_efc4, 0x00a9_29b0),
    (0x0109_c7a0, 0x00a6_ad40),
    (0x0109_d548, 0x00a7_44d0),
    (0x0109_e96c, 0x00a8_7140),
    (0x0109_db9c, 0x00a7_b790),
    (0x0109_e408, 0x00a8_1760),
    (0x0109_ce38, 0x00a7_1ce0),
    (0x0109_d990, 0x00a7_5ec0),
    (0x0109_efac, 0x00a9_23f0),
    (0x0109_ef98, 0x00a9_1fe0),
    (0x0109_b7dc, 0x00a5_f280),
    (0x0109_ef30, 0x00a8_9b80),
    (0x0109_ef84, 0x00a9_1ee0),
    (0x0109_ef70, 0x00a8_ff80),
    (0x0109_ef58, 0x00a9_0b20),
    (0x0109_ef48, 0x00a8_ffc0),
];

// Typed from 00a89cc0
pub fn init(e: &mut Engine) {
    if e.mem.u8(INITIALIZED) != 0 {
        return;
    }
    e.mem.set_u8(INITIALIZED, 1);
    for address in EARLY_STEPS {
        e.call(address, &args![]);
    }
    typed_call!(super::FAMILY, 0x00a9_c2a0, shader_constant_map::sdm_init(e));
    typed_call!(super::FAMILY, 0x00a9_27e0, texture_effect::sdm_init(e));
    typed_call!(
        super::FAMILY,
        0x00a5_cef0,
        alpha_property::create_default(e)
    );
    typed_call!(super::FAMILY, 0x00a9_a090, fog_property::init_default(e));
    typed_call!(
        super::FAMILY,
        0x00a7_59e0,
        material_property::create_default(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e)
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_1520,
        crate::geometry::nimain_objects::shade_property_build(e)
    );
    e.call(STEP_BEFORE_STENCIL, &args![]);
    typed_call!(super::FAMILY, 0x00a6_f450, stencil_property::sdm_init(e));
    typed_call!(super::FAMILY, 0x00a6_b410, texturing_property::sdm_init(e));
    typed_call!(super::FAMILY, 0x00a8_f5b0, culling_property::sdm_init(e));
    let first = e.mem.u32(SHARED_POINT);
    let second = e.mem.u32(SHARED_POINT + 4);
    let third = e.mem.u32(SHARED_POINT + 8);
    e.mem.set_u32(COPIED_POINT + 0x0c, 0.0f32.to_bits());
    e.mem.set_u32(COPIED_POINT, first);
    e.mem.set_u32(COPIED_POINT + 4, second);
    e.mem.set_u32(COPIED_POINT + 8, third);
    typed_call!(super::FAMILY, 0x00a7_6ab0, image_converter::init_default(e));
    e.call(STEP_IMAGE_AFTER_CONVERTER, &args![]);
    for (name, creator) in LOADERS {
        e.call(REGISTER_LOADER, &args![name, creator]);
    }
    typed_call!(super::FAMILY, 0x00a9_1290, old_screen_space::sdm_init(e));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_2110,
        crate::dispatch::runtime_objects::initialize_globals_count(e)
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_e930,
        crate::geometry::nimain_lifecycle::build_object(e)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e)
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_fd80,
        crate::geometry::nimain_lifecycle::material_library_create(e)
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_fa50,
        crate::geometry::nimain_lifecycle::table_object_build(e)
    );
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_4da0,
        crate::geometry::nimain_transform::install_transform_callbacks(e)
    );
}

// Typed from 00a8a5f0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let count = e.mem.u32(CONSTRUCTED_COUNT);
    e.mem.set_u32(CONSTRUCTED_COUNT, count.wrapping_add(1));
    if count == 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_2060,
            crate::crt::ni_system::set_start_hook(e, INITIALIZER_ADDRESS, HOOK_SHUTDOWN_ADDRESS)
        );
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_9cc0, init()),
        entry!(0x00a8_a5f0, construct(Ptr) -> Ptr),
    ]
}
