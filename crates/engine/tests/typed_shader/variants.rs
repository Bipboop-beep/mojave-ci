//! Exercise each pair of vtables with a real texture array and with live program references.
use super::{gamebryo_heap, image_space::for_release, ret, Common};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::{crt, dispatch, nimain, shader::variants};

#[test]
fn construct() {
    for entry in [
        entry!(0x00b8_bce0, variants::construct_interface_vats_scanlines_blend(Ptr) -> Ptr),
        entry!(0x00b8_bea0, variants::construct_sunbeams(Ptr) -> Ptr),
        entry!(0x00b8_c070, variants::construct_tv(Ptr) -> Ptr),
        entry!(0x00b8_d330, variants::construct_volumetric_fog(Ptr) -> Ptr),
        entry!(0x00b8_d5b0, variants::construct_alphamult(Ptr) -> Ptr),
        entry!(0x00b8_d700, variants::construct_blend(Ptr) -> Ptr),
        entry!(0x00b8_d850, variants::construct_blur(Ptr) -> Ptr),
        entry!(0x00b8_d990, variants::construct_blur3(Ptr) -> Ptr),
        entry!(0x00b8_dae0, variants::construct_blur5(Ptr) -> Ptr),
        entry!(0x00b8_dc30, variants::construct_blur7(Ptr) -> Ptr),
        entry!(0x00b8_dd80, variants::construct_blur9(Ptr) -> Ptr),
        entry!(0x00b8_ded0, variants::construct_blur11(Ptr) -> Ptr),
        entry!(0x00b8_e020, variants::construct_blur13(Ptr) -> Ptr),
        entry!(0x00b8_e170, variants::construct_blur15(Ptr) -> Ptr),
        entry!(0x00b8_e2c0, variants::construct_brightpass_blur3(Ptr) -> Ptr),
        entry!(0x00b8_e460, variants::construct_brightpass_blur5(Ptr) -> Ptr),
        entry!(0x00b8_e600, variants::construct_brightpass_blur7(Ptr) -> Ptr),
        entry!(0x00b8_e7a0, variants::construct_brightpass_blur9(Ptr) -> Ptr),
        entry!(0x00b8_e940, variants::construct_brightpass_blur11(Ptr) -> Ptr),
        entry!(0x00b8_eae0, variants::construct_brightpass_blur13(Ptr) -> Ptr),
        entry!(0x00b8_ec80, variants::construct_brightpass_blur15(Ptr) -> Ptr),
        entry!(0x00b8_ee20, variants::construct_cinematic(Ptr) -> Ptr),
        entry!(0x00b8_efa0, variants::construct_copy(Ptr) -> Ptr),
        entry!(0x00b8_f010, variants::construct_copy_render_target1(Ptr) -> Ptr),
        entry!(0x00b8_f1b0, variants::construct_stencilcopy(Ptr) -> Ptr),
        entry!(0x00b8_f360, variants::construct_stencilcopy_notex_nodepth(Ptr) -> Ptr),
        entry!(0x00b8_f520, variants::construct_null(Ptr) -> Ptr),
        entry!(0x00b8_f660, variants::construct_restore_edram(Ptr) -> Ptr),
        entry!(0x00b8_f7e0, variants::construct_depth_of_field(Ptr) -> Ptr),
        entry!(0x00b8_f930, variants::construct_radial_blur(Ptr) -> Ptr),
        entry!(0x00b8_fa80, variants::construct_radial_blur_med(Ptr) -> Ptr),
        entry!(0x00b8_fbe0, variants::construct_radial_blur_high(Ptr) -> Ptr),
        entry!(0x00b8_fd40, variants::construct_depth_of_field_mask(Ptr) -> Ptr),
        entry!(0x00b8_fea0, variants::construct_doublevis(Ptr) -> Ptr),
        entry!(0x00b8_fff0, variants::construct_hdr_blendinshader(Ptr) -> Ptr),
        entry!(0x00b9_0190, variants::construct_hdr_blendinshader_cinematic(Ptr) -> Ptr),
        entry!(0x00b9_0330, variants::construct_hdr_blendinshader_cinematic_alphamask(Ptr) -> Ptr),
        entry!(0x00b9_0520, variants::construct_hdr_blur(Ptr) -> Ptr),
        entry!(0x00b9_06b0, variants::construct_hdr_brightpassfilter(Ptr) -> Ptr),
        entry!(0x00b9_0830, variants::construct_hdr_downsample16(Ptr) -> Ptr),
        entry!(0x00b9_09c0, variants::construct_hdr_downsample9(Ptr) -> Ptr),
        entry!(0x00b9_0b50, variants::construct_hdr_downsample4(Ptr) -> Ptr),
        entry!(0x00b9_0ce0, variants::construct_hdr_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_0e70, variants::construct_hdr_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_1000, variants::construct_hdr_downsample4_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_11a0, variants::construct_hdr_downsample4_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_1340, variants::construct_hdr_downsample16_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_14e0, variants::construct_hdr_downsample16_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_1680, variants::construct_interface_scanlines_blend(Ptr) -> Ptr),
        entry!(0x00b9_17c0, variants::construct_map(Ptr) -> Ptr),
        entry!(0x00b9_1900, variants::construct_menubg(Ptr) -> Ptr),
        entry!(0x00b9_1a40, variants::construct_interface_menuunpack(Ptr) -> Ptr),
        entry!(0x00b9_1b80, variants::construct_motion_blur(Ptr) -> Ptr),
        entry!(0x00b9_1cf0, variants::construct_noise_scroll_and_blend(Ptr) -> Ptr),
        entry!(0x00b9_1e40, variants::construct_noise_normalmap(Ptr) -> Ptr),
        entry!(0x00b9_2180, variants::construct_refraction(Ptr) -> Ptr),
        entry!(0x00b9_2500, variants::construct_interface_vats_scan(Ptr) -> Ptr),
        entry!(0x00b9_2690, variants::construct_water_displacement_clear_simulation(Ptr) -> Ptr),
        entry!(0x00b9_27e0, variants::construct_water_displacement_tex_offset(Ptr) -> Ptr),
        entry!(0x00b9_2930, variants::construct_water_displacement_wading_ripple(Ptr) -> Ptr),
        entry!(0x00b9_2a80, variants::construct_water_displacement_rain_ripple(Ptr) -> Ptr),
        entry!(0x00b9_2bd0, variants::construct_water_displacement_wading_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_2d90, variants::construct_water_displacement_rain_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_2ee0, variants::construct_water_displacement_blend_heightmaps(Ptr) -> Ptr),
        entry!(0x00b9_3030, variants::construct_water_displacement_smooth_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_3180, variants::construct_water_displacement_normals(Ptr) -> Ptr),
        entry!(0x00b9_32d0, variants::construct_water_fft_water_spectrum(Ptr) -> Ptr),
        entry!(0x00b9_3600, variants::construct_water_fft_horizontal_butterfly(Ptr) -> Ptr),
        entry!(0x00b9_3950, variants::construct_water_fft_vertical_butterfly(Ptr) -> Ptr),
        entry!(0x00b9_3aa0, variants::construct_water_fft_horizontal_scramble(Ptr) -> Ptr),
        entry!(0x00b9_3bf0, variants::construct_water_fft_vertical_scramble(Ptr) -> Ptr),
        entry!(0x00b9_3d40, variants::construct_water_fft_normals(Ptr) -> Ptr),
        entry!(0x00b9_3e90, variants::construct_water_fft_filter(Ptr) -> Ptr),
        entry!(0x00b9_3fe0, variants::construct_water_fft_display_normals(Ptr) -> Ptr),
        entry!(0x00b9_4130, variants::construct_water_fft_display_highw(Ptr) -> Ptr),
        entry!(0x00b9_4280, variants::construct_water_fft_display_amplitude(Ptr) -> Ptr),
        entry!(0x00b9_43d0, variants::construct_water_fft_display_water_height(Ptr) -> Ptr),
    ] {
        Diff::new(entry)
            .common()
            .family(&nimain::NIMAIN)
            .family(&dispatch::DISPATCH)
            .setup(|e, _| {
                gamebryo_heap(
                    e,
                    |e, a| {
                        let size = e.mem.u32(a[1]);
                        ret(e.mem.alloc(size))
                    },
                    |_, _| Ret::default(),
                );
                e.register(0x00c0_4570, |e, a| {
                    e.mem.write(a[0] + 0x94, &[0; 16]);
                    ret(a[0])
                });
                let shader = e.mem.alloc(0xd0);
                e.mem.write(shader, &[0x6b; 0xd0]);
                vec![shader]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn delete() {
    for entry in [
        entry!(0x00b9_1b50, variants::delete_shared(Ptr, u32) -> Ptr),
        entry!(0x00b8_bd50, variants::delete_interface_vats_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_bfa0, variants::delete_sunbeams(Ptr, u32) -> Ptr),
        entry!(0x00b8_d6c0, variants::delete_alphamult(Ptr, u32) -> Ptr),
        entry!(0x00b8_d810, variants::delete_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_d950, variants::delete_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_daa0, variants::delete_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_dbf0, variants::delete_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_dd40, variants::delete_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_de90, variants::delete_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_dfe0, variants::delete_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_e130, variants::delete_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_e280, variants::delete_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_e420, variants::delete_brightpass_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_e5c0, variants::delete_brightpass_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_e760, variants::delete_brightpass_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_e900, variants::delete_brightpass_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_eaa0, variants::delete_brightpass_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_ec40, variants::delete_brightpass_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_ede0, variants::delete_brightpass_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_ef60, variants::delete_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b8_f7a0, variants::delete_copy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f120, variants::delete_copy_render_target1(Ptr, u32) -> Ptr),
        entry!(0x00b8_f2b0, variants::delete_stencilcopy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f470, variants::delete_stencilcopy_notex_nodepth(Ptr, u32) -> Ptr),
        entry!(0x00b8_f620, variants::delete_null(Ptr, u32) -> Ptr),
        entry!(0x00b8_f6d0, variants::delete_restore_edram(Ptr, u32) -> Ptr),
        entry!(0x00b8_f8f0, variants::delete_depth_of_field(Ptr, u32) -> Ptr),
        entry!(0x00b8_fa40, variants::delete_radial_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_fba0, variants::delete_radial_blur_med(Ptr, u32) -> Ptr),
        entry!(0x00b8_fd00, variants::delete_radial_blur_high(Ptr, u32) -> Ptr),
        entry!(0x00b8_fe60, variants::delete_depth_of_field_mask(Ptr, u32) -> Ptr),
        entry!(0x00b8_ffb0, variants::delete_doublevis(Ptr, u32) -> Ptr),
        entry!(0x00b9_0150, variants::delete_hdr_blendinshader(Ptr, u32) -> Ptr),
        entry!(0x00b9_02f0, variants::delete_hdr_blendinshader_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b9_04e0, variants::delete_hdr_blendinshader_cinematic_alphamask(Ptr, u32) -> Ptr),
        entry!(0x00b9_0670, variants::delete_hdr_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_07f0, variants::delete_hdr_brightpassfilter(Ptr, u32) -> Ptr),
        entry!(0x00b9_0980, variants::delete_hdr_downsample16(Ptr, u32) -> Ptr),
        entry!(0x00b9_0b10, variants::delete_hdr_downsample9(Ptr, u32) -> Ptr),
        entry!(0x00b9_0ca0, variants::delete_hdr_downsample4(Ptr, u32) -> Ptr),
        entry!(0x00b9_0e30, variants::delete_hdr_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_0fc0, variants::delete_hdr_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1160, variants::delete_hdr_downsample4_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_1300, variants::delete_hdr_downsample4_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_14a0, variants::delete_hdr_downsample16_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_1640, variants::delete_hdr_downsample16_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1780, variants::delete_interface_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_18c0, variants::delete_map(Ptr, u32) -> Ptr),
        entry!(0x00b9_1a00, variants::delete_menubg(Ptr, u32) -> Ptr),
        entry!(0x00b9_1cb0, variants::delete_motion_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_1e00, variants::delete_noise_scroll_and_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_1f50, variants::delete_noise_normalmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2290, variants::delete_refraction(Ptr, u32) -> Ptr),
        entry!(0x00b9_2570, variants::delete_interface_vats_scan(Ptr, u32) -> Ptr),
        entry!(0x00b9_27a0, variants::delete_water_displacement_clear_simulation(Ptr, u32) -> Ptr),
        entry!(0x00b9_28f0, variants::delete_water_displacement_tex_offset(Ptr, u32) -> Ptr),
        entry!(0x00b9_2a40, variants::delete_water_displacement_wading_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2b90, variants::delete_water_displacement_rain_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2ce0, variants::delete_water_displacement_wading_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2ea0, variants::delete_water_displacement_rain_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2ff0, variants::delete_water_displacement_blend_heightmaps(Ptr, u32) -> Ptr),
        entry!(0x00b9_3140, variants::delete_water_displacement_smooth_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_3290, variants::delete_water_displacement_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_33e0, variants::delete_water_fft_water_spectrum(Ptr, u32) -> Ptr),
        entry!(0x00b9_3710, variants::delete_water_fft_horizontal_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3a60, variants::delete_water_fft_vertical_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3bb0, variants::delete_water_fft_horizontal_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3d00, variants::delete_water_fft_vertical_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3e50, variants::delete_water_fft_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_3fa0, variants::delete_water_fft_filter(Ptr, u32) -> Ptr),
        entry!(0x00b9_40f0, variants::delete_water_fft_display_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_4240, variants::delete_water_fft_display_highw(Ptr, u32) -> Ptr),
        entry!(0x00b9_4390, variants::delete_water_fft_display_amplitude(Ptr, u32) -> Ptr),
        entry!(0x00b9_44e0, variants::delete_water_fft_display_water_height(Ptr, u32) -> Ptr),
    ] {
        Diff::new(entry)
            .common()
            .family(&crt::CRT)
            .inputs(&[Input::Of(&[2, 3]), Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                gamebryo_heap(
                    e,
                    |_, _| Ret::default(),
                    |_, a| {
                        assert_eq!(a[3], 0xd0);
                        Ret::default()
                    },
                );
                vec![for_release(e, c.word(1)), c.word(0)]
            })
            .run()
            .assert_same();
    }
}
