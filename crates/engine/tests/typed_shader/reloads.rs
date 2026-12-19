//! Capture both complete source blocks at the compile slot, before the frame is released.
use super::{loaders, obj, ret, setup_rsg_pools, tile, vtable, world, Common, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{crt, shader::reloads};

trait Reload {
    fn with_sources(self) -> Diff;
    fn with_stages(self) -> Diff;
}
impl Reload for Diff {
    fn with_stages(self) -> Diff {
        self.common()
            .goes_by_address(&[0x00e7_ecd0, 0x00ec_658f])
            .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
            .setup(|e, c| {
                world(e);
                loaders::counted_objects(e);
                tile::pass_pool(e, 2, 2);
                let vt = vtable(e, &[]);
                let shader = obj(e, 0xd0, vt);
                e.mem.set_u16(shader + 0x9c, c.word(0) as u16);
                if c.word(1) != 0 {
                    for offset in [0xc4, 0xc8] {
                        let program = loaders::counted(e, 1);
                        e.mem.set_u32(shader + offset, program);
                    }
                }
                let expected = c.word(0);
                e.register_double(VT_FN + 0x150, move |e, a| {
                    let pass = e.mem.u32(a[0] + 0x5c);
                    assert_eq!(e.mem.u32(pass + 0x14), expected);
                    Ret::default()
                });
                vec![shader]
            })
    }
    fn with_sources(self) -> Diff {
        self.common()
            .family(&crt::CRT)
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                setup_rsg_pools(e);
                e.map(0x011f_9000, 0x1000);
                e.map(0x011a_d000, 0x1000);
                e.map(0x011a_e000, 0x1000);
                e.mem.set_u32(0x011a_e680, 0x1234);
                e.mem.set_u8(0x011f_94fc, c.word(0) as u8);
                e.mem.set_u8(0x011a_d832, c.word(0) as u8);
                let vt = vtable(e, &[]);
                let shader = obj(e, 0xd0, vt);
                let pass = e.mem.alloc(0x40);
                e.mem.set_u32(shader + 0x5c, pass);
                e.register(0x00b4_f380, |_, a| {
                    assert_eq!(a[0], 1);
                    ret(0x9876)
                });
                let saved = e.mem.alloc(0x98);
                e.register_double(VT_FN + 0x13c, move |e, a| {
                    for offset in (0..0x4c).step_by(4) {
                        let vertex = e.mem.u32(a[1] + offset);
                        let pixel = e.mem.u32(a[2] + offset);
                        e.mem.set_u32(saved + offset, vertex);
                        e.mem.set_u32(saved + 0x4c + offset, pixel);
                    }
                    Ret::default()
                });
                e.register(VT_FN + 0x14c, |_, _| Ret::default());
                vec![shader]
            })
    }
}

#[test]
fn shader_sources() {
    Diff::new(entry!(
        0x00b8_bdb0,
        reloads::reload_interface_vats_scanlines_blend(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_bf10, reloads::reload_sunbeams(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_c0e0, reloads::reload_tv(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_d3a0, reloads::reload_volumetric_fog(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_d620, reloads::reload_alphamult(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_d770, reloads::reload_blend(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_d8c0, reloads::reload_blur(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_da00, reloads::reload_blur3(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_db50, reloads::reload_blur5(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_dca0, reloads::reload_blur7(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_ddf0, reloads::reload_blur9(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_df40, reloads::reload_blur11(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e090, reloads::reload_blur13(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e1e0, reloads::reload_blur15(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e330, reloads::reload_brightpass_blur3(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e4d0, reloads::reload_brightpass_blur5(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e670, reloads::reload_brightpass_blur7(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e810, reloads::reload_brightpass_blur9(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_e9b0, reloads::reload_brightpass_blur11(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_eb50, reloads::reload_brightpass_blur13(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_ecf0, reloads::reload_brightpass_blur15(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_ee90, reloads::reload_cinematic(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_f080,
        reloads::reload_copy_render_target1(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_f220, reloads::reload_stencilcopy(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_f3d0,
        reloads::reload_stencilcopy_notex_nodepth(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_f590, reloads::reload_null(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f710, reloads::reload_copy(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f850, reloads::reload_depth_of_field(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f9a0, reloads::reload_radial_blur(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_faf0, reloads::reload_radial_blur_med(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_fc50, reloads::reload_radial_blur_high(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b8_fdb0,
        reloads::reload_depth_of_field_mask(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b8_ff10, reloads::reload_doublevis(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_0060, reloads::reload_hdr_blendinshader(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_0200,
        reloads::reload_hdr_blendinshader_cinematic(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_03a0,
        reloads::reload_hdr_blendinshader_cinematic_alphamask(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_0590, reloads::reload_hdr_blur(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_0720,
        reloads::reload_hdr_brightpassfilter(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_08a0, reloads::reload_hdr_downsample16(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_0a30, reloads::reload_hdr_downsample9(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_0bc0, reloads::reload_hdr_downsample4(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_0d50, reloads::reload_hdr_lightadapt(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_0ee0, reloads::reload_hdr_lumclamp(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_1070,
        reloads::reload_hdr_downsample4_lightadapt(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_1210,
        reloads::reload_hdr_downsample4_lumclamp(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_13b0,
        reloads::reload_hdr_downsample16_lightadapt(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_1550,
        reloads::reload_hdr_downsample16_lumclamp(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_16f0,
        reloads::reload_interface_scanlines_blend(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_1830, reloads::reload_map(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_1970, reloads::reload_menubg(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_1ab0,
        reloads::reload_interface_menuunpack(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_1bf0, reloads::reload_motion_blur(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_1d60,
        reloads::reload_noise_scroll_and_blend(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_1eb0, reloads::reload_noise_normalmap(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_21f0, reloads::reload_refraction(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_2390, reloads::reload_texture_mask(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_25b0,
        reloads::reload_interface_vats_scan(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2700,
        reloads::reload_water_displacement_clear_simulation(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2850,
        reloads::reload_water_displacement_tex_offset(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_29a0,
        reloads::reload_water_displacement_wading_ripple(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2af0,
        reloads::reload_water_displacement_rain_ripple(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2c40,
        reloads::reload_water_displacement_wading_heightmap(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2e00,
        reloads::reload_water_displacement_rain_heightmap(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_2f50,
        reloads::reload_water_displacement_blend_heightmaps(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_30a0,
        reloads::reload_water_displacement_smooth_heightmap(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_31f0,
        reloads::reload_water_displacement_normals(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_3340,
        reloads::reload_water_fft_water_spectrum(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_3670,
        reloads::reload_water_fft_horizontal_butterfly(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_39c0,
        reloads::reload_water_fft_vertical_butterfly(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_3b10,
        reloads::reload_water_fft_horizontal_scramble(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_3c60,
        reloads::reload_water_fft_vertical_scramble(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(0x00b9_3db0, reloads::reload_water_fft_normals(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_3f00, reloads::reload_water_fft_filter(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00b9_4050,
        reloads::reload_water_fft_display_normals(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_41a0,
        reloads::reload_water_fft_display_highw(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_42f0,
        reloads::reload_water_fft_display_amplitude(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00b9_4440,
        reloads::reload_water_fft_display_water_height(Ptr)
    ))
    .with_sources()
    .run()
    .assert_same();
}

#[test]
fn state_groups() {
    Diff::new(entry!(0x00b8_d460, reloads::set_blend(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_2d20, reloads::set_optional_blend(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_bfe0, reloads::sunbeam_states(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f160, reloads::copy_states(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f2f0, reloads::stencil_states(Ptr)))
        .with_sources()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b8_f4b0, reloads::stencil_no_depth_states(Ptr)))
        .with_sources()
        .run()
        .assert_same();
}

#[test]
fn create_stages() {
    Diff::new(entry!(0x00b9_1f90,reloads::create_shared_pass(Ptr) -> u8))
        .with_stages()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_3420,reloads::create_pass(Ptr) -> u8))
        .with_stages()
        .run()
        .assert_same();
    Diff::new(entry!(0x00b9_3750,reloads::create_fft_pass(Ptr) -> u8))
        .with_stages()
        .run()
        .assert_same();
}
