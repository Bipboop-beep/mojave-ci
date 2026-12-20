//! Image-space shader subclasses pair a BSShader vtable with an effect vtable at +0x6c.
//! The effect names follow the manager's effect array, including variants sharing a destructor.
use super::bs_shader::{assign_pointer, release_reference};
use super::{image_space, FAMILY};
use crate::{crt, nimain, scene};
use engine_core::prelude::*;

fn set_tables(e: &mut Engine, this: Ptr, tables: [u32; 2]) {
    e.mem.set_u32(this.addr(), tables[0]);
    e.mem.set_u32(this.addr() + 0x6c, tables[1]);
}

fn construct(e: &mut Engine, this: Ptr, tables: [u32; 2], textures: u32) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00c0_4570,
        crate::shader::screen_quad::construct(e, crate::word_as(this))
    );
    set_tables(e, this, tables);
    typed_call!(
        nimain::FAMILY,
        0x00a9_0180,
        nimain::old_screen_space::element_array_set_size(e, this.byte_add(0x94), textures)
    );
    this
}

fn delete(e: &mut Engine, this: Ptr, flags: u32, tables: [u32; 2]) -> Ptr {
    set_tables(e, this, tables);
    delete_base(e, this, flags)
}

fn delete_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00c0_3a20, image_space::destroy(e, this));
    free_shader(e, this, flags, 0xd0)
}

fn free_shader(e: &mut Engine, this: Ptr, flags: u32, size: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), size)
        );
    }
    this
}

// Typed from 00b91b50
pub fn delete_shared(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_base(e, this, flags)
}

// Typed from 00b91b40
pub fn release_effect_shared(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_1b50, delete_shared(e, shader, flags))
}

const INTERFACE_VATS_SCANLINES_BLEND: [u32; 2] = [0x010a_ffc0, 0x010a_ffa0];

// Typed from 00b8bce0
pub fn construct_interface_vats_scanlines_blend(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, INTERFACE_VATS_SCANLINES_BLEND, 5)
}

// Typed from 00b8bd50
pub fn delete_interface_vats_scanlines_blend(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, INTERFACE_VATS_SCANLINES_BLEND)
}

// Typed from 00b8bd80
pub fn release_effect_interface_vats_scanlines_blend(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_bd50,
        delete_interface_vats_scanlines_blend(e, shader, flags)
    )
}

const SUNBEAMS: [u32; 2] = [0x010b_0198, 0x010b_0174];

// Typed from 00b8bea0
pub fn construct_sunbeams(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, SUNBEAMS, 2)
}

// Typed from 00b8bfa0
pub fn delete_sunbeams(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, SUNBEAMS)
}

// Typed from 00b8bfd0
pub fn release_effect_sunbeams(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_bfa0, delete_sunbeams(e, shader, flags))
}

const TV: [u32; 2] = [0x010b_0338, 0x010b_0318];

// Typed from 00b8c070
pub fn construct_tv(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, TV, 4)
}

const VOLUMETRIC_FOG: [u32; 2] = [0x010b_0518, 0x010b_04f4];

// Typed from 00b8d330
pub fn construct_volumetric_fog(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, VOLUMETRIC_FOG, 3)
}

const ALPHAMULT: [u32; 2] = [0x010b_06c0, 0x010b_06a0];

// Typed from 00b8d5b0
pub fn construct_alphamult(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, ALPHAMULT, 2)
}

// Typed from 00b8d6c0
pub fn delete_alphamult(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, ALPHAMULT)
}

// Typed from 00b8d6f0
pub fn release_effect_alphamult(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_d6c0, delete_alphamult(e, shader, flags))
}

const BLEND: [u32; 2] = [0x010b_0860, 0x010b_083c];

// Typed from 00b8d700
pub fn construct_blend(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLEND, 3)
}

// Typed from 00b8d810
pub fn delete_blend(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLEND)
}

// Typed from 00b8d840
pub fn release_effect_blend(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_d810, delete_blend(e, shader, flags))
}

const BLUR: [u32; 2] = [0x010b_0a00, 0x010b_09dc];

// Typed from 00b8d850
pub fn construct_blur(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR, 2)
}

// Typed from 00b8d950
pub fn delete_blur(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR)
}

// Typed from 00b8d980
pub fn release_effect_blur(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_d950, delete_blur(e, shader, flags))
}

const BLUR3: [u32; 2] = [0x010b_0b98, 0x010b_0b78];

// Typed from 00b8d990
pub fn construct_blur3(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR3, 2)
}

// Typed from 00b8daa0
pub fn delete_blur3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR3)
}

// Typed from 00b8dad0
pub fn release_effect_blur3(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_daa0, delete_blur3(e, shader, flags))
}

const BLUR5: [u32; 2] = [0x010b_0d40, 0x010b_0d1c];

// Typed from 00b8dae0
pub fn construct_blur5(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR5, 2)
}

// Typed from 00b8dbf0
pub fn delete_blur5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR5)
}

// Typed from 00b8dc20
pub fn release_effect_blur5(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_dbf0, delete_blur5(e, shader, flags))
}

const BLUR7: [u32; 2] = [0x010b_0ec0, 0x010b_0e9c];

// Typed from 00b8dc30
pub fn construct_blur7(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR7, 2)
}

// Typed from 00b8dd40
pub fn delete_blur7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR7)
}

// Typed from 00b8dd70
pub fn release_effect_blur7(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_dd40, delete_blur7(e, shader, flags))
}

const BLUR9: [u32; 2] = [0x010b_1040, 0x010b_101c];

// Typed from 00b8dd80
pub fn construct_blur9(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR9, 2)
}

// Typed from 00b8de90
pub fn delete_blur9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR9)
}

// Typed from 00b8dec0
pub fn release_effect_blur9(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_de90, delete_blur9(e, shader, flags))
}

const BLUR11: [u32; 2] = [0x010b_11c0, 0x010b_119c];

// Typed from 00b8ded0
pub fn construct_blur11(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR11, 2)
}

// Typed from 00b8dfe0
pub fn delete_blur11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR11)
}

// Typed from 00b8e010
pub fn release_effect_blur11(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_dfe0, delete_blur11(e, shader, flags))
}

const BLUR13: [u32; 2] = [0x010b_1340, 0x010b_1320];

// Typed from 00b8e020
pub fn construct_blur13(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR13, 2)
}

// Typed from 00b8e130
pub fn delete_blur13(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR13)
}

// Typed from 00b8e160
pub fn release_effect_blur13(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_e130, delete_blur13(e, shader, flags))
}

const BLUR15: [u32; 2] = [0x010b_14c0, 0x010b_14a0];

// Typed from 00b8e170
pub fn construct_blur15(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BLUR15, 2)
}

// Typed from 00b8e280
pub fn delete_blur15(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BLUR15)
}

// Typed from 00b8e2b0
pub fn release_effect_blur15(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_e280, delete_blur15(e, shader, flags))
}

const BRIGHTPASS_BLUR3: [u32; 2] = [0x010b_1640, 0x010b_1620];

// Typed from 00b8e2c0
pub fn construct_brightpass_blur3(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR3, 3)
}

// Typed from 00b8e420
pub fn delete_brightpass_blur3(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR3)
}

// Typed from 00b8e450
pub fn release_effect_brightpass_blur3(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_e420,
        delete_brightpass_blur3(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR5: [u32; 2] = [0x010b_17f8, 0x010b_17d8];

// Typed from 00b8e460
pub fn construct_brightpass_blur5(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR5, 3)
}

// Typed from 00b8e5c0
pub fn delete_brightpass_blur5(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR5)
}

// Typed from 00b8e5f0
pub fn release_effect_brightpass_blur5(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_e5c0,
        delete_brightpass_blur5(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR7: [u32; 2] = [0x010b_1980, 0x010b_1960];

// Typed from 00b8e600
pub fn construct_brightpass_blur7(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR7, 3)
}

// Typed from 00b8e760
pub fn delete_brightpass_blur7(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR7)
}

// Typed from 00b8e790
pub fn release_effect_brightpass_blur7(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_e760,
        delete_brightpass_blur7(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR9: [u32; 2] = [0x010b_1b08, 0x010b_1ae8];

// Typed from 00b8e7a0
pub fn construct_brightpass_blur9(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR9, 3)
}

// Typed from 00b8e900
pub fn delete_brightpass_blur9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR9)
}

// Typed from 00b8e930
pub fn release_effect_brightpass_blur9(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_e900,
        delete_brightpass_blur9(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR11: [u32; 2] = [0x010b_1c90, 0x010b_1c70];

// Typed from 00b8e940
pub fn construct_brightpass_blur11(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR11, 3)
}

// Typed from 00b8eaa0
pub fn delete_brightpass_blur11(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR11)
}

// Typed from 00b8ead0
pub fn release_effect_brightpass_blur11(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_eaa0,
        delete_brightpass_blur11(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR13: [u32; 2] = [0x010b_1e20, 0x010b_1dfc];

// Typed from 00b8eae0
pub fn construct_brightpass_blur13(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR13, 3)
}

// Typed from 00b8ec40
pub fn delete_brightpass_blur13(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR13)
}

// Typed from 00b8ec70
pub fn release_effect_brightpass_blur13(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_ec40,
        delete_brightpass_blur13(e, shader, flags)
    )
}

const BRIGHTPASS_BLUR15: [u32; 2] = [0x010b_1fb0, 0x010b_1f8c];

// Typed from 00b8ec80
pub fn construct_brightpass_blur15(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, BRIGHTPASS_BLUR15, 3)
}

// Typed from 00b8ede0
pub fn delete_brightpass_blur15(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, BRIGHTPASS_BLUR15)
}

// Typed from 00b8ee10
pub fn release_effect_brightpass_blur15(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_ede0,
        delete_brightpass_blur15(e, shader, flags)
    )
}

const CINEMATIC: [u32; 2] = [0x010b_2140, 0x010b_211c];

// Typed from 00b8ee20
pub fn construct_cinematic(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, CINEMATIC, 2)
}

// Typed from 00b8ef60
pub fn delete_cinematic(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, CINEMATIC)
}

// Typed from 00b8ef90
pub fn release_effect_cinematic(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_ef60, delete_cinematic(e, shader, flags))
}

const COPY: [u32; 2] = [0x010b_2a98, 0x010b_2a74];

// Typed from 00b8efa0
pub fn construct_copy(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, COPY, 2)
}

// Typed from 00b8f7a0
pub fn delete_copy(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, COPY)
}

// Typed from 00b8f7d0
pub fn release_effect_copy(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_f7a0, delete_copy(e, shader, flags))
}

const COPY_RENDER_TARGET1: [u32; 2] = [0x010b_2308, 0x010b_22e8];

// Typed from 00b8f010
pub fn construct_copy_render_target1(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, COPY_RENDER_TARGET1, 2)
}

// Typed from 00b8f120
pub fn delete_copy_render_target1(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, COPY_RENDER_TARGET1)
}

// Typed from 00b8f150
pub fn release_effect_copy_render_target1(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_f120,
        delete_copy_render_target1(e, shader, flags)
    )
}

const STENCILCOPY: [u32; 2] = [0x010b_2490, 0x010b_2470];

// Typed from 00b8f1b0
pub fn construct_stencilcopy(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, STENCILCOPY, 2)
}

// Typed from 00b8f2b0
pub fn delete_stencilcopy(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, STENCILCOPY)
}

// Typed from 00b8f2e0
pub fn release_effect_stencilcopy(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_f2b0, delete_stencilcopy(e, shader, flags))
}

const STENCILCOPY_NOTEX_NODEPTH: [u32; 2] = [0x010b_2610, 0x010b_25f0];

// Typed from 00b8f360
pub fn construct_stencilcopy_notex_nodepth(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, STENCILCOPY_NOTEX_NODEPTH, 1)
}

// Typed from 00b8f470
pub fn delete_stencilcopy_notex_nodepth(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, STENCILCOPY_NOTEX_NODEPTH)
}

// Typed from 00b8f4a0
pub fn release_effect_stencilcopy_notex_nodepth(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_f470,
        delete_stencilcopy_notex_nodepth(e, shader, flags)
    )
}

const NULL: [u32; 2] = [0x010b_27a8, 0x010b_2784];

// Typed from 00b8f520
pub fn construct_null(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, NULL, 1)
}

// Typed from 00b8f620
pub fn delete_null(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, NULL)
}

// Typed from 00b8f650
pub fn release_effect_null(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_f620, delete_null(e, shader, flags))
}

const RESTORE_EDRAM: [u32; 2] = [0x010b_2920, 0x010b_28fc];

// Typed from 00b8f660
pub fn construct_restore_edram(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, RESTORE_EDRAM, 3)
}

// Typed from 00b8f6d0
pub fn delete_restore_edram(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, RESTORE_EDRAM)
}

// Typed from 00b8f700
pub fn release_effect_restore_edram(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_f6d0, delete_restore_edram(e, shader, flags))
}

const DEPTH_OF_FIELD: [u32; 2] = [0x010b_2c10, 0x010b_2bec];

// Typed from 00b8f7e0
pub fn construct_depth_of_field(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, DEPTH_OF_FIELD, 4)
}

// Typed from 00b8f8f0
pub fn delete_depth_of_field(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, DEPTH_OF_FIELD)
}

// Typed from 00b8f920
pub fn release_effect_depth_of_field(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_f8f0, delete_depth_of_field(e, shader, flags))
}

const RADIAL_BLUR: [u32; 2] = [0x010b_2db0, 0x010b_2d8c];

// Typed from 00b8f930
pub fn construct_radial_blur(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, RADIAL_BLUR, 2)
}

// Typed from 00b8fa40
pub fn delete_radial_blur(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, RADIAL_BLUR)
}

// Typed from 00b8fa70
pub fn release_effect_radial_blur(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_fa40, delete_radial_blur(e, shader, flags))
}

const RADIAL_BLUR_MED: [u32; 2] = [0x010b_2f50, 0x010b_2f30];

// Typed from 00b8fa80
pub fn construct_radial_blur_med(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, RADIAL_BLUR_MED, 2)
}

// Typed from 00b8fba0
pub fn delete_radial_blur_med(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, RADIAL_BLUR_MED)
}

// Typed from 00b8fbd0
pub fn release_effect_radial_blur_med(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_fba0,
        delete_radial_blur_med(e, shader, flags)
    )
}

const RADIAL_BLUR_HIGH: [u32; 2] = [0x010b_30e0, 0x010b_30c0];

// Typed from 00b8fbe0
pub fn construct_radial_blur_high(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, RADIAL_BLUR_HIGH, 2)
}

// Typed from 00b8fd00
pub fn delete_radial_blur_high(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, RADIAL_BLUR_HIGH)
}

// Typed from 00b8fd30
pub fn release_effect_radial_blur_high(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_fd00,
        delete_radial_blur_high(e, shader, flags)
    )
}

const DEPTH_OF_FIELD_MASK: [u32; 2] = [0x010b_3268, 0x010b_3244];

// Typed from 00b8fd40
pub fn construct_depth_of_field_mask(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, DEPTH_OF_FIELD_MASK, 5)
}

// Typed from 00b8fe60
pub fn delete_depth_of_field_mask(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, DEPTH_OF_FIELD_MASK)
}

// Typed from 00b8fe90
pub fn release_effect_depth_of_field_mask(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b8_fe60,
        delete_depth_of_field_mask(e, shader, flags)
    )
}

const DOUBLEVIS: [u32; 2] = [0x010b_33f0, 0x010b_33cc];

// Typed from 00b8fea0
pub fn construct_doublevis(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, DOUBLEVIS, 3)
}

// Typed from 00b8ffb0
pub fn delete_doublevis(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, DOUBLEVIS)
}

// Typed from 00b8ffe0
pub fn release_effect_doublevis(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_ffb0, delete_doublevis(e, shader, flags))
}

const HDR_BLENDINSHADER: [u32; 2] = [0x010b_3598, 0x010b_3574];

// Typed from 00b8fff0
pub fn construct_hdr_blendinshader(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_BLENDINSHADER, 4)
}

// Typed from 00b90150
pub fn delete_hdr_blendinshader(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_BLENDINSHADER)
}

// Typed from 00b90180
pub fn release_effect_hdr_blendinshader(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_0150,
        delete_hdr_blendinshader(e, shader, flags)
    )
}

const HDR_BLENDINSHADER_CINEMATIC: [u32; 2] = [0x010b_37a8, 0x010b_3788];

// Typed from 00b90190
pub fn construct_hdr_blendinshader_cinematic(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_BLENDINSHADER_CINEMATIC, 4)
}

// Typed from 00b902f0
pub fn delete_hdr_blendinshader_cinematic(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_BLENDINSHADER_CINEMATIC)
}

// Typed from 00b90320
pub fn release_effect_hdr_blendinshader_cinematic(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_02f0,
        delete_hdr_blendinshader_cinematic(e, shader, flags)
    )
}

const HDR_BLENDINSHADER_CINEMATIC_ALPHAMASK: [u32; 2] = [0x010b_3958, 0x010b_3934];

// Typed from 00b90330
pub fn construct_hdr_blendinshader_cinematic_alphamask(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_BLENDINSHADER_CINEMATIC_ALPHAMASK, 4)
}

// Typed from 00b904e0
pub fn delete_hdr_blendinshader_cinematic_alphamask(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_BLENDINSHADER_CINEMATIC_ALPHAMASK)
}

// Typed from 00b90510
pub fn release_effect_hdr_blendinshader_cinematic_alphamask(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_04e0,
        delete_hdr_blendinshader_cinematic_alphamask(e, shader, flags)
    )
}

const HDR_BLUR: [u32; 2] = [0x010b_3af0, 0x010b_3ad0];

// Typed from 00b90520
pub fn construct_hdr_blur(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_BLUR, 2)
}

// Typed from 00b90670
pub fn delete_hdr_blur(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_BLUR)
}

// Typed from 00b906a0
pub fn release_effect_hdr_blur(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_0670, delete_hdr_blur(e, shader, flags))
}

const HDR_BRIGHTPASSFILTER: [u32; 2] = [0x010b_3c78, 0x010b_3c58];

// Typed from 00b906b0
pub fn construct_hdr_brightpassfilter(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_BRIGHTPASSFILTER, 2)
}

// Typed from 00b907f0
pub fn delete_hdr_brightpassfilter(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_BRIGHTPASSFILTER)
}

// Typed from 00b90820
pub fn release_effect_hdr_brightpassfilter(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_07f0,
        delete_hdr_brightpassfilter(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE16: [u32; 2] = [0x010b_3e18, 0x010b_3df4];

// Typed from 00b90830
pub fn construct_hdr_downsample16(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE16, 2)
}

// Typed from 00b90980
pub fn delete_hdr_downsample16(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE16)
}

// Typed from 00b909b0
pub fn release_effect_hdr_downsample16(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_0980,
        delete_hdr_downsample16(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE9: [u32; 2] = [0x010b_3fa8, 0x010b_3f88];

// Typed from 00b909c0
pub fn construct_hdr_downsample9(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE9, 2)
}

// Typed from 00b90b10
pub fn delete_hdr_downsample9(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE9)
}

// Typed from 00b90b40
pub fn release_effect_hdr_downsample9(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_0b10,
        delete_hdr_downsample9(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE4: [u32; 2] = [0x010b_4138, 0x010b_4114];

// Typed from 00b90b50
pub fn construct_hdr_downsample4(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE4, 2)
}

// Typed from 00b90ca0
pub fn delete_hdr_downsample4(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE4)
}

// Typed from 00b90cd0
pub fn release_effect_hdr_downsample4(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_0ca0,
        delete_hdr_downsample4(e, shader, flags)
    )
}

const HDR_LIGHTADAPT: [u32; 2] = [0x010b_42c8, 0x010b_42a4];

// Typed from 00b90ce0
pub fn construct_hdr_lightadapt(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_LIGHTADAPT, 3)
}

// Typed from 00b90e30
pub fn delete_hdr_lightadapt(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_LIGHTADAPT)
}

// Typed from 00b90e60
pub fn release_effect_hdr_lightadapt(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_0e30, delete_hdr_lightadapt(e, shader, flags))
}

const HDR_LUMCLAMP: [u32; 2] = [0x010b_4460, 0x010b_443c];

// Typed from 00b90e70
pub fn construct_hdr_lumclamp(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_LUMCLAMP, 2)
}

// Typed from 00b90fc0
pub fn delete_hdr_lumclamp(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_LUMCLAMP)
}

// Typed from 00b90ff0
pub fn release_effect_hdr_lumclamp(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_0fc0, delete_hdr_lumclamp(e, shader, flags))
}

const HDR_DOWNSAMPLE4_LIGHTADAPT: [u32; 2] = [0x010b_4600, 0x010b_45dc];

// Typed from 00b91000
pub fn construct_hdr_downsample4_lightadapt(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE4_LIGHTADAPT, 3)
}

// Typed from 00b91160
pub fn delete_hdr_downsample4_lightadapt(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE4_LIGHTADAPT)
}

// Typed from 00b91190
pub fn release_effect_hdr_downsample4_lightadapt(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1160,
        delete_hdr_downsample4_lightadapt(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE4_LUMCLAMP: [u32; 2] = [0x010b_47a0, 0x010b_477c];

// Typed from 00b911a0
pub fn construct_hdr_downsample4_lumclamp(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE4_LUMCLAMP, 2)
}

// Typed from 00b91300
pub fn delete_hdr_downsample4_lumclamp(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE4_LUMCLAMP)
}

// Typed from 00b91330
pub fn release_effect_hdr_downsample4_lumclamp(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1300,
        delete_hdr_downsample4_lumclamp(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE16_LIGHTADAPT: [u32; 2] = [0x010b_4938, 0x010b_4914];

// Typed from 00b91340
pub fn construct_hdr_downsample16_lightadapt(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE16_LIGHTADAPT, 3)
}

// Typed from 00b914a0
pub fn delete_hdr_downsample16_lightadapt(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE16_LIGHTADAPT)
}

// Typed from 00b914d0
pub fn release_effect_hdr_downsample16_lightadapt(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_14a0,
        delete_hdr_downsample16_lightadapt(e, shader, flags)
    )
}

const HDR_DOWNSAMPLE16_LUMCLAMP: [u32; 2] = [0x010b_4ad0, 0x010b_4aac];

// Typed from 00b914e0
pub fn construct_hdr_downsample16_lumclamp(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, HDR_DOWNSAMPLE16_LUMCLAMP, 2)
}

// Typed from 00b91640
pub fn delete_hdr_downsample16_lumclamp(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, HDR_DOWNSAMPLE16_LUMCLAMP)
}

// Typed from 00b91670
pub fn release_effect_hdr_downsample16_lumclamp(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1640,
        delete_hdr_downsample16_lumclamp(e, shader, flags)
    )
}

const INTERFACE_SCANLINES_BLEND: [u32; 2] = [0x010b_4c68, 0x010b_4c48];

// Typed from 00b91680
pub fn construct_interface_scanlines_blend(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, INTERFACE_SCANLINES_BLEND, 5)
}

// Typed from 00b91780
pub fn delete_interface_scanlines_blend(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, INTERFACE_SCANLINES_BLEND)
}

// Typed from 00b917b0
pub fn release_effect_interface_scanlines_blend(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1780,
        delete_interface_scanlines_blend(e, shader, flags)
    )
}

const MAP: [u32; 2] = [0x010b_4de8, 0x010b_4dc8];

// Typed from 00b917c0
pub fn construct_map(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, MAP, 2)
}

// Typed from 00b918c0
pub fn delete_map(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, MAP)
}

// Typed from 00b918f0
pub fn release_effect_map(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_18c0, delete_map(e, shader, flags))
}

const MENUBG: [u32; 2] = [0x010b_4f80, 0x010b_4f60];

// Typed from 00b91900
pub fn construct_menubg(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, MENUBG, 3)
}

// Typed from 00b91a00
pub fn delete_menubg(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, MENUBG)
}

// Typed from 00b91a30
pub fn release_effect_menubg(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_1a00, delete_menubg(e, shader, flags))
}

const INTERFACE_MENUUNPACK: [u32; 2] = [0x010b_5140, 0x010b_511c];

// Typed from 00b91a40
pub fn construct_interface_menuunpack(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, INTERFACE_MENUUNPACK, 2)
}

const MOTION_BLUR: [u32; 2] = [0x010b_52c0, 0x010b_52a0];

// Typed from 00b91b80
pub fn construct_motion_blur(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, MOTION_BLUR, 3)
}

// Typed from 00b91cb0
pub fn delete_motion_blur(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, MOTION_BLUR)
}

// Typed from 00b91ce0
pub fn release_effect_motion_blur(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_1cb0, delete_motion_blur(e, shader, flags))
}

const NOISE_SCROLL_AND_BLEND: [u32; 2] = [0x010b_5480, 0x010b_5460];

// Typed from 00b91cf0
pub fn construct_noise_scroll_and_blend(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, NOISE_SCROLL_AND_BLEND, 2)
}

// Typed from 00b91e00
pub fn delete_noise_scroll_and_blend(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, NOISE_SCROLL_AND_BLEND)
}

// Typed from 00b91e30
pub fn release_effect_noise_scroll_and_blend(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1e00,
        delete_noise_scroll_and_blend(e, shader, flags)
    )
}

const NOISE_NORMALMAP: [u32; 2] = [0x010b_5640, 0x010b_5620];

// Typed from 00b91e40
pub fn construct_noise_normalmap(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, NOISE_NORMALMAP, 2)
}

// Typed from 00b91f50
pub fn delete_noise_normalmap(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, NOISE_NORMALMAP)
}

// Typed from 00b91f80
pub fn release_effect_noise_normalmap(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_1f50,
        delete_noise_normalmap(e, shader, flags)
    )
}

const REFRACTION: [u32; 2] = [0x010b_57d0, 0x010b_57b0];

// Typed from 00b92180
pub fn construct_refraction(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, REFRACTION, 3)
}

// Typed from 00b92290
pub fn delete_refraction(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, REFRACTION)
}

// Typed from 00b922c0
pub fn release_effect_refraction(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_2290, delete_refraction(e, shader, flags))
}

const INTERFACE_VATS_SCAN: [u32; 2] = [0x010b_5b10, 0x010b_5af0];

// Typed from 00b92500
pub fn construct_interface_vats_scan(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, INTERFACE_VATS_SCAN, 5)
}

// Typed from 00b92570
pub fn delete_interface_vats_scan(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, INTERFACE_VATS_SCAN)
}

// Typed from 00b925a0
pub fn release_effect_interface_vats_scan(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2570,
        delete_interface_vats_scan(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_CLEAR_SIMULATION: [u32; 2] = [0x010b_5cb8, 0x010b_5c94];

// Typed from 00b92690
pub fn construct_water_displacement_clear_simulation(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_CLEAR_SIMULATION, 2)
}

// Typed from 00b927a0
pub fn delete_water_displacement_clear_simulation(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_CLEAR_SIMULATION)
}

// Typed from 00b927d0
pub fn release_effect_water_displacement_clear_simulation(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_27a0,
        delete_water_displacement_clear_simulation(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_TEX_OFFSET: [u32; 2] = [0x010b_5ea8, 0x010b_5e84];

// Typed from 00b927e0
pub fn construct_water_displacement_tex_offset(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_TEX_OFFSET, 2)
}

// Typed from 00b928f0
pub fn delete_water_displacement_tex_offset(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_TEX_OFFSET)
}

// Typed from 00b92920
pub fn release_effect_water_displacement_tex_offset(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_28f0,
        delete_water_displacement_tex_offset(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_WADING_RIPPLE: [u32; 2] = [0x010b_6048, 0x010b_6028];

// Typed from 00b92930
pub fn construct_water_displacement_wading_ripple(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_WADING_RIPPLE, 2)
}

// Typed from 00b92a40
pub fn delete_water_displacement_wading_ripple(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_WADING_RIPPLE)
}

// Typed from 00b92a70
pub fn release_effect_water_displacement_wading_ripple(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2a40,
        delete_water_displacement_wading_ripple(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_RAIN_RIPPLE: [u32; 2] = [0x010b_61f0, 0x010b_61d0];

// Typed from 00b92a80
pub fn construct_water_displacement_rain_ripple(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_RAIN_RIPPLE, 2)
}

// Typed from 00b92b90
pub fn delete_water_displacement_rain_ripple(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_RAIN_RIPPLE)
}

// Typed from 00b92bc0
pub fn release_effect_water_displacement_rain_ripple(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2b90,
        delete_water_displacement_rain_ripple(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_WADING_HEIGHTMAP: [u32; 2] = [0x010b_6398, 0x010b_6374];

// Typed from 00b92bd0
pub fn construct_water_displacement_wading_heightmap(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_WADING_HEIGHTMAP, 2)
}

// Typed from 00b92ce0
pub fn delete_water_displacement_wading_heightmap(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_WADING_HEIGHTMAP)
}

// Typed from 00b92d10
pub fn release_effect_water_displacement_wading_heightmap(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2ce0,
        delete_water_displacement_wading_heightmap(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_RAIN_HEIGHTMAP: [u32; 2] = [0x010b_6548, 0x010b_6524];

// Typed from 00b92d90
pub fn construct_water_displacement_rain_heightmap(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_RAIN_HEIGHTMAP, 2)
}

// Typed from 00b92ea0
pub fn delete_water_displacement_rain_heightmap(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_RAIN_HEIGHTMAP)
}

// Typed from 00b92ed0
pub fn release_effect_water_displacement_rain_heightmap(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2ea0,
        delete_water_displacement_rain_heightmap(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_BLEND_HEIGHTMAPS: [u32; 2] = [0x010b_66f0, 0x010b_66cc];

// Typed from 00b92ee0
pub fn construct_water_displacement_blend_heightmaps(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_BLEND_HEIGHTMAPS, 3)
}

// Typed from 00b92ff0
pub fn delete_water_displacement_blend_heightmaps(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_BLEND_HEIGHTMAPS)
}

// Typed from 00b93020
pub fn release_effect_water_displacement_blend_heightmaps(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_2ff0,
        delete_water_displacement_blend_heightmaps(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_SMOOTH_HEIGHTMAP: [u32; 2] = [0x010b_68a0, 0x010b_687c];

// Typed from 00b93030
pub fn construct_water_displacement_smooth_heightmap(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_SMOOTH_HEIGHTMAP, 2)
}

// Typed from 00b93140
pub fn delete_water_displacement_smooth_heightmap(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_SMOOTH_HEIGHTMAP)
}

// Typed from 00b93170
pub fn release_effect_water_displacement_smooth_heightmap(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3140,
        delete_water_displacement_smooth_heightmap(e, shader, flags)
    )
}

const WATER_DISPLACEMENT_NORMALS: [u32; 2] = [0x010b_6a40, 0x010b_6a20];

// Typed from 00b93180
pub fn construct_water_displacement_normals(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_DISPLACEMENT_NORMALS, 2)
}

// Typed from 00b93290
pub fn delete_water_displacement_normals(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_DISPLACEMENT_NORMALS)
}

// Typed from 00b932c0
pub fn release_effect_water_displacement_normals(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3290,
        delete_water_displacement_normals(e, shader, flags)
    )
}

const WATER_FFT_WATER_SPECTRUM: [u32; 2] = [0x010b_6bd8, 0x010b_6bb8];

// Typed from 00b932d0
pub fn construct_water_fft_water_spectrum(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_WATER_SPECTRUM, 3)
}

// Typed from 00b933e0
pub fn delete_water_fft_water_spectrum(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_WATER_SPECTRUM)
}

// Typed from 00b93410
pub fn release_effect_water_fft_water_spectrum(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_33e0,
        delete_water_fft_water_spectrum(e, shader, flags)
    )
}

const WATER_FFT_HORIZONTAL_BUTTERFLY: [u32; 2] = [0x010b_6d90, 0x010b_6d70];

// Typed from 00b93600
pub fn construct_water_fft_horizontal_butterfly(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_HORIZONTAL_BUTTERFLY, 4)
}

// Typed from 00b93710
pub fn delete_water_fft_horizontal_butterfly(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_HORIZONTAL_BUTTERFLY)
}

// Typed from 00b93740
pub fn release_effect_water_fft_horizontal_butterfly(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3710,
        delete_water_fft_horizontal_butterfly(e, shader, flags)
    )
}

const WATER_FFT_VERTICAL_BUTTERFLY: [u32; 2] = [0x010b_6f38, 0x010b_6f14];

// Typed from 00b93950
pub fn construct_water_fft_vertical_butterfly(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_VERTICAL_BUTTERFLY, 4)
}

// Typed from 00b93a60
pub fn delete_water_fft_vertical_butterfly(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_VERTICAL_BUTTERFLY)
}

// Typed from 00b93a90
pub fn release_effect_water_fft_vertical_butterfly(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3a60,
        delete_water_fft_vertical_butterfly(e, shader, flags)
    )
}

const WATER_FFT_HORIZONTAL_SCRAMBLE: [u32; 2] = [0x010b_70d8, 0x010b_70b8];

// Typed from 00b93aa0
pub fn construct_water_fft_horizontal_scramble(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_HORIZONTAL_SCRAMBLE, 4)
}

// Typed from 00b93bb0
pub fn delete_water_fft_horizontal_scramble(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_HORIZONTAL_SCRAMBLE)
}

// Typed from 00b93be0
pub fn release_effect_water_fft_horizontal_scramble(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3bb0,
        delete_water_fft_horizontal_scramble(e, shader, flags)
    )
}

const WATER_FFT_VERTICAL_SCRAMBLE: [u32; 2] = [0x010b_7278, 0x010b_7258];

// Typed from 00b93bf0
pub fn construct_water_fft_vertical_scramble(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_VERTICAL_SCRAMBLE, 4)
}

// Typed from 00b93d00
pub fn delete_water_fft_vertical_scramble(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_VERTICAL_SCRAMBLE)
}

// Typed from 00b93d30
pub fn release_effect_water_fft_vertical_scramble(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3d00,
        delete_water_fft_vertical_scramble(e, shader, flags)
    )
}

const WATER_FFT_NORMALS: [u32; 2] = [0x010b_7418, 0x010b_73f4];

// Typed from 00b93d40
pub fn construct_water_fft_normals(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_NORMALS, 2)
}

// Typed from 00b93e50
pub fn delete_water_fft_normals(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_NORMALS)
}

// Typed from 00b93e80
pub fn release_effect_water_fft_normals(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3e50,
        delete_water_fft_normals(e, shader, flags)
    )
}

const WATER_FFT_FILTER: [u32; 2] = [0x010b_7598, 0x010b_7578];

// Typed from 00b93e90
pub fn construct_water_fft_filter(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_FILTER, 2)
}

// Typed from 00b93fa0
pub fn delete_water_fft_filter(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_FILTER)
}

// Typed from 00b93fd0
pub fn release_effect_water_fft_filter(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_3fa0,
        delete_water_fft_filter(e, shader, flags)
    )
}

const WATER_FFT_DISPLAY_NORMALS: [u32; 2] = [0x010b_7720, 0x010b_7700];

// Typed from 00b93fe0
pub fn construct_water_fft_display_normals(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_DISPLAY_NORMALS, 2)
}

// Typed from 00b940f0
pub fn delete_water_fft_display_normals(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_DISPLAY_NORMALS)
}

// Typed from 00b94120
pub fn release_effect_water_fft_display_normals(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_40f0,
        delete_water_fft_display_normals(e, shader, flags)
    )
}

const WATER_FFT_DISPLAY_HIGHW: [u32; 2] = [0x010b_78b8, 0x010b_7898];

// Typed from 00b94130
pub fn construct_water_fft_display_highw(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_DISPLAY_HIGHW, 2)
}

// Typed from 00b94240
pub fn delete_water_fft_display_highw(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_DISPLAY_HIGHW)
}

// Typed from 00b94270
pub fn release_effect_water_fft_display_highw(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_4240,
        delete_water_fft_display_highw(e, shader, flags)
    )
}

const WATER_FFT_DISPLAY_AMPLITUDE: [u32; 2] = [0x010b_7a50, 0x010b_7a2c];

// Typed from 00b94280
pub fn construct_water_fft_display_amplitude(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_DISPLAY_AMPLITUDE, 2)
}

// Typed from 00b94390
pub fn delete_water_fft_display_amplitude(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_DISPLAY_AMPLITUDE)
}

// Typed from 00b943c0
pub fn release_effect_water_fft_display_amplitude(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_4390,
        delete_water_fft_display_amplitude(e, shader, flags)
    )
}

const WATER_FFT_DISPLAY_WATER_HEIGHT: [u32; 2] = [0x010b_7bf0, 0x010b_7bcc];

// Typed from 00b943d0
pub fn construct_water_fft_display_water_height(e: &mut Engine, this: Ptr) -> Ptr {
    construct(e, this, WATER_FFT_DISPLAY_WATER_HEIGHT, 2)
}

// Typed from 00b944e0
pub fn delete_water_fft_display_water_height(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete(e, this, flags, WATER_FFT_DISPLAY_WATER_HEIGHT)
}

// Typed from 00b94510
pub fn release_effect_water_fft_display_water_height(
    e: &mut Engine,
    effect: Ptr,
    flags: u32,
) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(
        FAMILY,
        0x00b9_44e0,
        delete_water_fft_display_water_height(e, shader, flags)
    )
}

const MASK_TABLES: [u32; 2] = [0x010b_5978, 0x010b_5954];

// Typed from 00b922d0
pub fn construct_mask(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00c0_4570,
        crate::shader::screen_quad::construct(e, crate::word_as(this))
    );
    set_tables(e, this, MASK_TABLES);
    let slot = this.addr() + 0xd0;
    e.mem.set_u32(slot, 0);
    typed_call!(
        nimain::FAMILY,
        0x00a9_0180,
        nimain::old_screen_space::element_array_set_size(e, this.byte_add(0x94), 2)
    );
    let object = e.global::<u32>(0x011f_9520);
    assign_pointer(e, slot, object);
    this
}

// Typed from 00b92450
pub fn destroy_mask(e: &mut Engine, this: Ptr) {
    set_tables(e, this, MASK_TABLES);
    let held = e.mem.u32(this.addr() + 0xd0);
    if held != 0 {
        release_reference(e, held);
    }
    typed_call!(FAMILY, 0x00c0_3a20, image_space::destroy(e, this));
}

// Typed from 00b8d4d0
pub fn destroy_volumetric_fog(e: &mut Engine, this: Ptr) {
    set_tables(e, this, [0x010b_0518, 0x010b_04f4]);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_3d10,
        crate::shader::accumulator_passes::return_fog_texture(e, crate::word_as(this))
    );
    let textures = e.mem.u32(this.addr() + 0x98);
    if e.mem.u32(textures + 8) != 0 {
        let third = e.mem.u32(textures + 8);
        if third != 0 {
            typed_call!(
                scene::FAMILY,
                0x00ba_3a00,
                scene::frame::image_space_texture_destruct(e, Ptr::new(third))
            );
            e.call(0x00aa_4060, &args![0x011f_6238u32, third]);
        }
        e.with_stack(4, |e, empty| {
            e.mem.set_u32(empty.addr(), 0);
            typed_call!(
                scene::FAMILY,
                0x00ba_3aa0,
                scene::frame::texture_array_set_at(e, this.byte_add(0x94), 2, empty)
            );
        });
    }
    typed_call!(FAMILY, 0x00c0_3a20, image_space::destroy(e, this));
}

// Typed from 00b924d0
pub fn delete_mask(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b9_2450, destroy_mask(e, this));
    free_shader(e, this, flags, 0xd4)
}

// Typed from 00b92440
pub fn release_effect_mask(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b9_24d0, delete_mask(e, shader, flags))
}

// Typed from 00b8d580
pub fn delete_volumetric_fog(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00b8_d4d0, destroy_volumetric_fog(e, this));
    free_shader(e, this, flags, 0xd0)
}

// Typed from 00b8d430
pub fn release_effect_volumetric_fog(e: &mut Engine, effect: Ptr, flags: u32) -> Ptr {
    let shader = Ptr::new(effect.addr().wrapping_sub(0x6c));
    typed_call!(FAMILY, 0x00b8_d580, delete_volumetric_fog(e, shader, flags))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b9_22d0,construct_mask(Ptr)->Ptr),
        entry!(0x00b9_2450, destroy_mask(Ptr)),
        entry!(0x00b9_24d0,delete_mask(Ptr,u32)->Ptr),
        entry!(0x00b9_2440,release_effect_mask(Ptr,u32)->Ptr),
        entry!(0x00b8_d4d0, destroy_volumetric_fog(Ptr)),
        entry!(0x00b8_d580,delete_volumetric_fog(Ptr,u32)->Ptr),
        entry!(0x00b8_d430,release_effect_volumetric_fog(Ptr,u32)->Ptr),
        entry!(0x00b9_1b40, release_effect_shared(Ptr, u32) -> Ptr),
        entry!(0x00b8_bd80, release_effect_interface_vats_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_bfd0, release_effect_sunbeams(Ptr, u32) -> Ptr),
        entry!(0x00b8_d6f0, release_effect_alphamult(Ptr, u32) -> Ptr),
        entry!(0x00b8_d840, release_effect_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_d980, release_effect_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_dad0, release_effect_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_dc20, release_effect_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_dd70, release_effect_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_dec0, release_effect_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_e010, release_effect_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_e160, release_effect_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_e2b0, release_effect_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_e450, release_effect_brightpass_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_e5f0, release_effect_brightpass_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_e790, release_effect_brightpass_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_e930, release_effect_brightpass_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_ead0, release_effect_brightpass_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_ec70, release_effect_brightpass_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_ee10, release_effect_brightpass_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_ef90, release_effect_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b8_f7d0, release_effect_copy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f150, release_effect_copy_render_target1(Ptr, u32) -> Ptr),
        entry!(0x00b8_f2e0, release_effect_stencilcopy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f4a0, release_effect_stencilcopy_notex_nodepth(Ptr, u32) -> Ptr),
        entry!(0x00b8_f650, release_effect_null(Ptr, u32) -> Ptr),
        entry!(0x00b8_f700, release_effect_restore_edram(Ptr, u32) -> Ptr),
        entry!(0x00b8_f920, release_effect_depth_of_field(Ptr, u32) -> Ptr),
        entry!(0x00b8_fa70, release_effect_radial_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_fbd0, release_effect_radial_blur_med(Ptr, u32) -> Ptr),
        entry!(0x00b8_fd30, release_effect_radial_blur_high(Ptr, u32) -> Ptr),
        entry!(0x00b8_fe90, release_effect_depth_of_field_mask(Ptr, u32) -> Ptr),
        entry!(0x00b8_ffe0, release_effect_doublevis(Ptr, u32) -> Ptr),
        entry!(0x00b9_0180, release_effect_hdr_blendinshader(Ptr, u32) -> Ptr),
        entry!(0x00b9_0320, release_effect_hdr_blendinshader_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b9_0510, release_effect_hdr_blendinshader_cinematic_alphamask(Ptr, u32) -> Ptr),
        entry!(0x00b9_06a0, release_effect_hdr_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_0820, release_effect_hdr_brightpassfilter(Ptr, u32) -> Ptr),
        entry!(0x00b9_09b0, release_effect_hdr_downsample16(Ptr, u32) -> Ptr),
        entry!(0x00b9_0b40, release_effect_hdr_downsample9(Ptr, u32) -> Ptr),
        entry!(0x00b9_0cd0, release_effect_hdr_downsample4(Ptr, u32) -> Ptr),
        entry!(0x00b9_0e60, release_effect_hdr_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_0ff0, release_effect_hdr_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1190, release_effect_hdr_downsample4_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_1330, release_effect_hdr_downsample4_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_14d0, release_effect_hdr_downsample16_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_1670, release_effect_hdr_downsample16_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_17b0, release_effect_interface_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_18f0, release_effect_map(Ptr, u32) -> Ptr),
        entry!(0x00b9_1a30, release_effect_menubg(Ptr, u32) -> Ptr),
        entry!(0x00b9_1ce0, release_effect_motion_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_1e30, release_effect_noise_scroll_and_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_1f80, release_effect_noise_normalmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_22c0, release_effect_refraction(Ptr, u32) -> Ptr),
        entry!(0x00b9_25a0, release_effect_interface_vats_scan(Ptr, u32) -> Ptr),
        entry!(0x00b9_27d0, release_effect_water_displacement_clear_simulation(Ptr, u32) -> Ptr),
        entry!(0x00b9_2920, release_effect_water_displacement_tex_offset(Ptr, u32) -> Ptr),
        entry!(0x00b9_2a70, release_effect_water_displacement_wading_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2bc0, release_effect_water_displacement_rain_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2d10, release_effect_water_displacement_wading_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2ed0, release_effect_water_displacement_rain_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_3020, release_effect_water_displacement_blend_heightmaps(Ptr, u32) -> Ptr),
        entry!(0x00b9_3170, release_effect_water_displacement_smooth_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_32c0, release_effect_water_displacement_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_3410, release_effect_water_fft_water_spectrum(Ptr, u32) -> Ptr),
        entry!(0x00b9_3740, release_effect_water_fft_horizontal_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3a90, release_effect_water_fft_vertical_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3be0, release_effect_water_fft_horizontal_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3d30, release_effect_water_fft_vertical_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3e80, release_effect_water_fft_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_3fd0, release_effect_water_fft_filter(Ptr, u32) -> Ptr),
        entry!(0x00b9_4120, release_effect_water_fft_display_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_4270, release_effect_water_fft_display_highw(Ptr, u32) -> Ptr),
        entry!(0x00b9_43c0, release_effect_water_fft_display_amplitude(Ptr, u32) -> Ptr),
        entry!(0x00b9_4510, release_effect_water_fft_display_water_height(Ptr, u32) -> Ptr),
        entry!(0x00b9_1b50, delete_shared(Ptr, u32) -> Ptr),
        entry!(0x00b8_bce0, construct_interface_vats_scanlines_blend(Ptr) -> Ptr),
        entry!(0x00b8_bd50, delete_interface_vats_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_bea0, construct_sunbeams(Ptr) -> Ptr),
        entry!(0x00b8_bfa0, delete_sunbeams(Ptr, u32) -> Ptr),
        entry!(0x00b8_c070, construct_tv(Ptr) -> Ptr),
        entry!(0x00b8_d330, construct_volumetric_fog(Ptr) -> Ptr),
        entry!(0x00b8_d5b0, construct_alphamult(Ptr) -> Ptr),
        entry!(0x00b8_d6c0, delete_alphamult(Ptr, u32) -> Ptr),
        entry!(0x00b8_d700, construct_blend(Ptr) -> Ptr),
        entry!(0x00b8_d810, delete_blend(Ptr, u32) -> Ptr),
        entry!(0x00b8_d850, construct_blur(Ptr) -> Ptr),
        entry!(0x00b8_d950, delete_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_d990, construct_blur3(Ptr) -> Ptr),
        entry!(0x00b8_daa0, delete_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_dae0, construct_blur5(Ptr) -> Ptr),
        entry!(0x00b8_dbf0, delete_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_dc30, construct_blur7(Ptr) -> Ptr),
        entry!(0x00b8_dd40, delete_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_dd80, construct_blur9(Ptr) -> Ptr),
        entry!(0x00b8_de90, delete_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_ded0, construct_blur11(Ptr) -> Ptr),
        entry!(0x00b8_dfe0, delete_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_e020, construct_blur13(Ptr) -> Ptr),
        entry!(0x00b8_e130, delete_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_e170, construct_blur15(Ptr) -> Ptr),
        entry!(0x00b8_e280, delete_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_e2c0, construct_brightpass_blur3(Ptr) -> Ptr),
        entry!(0x00b8_e420, delete_brightpass_blur3(Ptr, u32) -> Ptr),
        entry!(0x00b8_e460, construct_brightpass_blur5(Ptr) -> Ptr),
        entry!(0x00b8_e5c0, delete_brightpass_blur5(Ptr, u32) -> Ptr),
        entry!(0x00b8_e600, construct_brightpass_blur7(Ptr) -> Ptr),
        entry!(0x00b8_e760, delete_brightpass_blur7(Ptr, u32) -> Ptr),
        entry!(0x00b8_e7a0, construct_brightpass_blur9(Ptr) -> Ptr),
        entry!(0x00b8_e900, delete_brightpass_blur9(Ptr, u32) -> Ptr),
        entry!(0x00b8_e940, construct_brightpass_blur11(Ptr) -> Ptr),
        entry!(0x00b8_eaa0, delete_brightpass_blur11(Ptr, u32) -> Ptr),
        entry!(0x00b8_eae0, construct_brightpass_blur13(Ptr) -> Ptr),
        entry!(0x00b8_ec40, delete_brightpass_blur13(Ptr, u32) -> Ptr),
        entry!(0x00b8_ec80, construct_brightpass_blur15(Ptr) -> Ptr),
        entry!(0x00b8_ede0, delete_brightpass_blur15(Ptr, u32) -> Ptr),
        entry!(0x00b8_ee20, construct_cinematic(Ptr) -> Ptr),
        entry!(0x00b8_ef60, delete_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b8_efa0, construct_copy(Ptr) -> Ptr),
        entry!(0x00b8_f7a0, delete_copy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f010, construct_copy_render_target1(Ptr) -> Ptr),
        entry!(0x00b8_f120, delete_copy_render_target1(Ptr, u32) -> Ptr),
        entry!(0x00b8_f1b0, construct_stencilcopy(Ptr) -> Ptr),
        entry!(0x00b8_f2b0, delete_stencilcopy(Ptr, u32) -> Ptr),
        entry!(0x00b8_f360, construct_stencilcopy_notex_nodepth(Ptr) -> Ptr),
        entry!(0x00b8_f470, delete_stencilcopy_notex_nodepth(Ptr, u32) -> Ptr),
        entry!(0x00b8_f520, construct_null(Ptr) -> Ptr),
        entry!(0x00b8_f620, delete_null(Ptr, u32) -> Ptr),
        entry!(0x00b8_f660, construct_restore_edram(Ptr) -> Ptr),
        entry!(0x00b8_f6d0, delete_restore_edram(Ptr, u32) -> Ptr),
        entry!(0x00b8_f7e0, construct_depth_of_field(Ptr) -> Ptr),
        entry!(0x00b8_f8f0, delete_depth_of_field(Ptr, u32) -> Ptr),
        entry!(0x00b8_f930, construct_radial_blur(Ptr) -> Ptr),
        entry!(0x00b8_fa40, delete_radial_blur(Ptr, u32) -> Ptr),
        entry!(0x00b8_fa80, construct_radial_blur_med(Ptr) -> Ptr),
        entry!(0x00b8_fba0, delete_radial_blur_med(Ptr, u32) -> Ptr),
        entry!(0x00b8_fbe0, construct_radial_blur_high(Ptr) -> Ptr),
        entry!(0x00b8_fd00, delete_radial_blur_high(Ptr, u32) -> Ptr),
        entry!(0x00b8_fd40, construct_depth_of_field_mask(Ptr) -> Ptr),
        entry!(0x00b8_fe60, delete_depth_of_field_mask(Ptr, u32) -> Ptr),
        entry!(0x00b8_fea0, construct_doublevis(Ptr) -> Ptr),
        entry!(0x00b8_ffb0, delete_doublevis(Ptr, u32) -> Ptr),
        entry!(0x00b8_fff0, construct_hdr_blendinshader(Ptr) -> Ptr),
        entry!(0x00b9_0150, delete_hdr_blendinshader(Ptr, u32) -> Ptr),
        entry!(0x00b9_0190, construct_hdr_blendinshader_cinematic(Ptr) -> Ptr),
        entry!(0x00b9_02f0, delete_hdr_blendinshader_cinematic(Ptr, u32) -> Ptr),
        entry!(0x00b9_0330, construct_hdr_blendinshader_cinematic_alphamask(Ptr) -> Ptr),
        entry!(0x00b9_04e0, delete_hdr_blendinshader_cinematic_alphamask(Ptr, u32) -> Ptr),
        entry!(0x00b9_0520, construct_hdr_blur(Ptr) -> Ptr),
        entry!(0x00b9_0670, delete_hdr_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_06b0, construct_hdr_brightpassfilter(Ptr) -> Ptr),
        entry!(0x00b9_07f0, delete_hdr_brightpassfilter(Ptr, u32) -> Ptr),
        entry!(0x00b9_0830, construct_hdr_downsample16(Ptr) -> Ptr),
        entry!(0x00b9_0980, delete_hdr_downsample16(Ptr, u32) -> Ptr),
        entry!(0x00b9_09c0, construct_hdr_downsample9(Ptr) -> Ptr),
        entry!(0x00b9_0b10, delete_hdr_downsample9(Ptr, u32) -> Ptr),
        entry!(0x00b9_0b50, construct_hdr_downsample4(Ptr) -> Ptr),
        entry!(0x00b9_0ca0, delete_hdr_downsample4(Ptr, u32) -> Ptr),
        entry!(0x00b9_0ce0, construct_hdr_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_0e30, delete_hdr_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_0e70, construct_hdr_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_0fc0, delete_hdr_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1000, construct_hdr_downsample4_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_1160, delete_hdr_downsample4_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_11a0, construct_hdr_downsample4_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_1300, delete_hdr_downsample4_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1340, construct_hdr_downsample16_lightadapt(Ptr) -> Ptr),
        entry!(0x00b9_14a0, delete_hdr_downsample16_lightadapt(Ptr, u32) -> Ptr),
        entry!(0x00b9_14e0, construct_hdr_downsample16_lumclamp(Ptr) -> Ptr),
        entry!(0x00b9_1640, delete_hdr_downsample16_lumclamp(Ptr, u32) -> Ptr),
        entry!(0x00b9_1680, construct_interface_scanlines_blend(Ptr) -> Ptr),
        entry!(0x00b9_1780, delete_interface_scanlines_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_17c0, construct_map(Ptr) -> Ptr),
        entry!(0x00b9_18c0, delete_map(Ptr, u32) -> Ptr),
        entry!(0x00b9_1900, construct_menubg(Ptr) -> Ptr),
        entry!(0x00b9_1a00, delete_menubg(Ptr, u32) -> Ptr),
        entry!(0x00b9_1a40, construct_interface_menuunpack(Ptr) -> Ptr),
        entry!(0x00b9_1b80, construct_motion_blur(Ptr) -> Ptr),
        entry!(0x00b9_1cb0, delete_motion_blur(Ptr, u32) -> Ptr),
        entry!(0x00b9_1cf0, construct_noise_scroll_and_blend(Ptr) -> Ptr),
        entry!(0x00b9_1e00, delete_noise_scroll_and_blend(Ptr, u32) -> Ptr),
        entry!(0x00b9_1e40, construct_noise_normalmap(Ptr) -> Ptr),
        entry!(0x00b9_1f50, delete_noise_normalmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2180, construct_refraction(Ptr) -> Ptr),
        entry!(0x00b9_2290, delete_refraction(Ptr, u32) -> Ptr),
        entry!(0x00b9_2500, construct_interface_vats_scan(Ptr) -> Ptr),
        entry!(0x00b9_2570, delete_interface_vats_scan(Ptr, u32) -> Ptr),
        entry!(0x00b9_2690, construct_water_displacement_clear_simulation(Ptr) -> Ptr),
        entry!(0x00b9_27a0, delete_water_displacement_clear_simulation(Ptr, u32) -> Ptr),
        entry!(0x00b9_27e0, construct_water_displacement_tex_offset(Ptr) -> Ptr),
        entry!(0x00b9_28f0, delete_water_displacement_tex_offset(Ptr, u32) -> Ptr),
        entry!(0x00b9_2930, construct_water_displacement_wading_ripple(Ptr) -> Ptr),
        entry!(0x00b9_2a40, delete_water_displacement_wading_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2a80, construct_water_displacement_rain_ripple(Ptr) -> Ptr),
        entry!(0x00b9_2b90, delete_water_displacement_rain_ripple(Ptr, u32) -> Ptr),
        entry!(0x00b9_2bd0, construct_water_displacement_wading_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_2ce0, delete_water_displacement_wading_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2d90, construct_water_displacement_rain_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_2ea0, delete_water_displacement_rain_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_2ee0, construct_water_displacement_blend_heightmaps(Ptr) -> Ptr),
        entry!(0x00b9_2ff0, delete_water_displacement_blend_heightmaps(Ptr, u32) -> Ptr),
        entry!(0x00b9_3030, construct_water_displacement_smooth_heightmap(Ptr) -> Ptr),
        entry!(0x00b9_3140, delete_water_displacement_smooth_heightmap(Ptr, u32) -> Ptr),
        entry!(0x00b9_3180, construct_water_displacement_normals(Ptr) -> Ptr),
        entry!(0x00b9_3290, delete_water_displacement_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_32d0, construct_water_fft_water_spectrum(Ptr) -> Ptr),
        entry!(0x00b9_33e0, delete_water_fft_water_spectrum(Ptr, u32) -> Ptr),
        entry!(0x00b9_3600, construct_water_fft_horizontal_butterfly(Ptr) -> Ptr),
        entry!(0x00b9_3710, delete_water_fft_horizontal_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3950, construct_water_fft_vertical_butterfly(Ptr) -> Ptr),
        entry!(0x00b9_3a60, delete_water_fft_vertical_butterfly(Ptr, u32) -> Ptr),
        entry!(0x00b9_3aa0, construct_water_fft_horizontal_scramble(Ptr) -> Ptr),
        entry!(0x00b9_3bb0, delete_water_fft_horizontal_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3bf0, construct_water_fft_vertical_scramble(Ptr) -> Ptr),
        entry!(0x00b9_3d00, delete_water_fft_vertical_scramble(Ptr, u32) -> Ptr),
        entry!(0x00b9_3d40, construct_water_fft_normals(Ptr) -> Ptr),
        entry!(0x00b9_3e50, delete_water_fft_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_3e90, construct_water_fft_filter(Ptr) -> Ptr),
        entry!(0x00b9_3fa0, delete_water_fft_filter(Ptr, u32) -> Ptr),
        entry!(0x00b9_3fe0, construct_water_fft_display_normals(Ptr) -> Ptr),
        entry!(0x00b9_40f0, delete_water_fft_display_normals(Ptr, u32) -> Ptr),
        entry!(0x00b9_4130, construct_water_fft_display_highw(Ptr) -> Ptr),
        entry!(0x00b9_4240, delete_water_fft_display_highw(Ptr, u32) -> Ptr),
        entry!(0x00b9_4280, construct_water_fft_display_amplitude(Ptr) -> Ptr),
        entry!(0x00b9_4390, delete_water_fft_display_amplitude(Ptr, u32) -> Ptr),
        entry!(0x00b9_43d0, construct_water_fft_display_water_height(Ptr) -> Ptr),
        entry!(0x00b9_44e0, delete_water_fft_display_water_height(Ptr, u32) -> Ptr),
    ]
}
