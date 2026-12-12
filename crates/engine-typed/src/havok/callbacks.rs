//! Havok class metadata, empty interface methods and object cleanup callbacks.
//! A cleanup entry has a cdecl object argument. Some of the registered interfaces
//! expose the word returned in EAX, while the others have a void signature.

use engine_core::{args, entry, AbiFn, Engine, Ptr};

const DELETING_DESTRUCTOR: u32 = 0;
const KEEP_STORAGE: u32 = 0;

fn cleanup(e: &mut Engine, object: Ptr) -> u32 {
    e.vcall(object.addr(), DELETING_DESTRUCTOR, &args![KEEP_STORAGE])
        .u32()
}

// Typed from 00c69220
pub fn bhk_world_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RECORD: u32 = 0x0126_7824;
    RECORD
}

// Typed from 00c6b940
pub fn bhk_ni_collision_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_7b70;
    RECORD
}

// Typed from 00c7fa60
pub fn bhk_stiff_spring_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85f8;
    RECORD
}

// Typed from 00c87c80
pub fn bhk_ref_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8160;
    RECORD
}

// Typed from 00c88370
pub fn weapon_object_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_817c;
    RECORD
}

// Typed from 00c88400
pub fn bhk_limited_hinge_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_831c;
    RECORD
}

// Typed from 00c8a790
pub fn bhk_binary_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8198;
    RECORD
}

// Typed from 00c903d0
pub fn return_constant_00c903d0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e388;
    RECORD
}

// Typed from 00ca34b0
pub fn hk_packed_ni_tri_strips_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82bc;
    RECORD
}

// Typed from 00ca5300
pub fn bhk_packed_ni_tri_strips_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82dc;
    RECORD
}

// Typed from 00ca6600
pub fn bhk_ni_tri_strips_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_82e8;
    RECORD
}

// Typed from 00ca9910
pub fn bhk_malleable_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8310;
    RECORD
}

// Typed from 00cb8460
pub fn bhk_orient_hinged_body_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_83ec;
    RECORD
}

// Typed from 00cb9250
pub fn bhk_force_controller_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_83f4;
    RECORD
}

// Typed from 00cb9b50
pub fn bhk_ball_and_socket_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_864c;
    RECORD
}

// Typed from 00cb9c00
pub fn bhk_ragdoll_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8610;
    RECORD
}

// Typed from 00cba1c0
pub fn bhk_ragdoll_template_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8400;
    RECORD
}

// Typed from 00cbaf80
pub fn bhk_ragdoll_template_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8408;
    RECORD
}

// Typed from 00cbb8a0
pub fn hkp_unary_action_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8a14;
    RECORD
}

// Typed from 00cc04c0
pub fn hk_ostream_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8560;
    RECORD
}

// Typed from 00cc0770
pub fn hk_array_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8ad8;
    RECORD
}

// Typed from 00cc1e30
pub fn bhk_extra_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8598;
    RECORD
}

// Typed from 00cc2b30
pub fn bhk_spring_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85b0;
    RECORD
}

// Typed from 00cc32e0
pub fn bhk_motor_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85bc;
    RECORD
}

// Typed from 00cc3a20
pub fn bhk_dashpot_action_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_85c8;
    RECORD
}

// Typed from 00cc5ed0
pub fn bhk_ragdoll_limits_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8604;
    RECORD
}

// Typed from 00cc74c0
pub fn bhk_prismatic_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_861c;
    RECORD
}

// Typed from 00cc7d70
pub fn bhk_fixed_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8628;
    RECORD
}

// Typed from 00cc7d90
pub fn bhk_generic_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8f78;
    RECORD
}

// Typed from 00cc84f0
pub fn bhk_hinge_limits_constraint_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8634;
    RECORD
}

// Typed from 00cc9db0
pub fn bhk_mopp_bv_tree_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8658;
    RECORD
}

// Typed from 00ccb130
pub fn bhk_plane_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8670;
    RECORD
}

// Typed from 00ccb150
pub fn bhk_height_field_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8f90;
    RECORD
}

// Typed from 00ccb990
pub fn bhk_extended_mesh_shape_data_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8684;
    RECORD
}

// Typed from 00ccbb30
pub fn bhk_extended_mesh_shape_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_867c;
    RECORD
}

// Typed from 00cd2890
pub fn return_constant_00cd2890(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b2c0;
    RECORD
}

// Typed from 00cd4b50
pub fn hk_matrix3_get_identity(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8370;
    RECORD
}

// Typed from 00cf41b0
pub fn bhk_position_constraint_motor_get_rtti(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8730;
    RECORD
}

// Typed from 00cf4ef0
pub fn hkp_binary_action_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_9168;
    RECORD
}

// Typed from 00cf69b0
pub fn return_constant_00cf69b0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e378;
    RECORD
}

// Typed from 00cfdad0
pub fn hkp_simple_constraint_contact_mgr_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8798;
    RECORD
}

// Typed from 00d078d0
pub fn hkp_simulation_island_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87cc;
    RECORD
}

// Typed from 00d10790
pub fn return_constant_00d10790(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87fc;
    RECORD
}

// Typed from 00d107a0
pub fn hkp_null_agent_get_null_agent(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_87fc;
    RECORD
}

// Typed from 00d27560
pub fn hk_buffered_stream_writer_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_89e4;
    RECORD
}

// Typed from 00d47f90
pub fn return_constant_00d47f90(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_8b54;
    RECORD
}

// Typed from 00d48360
pub fn return_constant_00d48360(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_f9a4;
    RECORD
}

// Typed from 00d495f0
pub fn return_constant_00d495f0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_fb34;
    RECORD
}

// Typed from 00d9f6e0
pub fn return_constant_00d9f6e0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c4f4;
    RECORD
}

// Typed from 00d9fc60
pub fn hkp_default_toi_resource_mgr_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_955c;
    RECORD
}

// Typed from 00da0910
pub fn return_constant_00da0910(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6bec;
    RECORD
}

// Typed from 00da0950
pub fn return_constant_00da0950(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6c64;
    RECORD
}

// Typed from 00da0b20
pub fn return_constant_00da0b20(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6fd0;
    RECORD
}

// Typed from 00dc0eb0
pub fn hk_native_resource_get_name(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_6ab4;
    RECORD
}

// Typed from 00dc0fb0
pub fn hk_version_util_get_current_version(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_f830;
    RECORD
}

// Typed from 00dfb590
pub fn return_constant_00dfb590(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_dc5c;
    RECORD
}

// Typed from 00dfb8d0
pub fn return_constant_00dfb8d0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_e0ec;
    RECORD
}

// Typed from 00dfbb70
pub fn return_constant_00dfbb70(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_e90c;
    RECORD
}

// Typed from 00dfbd30
pub fn return_constant_00dfbd30(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ec3c;
    RECORD
}

// Typed from 00dfbf60
pub fn return_constant_00dfbf60(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_f89c;
    RECORD
}

// Typed from 00dfc070
pub fn return_constant_00dfc070(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_f9f4;
    RECORD
}

// Typed from 00dfc140
pub fn return_constant_00dfc140(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ff44;
    RECORD
}

// Typed from 00dfc290
pub fn return_constant_00dfc290(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_00cc;
    RECORD
}

// Typed from 00dfc2b0
pub fn return_constant_00dfc2b0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_00dc;
    RECORD
}

// Typed from 00dfc480
pub fn return_constant_00dfc480(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_04ac;
    RECORD
}

// Typed from 00dfc530
pub fn return_constant_00dfc530(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_0654;
    RECORD
}

// Typed from 00dfc630
pub fn return_constant_00dfc630(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0102_e368;
    RECORD
}

// Typed from 00dfc6d0
pub fn return_constant_00dfc6d0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0a64;
    RECORD
}

// Typed from 00dfc740
pub fn return_constant_00dfc740(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0aac;
    RECORD
}

// Typed from 00dfc910
pub fn return_constant_00dfc910(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_11ec;
    RECORD
}

// Typed from 00dfc9a0
pub fn return_constant_00dfc9a0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0af4;
    RECORD
}

// Typed from 00dfca30
pub fn return_constant_00dfca30(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b71c;
    RECORD
}

// Typed from 00dfcaa0
pub fn return_constant_00dfcaa0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_a04c;
    RECORD
}

// Typed from 00dfcb10
pub fn return_constant_00dfcb10(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0b3c;
    RECORD
}

// Typed from 00dfcc00
pub fn return_constant_00dfcc00(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_37e4;
    RECORD
}

// Typed from 00dfcc70
pub fn return_constant_00dfcc70(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_89e4;
    RECORD
}

// Typed from 00dfcce0
pub fn return_constant_00dfcce0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0be4;
    RECORD
}

// Typed from 00dfcd50
pub fn return_constant_00dfcd50(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_91ec;
    RECORD
}

// Typed from 00dfcea0
pub fn return_constant_00dfcea0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0cd4;
    RECORD
}

// Typed from 00dfd120
pub fn return_constant_00dfd120(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_222c;
    RECORD
}

// Typed from 00dfdb60
pub fn return_constant_00dfdb60(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_351c;
    RECORD
}

// Typed from 00dfdb80
pub fn return_constant_00dfdb80(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_352c;
    RECORD
}

// Typed from 00dfde50
pub fn return_constant_00dfde50(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_3cc0;
    RECORD
}

// Typed from 00dfdfc0
pub fn return_constant_00dfdfc0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_3e5c;
    RECORD
}

// Typed from 00dfe350
pub fn return_constant_00dfe350(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5474;
    RECORD
}

// Typed from 00dfe4a0
pub fn return_constant_00dfe4a0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_56d4;
    RECORD
}

// Typed from 00dfe510
pub fn return_constant_00dfe510(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_57a4;
    RECORD
}

// Typed from 00dfe6a0
pub fn return_constant_00dfe6a0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_58c8;
    RECORD
}

// Typed from 00dfe710
pub fn return_constant_00dfe710(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_59ac;
    RECORD
}

// Typed from 00dfeb00
pub fn return_constant_00dfeb00(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5ae4;
    RECORD
}

// Typed from 00dfeb70
pub fn return_constant_00dfeb70(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5b68;
    RECORD
}

// Typed from 00dfebe0
pub fn return_constant_00dfebe0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5b4c;
    RECORD
}

// Typed from 00dfec20
pub fn return_constant_00dfec20(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5bfc;
    RECORD
}

// Typed from 00dfec80
pub fn return_constant_00dfec80(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5d94;
    RECORD
}

// Typed from 00dfeca0
pub fn return_constant_00dfeca0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5da8;
    RECORD
}

// Typed from 00dfece0
pub fn return_constant_00dfece0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5e9c;
    RECORD
}

// Typed from 00dfed20
pub fn return_constant_00dfed20(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_5ff4;
    RECORD
}

// Typed from 00dfee10
pub fn return_constant_00dfee10(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_60c4;
    RECORD
}

// Typed from 00dfeeb0
pub fn return_constant_00dfeeb0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_62a4;
    RECORD
}

// Typed from 00dfeef0
pub fn return_constant_00dfeef0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_6394;
    RECORD
}

// Typed from 00dfef40
pub fn return_constant_00dfef40(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_ebf4;
    RECORD
}

// Typed from 00dff000
pub fn return_constant_00dff000(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_66fc;
    RECORD
}

// Typed from 00dff0e0
pub fn return_constant_00dff0e0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_676c;
    RECORD
}

// Typed from 00dff430
pub fn return_constant_00dff430(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_6dec;
    RECORD
}

// Typed from 00dff5f0
pub fn return_constant_00dff5f0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75cc;
    RECORD
}

// Typed from 00dff610
pub fn return_constant_00dff610(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75dc;
    RECORD
}

// Typed from 00dff630
pub fn return_constant_00dff630(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_75ec;
    RECORD
}

// Typed from 00dffaf0
pub fn return_constant_00dffaf0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_d658;
    RECORD
}

// Typed from 00dffc90
pub fn return_constant_00dffc90(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_7c24;
    RECORD
}

// Typed from 00dffdb0
pub fn return_constant_00dffdb0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c0d8;
    RECORD
}

// Typed from 00dffe10
pub fn return_constant_00dffe10(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6e34;
    RECORD
}

// Typed from 00dffe50
pub fn return_constant_00dffe50(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_3838;
    RECORD
}

// Typed from 00dffeb0
pub fn return_constant_00dffeb0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6d54;
    RECORD
}

// Typed from 00dffef0
pub fn return_constant_00dffef0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b798;
    RECORD
}

// Typed from 00dfff50
pub fn return_constant_00dfff50(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_a004;
    RECORD
}

// Typed from 00dffff0
pub fn return_constant_00dffff0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_80b4;
    RECORD
}

// Typed from 00e00150
pub fn return_constant_00e00150(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6cdc;
    RECORD
}

// Typed from 00e00190
pub fn return_constant_00e00190(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_81a4;
    RECORD
}

// Typed from 00e00320
pub fn return_constant_00e00320(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6ea4;
    RECORD
}

// Typed from 00e00360
pub fn return_constant_00e00360(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_83b4;
    RECORD
}

// Typed from 00e00480
pub fn return_constant_00e00480(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6dc4;
    RECORD
}

// Typed from 00e005a0
pub fn return_constant_00e005a0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_749c;
    RECORD
}

// Typed from 00e00780
pub fn return_constant_00e00780(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_c41c;
    RECORD
}

// Typed from 00e007e0
pub fn return_constant_00e007e0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_b5ac;
    RECORD
}

// Typed from 00e00820
pub fn return_constant_00e00820(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_8824;
    RECORD
}

// Typed from 00e00970
pub fn return_constant_00e00970(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_88b4;
    RECORD
}

// Typed from 00e00a10
pub fn return_constant_00e00a10(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0e18;
    RECORD
}

// Typed from 00e00b30
pub fn return_constant_00e00b30(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_e4bc;
    RECORD
}

// Typed from 00e00d20
pub fn return_constant_00e00d20(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_63cc;
    RECORD
}

// Typed from 00e00dc0
pub fn return_constant_00e00dc0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_8d8c;
    RECORD
}

// Typed from 00e00ed0
pub fn return_constant_00e00ed0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_0e5c;
    RECORD
}

// Typed from 00e00f40
pub fn return_constant_00e00f40(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_102c;
    RECORD
}

// Typed from 00e010b0
pub fn return_constant_00e010b0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010d_10c4;
    RECORD
}

// Typed from 00e01130
pub fn return_constant_00e01130(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_901c;
    RECORD
}

// Typed from 00e01370
pub fn return_constant_00e01370(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_e25c;
    RECORD
}

// Typed from 00e013e0
pub fn return_constant_00e013e0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_6ff8;
    RECORD
}

// Typed from 00e01440
pub fn return_constant_00e01440(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_70b4;
    RECORD
}

// Typed from 00e014c0
pub fn hk_memory_mesh_shape_get_class_type(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x0126_e330;
    RECORD
}

// Typed from 00e01540
pub fn return_constant_00e01540(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9300;
    RECORD
}

// Typed from 00e01580
pub fn return_constant_00e01580(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9358;
    RECORD
}

// Typed from 00e015c0
pub fn return_constant_00e015c0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_93ac;
    RECORD
}

// Typed from 00e01670
pub fn return_constant_00e01670(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_943c;
    RECORD
}

// Typed from 00e016b0
pub fn return_constant_00e016b0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9494;
    RECORD
}

// Typed from 00e018f0
pub fn return_constant_00e018f0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9614;
    RECORD
}

// Typed from 00e01a00
pub fn return_constant_00e01a00(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_350c;
    RECORD
}

// Typed from 00e01a40
pub fn return_constant_00e01a40(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_96c8;
    RECORD
}

// Typed from 00e01b20
pub fn return_constant_00e01b20(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_977c;
    RECORD
}

// Typed from 00e01f60
pub fn return_constant_00e01f60(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9b7c;
    RECORD
}

// Typed from 00e02370
pub fn return_constant_00e02370(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9e74;
    RECORD
}

// Typed from 00e023b0
pub fn return_constant_00e023b0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9f48;
    RECORD
}

// Typed from 00e02490
pub fn return_constant_00e02490(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_9fa4;
    RECORD
}

// Typed from 00e024d0
pub fn return_constant_00e024d0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a0a4;
    RECORD
}

// Typed from 00e02510
pub fn return_constant_00e02510(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_310c;
    RECORD
}

// Typed from 00e02550
pub fn return_constant_00e02550(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a10c;
    RECORD
}

// Typed from 00e02590
pub fn return_constant_00e02590(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a154;
    RECORD
}

// Typed from 00e02640
pub fn return_constant_00e02640(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a188;
    RECORD
}

// Typed from 00e026f0
pub fn return_constant_00e026f0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010e_a1ac;
    RECORD
}

// Typed from 00e027a0
pub fn return_constant_00e027a0(_e: &mut Engine) -> u32 {
    const RECORD: u32 = 0x010c_9314;
    RECORD
}

// Typed from 00c69230
pub fn bhk_world_q_cinfo_size(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf0
}

// Typed from 00c90e30
#[allow(clippy::too_many_arguments)]
pub fn constant_00c90e30(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
) -> u32 {
    0
}

// Typed from 00c9a420
pub fn constant_00c9a420(_e: &mut Engine, _this: u32, _unused_1: u32) -> bool {
    false
}

// Typed from 00c9e1a0
pub fn constant_00c9e1a0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x30
}

// Typed from 00ca3550
pub fn hk_packed_ni_tri_strips_shape_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x17
}

// Typed from 00ca98f0
pub fn constant_00ca98f0(_e: &mut Engine) -> u8 {
    0xff
}

// Typed from 00cb1570
pub fn hk_stream_reader_set_mark(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00cb1580
pub fn hk_stream_reader_rewind_to_mark(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cb1590
pub fn hk_stream_reader_seek(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32) -> u32 {
    1
}

// Typed from 00cb15d0
pub fn hk_stream_writer_seek(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00cbc440
pub fn constant_00cbc440(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00cbe230
pub fn hkp_hinge_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cbf270
pub fn hk_memory_allocator_can_alloc_total(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00cc9dc0
pub fn bhk_mopp_bv_tree_shape_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00cd0730
pub fn hk_free_list_memory_system_get_memory_snapshot(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    1
}

// Typed from 00cd2930
pub fn hkp_world_object_set_shape(_e: &mut Engine, _this: Ptr, _unused_0: u32) -> u32 {
    1
}

// Typed from 00cd8050
pub fn hkp_sphere_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00cd87f0
pub fn constant_00cd87f0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x20
}

// Typed from 00cdf6b0
pub fn hkp_malleable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xd
}

// Typed from 00cf2460
pub fn hkp_aabb_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d043d0
pub fn constant_00d043d0(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00d043e0
pub fn constant_00d043e0(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d10ac0
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d1f1d0
pub fn hkp_shape_container_get_collision_filter_info(
    _e: &mut Engine,
    _this: Ptr,
    _key: u32,
) -> u32 {
    0
}

// Typed from 00d1f220
pub fn hkp_simple_shape_phantom_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d22d60
pub fn constant_00d22d60(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x40
}

// Typed from 00d26390
pub fn constant_00d26390(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d26440
pub fn constant_00d26440(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d2b8b0
pub fn constant_00d2b8b0(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    1
}

// Typed from 00d46c90
pub fn returns_true_00d46c90(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    1
}

// Typed from 00d4dec0
pub fn hkp_breakable_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xc
}

// Typed from 00d52fb0
pub fn hkp_hinge_limits_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00d53c90
pub fn hkp_ball_socket_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x65
}

// Typed from 00d54280
pub fn hkp_ball_and_socket_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d571b0
pub fn hkp_cylinder_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    0x12
}

// Typed from 00d584f0
pub fn constant_00d584f0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0x60
}

// Typed from 00d5e0d0
pub fn constant_00d5e0d0(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00d5e0e0
pub fn constant_00d5e0e0(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d5e880
pub fn hk_solver_allocator_block_alloc(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00d847b0
pub fn point_to_plane_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xe
}

// Typed from 00d927f0
pub fn hkp_simple_contact_constraint_data_get_solver_results(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00d92810
pub fn hkp_simple_contact_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xb
}

// Typed from 00d9fb70
pub fn hkp_default_toi_resource_mgr_resources_depleted(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00d9fb80
pub fn hkp_default_toi_resource_mgr_cannot_solve(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) -> u32 {
    0
}

// Typed from 00da2b20
pub fn hk_stack_tracer_get_stack_trace(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00dba5b0
pub fn hk_serialize_deprecated_save_xml_packfile(
    _e: &mut Engine,
    _this: u32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    1
}

// Typed from 00dba5c0
pub fn hk_serialize_deprecated_is_loadable(_e: &mut Engine, _this: u32, _unused_0: u32) -> u32 {
    0
}

// Typed from 00dbb120
pub fn hk_data_world_native_new_class(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00dbb130
pub fn hk_data_world_native_new_array(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    0
}

// Typed from 00dbba40
pub fn constant_00dbba40(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u64 {
    0
}

// Typed from 00dceb80
pub fn hkp_physics_system_with_contacts_clone(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00deefc0
pub fn pulley_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0xf
}

// Typed from 00e04e50
pub fn hk_object_resource_get_name(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00e063d0
pub fn hkp_constraint_chain_instance_action_clone(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) -> Ptr {
    Ptr::NULL
}

// Typed from 00e09620
pub fn constant_00e09620(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0d
}

// Typed from 00e3af30
pub fn hkp_stiff_spring_chain_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x64
}

// Typed from 00e3b5b0
pub fn hkp_rotational_constraint_data_get_type(_e: &mut Engine) -> u32 {
    0x10
}

// Typed from 00e3b670
pub fn powered_chain_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    0x66
}

// Typed from 00e3c9d0
pub fn constant_00e3c9d0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0xf0
}

// Typed from 00e3ca00
pub fn constant_00e3ca00(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00e49030
pub fn constant_00e49030(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00e60670
pub fn constant_00e60670(_e: &mut Engine) -> u32 {
    0
}

// Typed from 00c6c760
pub fn ignore_00c6c760(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00c9e390
pub fn hkp_phantom_callback_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00cbbff0
pub fn hk_memory_system_garbage_collect(_e: &mut Engine, _this: Ptr) {}

// Typed from 00cd3b00
pub fn hkp_character_state_enter_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00cd3b10
pub fn hkp_character_state_leave_state(
    _e: &mut Engine,
    _this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00cf2f90
pub fn entity_added_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cf2fa0
pub fn entity_deleted_callback(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00cfb060
pub fn ignore_00cfb060(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00cfc580
pub fn ignore_00cfc580(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d02200
pub fn assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _agent: u32,
) {
}

// Typed from 00d02210
pub fn assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _first: u32,
    _second: u32,
    _third: u32,
) {
}

// Typed from 00d05db0
pub fn ignore_00d05db0(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d05de0
pub fn ignore_00d05de0(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d07120
pub fn ignore_00d07120(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d08370
pub fn ignore_00d08370(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d08380
pub fn ignore_00d08380(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0a2a0
pub fn ignore_00d0a2a0(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0b520
pub fn ignore_00d0b520(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d0bc50
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d0bcf0
pub fn hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00d10760
pub fn ignore_00d10760(_e: &mut Engine) {}

// Typed from 00d10770
pub fn ignore_00d10770(_e: &mut Engine) {}

// Typed from 00d10780
pub fn ignore_00d10780(_e: &mut Engine) {}

// Typed from 00d10ff0
pub fn check_determinism(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d1dec0
pub fn hkp_keyframed_rigid_motion_set_mass(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1ded0
pub fn hkp_keyframed_rigid_motion_set_mass_inv(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1dee0
pub fn hkp_keyframed_rigid_motion_set_inertia_local(_e: &mut Engine, _this: Ptr, _unused_0: u32) {}

// Typed from 00d1def0
pub fn hkp_keyframed_rigid_motion_set_inertia_inv_local(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df00
pub fn hkp_keyframed_rigid_motion_apply_linear_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df10
pub fn hkp_keyframed_rigid_motion_apply_point_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df20
pub fn hkp_keyframed_rigid_motion_apply_angular_impulse(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00d1df30
pub fn hkp_keyframed_rigid_motion_apply_force(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df40
pub fn hkp_keyframed_rigid_motion_apply_force_ov2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1df50
pub fn hkp_keyframed_rigid_motion_apply_torque(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1df60
pub fn hkp_keyframed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00d1e130
pub fn hkp_fixed_rigid_motion_set_step_position(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d1e140
pub fn hkp_fixed_rigid_motion_set_linear_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1e150
pub fn hkp_fixed_rigid_motion_set_angular_velocity(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d1f100
pub fn ignore_00d1f100(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f120
pub fn ignore_00d1f120(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d1f170
pub fn ignore_00d1f170(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00d1fa10
pub fn ignore_00d1fa10(_e: &mut Engine, _this: Ptr) {}

// Typed from 00d213f0
pub fn ignore_00d213f0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {}

// Typed from 00d21400
pub fn ignore_00d21400(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d21d00
#[allow(clippy::too_many_arguments)]
pub fn ignore_00d21d00(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d22db0
pub fn hk_display_capsule_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d39090
pub fn ignore_00d39090(_e: &mut Engine) {}

// Typed from 00d3dd00
pub fn ignore_00d3dd00(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32, _d: u32) {}

// Typed from 00d3fde0
pub fn ignore_00d3fde0(_e: &mut Engine) {}

// Typed from 00d42700
pub fn hkp_phantom_agent_process_collision(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42750
pub fn hkp_phantom_agent_get_closest_points(
    _e: &mut Engine,
    _this: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) {
}

// Typed from 00d42760
pub fn ignore_00d42760(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00d42770
pub fn hkp_phantom_agent_linear_cast(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00d42780
pub fn ignore_00d42780(_e: &mut Engine) {}

// Typed from 00d4b150
pub fn ignore_00d4b150(_e: &mut Engine) {}

// Typed from 00d4b290
pub fn ignore_00d4b290(_e: &mut Engine) {}

// Typed from 00d4b2b0
pub fn ignore_00d4b2b0(_e: &mut Engine) {}

// Typed from 00d4b360
pub fn ignore_00d4b360(_e: &mut Engine) {}

// Typed from 00d4b370
pub fn ignore_00d4b370(_e: &mut Engine) {}

// Typed from 00d4bef0
pub fn ignore_00d4bef0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d58500
pub fn hk_display_cylinder_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00d5e890
pub fn hk_solver_allocator_block_free(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) {
}

// Typed from 00d5fab0
pub fn hk_free_list_allocator_reserve_pages_from_system_memory(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
) {
}

// Typed from 00d6add0
pub fn ignore_00d6add0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00d87bd0
pub fn ignore_00d87bd0(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d87be0
pub fn ignore_00d87be0(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00d88300
pub fn shutdown_solver(_e: &mut Engine) {}

// Typed from 00d892d0
pub fn hk_solve_upload(_e: &mut Engine) {}

// Typed from 00da0600
pub fn ignore_00da0600(_e: &mut Engine) {}

// Typed from 00da0620
pub fn ignore_00da0620(_e: &mut Engine) {}

// Typed from 00da0640
pub fn ignore_00da0640(_e: &mut Engine) {}

// Typed from 00da0650
pub fn ignore_00da0650(_e: &mut Engine) {}

// Typed from 00da0960
pub fn hkp_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0980
pub fn hkp_material_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00da0990
pub fn hk_range_real_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09b0
pub fn hk_range_int32_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09d0
pub fn hk_ui_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da09f0
pub fn hk_gizmo_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a10
pub fn hk_modeler_node_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a30
pub fn hk_link_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a50
pub fn hk_semantics_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a70
pub fn hk_description_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0a90
pub fn hk_array_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ab0
pub fn hk_data_object_type_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da0ad0
pub fn hk_documentation_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00da2da0
pub fn ignore_00da2da0(_e: &mut Engine) {}

// Typed from 00dabe80
pub fn hkp_gsk_base_agent_process_collision(
    _e: &mut Engine,
    _unused_this: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}

// Typed from 00dccb20
pub fn ignore_00dccb20(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dccb40
pub fn ignore_00dccb40(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dcee70
pub fn hk_load_velocity_accumulators(_e: &mut Engine, _unused_1: u32) {}

// Typed from 00dd4b00
pub fn ignore_00dd4b00(_e: &mut Engine) {}

// Typed from 00dd51e0
pub fn hkp_mopp_shape_mediator_set_splitting_plane_directions(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00de1d10
pub fn hk_display_convex_build_geometry(_e: &mut Engine, _this: Ptr) {}

// Typed from 00de8140
pub fn ignore_00de8140(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8160
pub fn ignore_00de8160(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8180
pub fn ignore_00de8180(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de81c0
pub fn ignore_00de81c0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de81e0
pub fn ignore_00de81e0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8200
pub fn ignore_00de8200(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8220
pub fn ignore_00de8220(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8240
pub fn ignore_00de8240(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8260
pub fn ignore_00de8260(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8280
pub fn ignore_00de8280(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82a0
pub fn ignore_00de82a0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82c0
pub fn ignore_00de82c0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de82e0
pub fn ignore_00de82e0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8300
pub fn ignore_00de8300(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8320
pub fn ignore_00de8320(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8340
pub fn ignore_00de8340(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8360
pub fn ignore_00de8360(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8380
pub fn ignore_00de8380(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83a0
pub fn ignore_00de83a0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83c0
pub fn ignore_00de83c0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de83e0
pub fn ignore_00de83e0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8400
pub fn ignore_00de8400(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8420
pub fn ignore_00de8420(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8440
pub fn ignore_00de8440(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8460
pub fn ignore_00de8460(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8480
pub fn ignore_00de8480(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84a0
pub fn ignore_00de84a0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84c0
pub fn ignore_00de84c0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de84e0
pub fn ignore_00de84e0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8500
pub fn ignore_00de8500(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8520
pub fn ignore_00de8520(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8540
pub fn ignore_00de8540(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8590
pub fn ignore_00de8590(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85a0
pub fn ignore_00de85a0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85b0
pub fn ignore_00de85b0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85c0
pub fn ignore_00de85c0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85d0
pub fn ignore_00de85d0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85e0
pub fn ignore_00de85e0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de85f0
pub fn ignore_00de85f0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8600
pub fn ignore_00de8600(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8610
pub fn ignore_00de8610(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8620
pub fn ignore_00de8620(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8630
pub fn ignore_00de8630(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8640
pub fn ignore_00de8640(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8650
pub fn ignore_00de8650(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8660
pub fn ignore_00de8660(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8670
pub fn ignore_00de8670(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8680
pub fn ignore_00de8680(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8690
pub fn ignore_00de8690(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86a0
pub fn ignore_00de86a0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86b0
pub fn ignore_00de86b0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86c0
pub fn ignore_00de86c0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86d0
pub fn ignore_00de86d0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86e0
pub fn ignore_00de86e0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de86f0
pub fn ignore_00de86f0(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8700
pub fn ignore_00de8700(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8710
pub fn ignore_00de8710(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8720
pub fn ignore_00de8720(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8730
pub fn ignore_00de8730(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00de8740
pub fn ignore_00de8740(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00de8760
pub fn ignore_00de8760(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00df3160
pub fn hk_kd_tree_builder_sparse_writer_flush(_e: &mut Engine, _this: Ptr) {}

// Typed from 00df64a0
pub fn ignore_00df64a0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00df6540
pub fn ignore_00df6540(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb250
pub fn hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb350
pub fn hk_mesh_section_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb370
pub fn hk_mesh_section_cinfo_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb4b0
pub fn hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb4c0
pub fn hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb4e0
pub fn hka_key_frame_hierarchy_utility_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb500
pub fn hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb520
pub fn hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfb530
pub fn hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfb850
pub fn ignore_00dfb850(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb870
pub fn ignore_00dfb870(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfb910
pub fn ignore_00dfb910(_e: &mut Engine) {}

// Typed from 00dfb930
pub fn ignore_00dfb930(_e: &mut Engine) {}

// Typed from 00dfb9c0
pub fn ignore_00dfb9c0(_e: &mut Engine) {}

// Typed from 00dfbab0
pub fn ignore_00dfbab0(_e: &mut Engine) {}

// Typed from 00dfbb00
pub fn ignore_00dfbb00(_e: &mut Engine) {}

// Typed from 00dfbb10
pub fn ignore_00dfbb10(_e: &mut Engine) {}

// Typed from 00dfbcb0
pub fn ignore_00dfbcb0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbdb0
pub fn ignore_00dfbdb0(_e: &mut Engine) {}

// Typed from 00dfbe80
pub fn hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbea0
pub fn hkp_vehicle_friction_description_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbec0
pub fn hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfbee0
pub fn hkp_vehicle_friction_status_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfbf00
pub fn hkp_vehicle_friction_status_finish_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
) {
}

// Typed from 00dfbf10
pub fn hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(
    _e: &mut Engine,
    _unused_0: u32,
) {
}

// Typed from 00dfc020
pub fn ignore_00dfc020(_e: &mut Engine) {}

// Typed from 00dfc0f0
pub fn ignore_00dfc0f0(_e: &mut Engine) {}

// Typed from 00dfc210
pub fn ignore_00dfc210(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfc270
pub fn ignore_00dfc270(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfc3c0
pub fn ignore_00dfc3c0(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc3d0
pub fn ignore_00dfc3d0(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfc430
pub fn ignore_00dfc430(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc4c0
pub fn ignore_00dfc4c0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc4e0
pub fn ignore_00dfc4e0(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfc570
pub fn ignore_00dfc570(_e: &mut Engine) {}

// Typed from 00dfc580
pub fn ignore_00dfc580(_e: &mut Engine) {}

// Typed from 00dfc5a0
pub fn ignore_00dfc5a0(_e: &mut Engine) {}

// Typed from 00dfc5c0
pub fn ignore_00dfc5c0(_e: &mut Engine) {}

// Typed from 00dfc5e0
pub fn ignore_00dfc5e0(_e: &mut Engine) {}

// Typed from 00dfc640
pub fn ignore_00dfc640(_e: &mut Engine) {}

// Typed from 00dfc650
pub fn ignore_00dfc650(_e: &mut Engine) {}

// Typed from 00dfc670
pub fn ignore_00dfc670(_e: &mut Engine) {}

// Typed from 00dfc6b0
pub fn ignore_00dfc6b0(_e: &mut Engine) {}

// Typed from 00dfc6e0
pub fn ignore_00dfc6e0(_e: &mut Engine) {}

// Typed from 00dfc720
pub fn ignore_00dfc720(_e: &mut Engine) {}

// Typed from 00dfc750
pub fn ignore_00dfc750(_e: &mut Engine) {}

// Typed from 00dfc7d0
pub fn ignore_00dfc7d0(_e: &mut Engine) {}

// Typed from 00dfc8b0
pub fn ignore_00dfc8b0(_e: &mut Engine) {}

// Typed from 00dfc8f0
pub fn ignore_00dfc8f0(_e: &mut Engine) {}

// Typed from 00dfc920
pub fn ignore_00dfc920(_e: &mut Engine) {}

// Typed from 00dfc960
pub fn ignore_00dfc960(_e: &mut Engine) {}

// Typed from 00dfc9b0
pub fn ignore_00dfc9b0(_e: &mut Engine) {}

// Typed from 00dfc9f0
pub fn ignore_00dfc9f0(_e: &mut Engine) {}

// Typed from 00dfca40
pub fn ignore_00dfca40(_e: &mut Engine) {}

// Typed from 00dfca80
pub fn ignore_00dfca80(_e: &mut Engine) {}

// Typed from 00dfcab0
pub fn ignore_00dfcab0(_e: &mut Engine) {}

// Typed from 00dfcaf0
pub fn ignore_00dfcaf0(_e: &mut Engine) {}

// Typed from 00dfcb20
pub fn ignore_00dfcb20(_e: &mut Engine) {}

// Typed from 00dfcba0
pub fn ignore_00dfcba0(_e: &mut Engine) {}

// Typed from 00dfcbe0
pub fn ignore_00dfcbe0(_e: &mut Engine) {}

// Typed from 00dfcc10
pub fn ignore_00dfcc10(_e: &mut Engine) {}

// Typed from 00dfcc50
pub fn ignore_00dfcc50(_e: &mut Engine) {}

// Typed from 00dfcc80
pub fn ignore_00dfcc80(_e: &mut Engine) {}

// Typed from 00dfccc0
pub fn ignore_00dfccc0(_e: &mut Engine) {}

// Typed from 00dfccf0
pub fn ignore_00dfccf0(_e: &mut Engine) {}

// Typed from 00dfcd30
pub fn ignore_00dfcd30(_e: &mut Engine) {}

// Typed from 00dfcd60
pub fn ignore_00dfcd60(_e: &mut Engine) {}

// Typed from 00dfcdc0
pub fn ignore_00dfcdc0(_e: &mut Engine) {}

// Typed from 00dfce40
pub fn ignore_00dfce40(_e: &mut Engine) {}

// Typed from 00dfce80
pub fn ignore_00dfce80(_e: &mut Engine) {}

// Typed from 00dfceb0
pub fn ignore_00dfceb0(_e: &mut Engine) {}

// Typed from 00dfced0
pub fn ignore_00dfced0(_e: &mut Engine) {}

// Typed from 00dfcee0
pub fn ignore_00dfcee0(_e: &mut Engine) {}

// Typed from 00dfd0b0
pub fn ignore_00dfd0b0(_e: &mut Engine) {}

// Typed from 00dfd1a0
pub fn ignore_00dfd1a0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd220
pub fn ignore_00dfd220(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd2b0
pub fn ignore_00dfd2b0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd340
pub fn ignore_00dfd340(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd350
pub fn ignore_00dfd350(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd4d0
pub fn ignore_00dfd4d0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd4f0
pub fn ignore_00dfd4f0(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd510
pub fn ignore_00dfd510(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd520
pub fn ignore_00dfd520(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd530
pub fn ignore_00dfd530(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd550
pub fn ignore_00dfd550(_e: &mut Engine, _unused_0: Ptr) {}

// Typed from 00dfd660
pub fn ignore_00dfd660(_e: &mut Engine, _unused_0: Ptr, _unused_1: u32) {}

// Typed from 00dfd960
pub fn ignore_00dfd960(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfddb0
pub fn hk_packfile_section_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddd0
pub fn hk_packfile_header_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfddf0
pub fn hk_trace_stream_title_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde60
pub fn hk_swept_transform_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfde80
pub fn hk_sphere_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdea0
pub fn hk_motion_state_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfdf20
pub fn hk_monitor_stream_frame_info_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe080
pub fn hk_geometry_triangle_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0b0
pub fn hk_geometry_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00dfe0d0
pub fn hk_custom_attributes_attribute_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe0f0
pub fn hk_custom_attributes_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe110
pub fn hk_contact_point_material_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe130
pub fn hk_contact_point_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe150
pub fn hk_color_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe170
pub fn hk_class_member_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe190
pub fn hk_class_enum_item_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1b0
pub fn hk_class_enum_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe1d0
pub fn hk_class_cleanup_loaded_object(_e: &mut Engine, _unused_0: u32) {}

// Typed from 00dfe200
pub fn hk_bit_field_finish_loaded_object(_e: &mut Engine, _unused_0: u32, _unused_1: u32) {}

// Typed from 00e04e60
pub fn hk_object_resource_get_imports_exports(
    _e: &mut Engine,
    _unused_0: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e063c0
pub fn hkp_constraint_chain_instance_action_apply_action(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
) {
}

// Typed from 00e06480
pub fn hkp_mopp_code_generator_validate_jump_commands(_e: &mut Engine, _this: Ptr) {}

// Typed from 00e0af40
pub fn hk_display_sphere_get_wireframe_geometry(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
}

// Typed from 00e2f270
pub fn hka_animation_clear_all_cache_keys(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e360e0
pub fn ignore_00e360e0(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e3c600
pub fn hkp_multi_ray_shape_cast_ray_with_collector_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
}

// Typed from 00e467c0
pub fn ignore_00e467c0(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e46e70
pub fn ignore_00e46e70(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e4a020
pub fn hk_memory_mesh_shape_unlock_section(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00e52f10
pub fn ignore_00e52f10(_e: &mut Engine) {}

// Typed from 00e52f20
pub fn ignore_00e52f20(_e: &mut Engine) {}

// Typed from 00e52f30
pub fn ignore_00e52f30(_e: &mut Engine) {}

// Typed from 00e5cee0
pub fn ignore_00e5cee0(_e: &mut Engine) {}

// Typed from 00cf6980
pub fn cleanup_00cf6980(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d1f150
pub fn cleanup_00d1f150(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d48330
pub fn cleanup_00d48330(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d49510
pub fn cleanup_00d49510(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d49580
pub fn cleanup_00d49580(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b190
pub fn cleanup_00d4b190(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b1f0
pub fn cleanup_00d4b1f0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b250
pub fn cleanup_00d4b250(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4b320
pub fn cleanup_00d4b320(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4be50
pub fn cleanup_00d4be50(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4beb0
pub fn cleanup_00d4beb0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d4bf30
pub fn cleanup_00d4bf30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d6adf0
pub fn cleanup_00d6adf0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00d6aeb0
pub fn cleanup_00d6aeb0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da0720
pub fn cleanup_00da0720(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da0740
pub fn cleanup_00da0740(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00da08a0
pub fn hkp_keyframed_rigid_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00da08c0
pub fn hkp_max_size_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00da0af0
pub fn hkp_single_shape_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00db7c00
pub fn cleanup_00db7c00(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dced30
pub fn cleanup_00dced30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00df6460
pub fn cleanup_00df6460(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfb270
pub fn hkp_mopp_bv_tree_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb3f0
pub fn hk_memory_resource_handle_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb450
pub fn hk_memory_resource_container_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb550
pub fn hka_wavelet_compressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfb890
pub fn cleanup_00dfb890(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfb9a0
pub fn cleanup_00dfb9a0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfba70
pub fn cleanup_00dfba70(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbb30
pub fn cleanup_00dfbb30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbcd0
pub fn cleanup_00dfbcd0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfbf30
pub fn hkp_vehicle_default_suspension_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc040
pub fn cleanup_00dfc040(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc110
pub fn cleanup_00dfc110(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc230
pub fn cleanup_00dfc230(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc250
pub fn cleanup_00dfc250(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc380
pub fn cleanup_00dfc380(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc450
pub fn cleanup_00dfc450(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc500
pub fn cleanup_00dfc500(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfc600
pub fn cleanup_00dfc600(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc690
pub fn cleanup_00dfc690(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc700
pub fn cleanup_00dfc700(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc790
pub fn cleanup_00dfc790(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc7f0
pub fn cleanup_00dfc7f0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc8d0
pub fn cleanup_00dfc8d0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc940
pub fn cleanup_00dfc940(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfc9d0
pub fn cleanup_00dfc9d0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfca60
pub fn cleanup_00dfca60(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcad0
pub fn cleanup_00dfcad0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcb60
pub fn cleanup_00dfcb60(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcbc0
pub fn cleanup_00dfcbc0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcc30
pub fn cleanup_00dfcc30(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcca0
pub fn cleanup_00dfcca0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcd10
pub fn cleanup_00dfcd10(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfce00
pub fn cleanup_00dfce00(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfce60
pub fn cleanup_00dfce60(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfcf00
pub fn cleanup_00dfcf00(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd0d0
pub fn cleanup_00dfd0d0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd1c0
pub fn cleanup_00dfd1c0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd240
pub fn cleanup_00dfd240(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd2e0
pub fn cleanup_00dfd2e0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd620
pub fn cleanup_00dfd620(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd7a0
pub fn cleanup_00dfd7a0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfd940
pub fn cleanup_00dfd940(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfda70
pub fn cleanup_00dfda70(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfdb00
pub fn cleanup_00dfdb00(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfdb20
pub fn cleanup_00dfdb20(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfde10
pub fn hk_trace_stream_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfdf50
pub fn hk_monitor_stream_color_table_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe270
pub fn hka_ragdoll_instance_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe2b0
pub fn hka_skeleton_mapper_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe320
pub fn hka_interleaved_uncompressed_animation_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfe430
pub fn cleanup_00dfe430(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe470
pub fn cleanup_00dfe470(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe6e0
pub fn cleanup_00dfe6e0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfe970
pub fn cleanup_00dfe970(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeaa0
pub fn cleanup_00dfeaa0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeb40
pub fn cleanup_00dfeb40(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfebb0
pub fn cleanup_00dfebb0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfebf0
pub fn cleanup_00dfebf0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfec30
pub fn cleanup_00dfec30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfec50
pub fn cleanup_00dfec50(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfecb0
pub fn cleanup_00dfecb0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfecf0
pub fn cleanup_00dfecf0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfede0
pub fn cleanup_00dfede0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfee80
pub fn cleanup_00dfee80(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfeec0
pub fn cleanup_00dfeec0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfef00
pub fn cleanup_00dfef00(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfef80
pub fn cleanup_00dfef80(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dfefd0
pub fn cleanup_00dfefd0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dff0b0
pub fn cleanup_00dff0b0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff120
pub fn cleanup_00dff120(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff190
pub fn cleanup_00dff190(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff1d0
pub fn cleanup_00dff1d0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff250
pub fn cleanup_00dff250(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff300
pub fn cleanup_00dff300(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff370
pub fn cleanup_00dff370(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff3c0
pub fn cleanup_00dff3c0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff4e0
pub fn cleanup_00dff4e0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff540
pub fn cleanup_00dff540(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff580
pub fn cleanup_00dff580(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff5a0
pub fn cleanup_00dff5a0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff5c0
pub fn cleanup_00dff5c0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dff9e0
pub fn cleanup_00dff9e0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffa30
pub fn cleanup_00dffa30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffba0
pub fn cleanup_00dffba0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffc10
pub fn cleanup_00dffc10(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffc60
pub fn cleanup_00dffc60(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00dffd80
pub fn hkp_velocity_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffdc0
pub fn hkp_thin_box_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffe20
pub fn hkp_spring_damper_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffe60
pub fn hkp_sphere_motion_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dffec0
pub fn hkp_position_constraint_motor_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfff00
pub fn hkp_point_to_path_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfff60
pub fn hkp_malleable_constraint_data_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00dfffc0
pub fn hkp_linear_parametric_curve_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e000a0
pub fn cleanup_00e000a0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00100
pub fn cleanup_00e00100(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00160
pub fn cleanup_00e00160(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e001a0
pub fn cleanup_00e001a0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00220
pub fn cleanup_00e00220(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e002d0
pub fn cleanup_00e002d0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00330
pub fn cleanup_00e00330(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00370
pub fn cleanup_00e00370(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00430
pub fn cleanup_00e00430(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00490
pub fn cleanup_00e00490(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00550
pub fn cleanup_00e00550(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e005b0
pub fn cleanup_00e005b0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00670
pub fn cleanup_00e00670(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00720
pub fn cleanup_00e00720(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00790
pub fn cleanup_00e00790(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e007f0
pub fn cleanup_00e007f0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00930
pub fn hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e009c0
pub fn hkp_plane_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00a20
pub fn hkp_null_collision_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00ae0
pub fn hkp_multi_sphere_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00b40
pub fn hkp_group_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00c70
pub fn hkp_fast_mesh_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00cf0
pub fn hkp_default_convex_list_filter_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00d30
pub fn hkp_cylinder_shape_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00d90
pub fn hkp_convex_vertices_connectivity_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e00e70
pub fn cleanup_00e00e70(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e00ee0
pub fn cleanup_00e00ee0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e00f50
pub fn cleanup_00e00f50(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01050
pub fn cleanup_00e01050(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e010c0
pub fn cleanup_00e010c0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e011f0
pub fn cleanup_00e011f0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01320
pub fn cleanup_00e01320(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01380
pub fn cleanup_00e01380(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e013f0
pub fn cleanup_00e013f0(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01450
pub fn cleanup_00e01450(e: &mut Engine, object: Ptr) {
    cleanup(e, object);
}

// Typed from 00e01510
pub fn cleanup_00e01510(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01550
pub fn cleanup_00e01550(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01590
pub fn cleanup_00e01590(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01640
pub fn cleanup_00e01640(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01680
pub fn cleanup_00e01680(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e016c0
pub fn cleanup_00e016c0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e018c0
pub fn cleanup_00e018c0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e019d0
pub fn cleanup_00e019d0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01a10
pub fn cleanup_00e01a10(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01af0
pub fn cleanup_00e01af0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01cd0
pub fn cleanup_00e01cd0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01e00
pub fn cleanup_00e01e00(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01e40
pub fn cleanup_00e01e40(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e01f30
pub fn cleanup_00e01f30(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e020e0
pub fn cleanup_00e020e0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02120
pub fn cleanup_00e02120(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02260
pub fn cleanup_00e02260(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02340
pub fn cleanup_00e02340(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02380
pub fn cleanup_00e02380(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02460
pub fn cleanup_00e02460(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e024a0
pub fn cleanup_00e024a0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e024e0
pub fn cleanup_00e024e0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02520
pub fn cleanup_00e02520(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02560
pub fn cleanup_00e02560(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02610
pub fn cleanup_00e02610(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e026c0
pub fn cleanup_00e026c0(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02720
pub fn cleanup_00e02720(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

// Typed from 00e02760
pub fn cleanup_00e02760(e: &mut Engine, object: Ptr) -> u32 {
    cleanup(e, object)
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_9220, bhk_world_get_rtti(Ptr) -> u32),
        entry!(0x00c6_9230, bhk_world_q_cinfo_size(Ptr) -> u32),
        entry!(0x00c6_b940, bhk_ni_collision_object_get_rtti() -> u32),
        entry!(0x00c6_c760, ignore_00c6c760(Ptr, u32, u32, u32)),
        entry!(0x00c7_fa60, bhk_stiff_spring_constraint_get_rtti() -> u32),
        entry!(0x00c8_7c80, bhk_ref_object_get_rtti() -> u32),
        entry!(0x00c8_8370, weapon_object_get_rtti() -> u32),
        entry!(0x00c8_8400, bhk_limited_hinge_constraint_get_rtti() -> u32),
        entry!(0x00c8_a790, bhk_binary_action_get_rtti() -> u32),
        entry!(0x00c9_03d0, return_constant_00c903d0() -> u32),
        entry!(0x00c9_0e30, constant_00c90e30(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_a420, constant_00c9a420(u32, u32) -> bool),
        entry!(0x00c9_e1a0, constant_00c9e1a0(Ptr, u32, u32) -> u32),
        entry!(0x00c9_e390, hkp_phantom_callback_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)),
        entry!(0x00ca_34b0, hk_packed_ni_tri_strips_data_get_rtti() -> u32),
        entry!(0x00ca_3550, hk_packed_ni_tri_strips_shape_get_type(Ptr) -> u32),
        entry!(0x00ca_5300, bhk_packed_ni_tri_strips_shape_get_rtti() -> u32),
        entry!(0x00ca_6600, bhk_ni_tri_strips_shape_get_rtti() -> u32),
        entry!(0x00ca_98f0, constant_00ca98f0() -> u8),
        entry!(0x00ca_9910, bhk_malleable_constraint_get_rtti() -> u32),
        entry!(0x00cb_1570, hk_stream_reader_set_mark(Ptr, u32) -> u32),
        entry!(0x00cb_1580, hk_stream_reader_rewind_to_mark(Ptr) -> u32),
        entry!(0x00cb_1590, hk_stream_reader_seek(Ptr, u32, u32) -> u32),
        entry!(0x00cb_15d0, hk_stream_writer_seek(Ptr, u32, u32) -> u32),
        entry!(0x00cb_8460, bhk_orient_hinged_body_action_get_rtti() -> u32),
        entry!(0x00cb_9250, bhk_force_controller_get_rtti() -> u32),
        entry!(0x00cb_9b50, bhk_ball_and_socket_constraint_get_rtti() -> u32),
        entry!(0x00cb_9c00, bhk_ragdoll_constraint_get_rtti() -> u32),
        entry!(0x00cb_a1c0, bhk_ragdoll_template_data_get_rtti() -> u32),
        entry!(0x00cb_af80, bhk_ragdoll_template_get_rtti() -> u32),
        entry!(0x00cb_b8a0, hkp_unary_action_get_class_type() -> u32),
        entry!(0x00cb_bff0, hk_memory_system_garbage_collect(Ptr)),
        entry!(0x00cb_c440, constant_00cbc440(Ptr, u32, u32) -> u32),
        entry!(0x00cb_e230, hkp_hinge_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00cb_f270, hk_memory_allocator_can_alloc_total(Ptr, u32) -> bool),
        entry!(0x00cc_04c0, hk_ostream_get_class_type() -> u32),
        entry!(0x00cc_0770, hk_array_stream_writer_get_class_type() -> u32),
        entry!(0x00cc_1e30, bhk_extra_data_get_rtti() -> u32),
        entry!(0x00cc_2b30, bhk_spring_action_get_rtti() -> u32),
        entry!(0x00cc_32e0, bhk_motor_action_get_rtti() -> u32),
        entry!(0x00cc_3a20, bhk_dashpot_action_get_rtti() -> u32),
        entry!(0x00cc_5ed0, bhk_ragdoll_limits_constraint_get_rtti() -> u32),
        entry!(0x00cc_74c0, bhk_prismatic_constraint_get_rtti() -> u32),
        entry!(0x00cc_7d70, bhk_fixed_constraint_get_rtti() -> u32),
        entry!(0x00cc_7d90, bhk_generic_constraint_get_rtti() -> u32),
        entry!(0x00cc_84f0, bhk_hinge_limits_constraint_get_rtti() -> u32),
        entry!(0x00cc_9db0, bhk_mopp_bv_tree_shape_get_rtti() -> u32),
        entry!(0x00cc_9dc0, bhk_mopp_bv_tree_shape_q_cinfo_size() -> u32),
        entry!(0x00cc_b130, bhk_plane_shape_get_rtti() -> u32),
        entry!(0x00cc_b150, bhk_height_field_shape_get_rtti() -> u32),
        entry!(0x00cc_b990, bhk_extended_mesh_shape_data_get_rtti() -> u32),
        entry!(0x00cc_bb30, bhk_extended_mesh_shape_get_rtti() -> u32),
        entry!(0x00cd_0730, hk_free_list_memory_system_get_memory_snapshot(Ptr, u32) -> u32),
        entry!(0x00cd_2890, return_constant_00cd2890() -> u32),
        entry!(0x00cd_2930, hkp_world_object_set_shape(Ptr, u32) -> u32),
        entry!(0x00cd_3b00, hkp_character_state_enter_state(Ptr, u32, u32, u32, u32)),
        entry!(0x00cd_3b10, hkp_character_state_leave_state(Ptr, u32, u32, u32, u32)),
        entry!(0x00cd_4b50, hk_matrix3_get_identity() -> u32),
        entry!(0x00cd_8050, hkp_sphere_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00cd_87f0, constant_00cd87f0(Ptr, u32, u32) -> u32),
        entry!(0x00cd_f6b0, hkp_malleable_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00cf_2460, hkp_aabb_phantom_get_type(Ptr) -> u32),
        entry!(0x00cf_2f90, entity_added_callback(Ptr, u32)),
        entry!(0x00cf_2fa0, entity_deleted_callback(Ptr, u32)),
        entry!(0x00cf_41b0, bhk_position_constraint_motor_get_rtti() -> u32),
        entry!(0x00cf_4ef0, hkp_binary_action_get_class_type() -> u32),
        entry!(0x00cf_6980, cleanup_00cf6980(Ptr) -> u32),
        entry!(0x00cf_69b0, return_constant_00cf69b0() -> u32),
        entry!(0x00cf_b060, ignore_00cfb060(u32, u32, u32, u32, u32)),
        entry!(0x00cf_c580, ignore_00cfc580(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00cf_dad0, hkp_simple_constraint_contact_mgr_get_class_type() -> u32),
        entry!(0x00d0_2200, assert_there_is_no_collision_information_for_agent(Ptr, u32)),
        entry!(0x00d0_2210, assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)),
        entry!(0x00d0_43d0, constant_00d043d0(u32, u32, u32, u32) -> u32),
        entry!(0x00d0_43e0, constant_00d043e0(u32, u32, u32, u32) -> u32),
        entry!(0x00d0_5db0, ignore_00d05db0(Ptr)),
        entry!(0x00d0_5de0, ignore_00d05de0(Ptr)),
        entry!(0x00d0_7120, ignore_00d07120(Ptr)),
        entry!(0x00d0_78d0, hkp_simulation_island_get_class_type() -> u32),
        entry!(0x00d0_8370, ignore_00d08370(Ptr, u32)),
        entry!(0x00d0_8380, ignore_00d08380(Ptr, u32)),
        entry!(0x00d0_a2a0, ignore_00d0a2a0(Ptr, u32)),
        entry!(0x00d0_b520, ignore_00d0b520(Ptr, u32)),
        entry!(0x00d0_bc50, hkp_continuous_simulation_assert_there_is_no_collision_information_for_entities(Ptr, u32, u32, u32)),
        entry!(0x00d0_bcf0, hkp_continuous_simulation_assert_there_is_no_collision_information_for_agent(Ptr, u32)),
        entry!(0x00d1_0760, ignore_00d10760()),
        entry!(0x00d1_0770, ignore_00d10770()),
        entry!(0x00d1_0780, ignore_00d10780()),
        entry!(0x00d1_0790, return_constant_00d10790() -> u32),
        entry!(0x00d1_07a0, hkp_null_agent_get_null_agent() -> u32),
        entry!(0x00d1_0ac0, get_type(Ptr) -> u32),
        entry!(0x00d1_0ff0, check_determinism(Ptr)),
        entry!(0x00d1_dec0, hkp_keyframed_rigid_motion_set_mass(Ptr, u32)),
        entry!(0x00d1_ded0, hkp_keyframed_rigid_motion_set_mass_inv(Ptr, u32)),
        entry!(0x00d1_dee0, hkp_keyframed_rigid_motion_set_inertia_local(Ptr, u32)),
        entry!(0x00d1_def0, hkp_keyframed_rigid_motion_set_inertia_inv_local(Ptr, u32)),
        entry!(0x00d1_df00, hkp_keyframed_rigid_motion_apply_linear_impulse(Ptr, u32)),
        entry!(0x00d1_df10, hkp_keyframed_rigid_motion_apply_point_impulse(Ptr, u32, u32)),
        entry!(0x00d1_df20, hkp_keyframed_rigid_motion_apply_angular_impulse(Ptr, u32)),
        entry!(0x00d1_df30, hkp_keyframed_rigid_motion_apply_force(Ptr, u32, u32)),
        entry!(0x00d1_df40, hkp_keyframed_rigid_motion_apply_force_ov2(Ptr, u32, u32, u32)),
        entry!(0x00d1_df50, hkp_keyframed_rigid_motion_apply_torque(Ptr, u32, u32)),
        entry!(0x00d1_df60, hkp_keyframed_rigid_motion_set_step_position(Ptr, u32, u32)),
        entry!(0x00d1_e130, hkp_fixed_rigid_motion_set_step_position(Ptr, u32, u32)),
        entry!(0x00d1_e140, hkp_fixed_rigid_motion_set_linear_velocity(Ptr, u32)),
        entry!(0x00d1_e150, hkp_fixed_rigid_motion_set_angular_velocity(Ptr, u32)),
        entry!(0x00d1_f100, ignore_00d1f100(u32)),
        entry!(0x00d1_f120, ignore_00d1f120(u32)),
        entry!(0x00d1_f150, cleanup_00d1f150(Ptr) -> u32),
        entry!(0x00d1_f170, ignore_00d1f170(u32, u32)),
        entry!(0x00d1_f1d0, hkp_shape_container_get_collision_filter_info(Ptr, u32) -> u32),
        entry!(0x00d1_f220, hkp_simple_shape_phantom_get_type(Ptr) -> u32),
        entry!(0x00d1_fa10, ignore_00d1fa10(Ptr)),
        entry!(0x00d2_13f0, ignore_00d213f0(Ptr, u32, u32)),
        entry!(0x00d2_1400, ignore_00d21400(Ptr, u32)),
        entry!(0x00d2_1d00, ignore_00d21d00(Ptr, u32, u32, u32, u32, u32, u32)),
        entry!(0x00d2_2d60, constant_00d22d60(Ptr, u32, u32) -> u32),
        entry!(0x00d2_2db0, hk_display_capsule_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00d2_6390, constant_00d26390(Ptr) -> u32),
        entry!(0x00d2_6440, constant_00d26440(Ptr, u32) -> u32),
        entry!(0x00d2_7560, hk_buffered_stream_writer_get_class_type() -> u32),
        entry!(0x00d2_b8b0, constant_00d2b8b0(Ptr, u32, u32, u32) -> u32),
        entry!(0x00d3_9090, ignore_00d39090()),
        entry!(0x00d3_dd00, ignore_00d3dd00(Ptr, u32, u32, u32, u32)),
        entry!(0x00d3_fde0, ignore_00d3fde0()),
        entry!(0x00d4_2700, hkp_phantom_agent_process_collision(u32, u32, u32, u32, u32)),
        entry!(0x00d4_2750, hkp_phantom_agent_get_closest_points(u32, u32, u32, u32, u32)),
        entry!(0x00d4_2760, ignore_00d42760(u32, u32, u32, u32)),
        entry!(0x00d4_2770, hkp_phantom_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)),
        entry!(0x00d4_2780, ignore_00d42780()),
        entry!(0x00d4_6c90, returns_true_00d46c90(Ptr, u32) -> u32),
        entry!(0x00d4_7f90, return_constant_00d47f90() -> u32),
        entry!(0x00d4_8330, cleanup_00d48330(Ptr) -> u32),
        entry!(0x00d4_8360, return_constant_00d48360() -> u32),
        entry!(0x00d4_9510, cleanup_00d49510(Ptr) -> u32),
        entry!(0x00d4_9580, cleanup_00d49580(Ptr) -> u32),
        entry!(0x00d4_95f0, return_constant_00d495f0() -> u32),
        entry!(0x00d4_b150, ignore_00d4b150()),
        entry!(0x00d4_b190, cleanup_00d4b190(Ptr) -> u32),
        entry!(0x00d4_b1f0, cleanup_00d4b1f0(Ptr) -> u32),
        entry!(0x00d4_b250, cleanup_00d4b250(Ptr) -> u32),
        entry!(0x00d4_b290, ignore_00d4b290()),
        entry!(0x00d4_b2b0, ignore_00d4b2b0()),
        entry!(0x00d4_b320, cleanup_00d4b320(Ptr) -> u32),
        entry!(0x00d4_b360, ignore_00d4b360()),
        entry!(0x00d4_b370, ignore_00d4b370()),
        entry!(0x00d4_be50, cleanup_00d4be50(Ptr) -> u32),
        entry!(0x00d4_beb0, cleanup_00d4beb0(Ptr) -> u32),
        entry!(0x00d4_bef0, ignore_00d4bef0(u32)),
        entry!(0x00d4_bf30, cleanup_00d4bf30(Ptr) -> u32),
        entry!(0x00d4_dec0, hkp_breakable_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d5_2fb0, hkp_hinge_limits_data_get_type(Ptr) -> u32),
        entry!(0x00d5_3c90, hkp_ball_socket_chain_data_get_type(Ptr) -> u32),
        entry!(0x00d5_4280, hkp_ball_and_socket_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d5_71b0, hkp_cylinder_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00d5_84f0, constant_00d584f0(Ptr, u32, u32) -> u32),
        entry!(0x00d5_8500, hk_display_cylinder_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00d5_e0d0, constant_00d5e0d0(Ptr) -> u32),
        entry!(0x00d5_e0e0, constant_00d5e0e0(Ptr, u32) -> u32),
        entry!(0x00d5_e880, hk_solver_allocator_block_alloc(Ptr, u32) -> u32),
        entry!(0x00d5_e890, hk_solver_allocator_block_free(Ptr, u32, u32)),
        entry!(0x00d5_fab0, hk_free_list_allocator_reserve_pages_from_system_memory(Ptr, u32)),
        entry!(0x00d6_add0, ignore_00d6add0(u32)),
        entry!(0x00d6_adf0, cleanup_00d6adf0(Ptr) -> u32),
        entry!(0x00d6_aeb0, cleanup_00d6aeb0(Ptr) -> u32),
        entry!(0x00d8_47b0, point_to_plane_get_type(Ptr) -> u32),
        entry!(0x00d8_7bd0, ignore_00d87bd0(Ptr, u32)),
        entry!(0x00d8_7be0, ignore_00d87be0(Ptr, u32)),
        entry!(0x00d8_8300, shutdown_solver()),
        entry!(0x00d8_92d0, hk_solve_upload()),
        entry!(0x00d9_27f0, hkp_simple_contact_constraint_data_get_solver_results(Ptr, u32) -> u32),
        entry!(0x00d9_2810, hkp_simple_contact_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d9_f6e0, return_constant_00d9f6e0() -> u32),
        entry!(0x00d9_fb70, hkp_default_toi_resource_mgr_resources_depleted(Ptr) -> u32),
        entry!(0x00d9_fb80, hkp_default_toi_resource_mgr_cannot_solve(Ptr, u32) -> u32),
        entry!(0x00d9_fc60, hkp_default_toi_resource_mgr_get_class_type() -> u32),
        entry!(0x00da_0600, ignore_00da0600()),
        entry!(0x00da_0620, ignore_00da0620()),
        entry!(0x00da_0640, ignore_00da0640()),
        entry!(0x00da_0650, ignore_00da0650()),
        entry!(0x00da_0720, cleanup_00da0720(Ptr) -> u32),
        entry!(0x00da_0740, cleanup_00da0740(Ptr) -> u32),
        entry!(0x00da_08a0, hkp_keyframed_rigid_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00da_08c0, hkp_max_size_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00da_0910, return_constant_00da0910() -> u32),
        entry!(0x00da_0950, return_constant_00da0950() -> u32),
        entry!(0x00da_0960, hkp_material_cleanup_loaded_object(u32)),
        entry!(0x00da_0980, hkp_material_finish_loaded_object(u32, u32)),
        entry!(0x00da_0990, hk_range_real_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09b0, hk_range_int32_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09d0, hk_ui_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_09f0, hk_gizmo_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a10, hk_modeler_node_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a30, hk_link_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a50, hk_semantics_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a70, hk_description_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0a90, hk_array_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0ab0, hk_data_object_type_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0ad0, hk_documentation_attribute_cleanup_loaded_object(u32)),
        entry!(0x00da_0af0, hkp_single_shape_container_cleanup_loaded_object(Ptr)),
        entry!(0x00da_0b20, return_constant_00da0b20() -> u32),
        entry!(0x00da_2b20, hk_stack_tracer_get_stack_trace(Ptr, u32, u32) -> u32),
        entry!(0x00da_2da0, ignore_00da2da0()),
        entry!(0x00da_be80, hkp_gsk_base_agent_process_collision(Ptr, u32, u32, u32, u32)),
        entry!(0x00db_7c00, cleanup_00db7c00(Ptr) -> u32),
        entry!(0x00db_a5b0, hk_serialize_deprecated_save_xml_packfile(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00db_a5c0, hk_serialize_deprecated_is_loadable(u32, u32) -> u32),
        entry!(0x00db_b120, hk_data_world_native_new_class(Ptr, u32) -> u32),
        entry!(0x00db_b130, hk_data_world_native_new_array(Ptr, u32, u32) -> u32),
        entry!(0x00db_ba40, constant_00dbba40(Ptr, u32) -> u64),
        entry!(0x00dc_0eb0, hk_native_resource_get_name() -> u32),
        entry!(0x00dc_0fb0, hk_version_util_get_current_version() -> u32),
        entry!(0x00dc_cb20, ignore_00dccb20(u32)),
        entry!(0x00dc_cb40, ignore_00dccb40(u32)),
        entry!(0x00dc_eb80, hkp_physics_system_with_contacts_clone(Ptr) -> u32),
        entry!(0x00dc_ed30, cleanup_00dced30(Ptr) -> u32),
        entry!(0x00dc_ee70, hk_load_velocity_accumulators(u32)),
        entry!(0x00dd_4b00, ignore_00dd4b00()),
        entry!(0x00dd_51e0, hkp_mopp_shape_mediator_set_splitting_plane_directions(Ptr, u32, u32)),
        entry!(0x00de_1d10, hk_display_convex_build_geometry(Ptr)),
        entry!(0x00de_8140, ignore_00de8140(Ptr)),
        entry!(0x00de_8160, ignore_00de8160(Ptr)),
        entry!(0x00de_8180, ignore_00de8180(Ptr)),
        entry!(0x00de_81c0, ignore_00de81c0(Ptr)),
        entry!(0x00de_81e0, ignore_00de81e0(Ptr)),
        entry!(0x00de_8200, ignore_00de8200(Ptr)),
        entry!(0x00de_8220, ignore_00de8220(Ptr)),
        entry!(0x00de_8240, ignore_00de8240(Ptr)),
        entry!(0x00de_8260, ignore_00de8260(Ptr)),
        entry!(0x00de_8280, ignore_00de8280(Ptr)),
        entry!(0x00de_82a0, ignore_00de82a0(Ptr)),
        entry!(0x00de_82c0, ignore_00de82c0(Ptr)),
        entry!(0x00de_82e0, ignore_00de82e0(Ptr)),
        entry!(0x00de_8300, ignore_00de8300(Ptr)),
        entry!(0x00de_8320, ignore_00de8320(Ptr)),
        entry!(0x00de_8340, ignore_00de8340(Ptr)),
        entry!(0x00de_8360, ignore_00de8360(Ptr)),
        entry!(0x00de_8380, ignore_00de8380(Ptr)),
        entry!(0x00de_83a0, ignore_00de83a0(Ptr)),
        entry!(0x00de_83c0, ignore_00de83c0(Ptr)),
        entry!(0x00de_83e0, ignore_00de83e0(Ptr)),
        entry!(0x00de_8400, ignore_00de8400(Ptr)),
        entry!(0x00de_8420, ignore_00de8420(Ptr)),
        entry!(0x00de_8440, ignore_00de8440(Ptr)),
        entry!(0x00de_8460, ignore_00de8460(Ptr)),
        entry!(0x00de_8480, ignore_00de8480(Ptr)),
        entry!(0x00de_84a0, ignore_00de84a0(Ptr)),
        entry!(0x00de_84c0, ignore_00de84c0(Ptr)),
        entry!(0x00de_84e0, ignore_00de84e0(Ptr)),
        entry!(0x00de_8500, ignore_00de8500(Ptr)),
        entry!(0x00de_8520, ignore_00de8520(Ptr)),
        entry!(0x00de_8540, ignore_00de8540(Ptr, u32)),
        entry!(0x00de_8590, ignore_00de8590(Ptr, u32)),
        entry!(0x00de_85a0, ignore_00de85a0(Ptr, u32)),
        entry!(0x00de_85b0, ignore_00de85b0(Ptr, u32)),
        entry!(0x00de_85c0, ignore_00de85c0(Ptr, u32)),
        entry!(0x00de_85d0, ignore_00de85d0(Ptr, u32)),
        entry!(0x00de_85e0, ignore_00de85e0(Ptr, u32)),
        entry!(0x00de_85f0, ignore_00de85f0(Ptr, u32)),
        entry!(0x00de_8600, ignore_00de8600(Ptr, u32)),
        entry!(0x00de_8610, ignore_00de8610(Ptr, u32)),
        entry!(0x00de_8620, ignore_00de8620(Ptr, u32)),
        entry!(0x00de_8630, ignore_00de8630(Ptr, u32)),
        entry!(0x00de_8640, ignore_00de8640(Ptr, u32)),
        entry!(0x00de_8650, ignore_00de8650(Ptr, u32)),
        entry!(0x00de_8660, ignore_00de8660(Ptr, u32)),
        entry!(0x00de_8670, ignore_00de8670(Ptr, u32)),
        entry!(0x00de_8680, ignore_00de8680(Ptr, u32)),
        entry!(0x00de_8690, ignore_00de8690(Ptr, u32)),
        entry!(0x00de_86a0, ignore_00de86a0(Ptr, u32)),
        entry!(0x00de_86b0, ignore_00de86b0(Ptr, u32)),
        entry!(0x00de_86c0, ignore_00de86c0(Ptr, u32)),
        entry!(0x00de_86d0, ignore_00de86d0(Ptr, u32)),
        entry!(0x00de_86e0, ignore_00de86e0(Ptr, u32)),
        entry!(0x00de_86f0, ignore_00de86f0(Ptr, u32)),
        entry!(0x00de_8700, ignore_00de8700(Ptr, u32)),
        entry!(0x00de_8710, ignore_00de8710(Ptr, u32)),
        entry!(0x00de_8720, ignore_00de8720(Ptr, u32)),
        entry!(0x00de_8730, ignore_00de8730(Ptr, u32)),
        entry!(0x00de_8740, ignore_00de8740(Ptr)),
        entry!(0x00de_8760, ignore_00de8760(Ptr)),
        entry!(0x00de_efc0, pulley_get_type(Ptr) -> u32),
        entry!(0x00df_3160, hk_kd_tree_builder_sparse_writer_flush(Ptr)),
        entry!(0x00df_6460, cleanup_00df6460(Ptr) -> u32),
        entry!(0x00df_64a0, ignore_00df64a0(u32)),
        entry!(0x00df_6540, ignore_00df6540(u32)),
        entry!(0x00df_b250, hkp_vehicle_suspension_suspension_wheel_parameters_cleanup_loaded_object(u32)),
        entry!(0x00df_b270, hkp_mopp_bv_tree_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b350, hk_mesh_section_cleanup_loaded_object(u32)),
        entry!(0x00df_b370, hk_mesh_section_cinfo_cleanup_loaded_object(u32)),
        entry!(0x00df_b3f0, hk_memory_resource_handle_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b450, hk_memory_resource_container_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b4b0, hka_key_frame_hierarchy_utility_control_data_finish_loaded_object(u32, u32)),
        entry!(0x00df_b4c0, hka_key_frame_hierarchy_utility_control_data_cleanup_loaded_object(u32)),
        entry!(0x00df_b4e0, hka_key_frame_hierarchy_utility_cleanup_loaded_object(u32)),
        entry!(0x00df_b500, hka_wavelet_compressed_animation_compression_params_cleanup_loaded_object(u32)),
        entry!(0x00df_b520, hka_wavelet_compressed_animation_quantization_format_finish_loaded_object(u32, u32)),
        entry!(0x00df_b530, hka_wavelet_compressed_animation_quantization_format_cleanup_loaded_object(u32)),
        entry!(0x00df_b550, hka_wavelet_compressed_animation_cleanup_loaded_object(Ptr)),
        entry!(0x00df_b590, return_constant_00dfb590() -> u32),
        entry!(0x00df_b850, ignore_00dfb850(u32)),
        entry!(0x00df_b870, ignore_00dfb870(u32)),
        entry!(0x00df_b890, cleanup_00dfb890(Ptr) -> u32),
        entry!(0x00df_b8d0, return_constant_00dfb8d0() -> u32),
        entry!(0x00df_b910, ignore_00dfb910()),
        entry!(0x00df_b930, ignore_00dfb930()),
        entry!(0x00df_b9a0, cleanup_00dfb9a0(Ptr) -> u32),
        entry!(0x00df_b9c0, ignore_00dfb9c0()),
        entry!(0x00df_ba70, cleanup_00dfba70(Ptr) -> u32),
        entry!(0x00df_bab0, ignore_00dfbab0()),
        entry!(0x00df_bb00, ignore_00dfbb00()),
        entry!(0x00df_bb10, ignore_00dfbb10()),
        entry!(0x00df_bb30, cleanup_00dfbb30(Ptr) -> u32),
        entry!(0x00df_bb70, return_constant_00dfbb70() -> u32),
        entry!(0x00df_bcb0, ignore_00dfbcb0(u32)),
        entry!(0x00df_bcd0, cleanup_00dfbcd0(Ptr) -> u32),
        entry!(0x00df_bd30, return_constant_00dfbd30() -> u32),
        entry!(0x00df_bdb0, ignore_00dfbdb0()),
        entry!(0x00df_be80, hkp_vehicle_friction_description_axis_description_cleanup_loaded_object(u32)),
        entry!(0x00df_bea0, hkp_vehicle_friction_description_cleanup_loaded_object(u32)),
        entry!(0x00df_bec0, hkp_vehicle_friction_status_axis_status_cleanup_loaded_object(u32)),
        entry!(0x00df_bee0, hkp_vehicle_friction_status_cleanup_loaded_object(u32)),
        entry!(0x00df_bf00, hkp_vehicle_friction_status_finish_loaded_object(u32, u32)),
        entry!(0x00df_bf10, hkp_vehicle_default_suspension_wheel_spring_suspension_cleanup_loaded_object(u32)),
        entry!(0x00df_bf30, hkp_vehicle_default_suspension_cleanup_loaded_object(Ptr)),
        entry!(0x00df_bf60, return_constant_00dfbf60() -> u32),
        entry!(0x00df_c020, ignore_00dfc020()),
        entry!(0x00df_c040, cleanup_00dfc040(Ptr) -> u32),
        entry!(0x00df_c070, return_constant_00dfc070() -> u32),
        entry!(0x00df_c0f0, ignore_00dfc0f0()),
        entry!(0x00df_c110, cleanup_00dfc110(Ptr) -> u32),
        entry!(0x00df_c140, return_constant_00dfc140() -> u32),
        entry!(0x00df_c210, ignore_00dfc210(Ptr)),
        entry!(0x00df_c230, cleanup_00dfc230(Ptr)),
        entry!(0x00df_c250, cleanup_00dfc250(Ptr)),
        entry!(0x00df_c270, ignore_00dfc270(Ptr, u32)),
        entry!(0x00df_c290, return_constant_00dfc290() -> u32),
        entry!(0x00df_c2b0, return_constant_00dfc2b0() -> u32),
        entry!(0x00df_c380, cleanup_00dfc380(Ptr) -> u32),
        entry!(0x00df_c3c0, ignore_00dfc3c0(u32, u32)),
        entry!(0x00df_c3d0, ignore_00dfc3d0(u32, u32)),
        entry!(0x00df_c430, ignore_00dfc430(u32)),
        entry!(0x00df_c450, cleanup_00dfc450(Ptr) -> u32),
        entry!(0x00df_c480, return_constant_00dfc480() -> u32),
        entry!(0x00df_c4c0, ignore_00dfc4c0(u32)),
        entry!(0x00df_c4e0, ignore_00dfc4e0(u32)),
        entry!(0x00df_c500, cleanup_00dfc500(Ptr) -> u32),
        entry!(0x00df_c530, return_constant_00dfc530() -> u32),
        entry!(0x00df_c570, ignore_00dfc570()),
        entry!(0x00df_c580, ignore_00dfc580()),
        entry!(0x00df_c5a0, ignore_00dfc5a0()),
        entry!(0x00df_c5c0, ignore_00dfc5c0()),
        entry!(0x00df_c5e0, ignore_00dfc5e0()),
        entry!(0x00df_c600, cleanup_00dfc600(Ptr)),
        entry!(0x00df_c630, return_constant_00dfc630() -> u32),
        entry!(0x00df_c640, ignore_00dfc640()),
        entry!(0x00df_c650, ignore_00dfc650()),
        entry!(0x00df_c670, ignore_00dfc670()),
        entry!(0x00df_c690, cleanup_00dfc690(Ptr)),
        entry!(0x00df_c6b0, ignore_00dfc6b0()),
        entry!(0x00df_c6d0, return_constant_00dfc6d0() -> u32),
        entry!(0x00df_c6e0, ignore_00dfc6e0()),
        entry!(0x00df_c700, cleanup_00dfc700(Ptr)),
        entry!(0x00df_c720, ignore_00dfc720()),
        entry!(0x00df_c740, return_constant_00dfc740() -> u32),
        entry!(0x00df_c750, ignore_00dfc750()),
        entry!(0x00df_c790, cleanup_00dfc790(Ptr)),
        entry!(0x00df_c7d0, ignore_00dfc7d0()),
        entry!(0x00df_c7f0, cleanup_00dfc7f0(Ptr)),
        entry!(0x00df_c8b0, ignore_00dfc8b0()),
        entry!(0x00df_c8d0, cleanup_00dfc8d0(Ptr)),
        entry!(0x00df_c8f0, ignore_00dfc8f0()),
        entry!(0x00df_c910, return_constant_00dfc910() -> u32),
        entry!(0x00df_c920, ignore_00dfc920()),
        entry!(0x00df_c940, cleanup_00dfc940(Ptr)),
        entry!(0x00df_c960, ignore_00dfc960()),
        entry!(0x00df_c9a0, return_constant_00dfc9a0() -> u32),
        entry!(0x00df_c9b0, ignore_00dfc9b0()),
        entry!(0x00df_c9d0, cleanup_00dfc9d0(Ptr)),
        entry!(0x00df_c9f0, ignore_00dfc9f0()),
        entry!(0x00df_ca30, return_constant_00dfca30() -> u32),
        entry!(0x00df_ca40, ignore_00dfca40()),
        entry!(0x00df_ca60, cleanup_00dfca60(Ptr)),
        entry!(0x00df_ca80, ignore_00dfca80()),
        entry!(0x00df_caa0, return_constant_00dfcaa0() -> u32),
        entry!(0x00df_cab0, ignore_00dfcab0()),
        entry!(0x00df_cad0, cleanup_00dfcad0(Ptr)),
        entry!(0x00df_caf0, ignore_00dfcaf0()),
        entry!(0x00df_cb10, return_constant_00dfcb10() -> u32),
        entry!(0x00df_cb20, ignore_00dfcb20()),
        entry!(0x00df_cb60, cleanup_00dfcb60(Ptr)),
        entry!(0x00df_cba0, ignore_00dfcba0()),
        entry!(0x00df_cbc0, cleanup_00dfcbc0(Ptr)),
        entry!(0x00df_cbe0, ignore_00dfcbe0()),
        entry!(0x00df_cc00, return_constant_00dfcc00() -> u32),
        entry!(0x00df_cc10, ignore_00dfcc10()),
        entry!(0x00df_cc30, cleanup_00dfcc30(Ptr)),
        entry!(0x00df_cc50, ignore_00dfcc50()),
        entry!(0x00df_cc70, return_constant_00dfcc70() -> u32),
        entry!(0x00df_cc80, ignore_00dfcc80()),
        entry!(0x00df_cca0, cleanup_00dfcca0(Ptr)),
        entry!(0x00df_ccc0, ignore_00dfccc0()),
        entry!(0x00df_cce0, return_constant_00dfcce0() -> u32),
        entry!(0x00df_ccf0, ignore_00dfccf0()),
        entry!(0x00df_cd10, cleanup_00dfcd10(Ptr)),
        entry!(0x00df_cd30, ignore_00dfcd30()),
        entry!(0x00df_cd50, return_constant_00dfcd50() -> u32),
        entry!(0x00df_cd60, ignore_00dfcd60()),
        entry!(0x00df_cdc0, ignore_00dfcdc0()),
        entry!(0x00df_ce00, cleanup_00dfce00(Ptr)),
        entry!(0x00df_ce40, ignore_00dfce40()),
        entry!(0x00df_ce60, cleanup_00dfce60(Ptr)),
        entry!(0x00df_ce80, ignore_00dfce80()),
        entry!(0x00df_cea0, return_constant_00dfcea0() -> u32),
        entry!(0x00df_ceb0, ignore_00dfceb0()),
        entry!(0x00df_ced0, ignore_00dfced0()),
        entry!(0x00df_cee0, ignore_00dfcee0()),
        entry!(0x00df_cf00, cleanup_00dfcf00(Ptr)),
        entry!(0x00df_d0b0, ignore_00dfd0b0()),
        entry!(0x00df_d0d0, cleanup_00dfd0d0(Ptr)),
        entry!(0x00df_d120, return_constant_00dfd120() -> u32),
        entry!(0x00df_d1a0, ignore_00dfd1a0(Ptr)),
        entry!(0x00df_d1c0, cleanup_00dfd1c0(Ptr)),
        entry!(0x00df_d220, ignore_00dfd220(Ptr)),
        entry!(0x00df_d240, cleanup_00dfd240(Ptr)),
        entry!(0x00df_d2b0, ignore_00dfd2b0(Ptr)),
        entry!(0x00df_d2e0, cleanup_00dfd2e0(Ptr)),
        entry!(0x00df_d340, ignore_00dfd340(Ptr, u32)),
        entry!(0x00df_d350, ignore_00dfd350(Ptr, u32)),
        entry!(0x00df_d4d0, ignore_00dfd4d0(Ptr)),
        entry!(0x00df_d4f0, ignore_00dfd4f0(Ptr)),
        entry!(0x00df_d510, ignore_00dfd510(Ptr, u32)),
        entry!(0x00df_d520, ignore_00dfd520(Ptr, u32)),
        entry!(0x00df_d530, ignore_00dfd530(Ptr)),
        entry!(0x00df_d550, ignore_00dfd550(Ptr)),
        entry!(0x00df_d620, cleanup_00dfd620(Ptr)),
        entry!(0x00df_d660, ignore_00dfd660(Ptr, u32)),
        entry!(0x00df_d7a0, cleanup_00dfd7a0(Ptr)),
        entry!(0x00df_d940, cleanup_00dfd940(Ptr) -> u32),
        entry!(0x00df_d960, ignore_00dfd960(u32, u32)),
        entry!(0x00df_da70, cleanup_00dfda70(Ptr) -> u32),
        entry!(0x00df_db00, cleanup_00dfdb00(Ptr) -> u32),
        entry!(0x00df_db20, cleanup_00dfdb20(Ptr) -> u32),
        entry!(0x00df_db60, return_constant_00dfdb60() -> u32),
        entry!(0x00df_db80, return_constant_00dfdb80() -> u32),
        entry!(0x00df_ddb0, hk_packfile_section_header_cleanup_loaded_object(u32)),
        entry!(0x00df_ddd0, hk_packfile_header_cleanup_loaded_object(u32)),
        entry!(0x00df_ddf0, hk_trace_stream_title_cleanup_loaded_object(u32)),
        entry!(0x00df_de10, hk_trace_stream_cleanup_loaded_object(Ptr)),
        entry!(0x00df_de50, return_constant_00dfde50() -> u32),
        entry!(0x00df_de60, hk_swept_transform_cleanup_loaded_object(u32)),
        entry!(0x00df_de80, hk_sphere_cleanup_loaded_object(u32)),
        entry!(0x00df_dea0, hk_motion_state_cleanup_loaded_object(u32)),
        entry!(0x00df_df20, hk_monitor_stream_frame_info_cleanup_loaded_object(u32)),
        entry!(0x00df_df50, hk_monitor_stream_color_table_cleanup_loaded_object(Ptr)),
        entry!(0x00df_dfc0, return_constant_00dfdfc0() -> u32),
        entry!(0x00df_e080, hk_geometry_triangle_cleanup_loaded_object(u32)),
        entry!(0x00df_e0b0, hk_geometry_finish_loaded_object(u32, u32)),
        entry!(0x00df_e0d0, hk_custom_attributes_attribute_cleanup_loaded_object(u32)),
        entry!(0x00df_e0f0, hk_custom_attributes_cleanup_loaded_object(u32)),
        entry!(0x00df_e110, hk_contact_point_material_cleanup_loaded_object(u32)),
        entry!(0x00df_e130, hk_contact_point_cleanup_loaded_object(u32)),
        entry!(0x00df_e150, hk_color_cleanup_loaded_object(u32)),
        entry!(0x00df_e170, hk_class_member_cleanup_loaded_object(u32)),
        entry!(0x00df_e190, hk_class_enum_item_cleanup_loaded_object(u32)),
        entry!(0x00df_e1b0, hk_class_enum_cleanup_loaded_object(u32)),
        entry!(0x00df_e1d0, hk_class_cleanup_loaded_object(u32)),
        entry!(0x00df_e200, hk_bit_field_finish_loaded_object(u32, u32)),
        entry!(0x00df_e270, hka_ragdoll_instance_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e2b0, hka_skeleton_mapper_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e320, hka_interleaved_uncompressed_animation_cleanup_loaded_object(Ptr)),
        entry!(0x00df_e350, return_constant_00dfe350() -> u32),
        entry!(0x00df_e430, cleanup_00dfe430(Ptr) -> u32),
        entry!(0x00df_e470, cleanup_00dfe470(Ptr) -> u32),
        entry!(0x00df_e4a0, return_constant_00dfe4a0() -> u32),
        entry!(0x00df_e510, return_constant_00dfe510() -> u32),
        entry!(0x00df_e6a0, return_constant_00dfe6a0() -> u32),
        entry!(0x00df_e6e0, cleanup_00dfe6e0(Ptr) -> u32),
        entry!(0x00df_e710, return_constant_00dfe710() -> u32),
        entry!(0x00df_e970, cleanup_00dfe970(Ptr) -> u32),
        entry!(0x00df_eaa0, cleanup_00dfeaa0(Ptr) -> u32),
        entry!(0x00df_eb00, return_constant_00dfeb00() -> u32),
        entry!(0x00df_eb40, cleanup_00dfeb40(Ptr) -> u32),
        entry!(0x00df_eb70, return_constant_00dfeb70() -> u32),
        entry!(0x00df_ebb0, cleanup_00dfebb0(Ptr) -> u32),
        entry!(0x00df_ebe0, return_constant_00dfebe0() -> u32),
        entry!(0x00df_ebf0, cleanup_00dfebf0(Ptr) -> u32),
        entry!(0x00df_ec20, return_constant_00dfec20() -> u32),
        entry!(0x00df_ec30, cleanup_00dfec30(Ptr) -> u32),
        entry!(0x00df_ec50, cleanup_00dfec50(Ptr) -> u32),
        entry!(0x00df_ec80, return_constant_00dfec80() -> u32),
        entry!(0x00df_eca0, return_constant_00dfeca0() -> u32),
        entry!(0x00df_ecb0, cleanup_00dfecb0(Ptr) -> u32),
        entry!(0x00df_ece0, return_constant_00dfece0() -> u32),
        entry!(0x00df_ecf0, cleanup_00dfecf0(Ptr) -> u32),
        entry!(0x00df_ed20, return_constant_00dfed20() -> u32),
        entry!(0x00df_ede0, cleanup_00dfede0(Ptr) -> u32),
        entry!(0x00df_ee10, return_constant_00dfee10() -> u32),
        entry!(0x00df_ee80, cleanup_00dfee80(Ptr) -> u32),
        entry!(0x00df_eeb0, return_constant_00dfeeb0() -> u32),
        entry!(0x00df_eec0, cleanup_00dfeec0(Ptr) -> u32),
        entry!(0x00df_eef0, return_constant_00dfeef0() -> u32),
        entry!(0x00df_ef00, cleanup_00dfef00(Ptr) -> u32),
        entry!(0x00df_ef40, return_constant_00dfef40() -> u32),
        entry!(0x00df_ef80, cleanup_00dfef80(Ptr) -> u32),
        entry!(0x00df_efd0, cleanup_00dfefd0(Ptr) -> u32),
        entry!(0x00df_f000, return_constant_00dff000() -> u32),
        entry!(0x00df_f0b0, cleanup_00dff0b0(Ptr)),
        entry!(0x00df_f0e0, return_constant_00dff0e0() -> u32),
        entry!(0x00df_f120, cleanup_00dff120(Ptr)),
        entry!(0x00df_f190, cleanup_00dff190(Ptr)),
        entry!(0x00df_f1d0, cleanup_00dff1d0(Ptr)),
        entry!(0x00df_f250, cleanup_00dff250(Ptr)),
        entry!(0x00df_f300, cleanup_00dff300(Ptr)),
        entry!(0x00df_f370, cleanup_00dff370(Ptr)),
        entry!(0x00df_f3c0, cleanup_00dff3c0(Ptr)),
        entry!(0x00df_f430, return_constant_00dff430() -> u32),
        entry!(0x00df_f4e0, cleanup_00dff4e0(Ptr)),
        entry!(0x00df_f540, cleanup_00dff540(Ptr)),
        entry!(0x00df_f580, cleanup_00dff580(Ptr)),
        entry!(0x00df_f5a0, cleanup_00dff5a0(Ptr)),
        entry!(0x00df_f5c0, cleanup_00dff5c0(Ptr)),
        entry!(0x00df_f5f0, return_constant_00dff5f0() -> u32),
        entry!(0x00df_f610, return_constant_00dff610() -> u32),
        entry!(0x00df_f630, return_constant_00dff630() -> u32),
        entry!(0x00df_f9e0, cleanup_00dff9e0(Ptr) -> u32),
        entry!(0x00df_fa30, cleanup_00dffa30(Ptr) -> u32),
        entry!(0x00df_faf0, return_constant_00dffaf0() -> u32),
        entry!(0x00df_fba0, cleanup_00dffba0(Ptr) -> u32),
        entry!(0x00df_fc10, cleanup_00dffc10(Ptr) -> u32),
        entry!(0x00df_fc60, cleanup_00dffc60(Ptr) -> u32),
        entry!(0x00df_fc90, return_constant_00dffc90() -> u32),
        entry!(0x00df_fd80, hkp_velocity_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fdb0, return_constant_00dffdb0() -> u32),
        entry!(0x00df_fdc0, hkp_thin_box_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fe10, return_constant_00dffe10() -> u32),
        entry!(0x00df_fe20, hkp_spring_damper_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fe50, return_constant_00dffe50() -> u32),
        entry!(0x00df_fe60, hkp_sphere_motion_cleanup_loaded_object(Ptr)),
        entry!(0x00df_feb0, return_constant_00dffeb0() -> u32),
        entry!(0x00df_fec0, hkp_position_constraint_motor_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fef0, return_constant_00dffef0() -> u32),
        entry!(0x00df_ff00, hkp_point_to_path_constraint_data_cleanup_loaded_object(Ptr)),
        entry!(0x00df_ff50, return_constant_00dfff50() -> u32),
        entry!(0x00df_ff60, hkp_malleable_constraint_data_cleanup_loaded_object(Ptr)),
        entry!(0x00df_ffc0, hkp_linear_parametric_curve_cleanup_loaded_object(Ptr)),
        entry!(0x00df_fff0, return_constant_00dffff0() -> u32),
        entry!(0x00e0_00a0, cleanup_00e000a0(Ptr)),
        entry!(0x00e0_0100, cleanup_00e00100(Ptr)),
        entry!(0x00e0_0150, return_constant_00e00150() -> u32),
        entry!(0x00e0_0160, cleanup_00e00160(Ptr)),
        entry!(0x00e0_0190, return_constant_00e00190() -> u32),
        entry!(0x00e0_01a0, cleanup_00e001a0(Ptr)),
        entry!(0x00e0_0220, cleanup_00e00220(Ptr)),
        entry!(0x00e0_02d0, cleanup_00e002d0(Ptr)),
        entry!(0x00e0_0320, return_constant_00e00320() -> u32),
        entry!(0x00e0_0330, cleanup_00e00330(Ptr)),
        entry!(0x00e0_0360, return_constant_00e00360() -> u32),
        entry!(0x00e0_0370, cleanup_00e00370(Ptr)),
        entry!(0x00e0_0430, cleanup_00e00430(Ptr)),
        entry!(0x00e0_0480, return_constant_00e00480() -> u32),
        entry!(0x00e0_0490, cleanup_00e00490(Ptr)),
        entry!(0x00e0_0550, cleanup_00e00550(Ptr)),
        entry!(0x00e0_05a0, return_constant_00e005a0() -> u32),
        entry!(0x00e0_05b0, cleanup_00e005b0(Ptr)),
        entry!(0x00e0_0670, cleanup_00e00670(Ptr)),
        entry!(0x00e0_0720, cleanup_00e00720(Ptr)),
        entry!(0x00e0_0780, return_constant_00e00780() -> u32),
        entry!(0x00e0_0790, cleanup_00e00790(Ptr)),
        entry!(0x00e0_07e0, return_constant_00e007e0() -> u32),
        entry!(0x00e0_07f0, cleanup_00e007f0(Ptr)),
        entry!(0x00e0_0820, return_constant_00e00820() -> u32),
        entry!(0x00e0_0930, hkp_remove_terminals_mopp_modifier_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0970, return_constant_00e00970() -> u32),
        entry!(0x00e0_09c0, hkp_plane_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0a10, return_constant_00e00a10() -> u32),
        entry!(0x00e0_0a20, hkp_null_collision_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0ae0, hkp_multi_sphere_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0b30, return_constant_00e00b30() -> u32),
        entry!(0x00e0_0b40, hkp_group_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0c70, hkp_fast_mesh_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0cf0, hkp_default_convex_list_filter_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0d20, return_constant_00e00d20() -> u32),
        entry!(0x00e0_0d30, hkp_cylinder_shape_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0d90, hkp_convex_vertices_connectivity_cleanup_loaded_object(Ptr)),
        entry!(0x00e0_0dc0, return_constant_00e00dc0() -> u32),
        entry!(0x00e0_0e70, cleanup_00e00e70(Ptr) -> u32),
        entry!(0x00e0_0ed0, return_constant_00e00ed0() -> u32),
        entry!(0x00e0_0ee0, cleanup_00e00ee0(Ptr) -> u32),
        entry!(0x00e0_0f40, return_constant_00e00f40() -> u32),
        entry!(0x00e0_0f50, cleanup_00e00f50(Ptr) -> u32),
        entry!(0x00e0_1050, cleanup_00e01050(Ptr) -> u32),
        entry!(0x00e0_10b0, return_constant_00e010b0() -> u32),
        entry!(0x00e0_10c0, cleanup_00e010c0(Ptr) -> u32),
        entry!(0x00e0_1130, return_constant_00e01130() -> u32),
        entry!(0x00e0_11f0, cleanup_00e011f0(Ptr)),
        entry!(0x00e0_1320, cleanup_00e01320(Ptr)),
        entry!(0x00e0_1370, return_constant_00e01370() -> u32),
        entry!(0x00e0_1380, cleanup_00e01380(Ptr)),
        entry!(0x00e0_13e0, return_constant_00e013e0() -> u32),
        entry!(0x00e0_13f0, cleanup_00e013f0(Ptr)),
        entry!(0x00e0_1440, return_constant_00e01440() -> u32),
        entry!(0x00e0_1450, cleanup_00e01450(Ptr)),
        entry!(0x00e0_14c0, hk_memory_mesh_shape_get_class_type() -> u32),
        entry!(0x00e0_1510, cleanup_00e01510(Ptr) -> u32),
        entry!(0x00e0_1540, return_constant_00e01540() -> u32),
        entry!(0x00e0_1550, cleanup_00e01550(Ptr) -> u32),
        entry!(0x00e0_1580, return_constant_00e01580() -> u32),
        entry!(0x00e0_1590, cleanup_00e01590(Ptr) -> u32),
        entry!(0x00e0_15c0, return_constant_00e015c0() -> u32),
        entry!(0x00e0_1640, cleanup_00e01640(Ptr) -> u32),
        entry!(0x00e0_1670, return_constant_00e01670() -> u32),
        entry!(0x00e0_1680, cleanup_00e01680(Ptr) -> u32),
        entry!(0x00e0_16b0, return_constant_00e016b0() -> u32),
        entry!(0x00e0_16c0, cleanup_00e016c0(Ptr) -> u32),
        entry!(0x00e0_18c0, cleanup_00e018c0(Ptr) -> u32),
        entry!(0x00e0_18f0, return_constant_00e018f0() -> u32),
        entry!(0x00e0_19d0, cleanup_00e019d0(Ptr) -> u32),
        entry!(0x00e0_1a00, return_constant_00e01a00() -> u32),
        entry!(0x00e0_1a10, cleanup_00e01a10(Ptr) -> u32),
        entry!(0x00e0_1a40, return_constant_00e01a40() -> u32),
        entry!(0x00e0_1af0, cleanup_00e01af0(Ptr) -> u32),
        entry!(0x00e0_1b20, return_constant_00e01b20() -> u32),
        entry!(0x00e0_1cd0, cleanup_00e01cd0(Ptr) -> u32),
        entry!(0x00e0_1e00, cleanup_00e01e00(Ptr) -> u32),
        entry!(0x00e0_1e40, cleanup_00e01e40(Ptr) -> u32),
        entry!(0x00e0_1f30, cleanup_00e01f30(Ptr) -> u32),
        entry!(0x00e0_1f60, return_constant_00e01f60() -> u32),
        entry!(0x00e0_20e0, cleanup_00e020e0(Ptr) -> u32),
        entry!(0x00e0_2120, cleanup_00e02120(Ptr) -> u32),
        entry!(0x00e0_2260, cleanup_00e02260(Ptr) -> u32),
        entry!(0x00e0_2340, cleanup_00e02340(Ptr) -> u32),
        entry!(0x00e0_2370, return_constant_00e02370() -> u32),
        entry!(0x00e0_2380, cleanup_00e02380(Ptr) -> u32),
        entry!(0x00e0_23b0, return_constant_00e023b0() -> u32),
        entry!(0x00e0_2460, cleanup_00e02460(Ptr) -> u32),
        entry!(0x00e0_2490, return_constant_00e02490() -> u32),
        entry!(0x00e0_24a0, cleanup_00e024a0(Ptr) -> u32),
        entry!(0x00e0_24d0, return_constant_00e024d0() -> u32),
        entry!(0x00e0_24e0, cleanup_00e024e0(Ptr) -> u32),
        entry!(0x00e0_2510, return_constant_00e02510() -> u32),
        entry!(0x00e0_2520, cleanup_00e02520(Ptr) -> u32),
        entry!(0x00e0_2550, return_constant_00e02550() -> u32),
        entry!(0x00e0_2560, cleanup_00e02560(Ptr) -> u32),
        entry!(0x00e0_2590, return_constant_00e02590() -> u32),
        entry!(0x00e0_2610, cleanup_00e02610(Ptr) -> u32),
        entry!(0x00e0_2640, return_constant_00e02640() -> u32),
        entry!(0x00e0_26c0, cleanup_00e026c0(Ptr) -> u32),
        entry!(0x00e0_26f0, return_constant_00e026f0() -> u32),
        entry!(0x00e0_2720, cleanup_00e02720(Ptr) -> u32),
        entry!(0x00e0_2760, cleanup_00e02760(Ptr) -> u32),
        entry!(0x00e0_27a0, return_constant_00e027a0() -> u32),
        entry!(0x00e0_4e50, hk_object_resource_get_name() -> u32),
        entry!(0x00e0_4e60, hk_object_resource_get_imports_exports(Ptr, u32, u32)),
        entry!(0x00e0_63c0, hkp_constraint_chain_instance_action_apply_action(Ptr, u32)),
        entry!(0x00e0_63d0, hkp_constraint_chain_instance_action_clone(Ptr, u32, u32) -> Ptr),
        entry!(0x00e0_6480, hkp_mopp_code_generator_validate_jump_commands(Ptr)),
        entry!(0x00e0_9620, constant_00e09620(Ptr) -> u32),
        entry!(0x00e0_af40, hk_display_sphere_get_wireframe_geometry(Ptr, u32, u32)),
        entry!(0x00e2_f270, hka_animation_clear_all_cache_keys(Ptr, u32)),
        entry!(0x00e3_60e0, ignore_00e360e0(Ptr, u32)),
        entry!(0x00e3_af30, hkp_stiff_spring_chain_data_get_type(Ptr) -> u32),
        entry!(0x00e3_b5b0, hkp_rotational_constraint_data_get_type() -> u32),
        entry!(0x00e3_b670, powered_chain_get_type(Ptr) -> u32),
        entry!(0x00e3_c600, hkp_multi_ray_shape_cast_ray_with_collector_impl(Ptr, u32, u32, u32)),
        entry!(0x00e3_c9d0, constant_00e3c9d0(Ptr, u32, u32) -> u32),
        entry!(0x00e3_ca00, constant_00e3ca00(Ptr, u32) -> u32),
        entry!(0x00e4_67c0, ignore_00e467c0(Ptr, u32)),
        entry!(0x00e4_6e70, ignore_00e46e70(Ptr, u32)),
        entry!(0x00e4_9030, constant_00e49030(Ptr) -> u32),
        entry!(0x00e4_a020, hk_memory_mesh_shape_unlock_section(Ptr, u32)),
        entry!(0x00e5_2f10, ignore_00e52f10()),
        entry!(0x00e5_2f20, ignore_00e52f20()),
        entry!(0x00e5_2f30, ignore_00e52f30()),
        entry!(0x00e5_cee0, ignore_00e5cee0()),
        entry!(0x00e6_0670, constant_00e60670() -> u32),
    ]
}
