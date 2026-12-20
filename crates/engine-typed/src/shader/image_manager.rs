//! BSShader: image manager.
use super::FAMILY;
use engine_core::prelude::*;

const TLS_CONTEXT: u32 = 0x2b4;

const CONTEXT_IMAGE_SPACE: u32 = 0x27;

const INITIALIZED: u32 = 0x1e4;

const CONSTANT_MAP_01202410: u32 = 0x0120_2410;

const VALUE_01017870: u32 = 0x0101_7870;

const OBJECT_011F91A8: u32 = 0x011f_91a8;

const OBJECT_011F4748: u32 = 0x011f_4748;

const HALF_01016248: u32 = 0x0101_6248;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MAKE_FIXED_STRING_00A5B690: u32 = 0x00a5_b690;

const GEOMETRY_NAME_010B04AC: u32 = 0x010b_04ac;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const RECTANGLE_X_01012054: u32 = 0x0101_2054;

const RECTANGLE_WIDTH_010162C0: u32 = 0x0101_62c0;

const RECTANGLE_HEIGHT_0104A494: u32 = 0x0104_a494;

type Constructor = fn(&mut Engine, u32) -> u32;
const SET_UP_MANAGED: [(u32, Constructor, u32); 20] = [
    (
        0x68,
        |e, object| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c0_5680,
                crate::dispatch::runtime_objects::effect_volumetric_fog_construct(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0xd,
    ),
    (
        0x68,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00bd_93d0,
                crate::shader::effects::refraction_new(e, Ptr::new(object))
            )
            .addr()
        },
        0x2,
    ),
    (
        0x7c,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00c0_3810,
                crate::shader::post_process::construct_pair(e, Ptr::new(object))
            )
            .addr()
        },
        0x8,
    ),
    (
        0x70,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00ba_d500,
                crate::shader::hdr::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x1,
    ),
    (
        0x7c,
        |e, object| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c0_5420,
                crate::dispatch::lifecycle::effect_refraction_construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x0,
    ),
    (
        0xc8,
        |e, object| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c0_4d20,
                crate::dispatch::lifecycle::effect_cinematic_construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x3,
    ),
    (
        0x58,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00bb_8900,
                crate::shader::fog_effect::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0xa,
    ),
    (
        0x58,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00bc_0600,
                crate::shader::bolt_effect::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0xb,
    ),
    (
        0xbc,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00bd_7120,
                crate::shader::bounded_effect::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x4,
    ),
    (
        0x78,
        |e, object| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c0_49c0,
                crate::dispatch::runtime_objects::effect_motion_blur_construct(e, Ptr::new(object))
            )
            .addr()
        },
        0xc,
    ),
    (
        0x88,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00ba_4880,
                crate::shader::effect_passes::construct_composite(e, Ptr::new(object))
            )
            .addr()
        },
        0x7,
    ),
    (
        0xd4,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b5_a590,
                crate::shader::projection::construct_pair(e, Ptr::new(object))
            )
            .addr()
        },
        0x5,
    ),
    (
        0x74,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b5_a410,
                crate::shader::projection::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x6,
    ),
    (
        0x58,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00ba_a160,
                crate::shader::effects::effect_new(e, Ptr::new(object))
            )
            .addr()
        },
        0xe,
    ),
    (
        0x64,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00c0_4600,
                crate::shader::screen_quad::construct_effect(e, Ptr::new(object))
            )
            .addr()
        },
        0xf,
    ),
    (
        0xbc,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00ba_15e0,
                super::water_fft::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x1f,
    ),
    (
        0x74,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00ba_02f0,
                super::displacement::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x20,
    ),
    (
        0x2bc,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_b830,
                crate::shader::noise_passes::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x21,
    ),
    (
        0x68,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00c0_33c0,
                crate::shader::post_process::construct(e, Ptr::new(object))
            )
            .addr()
        },
        0x9,
    ),
    (
        0x58,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00bb_9180,
                crate::shader::fog_effect::construct_overlay(e, Ptr::new(object))
            )
            .addr()
        },
        0x1e,
    ),
];

const SET_UP_NI: [(u32, Constructor, u32); 78] = [
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_efa0,
                crate::shader::variants::construct_copy(e, Ptr::new(object))
            )
            .addr()
        },
        0x22,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f010,
                crate::shader::variants::construct_copy_render_target1(e, Ptr::new(object))
            )
            .addr()
        },
        0x23,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f660,
                crate::shader::variants::construct_restore_edram(e, Ptr::new(object))
            )
            .addr()
        },
        0x24,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f520,
                crate::shader::variants::construct_null(e, Ptr::new(object))
            )
            .addr()
        },
        0x25,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_efa0,
                crate::shader::variants::construct_copy(e, Ptr::new(object))
            )
            .addr()
        },
        0x26,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f1b0,
                crate::shader::variants::construct_stencilcopy(e, Ptr::new(object))
            )
            .addr()
        },
        0x27,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f360,
                crate::shader::variants::construct_stencilcopy_notex_nodepth(e, Ptr::new(object))
            )
            .addr()
        },
        0x28,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2180,
                crate::shader::variants::construct_refraction(e, Ptr::new(object))
            )
            .addr()
        },
        0x29,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_d330,
                crate::shader::variants::construct_volumetric_fog(e, Ptr::new(object))
            )
            .addr()
        },
        0x2a,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_d850,
                crate::shader::variants::construct_blur(e, Ptr::new(object))
            )
            .addr()
        },
        0x2b,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_fea0,
                crate::shader::variants::construct_doublevis(e, Ptr::new(object))
            )
            .addr()
        },
        0x2c,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_d5b0,
                crate::shader::variants::construct_alphamult(e, Ptr::new(object))
            )
            .addr()
        },
        0x2d,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_d700,
                crate::shader::variants::construct_blend(e, Ptr::new(object))
            )
            .addr()
        },
        0x2e,
    ),
    (
        0xd4,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_22d0,
                crate::shader::variants::construct_mask(e, Ptr::new(object))
            )
            .addr()
        },
        0x2f,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_ee20,
                crate::shader::variants::construct_cinematic(e, Ptr::new(object))
            )
            .addr()
        },
        0x32,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f7e0,
                crate::shader::variants::construct_depth_of_field(e, Ptr::new(object))
            )
            .addr()
        },
        0x33,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_fd40,
                crate::shader::variants::construct_depth_of_field_mask(e, Ptr::new(object))
            )
            .addr()
        },
        0x34,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_17c0,
                crate::shader::variants::construct_map(e, Ptr::new(object))
            )
            .addr()
        },
        0x30,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1900,
                crate::shader::variants::construct_menubg(e, Ptr::new(object))
            )
            .addr()
        },
        0x31,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1b80,
                crate::shader::variants::construct_motion_blur(e, Ptr::new(object))
            )
            .addr()
        },
        0x35,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_f930,
                crate::shader::variants::construct_radial_blur(e, Ptr::new(object))
            )
            .addr()
        },
        0x36,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_fa80,
                crate::shader::variants::construct_radial_blur_med(e, Ptr::new(object))
            )
            .addr()
        },
        0x37,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_fbe0,
                crate::shader::variants::construct_radial_blur_high(e, Ptr::new(object))
            )
            .addr()
        },
        0x38,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_bea0,
                crate::shader::variants::construct_sunbeams(e, Ptr::new(object))
            )
            .addr()
        },
        0x39,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_fff0,
                crate::shader::variants::construct_hdr_blendinshader(e, Ptr::new(object))
            )
            .addr()
        },
        0x3a,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0190,
                crate::shader::variants::construct_hdr_blendinshader_cinematic(e, Ptr::new(object))
            )
            .addr()
        },
        0x3b,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0330,
                crate::shader::variants::construct_hdr_blendinshader_cinematic_alphamask(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x3c,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0520,
                crate::shader::variants::construct_hdr_blur(e, Ptr::new(object))
            )
            .addr()
        },
        0x3d,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_06b0,
                crate::shader::variants::construct_hdr_brightpassfilter(e, Ptr::new(object))
            )
            .addr()
        },
        0x3e,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0830,
                crate::shader::variants::construct_hdr_downsample16(e, Ptr::new(object))
            )
            .addr()
        },
        0x3f,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_09c0,
                crate::shader::variants::construct_hdr_downsample9(e, Ptr::new(object))
            )
            .addr()
        },
        0x40,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0b50,
                crate::shader::variants::construct_hdr_downsample4(e, Ptr::new(object))
            )
            .addr()
        },
        0x41,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1000,
                crate::shader::variants::construct_hdr_downsample4_lightadapt(e, Ptr::new(object))
            )
            .addr()
        },
        0x43,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_11a0,
                crate::shader::variants::construct_hdr_downsample4_lumclamp(e, Ptr::new(object))
            )
            .addr()
        },
        0x42,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1340,
                crate::shader::variants::construct_hdr_downsample16_lightadapt(e, Ptr::new(object))
            )
            .addr()
        },
        0x45,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_14e0,
                crate::shader::variants::construct_hdr_downsample16_lumclamp(e, Ptr::new(object))
            )
            .addr()
        },
        0x44,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0ce0,
                crate::shader::variants::construct_hdr_lightadapt(e, Ptr::new(object))
            )
            .addr()
        },
        0x46,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_0e70,
                crate::shader::variants::construct_hdr_lumclamp(e, Ptr::new(object))
            )
            .addr()
        },
        0x47,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1680,
                crate::shader::variants::construct_interface_scanlines_blend(e, Ptr::new(object))
            )
            .addr()
        },
        0x48,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_bce0,
                crate::shader::variants::construct_interface_vats_scanlines_blend(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x49,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2500,
                crate::shader::variants::construct_interface_vats_scan(e, Ptr::new(object))
            )
            .addr()
        },
        0x4b,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1a40,
                crate::shader::variants::construct_interface_menuunpack(e, Ptr::new(object))
            )
            .addr()
        },
        0x4c,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_d990,
                crate::shader::variants::construct_blur3(e, Ptr::new(object))
            )
            .addr()
        },
        0x4e,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_dae0,
                crate::shader::variants::construct_blur5(e, Ptr::new(object))
            )
            .addr()
        },
        0x4f,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_dc30,
                crate::shader::variants::construct_blur7(e, Ptr::new(object))
            )
            .addr()
        },
        0x50,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_dd80,
                crate::shader::variants::construct_blur9(e, Ptr::new(object))
            )
            .addr()
        },
        0x51,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_ded0,
                crate::shader::variants::construct_blur11(e, Ptr::new(object))
            )
            .addr()
        },
        0x52,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e020,
                crate::shader::variants::construct_blur13(e, Ptr::new(object))
            )
            .addr()
        },
        0x53,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e170,
                crate::shader::variants::construct_blur15(e, Ptr::new(object))
            )
            .addr()
        },
        0x54,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e2c0,
                crate::shader::variants::construct_brightpass_blur3(e, Ptr::new(object))
            )
            .addr()
        },
        0x55,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e460,
                crate::shader::variants::construct_brightpass_blur5(e, Ptr::new(object))
            )
            .addr()
        },
        0x56,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e600,
                crate::shader::variants::construct_brightpass_blur7(e, Ptr::new(object))
            )
            .addr()
        },
        0x57,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e7a0,
                crate::shader::variants::construct_brightpass_blur9(e, Ptr::new(object))
            )
            .addr()
        },
        0x58,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_e940,
                crate::shader::variants::construct_brightpass_blur11(e, Ptr::new(object))
            )
            .addr()
        },
        0x59,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_eae0,
                crate::shader::variants::construct_brightpass_blur13(e, Ptr::new(object))
            )
            .addr()
        },
        0x5a,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_ec80,
                crate::shader::variants::construct_brightpass_blur15(e, Ptr::new(object))
            )
            .addr()
        },
        0x5b,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_32d0,
                crate::shader::variants::construct_water_fft_water_spectrum(e, Ptr::new(object))
            )
            .addr()
        },
        0x5d,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3600,
                crate::shader::variants::construct_water_fft_horizontal_butterfly(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x5e,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3950,
                crate::shader::variants::construct_water_fft_vertical_butterfly(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x5f,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3aa0,
                crate::shader::variants::construct_water_fft_horizontal_scramble(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x60,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3bf0,
                crate::shader::variants::construct_water_fft_vertical_scramble(e, Ptr::new(object))
            )
            .addr()
        },
        0x61,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3d40,
                crate::shader::variants::construct_water_fft_normals(e, Ptr::new(object))
            )
            .addr()
        },
        0x62,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3e90,
                crate::shader::variants::construct_water_fft_filter(e, Ptr::new(object))
            )
            .addr()
        },
        0x63,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3fe0,
                crate::shader::variants::construct_water_fft_display_normals(e, Ptr::new(object))
            )
            .addr()
        },
        0x64,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_4130,
                crate::shader::variants::construct_water_fft_display_highw(e, Ptr::new(object))
            )
            .addr()
        },
        0x65,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_4280,
                crate::shader::variants::construct_water_fft_display_amplitude(e, Ptr::new(object))
            )
            .addr()
        },
        0x66,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_32d0,
                crate::shader::variants::construct_water_fft_water_spectrum(e, Ptr::new(object))
            )
            .addr()
        },
        0x67,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_43d0,
                crate::shader::variants::construct_water_fft_display_water_height(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x68,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2690,
                crate::shader::variants::construct_water_displacement_clear_simulation(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x69,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_27e0,
                crate::shader::variants::construct_water_displacement_tex_offset(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6a,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2930,
                crate::shader::variants::construct_water_displacement_wading_ripple(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6b,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2a80,
                crate::shader::variants::construct_water_displacement_rain_ripple(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6c,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2bd0,
                crate::shader::variants::construct_water_displacement_wading_heightmap(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6d,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2d90,
                crate::shader::variants::construct_water_displacement_rain_heightmap(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6e,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_2ee0,
                crate::shader::variants::construct_water_displacement_blend_heightmaps(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x6f,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3030,
                crate::shader::variants::construct_water_displacement_smooth_heightmap(
                    e,
                    Ptr::new(object)
                )
            )
            .addr()
        },
        0x70,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_3180,
                crate::shader::variants::construct_water_displacement_normals(e, Ptr::new(object))
            )
            .addr()
        },
        0x71,
    ),
    (
        0xd0,
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1cf0,
                crate::shader::variants::construct_noise_scroll_and_blend(e, Ptr::new(object))
            )
            .addr()
        },
        0x72,
    ),
];

const SET_UP_NI_ARRAY: [(Constructor, u32); 2] = [
    (
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b9_1e40,
                crate::shader::variants::construct_noise_normalmap(e, Ptr::new(object))
            )
            .addr()
        },
        0x73,
    ),
    (
        |e, object| {
            typed_call!(
                FAMILY,
                0x00b8_c070,
                crate::shader::variants::construct_tv(e, Ptr::new(object))
            )
            .addr()
        },
        0x4d,
    ),
];

const EFFECTS: u32 = 0x8;

const EFFECTS_SIZE: u32 = 0xe;

const EFFECTS_COUNT: u32 = 0x10;

const CAMERA_011F917C: u32 = 0x011f_917c;

const PARTIAL_GEOMETRY_NAME_010B04C8: u32 = 0x010b_04c8;

const MINUS_TWO_0106D4C8: u32 = 0x0106_d4c8;
const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

fn loaded(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(address))
}

use super::bs_shader::assign_pointer;

fn effects_count_add(e: &mut Engine, base: u32, step: u16) {
    let count = e.mem.u16(base + EFFECTS_COUNT);
    e.mem
        .set_u16(base + EFFECTS_COUNT, count.wrapping_add(step));
}

fn release_object(e: &mut Engine, object: u32) {
    if object != 0 {
        super::bs_shader::release_reference(e, object);
    }
}

fn with_image_space_context<R>(e: &mut Engine, body: impl FnOnce(&mut Engine) -> R) -> R {
    let tls = e.tls();
    let saved = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_IMAGE_SPACE);
    let result = body(e);
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved);
    result
}

fn render_effect_ov2_in(e: &mut Engine, this: Ptr, words: [u32; 6]) {
    let [effect, word, first_source, second_source, fifth, sixth] = words;
    let base = this.addr();
    with_image_space_context(e, |e| {
        e.with_stack(0x20, |e, locals| {
            let second = locals.addr();
            let first = second + 0x10;
            for texture in [first, second] {
                for offset in 0..3u32 {
                    e.mem.set_u8(texture + offset, 0);
                }
                for offset in [4u32, 8, 0xc] {
                    e.mem.set_u32(texture + offset, 0);
                }
            }
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_37a0,
                crate::scene::frame::set_texture(
                    e,
                    crate::word_as(first),
                    crate::word_as(first_source)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_37a0,
                crate::scene::frame::set_texture(
                    e,
                    crate::word_as(second),
                    crate::word_as(second_source)
                )
            );
            if effect != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_3cb0,
                    crate::scene::frame::effect_set_texture(
                        e,
                        crate::word_as(effect),
                        0,
                        crate::word_as(second),
                        0
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_3cb0,
                    crate::scene::frame::effect_set_texture(
                        e,
                        crate::word_as(effect),
                        1,
                        crate::word_as(first),
                        0
                    )
                );
                let slot = if e.mem.u8(base + 0x1fc) != 0 {
                    base + 0x1f8
                } else {
                    base + 0x1f0
                };
                let target = e.mem.u32(slot);
                e.vcall(effect, 4, &args![target, word, fifth, sixth]);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_3cb0,
                    crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, 0, 0)
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_3cb0,
                    crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 1, 0, 0)
                );
            }
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(second))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(first))
            );
        });
    });
}

fn camera_distance_squared(e: &Engine, point: u32) -> f64 {
    let camera = e.mem.u32(CAMERA_011F917C);
    let mut d = [0u32; 3];
    for (k, v) in d.iter_mut().enumerate() {
        let offset = 4 * u32::try_from(k).unwrap();
        *v = x87_store32(x87_sub(
            x87_m32(e.mem.u32(point.wrapping_add(offset))),
            x87_m32(e.mem.u32(camera.wrapping_add(0x8c + offset))),
        ));
    }
    let dx = x87_load32(d[0]);
    let dy = x87_load32(d[1]);
    let dz = x87_load32(d[2]);
    x87_add(x87_add(x87_mul(dy, dy), x87_mul(dx, dx)), x87_mul(dz, dz))
}

fn camera_distance(e: &mut Engine, point: u32) -> u32 {
    let squared = x87_store32(camera_distance_squared(e, point));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(squared))
    );
    x87_store32(root)
}

fn image_space_texture_local(e: &mut Engine, texture: u32) {
    for k in 0..3u32 {
        e.mem.set_u8(texture + k, 0);
    }
    for k in 1..4u32 {
        e.mem.set_u32(texture + 4 * k, 0);
    }
}

fn effect_geometry(e: &Engine, this: u32) -> u32 {
    if e.mem.u8(this + 0x1fc) != 0 {
        e.mem.u32(this + 0x1f8)
    } else {
        e.mem.u32(this + 0x1f0)
    }
}
// Typed from 00b8ad00
pub fn endian(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let swap = |e: &mut Engine, at: u32| {
        let v = e.mem.u32(at);
        e.mem.set_u32(at, v.swap_bytes());
    };
    for k in 0..15u32 {
        swap(e, base + 4 * k);
    }
    for k in 0..3u32 {
        swap(e, base + 0x3c + 4 * k);
    }
    for k in 0..3u32 {
        swap(e, base + 0x48 + 4 * k);
    }
    for k in 0..12u32 {
        swap(e, base + 0x64 + 4 * k);
    }
    swap(e, base + 0x94);
}

// Typed from 00b8ad70
pub fn reset(e: &mut Engine) {
    let one = 1.0f32.to_bits();
    let zero = 0.0f32.to_bits();
    let half = loaded(e, HALF_01016248);
    e.set_global::<u32>(0x011f_f940, half);
    let value = loaded(e, 0x0101_8f98);
    e.set_global::<u32>(0x011f_f944, value);
    for target in [0x011f_f94cu32, 0x011f_f950, 0x011f_f954] {
        e.set_global::<u32>(target, one);
    }
    let value = loaded(e, 0x0102_2154);
    e.set_global::<u32>(0x011f_f958, value);
    let value = loaded(e, 0x0102_212c);
    e.set_global::<u32>(0x011f_f95c, value);
    e.set_global::<u32>(0x011f_f960, one);
    e.set_global::<u32>(0x011f_f964, zero);
    e.set_global::<u32>(0x011f_f968, zero);
    let value = loaded(e, 0x0101_6088);
    e.set_global::<u32>(0x011f_f96c, value);
    e.set_global::<u32>(0x011f_f970, value);
    e.set_global::<u32>(0x011f_f974, one);
    e.set_global::<u32>(0x011f_f948, one);
    let value = loaded(e, 0x0102_1c9c);
    e.set_global::<u32>(0x011f_f97c, value);
    let value = loaded(e, 0x0101_df44);
    e.set_global::<u32>(0x011f_f984, value);
    let value = loaded(e, 0x0101_8238);
    e.set_global::<u32>(0x011f_f980, value);
    e.set_global::<u32>(0x011f_f988, half);
    e.set_global::<u32>(0x011f_f98c, half);
    let value = loaded(e, 0x0102_d934);
    e.set_global::<u32>(0x011f_f990, value);
    let value = loaded(e, 0x0101_84f4);
    e.set_global::<u32>(0x011f_f9a0, value);
    let value = loaded(e, 0x0102_d930);
    e.set_global::<u32>(0x011f_f994, value);
    e.set_global::<u32>(0x011f_f998, half);
    let value = loaded(e, 0x0102_d92c);
    e.set_global::<u32>(0x011f_f99c, value);
    for target in [
        0x011f_f9b0u32,
        0x011f_f9ac,
        0x011f_f9a4,
        0x011f_f9b4,
        0x011f_f9b8,
        0x011f_f9bc,
        0x011f_f9c4,
        0x011f_f9c8,
        0x011f_f9cc,
    ] {
        e.set_global::<u32>(target, one);
    }
    e.set_global::<u32>(0x011f_f9a8, half);
    e.set_global::<u32>(0x011f_f9c0, zero);
    e.set_global::<u32>(0x011f_f9d0, zero);
}

// Typed from 00b8b1c0
pub fn project(e: &mut Engine, _this: u32, point: u32, screen: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), screen);
        typed_call!(
            FAMILY,
            0x00b5_9d30,
            crate::shader::projection::project(
                e,
                crate::word_as(point),
                crate::word_as(screen),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00b8b760
pub fn radial_blur(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    point: u32,
) {
    e.with_stack(0xc, |e, locals| {
        let screen = locals.addr();
        let slot = screen + 8;
        e.mem.set_u32(slot, point);
        typed_call!(
            FAMILY,
            0x00b5_9d30,
            crate::shader::projection::project(
                e,
                crate::word_as(point),
                crate::word_as(screen),
                crate::word_as(slot)
            )
        );
        let depth = x87_m32(e.mem.u32(slot));
        let far = x87_store32(x87_add(depth, x87_m32(fifth)));
        let near = x87_store32(x87_add(depth, x87_m32(third)));
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_b000,
            crate::game_update::image_space::manager_radial_blur(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet_bits(first)),
                crate::word_as(x87_quiet_bits(second)),
                crate::word_as(near),
                crate::word_as(x87_quiet_bits(fourth)),
                crate::word_as(far),
                crate::word_as(screen)
            )
        );
    });
}

// Typed from 00b8b7d0
pub fn depth_blur(
    e: &mut Engine,
    this: Ptr,
    strength: u32,
    second: u32,
    third: u32,
    fourth: u32,
    point: u32,
) {
    let distance = camera_distance(e, point);
    e.with_stack(0xc, |e, locals| {
        let screen = locals.addr();
        let slot = screen + 8;
        e.mem.set_u32(slot, distance);
        typed_call!(
            FAMILY,
            0x00b5_9d30,
            crate::shader::projection::project(
                e,
                crate::word_as(point),
                crate::word_as(screen),
                crate::word_as(slot)
            )
        );
        let depth = x87_store32(x87_add(x87_m32(e.mem.u32(slot)), x87_m32(fourth)));
        let distance = x87_quiet_bits(distance);
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_b060,
            crate::game_update::image_space::manager_depth_radial_blur(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet_bits(strength)),
                crate::word_as(second),
                crate::word_as(distance),
                crate::word_as(distance),
                crate::word_as(x87_quiet_bits(third)),
                crate::word_as(x87_quiet_bits(depth)),
                crate::word_as(screen)
            )
        );
    });
}

// Typed from 00b8b8d0
pub fn set_parameters(
    e: &mut Engine,
    this: Ptr,
    strength: u32,
    second: u32,
    third: u32,
    point: u32,
) {
    let distance = x87_quiet_bits(camera_distance(e, point));
    typed_call!(
        crate::game_update::FAMILY,
        0x00b8_b0d0,
        crate::game_update::image_space::manager_dof(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet_bits(strength)),
            crate::word_as(second),
            crate::word_as(x87_quiet_bits(third)),
            crate::word_as(distance),
            crate::word_as(distance)
        )
    );
}

// Typed from 00b8bb70
pub fn set_distance(e: &mut Engine, _this: u32, point: u32, out: u32) {
    let distance = x87_quiet_bits(x87_quiet_bits(camera_distance(e, point)));
    e.mem.set_u32(out, distance);
    e.mem.set_u32(out.wrapping_add(4), distance);
}

// Typed from 00b8bc80
pub fn set_flags(e: &mut Engine, this: Ptr) {
    let target = this.addr() + 0x58;
    e.with_stack(4, |e, flag| {
        for (index, value) in [1u8, 1, 0, 1].iter().enumerate() {
            e.mem.set_u8(flag.addr(), *value);
            typed_call!(
                crate::game_update::FAMILY,
                0x00b8_b270,
                crate::game_update::image_space::byte_array_set(
                    e,
                    crate::word_as(target),
                    crate::word_as(u32::try_from(index).unwrap()),
                    crate::word_as(flag)
                )
            );
        }
    });
}

// Typed from 00b8c170
pub fn init_geometry(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    );
    let data = if block != 0 {
        typed_call!(crate::nimain::FAMILY, 0x00a8_81e0, crate::nimain::screen_elements_data::construct(e, crate::word_as(block), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(1u32)); words block, 0u32, 0u32, 1u32, 1u32, 1u32, 4u32, 1u32, 2u32, 1u32).addr()
    } else {
        0
    };
    assign_pointer(e, base + 0x1f4, data);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let elements = if block != 0 {
        let data = e.mem.u32(base + 0x1f4);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_7810,
            crate::nimain::screen_elements::construct(
                e,
                crate::word_as(block),
                crate::word_as(data)
            )
        )
        .addr()
    } else {
        0
    };
    assign_pointer(e, base + 0x1f0, elements);
    let elements_data = |e: &Engine| e.mem.u32(e.mem.u32(base + 0x1f0) + 0xb8);
    let data = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7ae0,
        crate::nimain::screen_elements_data::insert(e, crate::word_as(data), 4, 0, 0)
    );
    let height = x87_quiet_bits(e.global::<u32>(RECTANGLE_HEIGHT_0104A494));
    let data = elements_data(e);
    let width = x87_quiet_bits(e.global::<u32>(RECTANGLE_WIDTH_010162C0));
    let x = x87_quiet_bits(e.global::<u32>(RECTANGLE_X_01012054));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8020,
        crate::nimain::screen_elements_data::set_rectangle(
            e,
            crate::word_as(data),
            crate::word_as(0u32),
            crate::word_as(x),
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(width),
            crate::word_as(height)
        )
    );
    let data = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8130,
        crate::nimain::screen_elements_data::set_textures(
            e,
            crate::word_as(data),
            crate::word_as(0u32),
            0,
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(1.0f32.to_bits()),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let data = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7900,
        crate::nimain::screen_elements_data::update_bound(e, crate::word_as(data))
    );
    e.with_stack(0x10, |e, locals| {
        let name_slot = locals.addr();
        let update = name_slot + 4;
        let name = e
            .call(MAKE_FIXED_STRING_00A5B690, &args![GEOMETRY_NAME_010B04AC])
            .u32();
        e.mem.set_u32(name_slot, name);
        let elements = e.mem.u32(base + 0x1f0);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(
                e,
                crate::word_as(elements),
                crate::word_as(name_slot)
            )
        );
        let name = e.mem.u32(name_slot);
        if name != e.global::<u32>(NULL_NAME_0109B220) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
        let elements = e.mem.u32(base + 0x1f0);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(elements))
        );
        let elements = e.mem.u32(base + 0x1f0);
        e.mem.set_f32(update, 0.0);
        for offset in 4..9u32 {
            e.mem.set_u8(update + offset, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(elements), crate::word_as(update))
        );
    });
}

// Typed from 00b8c3b0
pub fn partial_screen(e: &mut Engine, this: Ptr, width: u32, height: u32, result: u32) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, CONTEXT_IMAGE_SPACE);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70)
    );
    let data = if block != 0 {
        typed_call!(crate::nimain::FAMILY, 0x00a8_81e0, crate::nimain::screen_elements_data::construct(e, crate::word_as(block), crate::word_as(0u32), crate::word_as(0u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(2u32), crate::word_as(1u32)); words block, 0u32, 0u32, 1u32, 1u32, 1u32, 4u32, 1u32, 2u32, 1u32).addr()
    } else {
        0
    };
    if data != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![data + 4]);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4)
    );
    let elements = if block != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a8_7810,
            crate::nimain::screen_elements::construct(
                e,
                crate::word_as(block),
                crate::word_as(data)
            )
        )
        .addr()
    } else {
        0
    };
    assign_pointer(e, base + 0x1f8, elements);
    let elements_data = |e: &Engine| e.mem.u32(e.mem.u32(base + 0x1f8) + 0xb8);
    let double_width = x87_store32(x87_add(x87_m32(width), x87_m32(width)));
    let minus_two: f64 = e.global(MINUS_TWO_0106D4C8);
    let scaled_height = x87_store32(x87_mul(x87_m32(height), minus_two));
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7ae0,
        crate::nimain::screen_elements_data::insert(e, crate::word_as(target), 4, 0, 0)
    );
    let target = elements_data(e);
    let x = x87_quiet_bits(e.global::<u32>(RECTANGLE_X_01012054));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8020,
        crate::nimain::screen_elements_data::set_rectangle(
            e,
            crate::word_as(target),
            crate::word_as(0u32),
            crate::word_as(x),
            crate::word_as(x87_store32(1.0)),
            crate::word_as(x87_quiet_bits(double_width)),
            crate::word_as(x87_quiet_bits(scaled_height))
        )
    );
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_7900,
        crate::nimain::screen_elements_data::update_bound(e, crate::word_as(target))
    );
    let target = elements_data(e);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_8130,
        crate::nimain::screen_elements_data::set_textures(
            e,
            crate::word_as(target),
            crate::word_as(0u32),
            0,
            crate::word_as(x87_store32(0.0)),
            crate::word_as(x87_store32(0.0)),
            crate::word_as(x87_quiet_bits(width)),
            crate::word_as(x87_quiet_bits(height))
        )
    );
    let elements = e.mem.u32(base + 0x1f8);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(elements))
    );
    e.with_stack(0x10, |e, locals| {
        let update = locals.addr();
        let name_slot = update + 0xc;
        let elements = e.mem.u32(base + 0x1f8);
        e.mem.set_u32(update, x87_store32(0.0));
        for offset in 4..9u32 {
            e.mem.set_u8(update + offset, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(elements), crate::word_as(update))
        );
        let name = e
            .call(
                MAKE_FIXED_STRING_00A5B690,
                &args![PARTIAL_GEOMETRY_NAME_010B04C8],
            )
            .u32();
        e.mem.set_u32(name_slot, name);
        let elements = e.mem.u32(base + 0x1f8);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(
                e,
                crate::word_as(elements),
                crate::word_as(name_slot)
            )
        );
        let name = e.mem.u32(name_slot);
        if name != e.global::<u32>(NULL_NAME_0109B220) {
            e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
    });
    let elements = e.mem.u32(base + 0x1f8);
    assign_pointer(e, result, elements);
    if data != 0 {
        let left = e.call(IMPORT_INTERLOCKED_DECREMENT, &args![data + 4]).u32();
        if left == 0 {
            e.vcall(data, 4, &args![]);
        }
    }
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

// Typed from 00b8c730
pub fn render_effect(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    renderer: u32,
    texture: u32,
    fourth: u32,
    fifth: u32,
) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, CONTEXT_IMAGE_SPACE);
    let table = e.mem.u32(base + EFFECTS);
    let effect = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    e.with_stack(0x10, |e, local| {
        let local = local.addr();
        image_space_texture_local(e, local);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_37a0,
            crate::scene::frame::set_texture(e, crate::word_as(local), crate::word_as(texture))
        );
        if effect != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(
                    e,
                    crate::word_as(effect),
                    0,
                    crate::word_as(local),
                    0
                )
            );
            let geometry = effect_geometry(e, base);
            e.vcall(effect, 4, &args![geometry, renderer, fourth, fifth]);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, 0, 0)
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(local))
        );
    });
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

// Typed from 00b8c830
pub fn render_second(
    e: &mut Engine,
    this: Ptr,
    effect: u32,
    word: u32,
    first_source: u32,
    second_source: u32,
    fifth: u32,
    sixth: u32,
) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::ImageSpace, |e| {
        render_effect_ov2_in(
            e,
            this,
            [effect, word, first_source, second_source, fifth, sixth],
        )
    });
}

// Typed from 00b8c980
pub fn render_pair(
    e: &mut Engine,
    this: Ptr,
    effect: u32,
    renderer: u32,
    first: u32,
    second: u32,
    fifth: u32,
    sixth: u32,
) {
    let base = this.addr();
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, CONTEXT_IMAGE_SPACE);
    e.with_stack(0x20, |e, locals| {
        let one = locals.addr();
        let two = one + 0x10;
        image_space_texture_local(e, one);
        image_space_texture_local(e, two);
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(
                e,
                crate::word_as(one),
                crate::word_as(first)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_37a0,
            crate::scene::frame::set_texture(e, crate::word_as(two), crate::word_as(second))
        );
        if effect != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(
                    e,
                    crate::word_as(effect),
                    0,
                    crate::word_as(two),
                    0
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(
                    e,
                    crate::word_as(effect),
                    1,
                    crate::word_as(one),
                    0
                )
            );
            let geometry = effect_geometry(e, base);
            e.vcall(effect, 4, &args![geometry, renderer, fifth, sixth]);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 0, 0, 0)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3cb0,
                crate::scene::frame::effect_set_texture(e, crate::word_as(effect), 1, 0, 0)
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(two))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3a00,
            crate::scene::frame::image_space_texture_destruct(e, crate::word_as(one))
        );
    });
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

// Typed from 00b94520
pub fn build_effects(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let array = base + 4;
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for (size, construct, index) in SET_UP_MANAGED {
            let object = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
            e.mem.set_u32(local, object);
            let made = if object != 0 { construct(e, object) } else { 0 };
            e.mem.set_u32(local, made);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    crate::word_as(local)
                )
            );
        }
        for k in 1..=7u32 {
            for (flag, index) in [(0u32, k + 0xf), (1, k + 0x16)] {
                let object = e
                    .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x60u32])
                    .u32();
                let element = if object != 0 {
                    typed_call!(
                        FAMILY,
                        0x00ba_4640,
                        crate::shader::effect_passes::construct_pair(e, crate::word_as(object))
                    )
                    .addr()
                } else {
                    0
                };
                e.vcall(element, 0x20, &args![k]);
                e.vcall(element, 0x24, &args![flag]);
                let size = u32::from(e.mem.u16(base + EFFECTS_SIZE));
                if index >= size {
                    e.mem
                        .set_u16(base + EFFECTS_SIZE, u16::try_from(index + 1).unwrap());
                    effects_count_add(e, base, 1);
                } else {
                    let block = e.mem.u32(base + EFFECTS);
                    if e.mem.u32(block + 4 * index) == 0 {
                        effects_count_add(e, base, 1);
                    }
                }
                let block = e.mem.u32(base + EFFECTS);
                e.mem.set_u32(block + 4 * index, element);
            }
        }
        for (size, construct, index) in SET_UP_NI {
            let object = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(size))
            );
            let made = if object != 0 { construct(e, object) } else { 0 };
            let element = if made != 0 { made + 0x6c } else { 0 };
            if u16::try_from(index).unwrap() >= e.mem.u16(base + EFFECTS_SIZE) {
                e.mem
                    .set_u16(base + EFFECTS_SIZE, u16::try_from(index + 1).unwrap());
                if element != 0 {
                    effects_count_add(e, base, 1);
                }
            } else if element != 0 {
                let block = e.mem.u32(base + EFFECTS);
                if e.mem.u32(block + 4 * index) == 0 {
                    effects_count_add(e, base, 1);
                }
            } else {
                let block = e.mem.u32(base + EFFECTS);
                if e.mem.u32(block + 4 * index) != 0 {
                    effects_count_add(e, base, 0xffff);
                }
            }
            let block = e.mem.u32(base + EFFECTS);
            e.mem.set_u32(block + 4 * index, element);
        }
        for (construct, index) in SET_UP_NI_ARRAY {
            let object = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0xd0)
            );
            let made = if object != 0 { construct(e, object) } else { 0 };
            let element = if made != 0 { made + 0x6c } else { 0 };
            e.mem.set_u32(local, element);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    crate::word_as(local)
                )
            );
        }
    });
    for offset in (0x88..0x1d0u32).step_by(4) {
        let block = e.mem.u32(base + EFFECTS);
        let element = e.mem.u32(block + offset);
        if element != 0 {
            let effect = if element != 0 { element - 0x6c } else { 0 };
            e.vcall(effect, 0x120, &args![]);
        }
    }
}

// Typed from 00b97550
pub fn render_indexed(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    word: u32,
    first_source: u32,
    second_source: u32,
    fifth: u32,
    sixth: u32,
) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::ImageSpace, |e| {
        with_image_space_context(e, |e| {
            let block = e.mem.u32(this.addr() + EFFECTS);
            let effect = e.mem.u32(block.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00b8_c830,
                render_second(
                    e,
                    this,
                    effect,
                    word,
                    first_source,
                    second_source,
                    fifth,
                    sixth
                )
            );
        });
    });
}

// Typed from 00b975f0
pub fn render_indexed_pair(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    renderer: u32,
    first: u32,
    second: u32,
    fifth: u32,
    sixth: u32,
) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, CONTEXT_IMAGE_SPACE);
    let table = e.mem.u32(this.addr() + EFFECTS);
    let effect = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
    typed_call!(
        FAMILY,
        0x00b8_c980,
        render_pair(e, this, effect, renderer, first, second, fifth, sixth)
    );
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
}

// Typed from 00b97690
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u8(base + INITIALIZED) != 0 {
        typed_call!(
            FAMILY,
            0x00b8_b2e0,
            crate::shader::image_space::clear_effects(e, crate::word_as(this))
        );
        typed_call!(
            FAMILY,
            0x00b8_c690,
            crate::shader::image_space::release_geometry(e, crate::word_as(this))
        );
        typed_call!(
            FAMILY,
            0x00b8_a7e0,
            crate::shader::effect_parameters::destroy(e, crate::word_as(CONSTANT_MAP_01202410))
        );
        let texture = e.mem.u32(base + 0x318);
        e.mem.set_u8(base + INITIALIZED, 0);
        let manager = e.global::<u32>(OBJECT_011F91A8);
        typed_call!(
            FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(texture)
            )
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + 0x204))
    );
    for offset in [0x200u32, 0x1f8, 0x1f4, 0x1f0] {
        let object = e.mem.u32(base + offset);
        release_object(e, object);
    }
    let block = e.mem.u32(base + EFFECTS);
    e.mem.set_u32(base + 4, 0x010b_9d24);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
}

// Typed from 00b977d0
pub fn initialize(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let tls = e.tls();
    let saved_context = e.mem.u32(tls.wrapping_add(TLS_CONTEXT));
    e.mem
        .set_u32(tls.wrapping_add(TLS_CONTEXT), CONTEXT_IMAGE_SPACE);
    if e.mem.u8(base.wrapping_add(INITIALIZED)) == 0 {
        typed_call!(
            FAMILY,
            0x00b9_4520,
            crate::shader::image_manager::build_effects(e, crate::word_as(this))
        );
        typed_call!(
            FAMILY,
            0x00b8_c170,
            crate::shader::image_manager::init_geometry(e, crate::word_as(this))
        );
        e.mem.set_u8(base.wrapping_add(INITIALIZED), 1);
        typed_call!(
            FAMILY,
            0x00b8_b360,
            crate::shader::image_space::setup_effects(e, crate::word_as(this))
        );
        typed_call!(
            FAMILY,
            0x00b8_ab10,
            crate::shader::effect_parameters::init_map(
                e,
                crate::word_as(CONSTANT_MAP_01202410),
                0,
                0
            )
        );
        typed_call!(FAMILY, 0x00b8_ad70, crate::shader::image_manager::reset(e); words this);
        let zero = x87_store32(0.0);
        let one = x87_store32(1.0);
        let loaded = x87_quiet_bits(e.global::<u32>(VALUE_01017870));
        for offset in [0x2f8u32, 0x2fc, 0x308, 0x300] {
            e.mem.set_u32(base.wrapping_add(offset), zero);
        }
        e.mem.set_u32(base.wrapping_add(0x30c), one);
        e.mem.set_u32(base.wrapping_add(0x310), one);
        e.mem.set_u32(base.wrapping_add(0x304), loaded);
        e.mem.set_u32(base, 0);
        e.mem.set_u32(base.wrapping_add(0x314), zero);
        let object = e.global::<u32>(OBJECT_011F91A8);
        let word = e.global::<u32>(OBJECT_011F4748);
        let made = typed_call!(
            FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(object),
                crate::word_as(word),
                3,
                0,
                0,
                0
            )
        );
        e.mem.set_u32(base.wrapping_add(0x318), made);
    }
    e.mem.set_u32(tls.wrapping_add(TLS_CONTEXT), saved_context);
}
