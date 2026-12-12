//! Havok type-info callbacks used to finish objects read from a packfile.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

const NOT_FINISHING: u32 = 0;
const FINISH_MEMBER: u32 = 0x00cb_0a70;

fn install(e: &mut Engine, object: Ptr, vtable: u32) {
    if !object.is_null() {
        e.mem.set_u32(object.addr(), vtable);
    }
}

fn construct(e: &mut Engine, object: Ptr, flag: u32, target: u32) {
    match target {
        0x00ce_25f0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00ce_25f0,
                super::fields::write_u32_00ce25f0(e, object, flag)
            );
        }
        0x00d4_9c40 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_9c40,
                super::fields::write_u32_00d49c40(e, object, flag)
            );
        }
        0x00d4_a170 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_a170,
                super::fields::write_u32_00d4a170(e, object, flag)
            );
        }
        0x00d4_b3b0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_b3b0,
                super::fields::write_u32_00d4b3b0(e, object, flag)
            );
        }
        0x00e3_f510 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_f510,
                super::fields::write_u32_00e3f510(e, object, flag)
            );
        }
        0x00e4_0ca0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_0ca0,
                super::fields::constructor_00e40ca0(e, object, flag)
            );
        }
        _ => {
            e.call(target, &args![object, flag]);
        }
    }
}

fn finish_at(e: &mut Engine, object: Ptr, flag: u32, offset: u32, target: u32) {
    if !object.is_null() {
        let member = object.addr().wrapping_add(offset);
        construct(e, Ptr::new(member), flag, target);
    }
}

fn finish_member(e: &mut Engine, object: Ptr, flag: u32, vtable: u32, offset: u32, target: u32) {
    install(e, object, vtable);
    finish_at(e, object, flag, offset, target);
}

fn finish_referenced(e: &mut Engine, object: Ptr, vtable: u32) {
    const REFERENCE_COUNT: u32 = 6;
    if !object.is_null() {
        e.mem.set_u16(object.addr() + REFERENCE_COUNT, 1);
        e.mem.set_u32(object.addr(), vtable);
    }
}

fn probe(e: &mut Engine, size: u32, constructor: u32, fixed: Option<u32>) -> u32 {
    e.with_stack(size, |e, record| {
        construct(e, record, NOT_FINISHING, constructor);
        fixed.unwrap_or_else(|| e.mem.u32(record.addr()))
    })
}

// Typed from 00cf69a0
pub fn finish_00cf69a0(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x0102_e378;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00d1f180
pub fn finish_00d1f180(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00c9_ce00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d1f1a0
pub fn probe_vtable_00d1f1a0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x220;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d47f40
pub fn finish_00d47f40(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_8300;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d47f70
pub fn finish_00d47f70(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_8320;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d48350
pub fn finish_00d48350(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_f9a4;
    install(e, object, VTABLE);
}

// Typed from 00d49530
pub fn finish_00d49530(e: &mut Engine, object: u32, flag: u32) {
    const VTABLE: u32 = 0x010c_7888;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    finish_at(e, Ptr::new(object), flag, 0, CONSTRUCT);
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00d49550
pub fn probe_vtable_00d49550(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x220;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    const TABLE: u32 = 0x010c_7888;
    probe(e, SIZE, CONSTRUCT, Some(TABLE))
}

// Typed from 00d4b170
pub fn finish_00d4b170(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_a170;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b1a0
pub fn probe_vtable_00d4b1a0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d4_a170;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b1d0
pub fn finish_00d4b1d0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_9c40;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b200
pub fn probe_vtable_00d4b200(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00d4_9c40;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b230
pub fn finish_00d4b230(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_a180;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b260
pub fn probe_vtable_00d4b260(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x110;
    const CONSTRUCT: u32 = 0x00d4_a180;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b2d0
pub fn finish_00d4b2d0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_6470;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b300
pub fn finish_00d4b300(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_6f10;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b330
pub fn probe_vtable_00d4b330(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00d5_6f10;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4be30
pub fn finish_00d4be30(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_b3b0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4be60
pub fn probe_vtable_00d4be60(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x50;
    const CONSTRUCT: u32 = 0x00d4_b3b0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4be90
pub fn finish_00d4be90(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_ba30;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4bec0
pub fn probe_vtable_00d4bec0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d4_ba30;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4bf10
pub fn finish_00d4bf10(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00dc_d380;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4bf40
pub fn probe_vtable_00d4bf40(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00dc_d380;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d6ae90
pub fn finish_00d6ae90(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00c9_0e00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d6aec0
pub fn probe_vtable_00d6aec0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00c9_0e00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d9f6d0
pub fn finish_00d9f6d0(e: &mut Engine, object: u32, _flag: u32) {
    const VTABLE: u32 = 0x010c_c4f4;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00da0760
pub fn finish_00da0760(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010d_460c;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00da07b0
pub fn finish_00da07b0(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010d_461c;
    const MEMBER: u32 = 0x64;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00da0b10
pub fn hkp_single_shape_container_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_6fd0;
    install(e, object, VTABLE);
}

// Typed from 00db7c20
pub fn finish_00db7c20(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010c_ce28;
    const MEMBER: u32 = 0x38;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dccae0
pub fn finish_00dccae0(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dced50
pub fn finish_00dced50(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_dfc0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dced70
pub fn probe_vtable_00dced70(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00d4_dfc0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00de81a0
pub fn finish_00de81a0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d2_1de0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00df6440
pub fn finish_00df6440(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x00c9_3d10,
            super::hkpworld_f::finish_loading(e, object, flag)
        );
    }
}

// Typed from 00df6470
pub fn probe_vtable_00df6470(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x350;
    e.with_stack(SIZE, |e, world| {
        engine_core::typed_call!(
            super::FAMILY,
            0x00c9_3d10,
            super::hkpworld_f::finish_loading(e, world, NOT_FINISHING)
        );
        e.mem.u32(world.addr())
    })
}

// Typed from 00dfb2b0
pub fn probe_vtable_00dfb2b0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00df_b2d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfb390
pub fn hk_memory_resource_handle_external_link_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfb3d0
pub fn hk_memory_resource_handle_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e2_ea20;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfb400
pub fn probe_vtable_00dfb400(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e2_ea20;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfb430
pub fn hk_memory_resource_container_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e2_ebc0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfb460
pub fn probe_vtable_00dfb460(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e2_ebc0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfb950
pub fn finish_00dfb950(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00ce_5360;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfb9f0
pub fn finish_00dfb9f0(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010c_4dec;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfba50
pub fn finish_00dfba50(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_4800;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfba80
pub fn probe_vtable_00dfba80(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e3_4800;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfbbf0
pub fn finish_00dfbbf0(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
}

// Typed from 00dfbc30
pub fn finish_00dfbc30(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfbc80
pub fn finish_00dfbc80(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
}

// Typed from 00dfbf50
pub fn hkp_vehicle_default_suspension_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010d_f89c;
    install(e, object, VTABLE);
}

// Typed from 00dfc060
pub fn finish_00dfc060(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010d_f9f4;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfc130
pub fn finish_00dfc130(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010d_ff44;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfc280
pub fn finish_00dfc280(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_00cc;
    install(e, object, VTABLE);
}

// Typed from 00dfc2a0
pub fn finish_00dfc2a0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_00dc;
    install(e, object, VTABLE);
}

// Typed from 00dfc3e0
pub fn finish_00dfc3e0(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010d_77d8;
    const CONSTRUCT: u32 = 0x00d2_1de0;
    const MEMBER: u32 = 32;
    finish_member(e, object, flag, VTABLE, MEMBER, CONSTRUCT);
}

// Typed from 00dfc470
pub fn finish_00dfc470(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_04ac;
    install(e, object, VTABLE);
}

// Typed from 00dfc520
pub fn finish_00dfc520(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_0654;
    install(e, object, VTABLE);
}

// Typed from 00dfc620
pub fn finish_00dfc620(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x0102_e368;
    install(e, object, VTABLE);
}

// Typed from 00dfc6c0
pub fn finish_00dfc6c0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0a64;
    install(e, object, VTABLE);
}

// Typed from 00dfc730
pub fn finish_00dfc730(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0aac;
    install(e, object, VTABLE);
}

// Typed from 00dfc770
pub fn finish_00dfc770(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_b060;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfc7a0
pub fn probe_vtable_00dfc7a0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e3_b060;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfc830
pub fn probe_vtable_00dfc830(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x170;
    const CONSTRUCT: u32 = 0x00df_c850;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfc900
pub fn finish_00dfc900(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_11ec;
    install(e, object, VTABLE);
}

// Typed from 00dfca90
pub fn finish_00dfca90(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_a04c;
    install(e, object, VTABLE);
}

// Typed from 00dfcb00
pub fn finish_00dfcb00(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0b3c;
    install(e, object, VTABLE);
}

// Typed from 00dfcb40
pub fn finish_00dfcb40(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_b960;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfcb70
pub fn probe_vtable_00dfcb70(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e3_b960;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfcbf0
pub fn finish_00dfcbf0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_37e4;
    install(e, object, VTABLE);
}

// Typed from 00dfcc60
pub fn finish_00dfcc60(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_89e4;
    install(e, object, VTABLE);
}

// Typed from 00dfccd0
pub fn finish_00dfccd0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0be4;
    install(e, object, VTABLE);
}

// Typed from 00dfcd40
pub fn finish_00dfcd40(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_91ec;
    install(e, object, VTABLE);
}

// Typed from 00dfcd80
pub fn finish_00dfcd80(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00dd_0420;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfcde0
pub fn finish_00dfcde0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_3df0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfce10
pub fn probe_vtable_00dfce10(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00d5_3df0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfce90
pub fn finish_00dfce90(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0cd4;
    install(e, object, VTABLE);
}

// Typed from 00dfcf40
pub fn probe_vtable_00dfcf40(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x50;
    const CONSTRUCT: u32 = 0x00df_cf60;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd1e0
pub fn finish_00dfd1e0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00cf_56f0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd200
pub fn probe_vtable_00dfd200(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00cf_56f0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd260
pub fn finish_00dfd260(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_9830;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd280
pub fn probe_vtable_00dfd280(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d5_9830;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd300
pub fn finish_00dfd300(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_dbd0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd320
pub fn probe_vtable_00dfd320(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00e3_dbd0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd570
pub fn finish_00dfd570(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_df50;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd600
pub fn finish_00dfd600(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_e380;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd630
pub fn probe_vtable_00dfd630(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00e3_e380;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd770
pub fn finish_00dfd770(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfd990
pub fn finish_00dfd990(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_33dc;
    const MEMBER: u32 = 20;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfda10
pub fn finish_00dfda10(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfda50
pub fn finish_00dfda50(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_f510;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfda80
pub fn probe_vtable_00dfda80(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e3_f510;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfdad0
pub fn finish_00dfdad0(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfdb50
pub fn finish_00dfdb50(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_351c;
    install(e, object, VTABLE);
}

// Typed from 00dfdb70
pub fn finish_00dfdb70(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_352c;
    install(e, object, VTABLE);
}

// Typed from 00dfdd30
pub fn hkx_attribute_group_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
}

// Typed from 00dfdd60
pub fn hkx_attribute_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_f900;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfde30
pub fn hk_trace_stream_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_3cc0;
    finish_referenced(e, object, VTABLE);
}

// Typed from 00dfdec0
pub fn hk_monitor_stream_string_map_string_map_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const CONSTRUCT: u32 = 0x00e0_bf30;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfdef0
pub fn hk_monitor_stream_string_map_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e0_f700;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfdf70
pub fn hk_monitor_stream_color_table_color_pair_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
}

// Typed from 00dfdfb0
pub fn hk_monitor_stream_color_table_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_3e5c;
    install(e, object, VTABLE);
}

// Typed from 00dfe250
pub fn hka_ragdoll_instance_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00ce_25f0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfe280
pub fn probe_vtable_00dfe280(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00ce_25f0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfe2d0
pub fn hka_skeleton_mapper_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010c_b864;
    const CONSTRUCT: u32 = 0x00ce_5360;
    const MEMBER: u32 = 0x10;
    finish_member(e, object, flag, VTABLE, MEMBER, CONSTRUCT);
}

// Typed from 00dfe340
pub fn hka_interleaved_uncompressed_animation_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010e_5474;
    install(e, object, VTABLE);
}

// Typed from 00dfe410
pub fn finish_00dfe410(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_0ca0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfe440
pub fn probe_vtable_00dfe440(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xa0;
    const CONSTRUCT: u32 = 0x00e4_0ca0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfe490
pub fn finish_00dfe490(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_56d4;
    install(e, object, VTABLE);
}

// Typed from 00dfe500
pub fn finish_00dfe500(e: &mut Engine, object: u32, _flag: u32) {
    const VTABLE: u32 = 0x010e_57a4;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00dfe690
pub fn finish_00dfe690(e: &mut Engine, object: u32, _flag: u32) {
    const VTABLE: u32 = 0x010e_58c8;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00dfe700
pub fn finish_00dfe700(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_59ac;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfe990
pub fn finish_00dfe990(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_5a58;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfeb60
pub fn finish_00dfeb60(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_5b68;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfebd0
pub fn finish_00dfebd0(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5b4c;
    install(e, object, VTABLE);
}

// Typed from 00dfec10
pub fn finish_00dfec10(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5bfc;
    install(e, object, VTABLE);
}

// Typed from 00dfec70
pub fn finish_00dfec70(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5d94;
    install(e, object, VTABLE);
}

// Typed from 00dfec90
pub fn finish_00dfec90(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5da8;
    install(e, object, VTABLE);
}

// Typed from 00dfecd0
pub fn finish_00dfecd0(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5e9c;
    install(e, object, VTABLE);
}

// Typed from 00dfed10
pub fn finish_00dfed10(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5ff4;
    install(e, object, VTABLE);
}

// Typed from 00dfee00
pub fn finish_00dfee00(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_60c4;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfeea0
pub fn finish_00dfeea0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_62a4;
    install(e, object, VTABLE);
}

// Typed from 00dfeee0
pub fn finish_00dfeee0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_6394;
    install(e, object, VTABLE);
}

// Typed from 00dfeff0
pub fn finish_00dfeff0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_66fc;
    install(e, object, VTABLE);
}

// Typed from 00dff0d0
pub fn finish_00dff0d0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_676c;
    install(e, object, VTABLE);
}

// Typed from 00dff170
pub fn finish_00dff170(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_5010;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff1a0
pub fn probe_vtable_00dff1a0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e4_5010;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff2e0
pub fn finish_00dff2e0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_5120;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff310
pub fn probe_vtable_00dff310(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00e4_5120;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff4c0
pub fn finish_00dff4c0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_6300;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff4f0
pub fn probe_vtable_00dff4f0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00e4_6300;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff520
pub fn finish_00dff520(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_66a0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff550
pub fn probe_vtable_00dff550(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_66a0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff5e0
pub fn finish_00dff5e0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_75cc;
    install(e, object, VTABLE);
}

// Typed from 00dff600
pub fn finish_00dff600(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_75dc;
    install(e, object, VTABLE);
}

// Typed from 00dff620
pub fn finish_00dff620(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_75ec;
    install(e, object, VTABLE);
}

// Typed from 00dff890
pub fn finish_00dff890(e: &mut Engine, object: u32, flag: u32) {
    const CONSTRUCT: u32 = 0x00df_f8d0;
    finish_at(e, Ptr::new(object), flag, 0, CONSTRUCT);
}

// Typed from 00dff8b0
pub fn probe_vtable_00dff8b0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00df_f8d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffa50
pub fn finish_00dffa50(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00df_fa90;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dffa70
pub fn probe_vtable_00dffa70(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00df_fa90;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffb80
pub fn finish_00dffb80(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_6f20;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dffbb0
pub fn probe_vtable_00dffbb0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00e4_6f20;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffc80
pub fn finish_00dffc80(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_7c24;
    install(e, object, VTABLE);
}

// Typed from 00dffda0
pub fn hkp_velocity_constraint_motor_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_c0d8;
    install(e, object, VTABLE);
}

// Typed from 00dffe40
pub fn hkp_spring_damper_constraint_motor_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010d_3838;
    install(e, object, VTABLE);
}

// Typed from 00dffee0
pub fn hkp_position_constraint_motor_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_b798;
    install(e, object, VTABLE);
}

// Typed from 00dfff80
pub fn hkp_malleable_constraint_data_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00cd_f760;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfffa0
pub fn probe_vtable_00dfffa0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00cd_f760;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfffe0
pub fn hkp_linear_parametric_curve_finish_loaded_object(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_80b4;
    install(e, object, VTABLE);
}

// Typed from 00e000c0
pub fn finish_00e000c0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_0c00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e000e0
pub fn probe_vtable_00e000e0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00d5_0c00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00180
pub fn finish_00e00180(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_81a4;
    install(e, object, VTABLE);
}

// Typed from 00e00350
pub fn finish_00e00350(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_83b4;
    install(e, object, VTABLE);
}

// Typed from 00e003b0
pub fn probe_vtable_00e003b0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x170;
    const CONSTRUCT: u32 = 0x00e0_03d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e004d0
pub fn probe_vtable_00e004d0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xe0;
    const CONSTRUCT: u32 = 0x00e0_04f0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e005f0
pub fn probe_vtable_00e005f0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e0_0610;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e006b0
pub fn probe_vtable_00e006b0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_06d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00810
pub fn finish_00e00810(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_8824;
    install(e, object, VTABLE);
}

// Typed from 00e00a60
pub fn probe_vtable_00e00a60(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_0a80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00b80
pub fn probe_vtable_00e00b80(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x100;
    const CONSTRUCT: u32 = 0x00e0_0ba0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00cd0
pub fn probe_vtable_00e00cd0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00dc_d380;
    const TABLE: u32 = 0x010e_8ab0;
    probe(e, SIZE, CONSTRUCT, Some(TABLE))
}

// Typed from 00e00d10
pub fn hkp_default_convex_list_filter_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010c_63cc;
    install(e, object, VTABLE);
}

// Typed from 00e00d50
pub fn hkp_cylinder_shape_finish_loaded_object(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_7b20;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e00d70
pub fn probe_vtable_00e00d70(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00d5_7b20;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00db0
pub fn hkp_convex_vertices_connectivity_finish_loaded_object(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010e_8d8c;
    install(e, object, VTABLE);
}

// Typed from 00e00f70
pub fn finish_00e00f70(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e0_0fb0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e00f90
pub fn probe_vtable_00e00f90(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_0fb0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01230
pub fn probe_vtable_00e01230(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e0_1250;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01530
pub fn finish_00e01530(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9300;
    install(e, object, VTABLE);
}

// Typed from 00e01570
pub fn finish_00e01570(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9358;
    install(e, object, VTABLE);
}

// Typed from 00e015b0
pub fn finish_00e015b0(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_93ac;
    install(e, object, VTABLE);
}

// Typed from 00e01660
pub fn finish_00e01660(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_943c;
    install(e, object, VTABLE);
}

// Typed from 00e016a0
pub fn finish_00e016a0(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9494;
    install(e, object, VTABLE);
}

// Typed from 00e018e0
pub fn finish_00e018e0(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9614;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e019f0
pub fn finish_00e019f0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_350c;
    install(e, object, VTABLE);
}

// Typed from 00e01a30
pub fn finish_00e01a30(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_96c8;
    install(e, object, VTABLE);
}

// Typed from 00e01b10
pub fn finish_00e01b10(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_977c;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e01cf0
pub fn finish_00e01cf0(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_9a34;
    const MEMBER: u32 = 0x20;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00e01e20
pub fn finish_00e01e20(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_ad00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e01e50
pub fn probe_vtable_00e01e50(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_ad00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01f50
pub fn finish_00e01f50(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9b7c;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e020c0
pub fn finish_00e020c0(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_ae80;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e020f0
pub fn probe_vtable_00e020f0(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_ae80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e02280
pub fn finish_00e02280(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_9dec;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00e02360
pub fn finish_00e02360(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9e74;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e023a0
pub fn finish_00e023a0(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9f48;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e02480
pub fn finish_00e02480(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9fa4;
    install(e, object, VTABLE);
}

// Typed from 00e024c0
pub fn finish_00e024c0(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a0a4;
    install(e, object, VTABLE);
}

// Typed from 00e02500
pub fn finish_00e02500(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_310c;
    install(e, object, VTABLE);
}

// Typed from 00e02540
pub fn finish_00e02540(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a10c;
    install(e, object, VTABLE);
}

// Typed from 00e02580
pub fn finish_00e02580(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a154;
    install(e, object, VTABLE);
}

// Typed from 00e02630
pub fn finish_00e02630(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_a188;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e026e0
pub fn finish_00e026e0(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_a1ac;
    install(e, object, VTABLE);
}

// Typed from 00e02700
pub fn finish_00e02700(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_af80;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e02730
pub fn probe_vtable_00e02730(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_af80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e02780
pub fn finish_00e02780(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_9314;
    finish_referenced(e, object, VTABLE);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cf_69a0, finish_00cf69a0(Ptr, u32) -> u32),
        entry!(0x00d1_f180, finish_00d1f180(Ptr, u32)),
        entry!(0x00d1_f1a0, probe_vtable_00d1f1a0() -> u32),
        entry!(0x00d4_7f40, finish_00d47f40(Ptr, u32)),
        entry!(0x00d4_7f70, finish_00d47f70(Ptr, u32)),
        entry!(0x00d4_8350, finish_00d48350(Ptr, u32)),
        entry!(0x00d4_9530, finish_00d49530(u32, u32)),
        entry!(0x00d4_9550, probe_vtable_00d49550() -> u32),
        entry!(0x00d4_b170, finish_00d4b170(Ptr, u32)),
        entry!(0x00d4_b1a0, probe_vtable_00d4b1a0() -> u32),
        entry!(0x00d4_b1d0, finish_00d4b1d0(Ptr, u32)),
        entry!(0x00d4_b200, probe_vtable_00d4b200() -> u32),
        entry!(0x00d4_b230, finish_00d4b230(Ptr, u32)),
        entry!(0x00d4_b260, probe_vtable_00d4b260() -> u32),
        entry!(0x00d4_b2d0, finish_00d4b2d0(Ptr, u32)),
        entry!(0x00d4_b300, finish_00d4b300(Ptr, u32)),
        entry!(0x00d4_b330, probe_vtable_00d4b330() -> u32),
        entry!(0x00d4_be30, finish_00d4be30(Ptr, u32)),
        entry!(0x00d4_be60, probe_vtable_00d4be60() -> u32),
        entry!(0x00d4_be90, finish_00d4be90(Ptr, u32)),
        entry!(0x00d4_bec0, probe_vtable_00d4bec0() -> u32),
        entry!(0x00d4_bf10, finish_00d4bf10(Ptr, u32)),
        entry!(0x00d4_bf40, probe_vtable_00d4bf40() -> u32),
        entry!(0x00d6_ae90, finish_00d6ae90(Ptr, u32)),
        entry!(0x00d6_aec0, probe_vtable_00d6aec0() -> u32),
        entry!(0x00d9_f6d0, finish_00d9f6d0(u32, u32)),
        entry!(0x00da_0760, finish_00da0760(Ptr, u32)),
        entry!(0x00da_07b0, finish_00da07b0(Ptr, u32)),
        entry!(
            0x00da_0b10,
            hkp_single_shape_container_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00db_7c20, finish_00db7c20(Ptr, u32)),
        entry!(0x00dc_cae0, finish_00dccae0(Ptr, u32)),
        entry!(0x00dc_ed50, finish_00dced50(Ptr, u32)),
        entry!(0x00dc_ed70, probe_vtable_00dced70() -> u32),
        entry!(0x00de_81a0, finish_00de81a0(Ptr, u32)),
        entry!(0x00df_6440, finish_00df6440(Ptr, u32)),
        entry!(0x00df_6470, probe_vtable_00df6470() -> u32),
        entry!(0x00df_b2b0, probe_vtable_00dfb2b0() -> u32),
        entry!(
            0x00df_b390,
            hk_memory_resource_handle_external_link_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_b3d0,
            hk_memory_resource_handle_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_b400, probe_vtable_00dfb400() -> u32),
        entry!(
            0x00df_b430,
            hk_memory_resource_container_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_b460, probe_vtable_00dfb460() -> u32),
        entry!(0x00df_b950, finish_00dfb950(Ptr, u32)),
        entry!(0x00df_b9f0, finish_00dfb9f0(Ptr, u32)),
        entry!(0x00df_ba50, finish_00dfba50(Ptr, u32)),
        entry!(0x00df_ba80, probe_vtable_00dfba80() -> u32),
        entry!(0x00df_bbf0, finish_00dfbbf0(Ptr, u32)),
        entry!(0x00df_bc30, finish_00dfbc30(Ptr, u32)),
        entry!(0x00df_bc80, finish_00dfbc80(Ptr, u32)),
        entry!(
            0x00df_bf50,
            hkp_vehicle_default_suspension_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_c060, finish_00dfc060(Ptr, u32) -> u32),
        entry!(0x00df_c130, finish_00dfc130(Ptr, u32) -> u32),
        entry!(0x00df_c280, finish_00dfc280(Ptr, u32)),
        entry!(0x00df_c2a0, finish_00dfc2a0(Ptr, u32)),
        entry!(0x00df_c3e0, finish_00dfc3e0(Ptr, u32)),
        entry!(0x00df_c470, finish_00dfc470(Ptr, u32)),
        entry!(0x00df_c520, finish_00dfc520(Ptr, u32)),
        entry!(0x00df_c620, finish_00dfc620(Ptr, u32)),
        entry!(0x00df_c6c0, finish_00dfc6c0(Ptr, u32)),
        entry!(0x00df_c730, finish_00dfc730(Ptr, u32)),
        entry!(0x00df_c770, finish_00dfc770(Ptr, u32)),
        entry!(0x00df_c7a0, probe_vtable_00dfc7a0() -> u32),
        entry!(0x00df_c830, probe_vtable_00dfc830() -> u32),
        entry!(0x00df_c900, finish_00dfc900(Ptr, u32)),
        entry!(0x00df_ca90, finish_00dfca90(Ptr, u32)),
        entry!(0x00df_cb00, finish_00dfcb00(Ptr, u32)),
        entry!(0x00df_cb40, finish_00dfcb40(Ptr, u32)),
        entry!(0x00df_cb70, probe_vtable_00dfcb70() -> u32),
        entry!(0x00df_cbf0, finish_00dfcbf0(Ptr, u32)),
        entry!(0x00df_cc60, finish_00dfcc60(Ptr, u32)),
        entry!(0x00df_ccd0, finish_00dfccd0(Ptr, u32)),
        entry!(0x00df_cd40, finish_00dfcd40(Ptr, u32)),
        entry!(0x00df_cd80, finish_00dfcd80(Ptr, u32)),
        entry!(0x00df_cde0, finish_00dfcde0(Ptr, u32)),
        entry!(0x00df_ce10, probe_vtable_00dfce10() -> u32),
        entry!(0x00df_ce90, finish_00dfce90(Ptr, u32)),
        entry!(0x00df_cf40, probe_vtable_00dfcf40() -> u32),
        entry!(0x00df_d1e0, finish_00dfd1e0(Ptr, u32)),
        entry!(0x00df_d200, probe_vtable_00dfd200() -> u32),
        entry!(0x00df_d260, finish_00dfd260(Ptr, u32)),
        entry!(0x00df_d280, probe_vtable_00dfd280() -> u32),
        entry!(0x00df_d300, finish_00dfd300(Ptr, u32)),
        entry!(0x00df_d320, probe_vtable_00dfd320() -> u32),
        entry!(0x00df_d570, finish_00dfd570(Ptr, u32)),
        entry!(0x00df_d600, finish_00dfd600(Ptr, u32)),
        entry!(0x00df_d630, probe_vtable_00dfd630() -> u32),
        entry!(0x00df_d770, finish_00dfd770(Ptr, u32)),
        entry!(0x00df_d990, finish_00dfd990(Ptr, u32)),
        entry!(0x00df_da10, finish_00dfda10(Ptr, u32)),
        entry!(0x00df_da50, finish_00dfda50(Ptr, u32)),
        entry!(0x00df_da80, probe_vtable_00dfda80() -> u32),
        entry!(0x00df_dad0, finish_00dfdad0(Ptr, u32)),
        entry!(0x00df_db50, finish_00dfdb50(Ptr)),
        entry!(0x00df_db70, finish_00dfdb70(Ptr)),
        entry!(
            0x00df_dd30,
            hkx_attribute_group_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_dd60, hkx_attribute_finish_loaded_object(Ptr, u32)),
        entry!(0x00df_de30, hk_trace_stream_finish_loaded_object(Ptr, u32)),
        entry!(
            0x00df_dec0,
            hk_monitor_stream_string_map_string_map_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_def0,
            hk_monitor_stream_string_map_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_df70,
            hk_monitor_stream_color_table_color_pair_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_dfb0,
            hk_monitor_stream_color_table_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_e250,
            hka_ragdoll_instance_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_e280, probe_vtable_00dfe280() -> u32),
        entry!(
            0x00df_e2d0,
            hka_skeleton_mapper_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_e340,
            hka_interleaved_uncompressed_animation_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_e410, finish_00dfe410(Ptr, u32)),
        entry!(0x00df_e440, probe_vtable_00dfe440() -> u32),
        entry!(0x00df_e490, finish_00dfe490(Ptr, u32)),
        entry!(0x00df_e500, finish_00dfe500(u32, u32)),
        entry!(0x00df_e690, finish_00dfe690(u32, u32)),
        entry!(0x00df_e700, finish_00dfe700(Ptr, u32) -> u32),
        entry!(0x00df_e990, finish_00dfe990(Ptr, u32)),
        entry!(0x00df_eb60, finish_00dfeb60(Ptr, u32) -> u32),
        entry!(0x00df_ebd0, finish_00dfebd0(Ptr)),
        entry!(0x00df_ec10, finish_00dfec10(Ptr)),
        entry!(0x00df_ec70, finish_00dfec70(Ptr)),
        entry!(0x00df_ec90, finish_00dfec90(Ptr)),
        entry!(0x00df_ecd0, finish_00dfecd0(Ptr)),
        entry!(0x00df_ed10, finish_00dfed10(Ptr)),
        entry!(0x00df_ee00, finish_00dfee00(Ptr, u32) -> u32),
        entry!(0x00df_eea0, finish_00dfeea0(Ptr, u32)),
        entry!(0x00df_eee0, finish_00dfeee0(Ptr, u32)),
        entry!(0x00df_eff0, finish_00dfeff0(Ptr, u32)),
        entry!(0x00df_f0d0, finish_00dff0d0(Ptr, u32)),
        entry!(0x00df_f170, finish_00dff170(Ptr, u32)),
        entry!(0x00df_f1a0, probe_vtable_00dff1a0() -> u32),
        entry!(0x00df_f2e0, finish_00dff2e0(Ptr, u32)),
        entry!(0x00df_f310, probe_vtable_00dff310() -> u32),
        entry!(0x00df_f4c0, finish_00dff4c0(Ptr, u32)),
        entry!(0x00df_f4f0, probe_vtable_00dff4f0() -> u32),
        entry!(0x00df_f520, finish_00dff520(Ptr, u32)),
        entry!(0x00df_f550, probe_vtable_00dff550() -> u32),
        entry!(0x00df_f5e0, finish_00dff5e0(Ptr, u32)),
        entry!(0x00df_f600, finish_00dff600(Ptr, u32)),
        entry!(0x00df_f620, finish_00dff620(Ptr, u32)),
        entry!(0x00df_f890, finish_00dff890(u32, u32)),
        entry!(0x00df_f8b0, probe_vtable_00dff8b0() -> u32),
        entry!(0x00df_fa50, finish_00dffa50(Ptr, u32)),
        entry!(0x00df_fa70, probe_vtable_00dffa70() -> u32),
        entry!(0x00df_fb80, finish_00dffb80(Ptr, u32)),
        entry!(0x00df_fbb0, probe_vtable_00dffbb0() -> u32),
        entry!(0x00df_fc80, finish_00dffc80(Ptr, u32)),
        entry!(
            0x00df_fda0,
            hkp_velocity_constraint_motor_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_fe40,
            hkp_spring_damper_constraint_motor_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_fee0,
            hkp_position_constraint_motor_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_ff80,
            hkp_malleable_constraint_data_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_ffa0, probe_vtable_00dfffa0() -> u32),
        entry!(
            0x00df_ffe0,
            hkp_linear_parametric_curve_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_00c0, finish_00e000c0(Ptr, u32)),
        entry!(0x00e0_00e0, probe_vtable_00e000e0() -> u32),
        entry!(0x00e0_0180, finish_00e00180(Ptr, u32)),
        entry!(0x00e0_0350, finish_00e00350(Ptr, u32)),
        entry!(0x00e0_03b0, probe_vtable_00e003b0() -> u32),
        entry!(0x00e0_04d0, probe_vtable_00e004d0() -> u32),
        entry!(0x00e0_05f0, probe_vtable_00e005f0() -> u32),
        entry!(0x00e0_06b0, probe_vtable_00e006b0() -> u32),
        entry!(0x00e0_0810, finish_00e00810(Ptr, u32)),
        entry!(0x00e0_0a60, probe_vtable_00e00a60() -> u32),
        entry!(0x00e0_0b80, probe_vtable_00e00b80() -> u32),
        entry!(0x00e0_0cd0, probe_vtable_00e00cd0() -> u32),
        entry!(
            0x00e0_0d10,
            hkp_default_convex_list_filter_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00e0_0d50,
            hkp_cylinder_shape_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_0d70, probe_vtable_00e00d70() -> u32),
        entry!(
            0x00e0_0db0,
            hkp_convex_vertices_connectivity_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_0f70, finish_00e00f70(Ptr, u32)),
        entry!(0x00e0_0f90, probe_vtable_00e00f90() -> u32),
        entry!(0x00e0_1230, probe_vtable_00e01230() -> u32),
        entry!(0x00e0_1530, finish_00e01530(Ptr)),
        entry!(0x00e0_1570, finish_00e01570(Ptr)),
        entry!(0x00e0_15b0, finish_00e015b0(Ptr)),
        entry!(0x00e0_1660, finish_00e01660(Ptr)),
        entry!(0x00e0_16a0, finish_00e016a0(Ptr)),
        entry!(0x00e0_18e0, finish_00e018e0(Ptr, u32) -> u32),
        entry!(0x00e0_19f0, finish_00e019f0(Ptr, u32)),
        entry!(0x00e0_1a30, finish_00e01a30(Ptr, u32)),
        entry!(0x00e0_1b10, finish_00e01b10(Ptr, u32) -> u32),
        entry!(0x00e0_1cf0, finish_00e01cf0(Ptr, u32)),
        entry!(0x00e0_1e20, finish_00e01e20(Ptr, u32)),
        entry!(0x00e0_1e50, probe_vtable_00e01e50() -> u32),
        entry!(0x00e0_1f50, finish_00e01f50(Ptr, u32) -> u32),
        entry!(0x00e0_20c0, finish_00e020c0(Ptr, u32)),
        entry!(0x00e0_20f0, probe_vtable_00e020f0() -> u32),
        entry!(0x00e0_2280, finish_00e02280(Ptr, u32)),
        entry!(0x00e0_2360, finish_00e02360(Ptr, u32) -> u32),
        entry!(0x00e0_23a0, finish_00e023a0(Ptr, u32) -> u32),
        entry!(0x00e0_2480, finish_00e02480(Ptr)),
        entry!(0x00e0_24c0, finish_00e024c0(Ptr)),
        entry!(0x00e0_2500, finish_00e02500(Ptr)),
        entry!(0x00e0_2540, finish_00e02540(Ptr)),
        entry!(0x00e0_2580, finish_00e02580(Ptr)),
        entry!(0x00e0_2630, finish_00e02630(Ptr, u32) -> u32),
        entry!(0x00e0_26e0, finish_00e026e0(Ptr, u32)),
        entry!(0x00e0_2700, finish_00e02700(Ptr, u32)),
        entry!(0x00e0_2730, probe_vtable_00e02730() -> u32),
        entry!(0x00e0_2780, finish_00e02780(Ptr, u32)),
    ]
}
