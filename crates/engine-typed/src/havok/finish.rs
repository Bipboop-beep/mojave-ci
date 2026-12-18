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
        0x00d4_8300 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_8300,
                super::lifecycle::hk_string_ptr_query_field_4(e, object, flag)
            );
        }
        0x00df_c850 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00df_c850,
                super::lifecycle::hk_array_construct(e, object, flag)
            );
        }
        0x00df_f8d0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00df_f8d0,
                super::lifecycle::construct_10(e, object, flag)
            );
        }
        0x00df_fa90 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00df_fa90,
                super::lifecycle::construct_11(e, object, flag)
            );
        }
        0x00e0_03d0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e0_03d0,
                super::lifecycle::hk_array_construct_2(e, object, flag)
            );
        }
        0x00e0_04f0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e0_04f0,
                super::lifecycle::hk_array_construct_3(e, object, flag)
            );
        }
        0x00e0_bf30 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e0_bf30,
                super::lifecycle::hkmonitorstreamanalyzer_query_field_8(e, object, flag)
            );
        }
        0x00e2_ea20 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e2_ea20,
                super::lifecycle::hkresourcehandle_construct(e, object, flag)
            );
        }
        0x00e2_ebc0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e2_ebc0,
                super::resource_lookup::containers::finish_container(e, object, flag)
            );
        }
        0x00e3_4800 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_4800,
                super::lifecycle::hk_string_ptr_construct_2(e, object, flag)
            );
        }
        0x00e3_f900 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_f900,
                super::lifecycle::query(e, object.addr(), flag)
            );
        }
        0x00e4_5010 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_5010,
                super::lifecycle::hkpprojectilegun_construct(e, object, flag)
            );
        }
        0x00e4_ad00 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_ad00,
                super::lifecycle::install_table_4(e, object, flag)
            );
        }
        0x00e4_ae80 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_ae80,
                super::lifecycle::install_table_5(e, object, flag)
            );
        }
        0x00e4_af80 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_af80,
                super::lifecycle::construct_13(e, object, flag)
            );
        }
        0x00cb_0a70 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00cb_0a70,
                super::fields::hkstringptr_return_self(e, object, flag)
            );
        }
        0x00ce_5360 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00ce_5360,
                super::fields::return_self_1(e, object, flag)
            );
        }
        0x00d4_8320 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_8320,
                super::fields::return_self_3(e, object, flag)
            );
        }
        0x00e0_f700 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e0_f700,
                super::fields::hkmonitorstreamanalyzer_return_self(e, object, flag)
            );
        }
        0x00e3_df50 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_df50,
                super::fields::hkx_vertex_description_return_self(e, object, flag)
            );
        }
        0x00ce_25f0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00ce_25f0,
                super::fields::hkaragdollinstance_install_vtable(e, object, flag)
            );
        }
        0x00d4_9c40 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_9c40,
                super::fields::install_vtable_6(e, object, flag)
            );
        }
        0x00d4_a170 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_a170,
                super::fields::hkpstorageextendedmeshshape_write_triangles_storage_vtable(
                    e, object, flag
                )
            );
        }
        0x00d4_b3b0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00d4_b3b0,
                super::fields::install_vtable_7(e, object, flag)
            );
        }
        0x00e3_f510 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e3_f510,
                super::fields::hkxenvironment_write_environment_vtable(e, object, flag)
            );
        }
        0x00e4_0ca0 => {
            engine_core::typed_call!(
                super::FAMILY,
                0x00e4_0ca0,
                super::fields::hkafootstepanalysisinfo_constructor(e, object, flag)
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
pub fn hk_referenced_object_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x0102_e378;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00d1f180
pub fn hkp_entity_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00c9_ce00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d1f1a0
pub fn hkp_entity_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x220;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d47f40
pub fn call_finish_loaded_1(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_8300;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d47f70
pub fn call_finish_loaded_2(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_8320;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d48350
pub fn hkp_physics_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_f9a4;
    install(e, object, VTABLE);
}

// Typed from 00d49530
pub fn hkp_rigid_body_finish_loaded(e: &mut Engine, object: u32, flag: u32) {
    const VTABLE: u32 = 0x010c_7888;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    finish_at(e, Ptr::new(object), flag, 0, CONSTRUCT);
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00d49550
pub fn hkp_rigid_body_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x220;
    const CONSTRUCT: u32 = 0x00c9_ce00;
    const TABLE: u32 = 0x010c_7888;
    probe(e, SIZE, CONSTRUCT, Some(TABLE))
}

// Typed from 00d4b170
pub fn hkp_storage_extended_mesh_shape_mesh_subpart_storage_finish_loaded(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const CONSTRUCT: u32 = 0x00d4_a170;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b1a0
pub fn hkp_storage_extended_mesh_shape_mesh_subpart_storage_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d4_a170;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b1d0
pub fn hkp_storage_extended_mesh_shape_shape_subpart_storage_finish_loaded(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const CONSTRUCT: u32 = 0x00d4_9c40;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b200
pub fn hkp_storage_extended_mesh_shape_shape_subpart_storage_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00d4_9c40;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b230
pub fn hkp_storage_extended_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_a180;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b260
pub fn hkp_storage_extended_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x110;
    const CONSTRUCT: u32 = 0x00d4_a180;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4b2d0
pub fn finish_loaded_1(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_6470;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b300
pub fn hkp_extended_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_6f10;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4b330
pub fn hkp_extended_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00d5_6f10;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4be30
pub fn hkp_storage_mesh_shape_subpart_storage_finish_loaded(
    e: &mut Engine,
    object: Ptr,
    flag: u32,
) {
    const CONSTRUCT: u32 = 0x00d4_b3b0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4be60
pub fn hkp_storage_mesh_shape_subpart_storage_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x50;
    const CONSTRUCT: u32 = 0x00d4_b3b0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4be90
pub fn hkp_storage_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_ba30;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4bec0
pub fn hkp_storage_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d4_ba30;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d4bf10
pub fn hkp_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00dc_d380;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d4bf40
pub fn hkp_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00dc_d380;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d6ae90
pub fn hkp_world_cinfo_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00c9_0e00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00d6aec0
pub fn hkp_world_cinfo_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00c9_0e00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00d9f6d0
pub fn hkp_simulation_finish_loaded(e: &mut Engine, object: u32, _flag: u32) {
    const VTABLE: u32 = 0x010c_c4f4;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00da0760
pub fn hk_local_frame_group_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010d_460c;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00da07b0
pub fn hk_simple_local_frame_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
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
pub fn hkp_physics_system_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010c_ce28;
    const MEMBER: u32 = 0x38;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dccae0
pub fn call_finish_loaded_3(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dced50
pub fn hkp_breakable_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d4_dfc0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dced70
pub fn hkp_breakable_constraint_data_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00d4_dfc0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00de81a0
pub fn finish_loaded_2(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d2_1de0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00df6440
pub fn hkp_world_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    if !object.is_null() {
        engine_core::typed_call!(
            super::FAMILY,
            0x00c9_3d10,
            super::hkpworld_f::finish_loading(e, object, flag)
        );
    }
}

// Typed from 00df6470
pub fn hkp_world_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hkp_mopp_bv_tree_shape_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hk_memory_resource_handle_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hk_memory_resource_container_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e2_ebc0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfb950
pub fn finish_loaded_3(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00ce_5360;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfb9f0
pub fn hka_skeleton_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010c_4dec;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfba50
pub fn hka_mesh_binding_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_4800;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfba80
pub fn hka_mesh_binding_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e3_4800;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfbbf0
pub fn call_finish_loaded_4(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
}

// Typed from 00dfbc30
pub fn call_finish_loaded_5(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfbc80
pub fn call_finish_loaded_6(e: &mut Engine, object: Ptr, flag: u32) {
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
pub fn hkp_vehicle_default_brake_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010d_f9f4;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfc130
pub fn hkp_vehicle_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010d_ff44;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfc280
pub fn hkp_tyremarks_wheel_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_00cc;
    install(e, object, VTABLE);
}

// Typed from 00dfc2a0
pub fn hkp_tyremarks_info_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_00dc;
    install(e, object, VTABLE);
}

// Typed from 00dfc3e0
pub fn hkp_serialized_agent_nn_entry_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010d_77d8;
    const CONSTRUCT: u32 = 0x00d2_1de0;
    const MEMBER: u32 = 32;
    finish_member(e, object, flag, VTABLE, MEMBER, CONSTRUCT);
}

// Typed from 00dfc470
pub fn hkp_serialized_display_rb_transforms_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_04ac;
    install(e, object, VTABLE);
}

// Typed from 00dfc520
pub fn hkp_powered_chain_mapper_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_0654;
    install(e, object, VTABLE);
}

// Typed from 00dfc620
pub fn hkp_mopp_code_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x0102_e368;
    install(e, object, VTABLE);
}

// Typed from 00dfc6c0
pub fn hkp_wheel_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0a64;
    install(e, object, VTABLE);
}

// Typed from 00dfc730
pub fn hkp_stiff_spring_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0aac;
    install(e, object, VTABLE);
}

// Typed from 00dfc770
pub fn hkp_stiff_spring_chain_data_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_b060;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfc7a0
pub fn hkp_stiff_spring_chain_data_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e3_b060;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfc830
pub fn hkp_simple_shape_phantom_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x170;
    const CONSTRUCT: u32 = 0x00df_c850;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfc900
pub fn hkp_rotational_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_11ec;
    install(e, object, VTABLE);
}

// Typed from 00dfca90
pub fn hkp_pulley_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_a04c;
    install(e, object, VTABLE);
}

// Typed from 00dfcb00
pub fn hkp_prismatic_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0b3c;
    install(e, object, VTABLE);
}

// Typed from 00dfcb40
pub fn hkp_powered_chain_data_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_b960;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfcb70
pub fn hkp_powered_chain_data_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e3_b960;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfcbf0
pub fn hkp_point_to_plane_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_37e4;
    install(e, object, VTABLE);
}

// Typed from 00dfcc60
pub fn hkp_limited_hinge_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_89e4;
    install(e, object, VTABLE);
}

// Typed from 00dfccd0
pub fn hkp_hinge_limits_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0be4;
    install(e, object, VTABLE);
}

// Typed from 00dfcd40
pub fn hkp_hinge_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_91ec;
    install(e, object, VTABLE);
}

// Typed from 00dfcd80
pub fn finish_loaded_4(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00dd_0420;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfcde0
pub fn hkp_ball_socket_chain_data_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_3df0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfce10
pub fn hkp_ball_socket_chain_data_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00d5_3df0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfce90
pub fn hkp_ball_and_socket_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010d_0cd4;
    install(e, object, VTABLE);
}

// Typed from 00dfcf40
pub fn hkp_simple_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x50;
    const CONSTRUCT: u32 = 0x00df_cf60;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd1e0
pub fn hkp_list_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00cf_56f0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd200
pub fn hkp_list_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00cf_56f0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd260
pub fn hkp_convex_vertices_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_9830;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd280
pub fn hkp_convex_vertices_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00d5_9830;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd300
pub fn hkp_compressed_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_dbd0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd320
pub fn hkp_compressed_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xf0;
    const CONSTRUCT: u32 = 0x00e3_dbd0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd570
pub fn finish_loaded_5(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_df50;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd600
pub fn hkx_vertex_buffer_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_e380;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfd630
pub fn hkx_vertex_buffer_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00e3_e380;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfd770
pub fn finish_loaded_6(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfd990
pub fn hkx_material_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_33dc;
    const MEMBER: u32 = 20;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfda10
pub fn finish_loaded_7(e: &mut Engine, object: Ptr, flag: u32) {
    finish_at(e, object, flag, 0, FINISH_MEMBER);
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfda50
pub fn hkx_environment_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e3_f510;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfda80
pub fn hkx_environment_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e3_f510;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfdad0
pub fn finish_loaded_8(e: &mut Engine, object: Ptr, flag: u32) {
    const MEMBER: u32 = 4;
    finish_at(e, object, flag, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfdb50
pub fn hkx_sparsely_animated_enum_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_351c;
    install(e, object, VTABLE);
}

// Typed from 00dfdb70
pub fn hkx_enum_finish_loaded(e: &mut Engine, object: Ptr) {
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
pub fn hka_ragdoll_instance_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hka_footstep_analysis_info_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_0ca0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dfe440
pub fn hka_footstep_analysis_info_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xa0;
    const CONSTRUCT: u32 = 0x00e4_0ca0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dfe490
pub fn hka_footstep_analysis_info_container_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_56d4;
    install(e, object, VTABLE);
}

// Typed from 00dfe500
pub fn hka_default_animated_reference_frame_finish_loaded(e: &mut Engine, object: u32, _flag: u32) {
    const VTABLE: u32 = 0x010e_57a4;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00dfe690
pub fn hka_animation_preview_color_container_finish_loaded(
    e: &mut Engine,
    object: u32,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010e_58c8;
    install(e, Ptr::new(object), VTABLE);
}

// Typed from 00dfe700
pub fn hka_animation_container_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_59ac;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfe990
pub fn hka_animation_binding_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_5a58;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00dfeb60
pub fn hkp_vehicle_ray_cast_batching_manager_finish_loaded(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) -> u32 {
    const VTABLE: u32 = 0x010e_5b68;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfebd0
pub fn hkp_vehicle_manager_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5b4c;
    install(e, object, VTABLE);
}

// Typed from 00dfec10
pub fn hkp_vehicle_linear_cast_batching_manager_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5bfc;
    install(e, object, VTABLE);
}

// Typed from 00dfec70
pub fn hkp_vehicle_driver_input_analog_status_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5d94;
    install(e, object, VTABLE);
}

// Typed from 00dfec90
pub fn hkp_vehicle_default_analog_driver_input_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5da8;
    install(e, object, VTABLE);
}

// Typed from 00dfecd0
pub fn hkp_vehicle_default_velocity_damper_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5e9c;
    install(e, object, VTABLE);
}

// Typed from 00dfed10
pub fn hkp_vehicle_default_transmission_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_5ff4;
    install(e, object, VTABLE);
}

// Typed from 00dfee00
pub fn hkp_vehicle_default_steering_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_60c4;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00dfeea0
pub fn hkp_vehicle_default_engine_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_62a4;
    install(e, object, VTABLE);
}

// Typed from 00dfeee0
pub fn hkp_vehicle_default_aerodynamics_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_6394;
    install(e, object, VTABLE);
}

// Typed from 00dfeff0
pub fn hkp_serialized_display_marker_list_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_66fc;
    install(e, object, VTABLE);
}

// Typed from 00dff0d0
pub fn hkp_serialized_display_marker_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_676c;
    install(e, object, VTABLE);
}

// Typed from 00dff170
pub fn hkp_projectile_gun_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_5010;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff1a0
pub fn hkp_projectile_gun_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e4_5010;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff2e0
pub fn hkp_mounted_ball_gun_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_5120;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff310
pub fn hkp_mounted_ball_gun_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x70;
    const CONSTRUCT: u32 = 0x00e4_5120;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff4c0
pub fn hkp_gravity_gun_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_6300;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff4f0
pub fn hkp_gravity_gun_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00e4_6300;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff520
pub fn hkp_first_person_gun_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_66a0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dff550
pub fn hkp_first_person_gun_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_66a0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dff5e0
pub fn hkp_display_binding_data_rigid_body_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_75cc;
    install(e, object, VTABLE);
}

// Typed from 00dff600
pub fn hkp_display_binding_data_physics_system_finish_loaded(
    e: &mut Engine,
    object: Ptr,
    _flag: u32,
) {
    const VTABLE: u32 = 0x010e_75dc;
    install(e, object, VTABLE);
}

// Typed from 00dff620
pub fn hkp_display_binding_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_75ec;
    install(e, object, VTABLE);
}

// Typed from 00dff890
pub fn hkp_disable_entity_collision_filter_finish_loaded(e: &mut Engine, object: u32, flag: u32) {
    const CONSTRUCT: u32 = 0x00df_f8d0;
    finish_at(e, Ptr::new(object), flag, 0, CONSTRUCT);
}

// Typed from 00dff8b0
pub fn hkp_disable_entity_collision_filter_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00df_f8d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffa50
pub fn hkp_constrained_system_filter_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00df_fa90;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dffa70
pub fn hkp_constrained_system_filter_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00df_fa90;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffb80
pub fn hkp_ball_gun_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_6f20;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00dffbb0
pub fn hkp_ball_gun_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00e4_6f20;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00dffc80
pub fn hkp_convex_piece_stream_data_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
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
pub fn hkp_malleable_constraint_data_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hkp_generic_constraint_data_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00d5_0c00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e000e0
pub fn hkp_generic_constraint_data_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x60;
    const CONSTRUCT: u32 = 0x00d5_0c00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00180
pub fn hkp_default_world_memory_watch_dog_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_81a4;
    install(e, object, VTABLE);
}

// Typed from 00e00350
pub fn hkp_callback_constraint_motor_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_83b4;
    install(e, object, VTABLE);
}

// Typed from 00e003b0
pub fn hkp_caching_shape_phantom_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x170;
    const CONSTRUCT: u32 = 0x00e0_03d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e004d0
pub fn hkp_aabb_phantom_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0xe0;
    const CONSTRUCT: u32 = 0x00e0_04f0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e005f0
pub fn hkp_tri_sampled_height_field_collection_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e0_0610;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e006b0
pub fn hkp_tri_sampled_height_field_bv_tree_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_06d0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00810
pub fn hkp_shape_info_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_8824;
    install(e, object, VTABLE);
}

// Typed from 00e00a60
pub fn hkp_null_collision_filter_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_0a80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00b80
pub fn hkp_group_filter_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x100;
    const CONSTRUCT: u32 = 0x00e0_0ba0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e00cd0
pub fn hkp_fast_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hkp_cylinder_shape_probe_vtable(e: &mut Engine) -> u32 {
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
pub fn hkp_convex_piece_mesh_shape_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e0_0fb0;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e00f90
pub fn hkp_convex_piece_mesh_shape_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x30;
    const CONSTRUCT: u32 = 0x00e0_0fb0;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01230
pub fn hkp_collision_filter_list_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x40;
    const CONSTRUCT: u32 = 0x00e0_1250;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01530
pub fn hkx_vertex_vector_data_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9300;
    install(e, object, VTABLE);
}

// Typed from 00e01570
pub fn hkx_vertex_selection_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9358;
    install(e, object, VTABLE);
}

// Typed from 00e015b0
pub fn hkx_vertex_int_data_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_93ac;
    install(e, object, VTABLE);
}

// Typed from 00e01660
pub fn hkx_vertex_float_data_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_943c;
    install(e, object, VTABLE);
}

// Typed from 00e016a0
pub fn hkx_triangle_selection_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9494;
    install(e, object, VTABLE);
}

// Typed from 00e018e0
pub fn hkx_sparsely_animated_string_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9614;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e019f0
pub fn hkx_sparsely_animated_int_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_350c;
    install(e, object, VTABLE);
}

// Typed from 00e01a30
pub fn hkx_sparsely_animated_bool_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_96c8;
    install(e, object, VTABLE);
}

// Typed from 00e01b10
pub fn hkx_skin_binding_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_977c;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e01cf0
pub fn hkx_node_selection_set_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_9a34;
    const MEMBER: u32 = 0x20;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00e01e20
pub fn hkx_mesh_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_ad00;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e01e50
pub fn hkx_mesh_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_ad00;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e01f50
pub fn hkx_mesh_section_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9b7c;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e020c0
pub fn hkx_material_shader_set_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_ae80;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e020f0
pub fn hkx_material_shader_set_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_ae80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e02280
pub fn hkx_material_effect_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const VTABLE: u32 = 0x010e_9dec;
    const MEMBER: u32 = 8;
    finish_member(e, object, flag, VTABLE, MEMBER, FINISH_MEMBER);
}

// Typed from 00e02360
pub fn hkx_light_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9e74;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e023a0
pub fn hkx_index_buffer_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_9f48;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e02480
pub fn hkx_edge_selection_channel_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_9fa4;
    install(e, object, VTABLE);
}

// Typed from 00e024c0
pub fn hkx_camera_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a0a4;
    install(e, object, VTABLE);
}

// Typed from 00e02500
pub fn hkx_attribute_holder_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_310c;
    install(e, object, VTABLE);
}

// Typed from 00e02540
pub fn hkx_animated_vector_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a10c;
    install(e, object, VTABLE);
}

// Typed from 00e02580
pub fn hkx_animated_quaternion_finish_loaded(e: &mut Engine, object: Ptr) {
    const VTABLE: u32 = 0x010e_a154;
    install(e, object, VTABLE);
}

// Typed from 00e02630
pub fn hkx_animated_matrix_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) -> u32 {
    const VTABLE: u32 = 0x010e_a188;
    install(e, object, VTABLE);
    object.addr()
}

// Typed from 00e026e0
pub fn hkx_animated_float_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010e_a1ac;
    install(e, object, VTABLE);
}

// Typed from 00e02700
pub fn hk_align_scene_to_node_options_finish_loaded(e: &mut Engine, object: Ptr, flag: u32) {
    const CONSTRUCT: u32 = 0x00e4_af80;
    finish_at(e, object, flag, 0, CONSTRUCT);
}

// Typed from 00e02730
pub fn hk_align_scene_to_node_options_probe_vtable(e: &mut Engine) -> u32 {
    const SIZE: u32 = 0x20;
    const CONSTRUCT: u32 = 0x00e4_af80;
    probe(e, SIZE, CONSTRUCT, None)
}

// Typed from 00e02780
pub fn hk_ostream_finish_loaded(e: &mut Engine, object: Ptr, _flag: u32) {
    const VTABLE: u32 = 0x010c_9314;
    finish_referenced(e, object, VTABLE);
}

fn finish_motion(e: &mut Engine, object: Ptr, mode: u32, table: u32) {
    if object.is_null() {
        return;
    }
    let base = object.addr();
    e.mem.set_u32(base, 0x010c_59f4);
    if mode != 0 {
        // The serialized motion field stores the high half of 1.0f32.
        e.mem.set_u16(base + 0x11e, 0x3f80);
    }
    e.mem.set_u32(base, table);
}

// Typed from 00e00120
pub fn restore_vtable_and_fields_ov4(e: &mut Engine, object: Ptr, mode: u32) {
    finish_motion(e, object, mode, 0x010c_6cdc);
}

// Typed from 00e002f0
pub fn restore_vtable_and_fields_ov5(e: &mut Engine, object: Ptr, mode: u32) {
    finish_motion(e, object, mode, 0x010c_6ea4);
}

// Typed from 00e00450
pub fn restore_vtable_and_fields_ov6(e: &mut Engine, object: Ptr, mode: u32) {
    finish_motion(e, object, mode, 0x010c_6dc4);
}

// Typed from 00dffde0
pub fn hkp_thin_box_motion_finish_loaded(e: &mut Engine, object: Ptr, mode: u32) {
    finish_motion(e, object, mode, 0x010c_6e34);
}

// Typed from 00dffe80
pub fn hkp_sphere_motion_finish_loaded(e: &mut Engine, object: Ptr, mode: u32) {
    finish_motion(e, object, mode, 0x010c_6d54);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00df_fde0, hkp_thin_box_motion_finish_loaded(Ptr, u32)),
        entry!(0x00df_fe80, hkp_sphere_motion_finish_loaded(Ptr, u32)),
        entry!(0x00e0_0120, restore_vtable_and_fields_ov4(Ptr, u32)),
        entry!(0x00e0_02f0, restore_vtable_and_fields_ov5(Ptr, u32)),
        entry!(0x00e0_0450, restore_vtable_and_fields_ov6(Ptr, u32)),
        entry!(0x00cf_69a0, hk_referenced_object_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00d1_f180, hkp_entity_finish_loaded(Ptr, u32)),
        entry!(0x00d1_f1a0, hkp_entity_probe_vtable() -> u32),
        entry!(0x00d4_7f40, call_finish_loaded_1(Ptr, u32)),
        entry!(0x00d4_7f70, call_finish_loaded_2(Ptr, u32)),
        entry!(0x00d4_8350, hkp_physics_data_finish_loaded(Ptr, u32)),
        entry!(0x00d4_9530, hkp_rigid_body_finish_loaded(u32, u32)),
        entry!(0x00d4_9550, hkp_rigid_body_probe_vtable() -> u32),
        entry!(
            0x00d4_b170,
            hkp_storage_extended_mesh_shape_mesh_subpart_storage_finish_loaded(Ptr, u32)
        ),
        entry!(0x00d4_b1a0, hkp_storage_extended_mesh_shape_mesh_subpart_storage_probe_vtable() -> u32),
        entry!(
            0x00d4_b1d0,
            hkp_storage_extended_mesh_shape_shape_subpart_storage_finish_loaded(Ptr, u32)
        ),
        entry!(0x00d4_b200, hkp_storage_extended_mesh_shape_shape_subpart_storage_probe_vtable() -> u32),
        entry!(
            0x00d4_b230,
            hkp_storage_extended_mesh_shape_finish_loaded(Ptr, u32)
        ),
        entry!(0x00d4_b260, hkp_storage_extended_mesh_shape_probe_vtable() -> u32),
        entry!(0x00d4_b2d0, finish_loaded_1(Ptr, u32)),
        entry!(0x00d4_b300, hkp_extended_mesh_shape_finish_loaded(Ptr, u32)),
        entry!(0x00d4_b330, hkp_extended_mesh_shape_probe_vtable() -> u32),
        entry!(
            0x00d4_be30,
            hkp_storage_mesh_shape_subpart_storage_finish_loaded(Ptr, u32)
        ),
        entry!(0x00d4_be60, hkp_storage_mesh_shape_subpart_storage_probe_vtable() -> u32),
        entry!(0x00d4_be90, hkp_storage_mesh_shape_finish_loaded(Ptr, u32)),
        entry!(0x00d4_bec0, hkp_storage_mesh_shape_probe_vtable() -> u32),
        entry!(0x00d4_bf10, hkp_mesh_shape_finish_loaded(Ptr, u32)),
        entry!(0x00d4_bf40, hkp_mesh_shape_probe_vtable() -> u32),
        entry!(0x00d6_ae90, hkp_world_cinfo_finish_loaded(Ptr, u32)),
        entry!(0x00d6_aec0, hkp_world_cinfo_probe_vtable() -> u32),
        entry!(0x00d9_f6d0, hkp_simulation_finish_loaded(u32, u32)),
        entry!(0x00da_0760, hk_local_frame_group_finish_loaded(Ptr, u32)),
        entry!(0x00da_07b0, hk_simple_local_frame_finish_loaded(Ptr, u32)),
        entry!(
            0x00da_0b10,
            hkp_single_shape_container_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00db_7c20, hkp_physics_system_finish_loaded(Ptr, u32)),
        entry!(0x00dc_cae0, call_finish_loaded_3(Ptr, u32)),
        entry!(
            0x00dc_ed50,
            hkp_breakable_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00dc_ed70, hkp_breakable_constraint_data_probe_vtable() -> u32),
        entry!(0x00de_81a0, finish_loaded_2(Ptr, u32)),
        entry!(0x00df_6440, hkp_world_finish_loaded(Ptr, u32)),
        entry!(0x00df_6470, hkp_world_probe_vtable() -> u32),
        entry!(0x00df_b2b0, hkp_mopp_bv_tree_shape_probe_vtable() -> u32),
        entry!(
            0x00df_b390,
            hk_memory_resource_handle_external_link_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_b3d0,
            hk_memory_resource_handle_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_b400, hk_memory_resource_handle_probe_vtable() -> u32),
        entry!(
            0x00df_b430,
            hk_memory_resource_container_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_b460, hk_memory_resource_container_probe_vtable() -> u32),
        entry!(0x00df_b950, finish_loaded_3(Ptr, u32)),
        entry!(0x00df_b9f0, hka_skeleton_finish_loaded(Ptr, u32)),
        entry!(0x00df_ba50, hka_mesh_binding_finish_loaded(Ptr, u32)),
        entry!(0x00df_ba80, hka_mesh_binding_probe_vtable() -> u32),
        entry!(0x00df_bbf0, call_finish_loaded_4(Ptr, u32)),
        entry!(0x00df_bc30, call_finish_loaded_5(Ptr, u32)),
        entry!(0x00df_bc80, call_finish_loaded_6(Ptr, u32)),
        entry!(
            0x00df_bf50,
            hkp_vehicle_default_suspension_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00df_c060, hkp_vehicle_default_brake_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00df_c130, hkp_vehicle_data_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00df_c280, hkp_tyremarks_wheel_finish_loaded(Ptr, u32)),
        entry!(0x00df_c2a0, hkp_tyremarks_info_finish_loaded(Ptr, u32)),
        entry!(
            0x00df_c3e0,
            hkp_serialized_agent_nn_entry_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_c470,
            hkp_serialized_display_rb_transforms_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_c520,
            hkp_powered_chain_mapper_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_c620, hkp_mopp_code_finish_loaded(Ptr, u32)),
        entry!(
            0x00df_c6c0,
            hkp_wheel_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_c730,
            hkp_stiff_spring_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_c770,
            hkp_stiff_spring_chain_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_c7a0, hkp_stiff_spring_chain_data_probe_vtable() -> u32),
        entry!(0x00df_c830, hkp_simple_shape_phantom_probe_vtable() -> u32),
        entry!(
            0x00df_c900,
            hkp_rotational_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_ca90,
            hkp_pulley_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_cb00,
            hkp_prismatic_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_cb40, hkp_powered_chain_data_finish_loaded(Ptr, u32)),
        entry!(0x00df_cb70, hkp_powered_chain_data_probe_vtable() -> u32),
        entry!(
            0x00df_cbf0,
            hkp_point_to_plane_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_cc60,
            hkp_limited_hinge_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_ccd0, hkp_hinge_limits_data_finish_loaded(Ptr, u32)),
        entry!(
            0x00df_cd40,
            hkp_hinge_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_cd80, finish_loaded_4(Ptr, u32)),
        entry!(
            0x00df_cde0,
            hkp_ball_socket_chain_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_ce10, hkp_ball_socket_chain_data_probe_vtable() -> u32),
        entry!(
            0x00df_ce90,
            hkp_ball_and_socket_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_cf40, hkp_simple_mesh_shape_probe_vtable() -> u32),
        entry!(0x00df_d1e0, hkp_list_shape_finish_loaded(Ptr, u32)),
        entry!(0x00df_d200, hkp_list_shape_probe_vtable() -> u32),
        entry!(
            0x00df_d260,
            hkp_convex_vertices_shape_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_d280, hkp_convex_vertices_shape_probe_vtable() -> u32),
        entry!(
            0x00df_d300,
            hkp_compressed_mesh_shape_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_d320, hkp_compressed_mesh_shape_probe_vtable() -> u32),
        entry!(0x00df_d570, finish_loaded_5(Ptr, u32)),
        entry!(0x00df_d600, hkx_vertex_buffer_finish_loaded(Ptr, u32)),
        entry!(0x00df_d630, hkx_vertex_buffer_probe_vtable() -> u32),
        entry!(0x00df_d770, finish_loaded_6(Ptr, u32)),
        entry!(0x00df_d990, hkx_material_finish_loaded(Ptr, u32)),
        entry!(0x00df_da10, finish_loaded_7(Ptr, u32)),
        entry!(0x00df_da50, hkx_environment_finish_loaded(Ptr, u32)),
        entry!(0x00df_da80, hkx_environment_probe_vtable() -> u32),
        entry!(0x00df_dad0, finish_loaded_8(Ptr, u32)),
        entry!(0x00df_db50, hkx_sparsely_animated_enum_finish_loaded(Ptr)),
        entry!(0x00df_db70, hkx_enum_finish_loaded(Ptr)),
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
        entry!(0x00df_e280, hka_ragdoll_instance_probe_vtable() -> u32),
        entry!(
            0x00df_e2d0,
            hka_skeleton_mapper_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_e340,
            hka_interleaved_uncompressed_animation_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00df_e410,
            hka_footstep_analysis_info_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_e440, hka_footstep_analysis_info_probe_vtable() -> u32),
        entry!(
            0x00df_e490,
            hka_footstep_analysis_info_container_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_e500,
            hka_default_animated_reference_frame_finish_loaded(u32, u32)
        ),
        entry!(
            0x00df_e690,
            hka_animation_preview_color_container_finish_loaded(u32, u32)
        ),
        entry!(0x00df_e700, hka_animation_container_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00df_e990, hka_animation_binding_finish_loaded(Ptr, u32)),
        entry!(0x00df_eb60, hkp_vehicle_ray_cast_batching_manager_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00df_ebd0, hkp_vehicle_manager_finish_loaded(Ptr)),
        entry!(
            0x00df_ec10,
            hkp_vehicle_linear_cast_batching_manager_finish_loaded(Ptr)
        ),
        entry!(
            0x00df_ec70,
            hkp_vehicle_driver_input_analog_status_finish_loaded(Ptr)
        ),
        entry!(
            0x00df_ec90,
            hkp_vehicle_default_analog_driver_input_finish_loaded(Ptr)
        ),
        entry!(
            0x00df_ecd0,
            hkp_vehicle_default_velocity_damper_finish_loaded(Ptr)
        ),
        entry!(
            0x00df_ed10,
            hkp_vehicle_default_transmission_finish_loaded(Ptr)
        ),
        entry!(0x00df_ee00, hkp_vehicle_default_steering_finish_loaded(Ptr, u32) -> u32),
        entry!(
            0x00df_eea0,
            hkp_vehicle_default_engine_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_eee0,
            hkp_vehicle_default_aerodynamics_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_eff0,
            hkp_serialized_display_marker_list_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_f0d0,
            hkp_serialized_display_marker_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_f170, hkp_projectile_gun_finish_loaded(Ptr, u32)),
        entry!(0x00df_f1a0, hkp_projectile_gun_probe_vtable() -> u32),
        entry!(0x00df_f2e0, hkp_mounted_ball_gun_finish_loaded(Ptr, u32)),
        entry!(0x00df_f310, hkp_mounted_ball_gun_probe_vtable() -> u32),
        entry!(0x00df_f4c0, hkp_gravity_gun_finish_loaded(Ptr, u32)),
        entry!(0x00df_f4f0, hkp_gravity_gun_probe_vtable() -> u32),
        entry!(0x00df_f520, hkp_first_person_gun_finish_loaded(Ptr, u32)),
        entry!(0x00df_f550, hkp_first_person_gun_probe_vtable() -> u32),
        entry!(
            0x00df_f5e0,
            hkp_display_binding_data_rigid_body_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_f600,
            hkp_display_binding_data_physics_system_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_f620,
            hkp_display_binding_data_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00df_f890,
            hkp_disable_entity_collision_filter_finish_loaded(u32, u32)
        ),
        entry!(0x00df_f8b0, hkp_disable_entity_collision_filter_probe_vtable() -> u32),
        entry!(
            0x00df_fa50,
            hkp_constrained_system_filter_finish_loaded(Ptr, u32)
        ),
        entry!(0x00df_fa70, hkp_constrained_system_filter_probe_vtable() -> u32),
        entry!(0x00df_fb80, hkp_ball_gun_finish_loaded(Ptr, u32)),
        entry!(0x00df_fbb0, hkp_ball_gun_probe_vtable() -> u32),
        entry!(
            0x00df_fc80,
            hkp_convex_piece_stream_data_finish_loaded(Ptr, u32)
        ),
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
        entry!(0x00df_ffa0, hkp_malleable_constraint_data_probe_vtable() -> u32),
        entry!(
            0x00df_ffe0,
            hkp_linear_parametric_curve_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00e0_00c0,
            hkp_generic_constraint_data_finish_loaded(Ptr, u32)
        ),
        entry!(0x00e0_00e0, hkp_generic_constraint_data_probe_vtable() -> u32),
        entry!(
            0x00e0_0180,
            hkp_default_world_memory_watch_dog_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00e0_0350,
            hkp_callback_constraint_motor_finish_loaded(Ptr, u32)
        ),
        entry!(0x00e0_03b0, hkp_caching_shape_phantom_probe_vtable() -> u32),
        entry!(0x00e0_04d0, hkp_aabb_phantom_probe_vtable() -> u32),
        entry!(0x00e0_05f0, hkp_tri_sampled_height_field_collection_probe_vtable() -> u32),
        entry!(0x00e0_06b0, hkp_tri_sampled_height_field_bv_tree_shape_probe_vtable() -> u32),
        entry!(0x00e0_0810, hkp_shape_info_finish_loaded(Ptr, u32)),
        entry!(0x00e0_0a60, hkp_null_collision_filter_probe_vtable() -> u32),
        entry!(0x00e0_0b80, hkp_group_filter_probe_vtable() -> u32),
        entry!(0x00e0_0cd0, hkp_fast_mesh_shape_probe_vtable() -> u32),
        entry!(
            0x00e0_0d10,
            hkp_default_convex_list_filter_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00e0_0d50,
            hkp_cylinder_shape_finish_loaded_object(Ptr, u32)
        ),
        entry!(0x00e0_0d70, hkp_cylinder_shape_probe_vtable() -> u32),
        entry!(
            0x00e0_0db0,
            hkp_convex_vertices_connectivity_finish_loaded_object(Ptr, u32)
        ),
        entry!(
            0x00e0_0f70,
            hkp_convex_piece_mesh_shape_finish_loaded(Ptr, u32)
        ),
        entry!(0x00e0_0f90, hkp_convex_piece_mesh_shape_probe_vtable() -> u32),
        entry!(0x00e0_1230, hkp_collision_filter_list_probe_vtable() -> u32),
        entry!(
            0x00e0_1530,
            hkx_vertex_vector_data_channel_finish_loaded(Ptr)
        ),
        entry!(0x00e0_1570, hkx_vertex_selection_channel_finish_loaded(Ptr)),
        entry!(0x00e0_15b0, hkx_vertex_int_data_channel_finish_loaded(Ptr)),
        entry!(
            0x00e0_1660,
            hkx_vertex_float_data_channel_finish_loaded(Ptr)
        ),
        entry!(
            0x00e0_16a0,
            hkx_triangle_selection_channel_finish_loaded(Ptr)
        ),
        entry!(0x00e0_18e0, hkx_sparsely_animated_string_finish_loaded(Ptr, u32) -> u32),
        entry!(
            0x00e0_19f0,
            hkx_sparsely_animated_int_finish_loaded(Ptr, u32)
        ),
        entry!(
            0x00e0_1a30,
            hkx_sparsely_animated_bool_finish_loaded(Ptr, u32)
        ),
        entry!(0x00e0_1b10, hkx_skin_binding_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00e0_1cf0, hkx_node_selection_set_finish_loaded(Ptr, u32)),
        entry!(0x00e0_1e20, hkx_mesh_finish_loaded(Ptr, u32)),
        entry!(0x00e0_1e50, hkx_mesh_probe_vtable() -> u32),
        entry!(0x00e0_1f50, hkx_mesh_section_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00e0_20c0, hkx_material_shader_set_finish_loaded(Ptr, u32)),
        entry!(0x00e0_20f0, hkx_material_shader_set_probe_vtable() -> u32),
        entry!(0x00e0_2280, hkx_material_effect_finish_loaded(Ptr, u32)),
        entry!(0x00e0_2360, hkx_light_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00e0_23a0, hkx_index_buffer_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00e0_2480, hkx_edge_selection_channel_finish_loaded(Ptr)),
        entry!(0x00e0_24c0, hkx_camera_finish_loaded(Ptr)),
        entry!(0x00e0_2500, hkx_attribute_holder_finish_loaded(Ptr)),
        entry!(0x00e0_2540, hkx_animated_vector_finish_loaded(Ptr)),
        entry!(0x00e0_2580, hkx_animated_quaternion_finish_loaded(Ptr)),
        entry!(0x00e0_2630, hkx_animated_matrix_finish_loaded(Ptr, u32) -> u32),
        entry!(0x00e0_26e0, hkx_animated_float_finish_loaded(Ptr, u32)),
        entry!(
            0x00e0_2700,
            hk_align_scene_to_node_options_finish_loaded(Ptr, u32)
        ),
        entry!(0x00e0_2730, hk_align_scene_to_node_options_probe_vtable() -> u32),
        entry!(0x00e0_2780, hk_ostream_finish_loaded(Ptr, u32)),
    ]
}
