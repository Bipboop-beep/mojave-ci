//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00435dd0
pub fn extradataobjects_read_hit_clock(e: &mut Engine) -> f32 {
    const HIT_CLOCK: u32 = 0x011f_1bf0;
    e.mem.f32(HIT_CLOCK)
}

// Typed from 00437b90
pub fn extradataobjects_test_u32_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x820;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00438220
pub fn extradataobjects_return_constant(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 3;
    RESULT
}

// Typed from 0043b1d0
pub fn modelloader_read_u32(e: &mut Engine, pointer: Ptr) -> u32 {
    e.mem.u32(pointer.addr())
}

// Typed from 0043b290
pub fn modelloader_return_constant_1(_e: &mut Engine) -> u32 {
    const PROPERTY_TYPE_FIRST: u32 = 0xb;
    PROPERTY_TYPE_FIRST
}

// Typed from 0043bce0
pub fn modelloader_read_message_sink_1(e: &mut Engine) -> bool {
    const MESSAGE_SINK: u32 = 0x011f_6388;
    e.mem.u32(MESSAGE_SINK) != 0
}

// Typed from 0043bd00
pub fn modelloader_read_message_sink_2(e: &mut Engine) -> u32 {
    const MESSAGE_SINK: u32 = 0x011f_6388;
    e.mem.u32(MESSAGE_SINK)
}

// Typed from 0043c030
pub fn modelloader_read_u32_at_1c8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x1c8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0043c470
pub fn modelloader_read_u8_at_3(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 3;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0043c490
pub fn modelloader_member_address_at_58(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x58;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 0043c4b0
pub fn modelloader_read_default_texture_setting(e: &mut Engine) -> u32 {
    const DEFAULT_TEXTURE_SETTING: u32 = 0x011f_4748;
    e.mem.u32(DEFAULT_TEXTURE_SETTING)
}

// Typed from 0043f010
pub fn modelloader_read_u32_at_2b0(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x2b0;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00441b00
pub fn modelloader_test_bit_21_at_1c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1c;
    const MASK: u32 = 0x0020_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00442a80
pub fn modelloader_write_u32_at_78(e: &mut Engine, this: Ptr, callback: u32) {
    const FIELD: u32 = 0x78;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), callback);
}

// Typed from 00444d20
pub fn modelloader_test_bit_3_at_244(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x244;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00446ef0
pub fn modelloader_return_constant_2(_e: &mut Engine) -> u32 {
    const REFRESH_OBJECT: u32 = 0x011d_effc;
    REFRESH_OBJECT
}

// Typed from 00448a20
pub fn modelloader_test_bit_7_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x80;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00448a80
pub fn modelloader_read_addon_node_name(e: &mut Engine) -> u32 {
    const ADDON_NODE_NAME: u32 = 0x0120_2ddc;
    e.mem.u32(ADDON_NODE_NAME)
}

// Typed from 0044ada0
pub fn modelloader_write_task_manager_flag(e: &mut Engine, value: u8) {
    const TASK_MANAGER_FLAG: u32 = 0x0120_2df0;
    e.mem.set_u8(TASK_MANAGER_FLAG, value);
}

// Typed from 0044b4b0
pub fn modelloader_write_interfaced_class_vtable_1(e: &mut Engine, this: Ptr) {
    const INTERFACED_CLASS_VTABLE: u32 = 0x0101_7458;
    e.mem.set_u32(this.addr(), INTERFACED_CLASS_VTABLE);
}

// Typed from 0044d7f0
pub fn modelloader_write_interfaced_class_vtable_2(e: &mut Engine, this: Ptr) -> Ptr {
    const INTERFACED_CLASS_VTABLE: u32 = 0x0101_7458;
    e.mem.set_u32(this.addr(), INTERFACED_CLASS_VTABLE);
    this
}

// Typed from 00450430
pub fn tes_write_global_u32_1(e: &mut Engine, value: u32) {
    const GLOBAL: u32 = 0x011f_4300;
    e.mem.set_u32(GLOBAL, value);
}

// Typed from 00450440
pub fn tes_write_global_u8_1(e: &mut Engine, value: u8) {
    const GLOBAL: u32 = 0x0120_2d62;
    e.mem.set_u8(GLOBAL, value);
}

// Typed from 00450450
pub fn tes_write_global_u32_2(e: &mut Engine, value: u32) {
    const GLOBAL: u32 = 0x0126_77b8;
    e.mem.set_u32(GLOBAL, value);
}

// Typed from 00450460
pub fn tes_write_global_f32_1(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_fe70;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450490
pub fn tes_write_global_u8_2(e: &mut Engine, value: u8) {
    const GLOBAL: u32 = 0x011a_fe59;
    e.mem.set_u8(GLOBAL, value);
}

// Typed from 004504a0
pub fn tes_write_global_f32_2(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x0126_77c0;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 004504b0
pub fn tes_write_global_f32_3(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x0126_77bc;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 004504c0
pub fn tes_write_global_f32_4(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_fe74;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 004504d0
pub fn tes_write_global_f32_5(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_fe78;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 004504e0
pub fn tes_write_global_u32_3(e: &mut Engine, value: u32) {
    const GLOBAL: u32 = 0x011a_fe7c;
    e.mem.set_u32(GLOBAL, value);
}

// Typed from 00450510
pub fn tes_write_global_f32_6(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_d7e4;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450520
pub fn tes_write_global_f32_7(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_d7e8;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450530
pub fn tes_write_global_f32_8(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_d7ec;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450540
pub fn tes_write_global_f32_9(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_d7f0;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450550
pub fn tes_write_global_f32_10(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011a_d7f4;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450560
pub fn tes_write_global_u8_3(e: &mut Engine, value: u8) {
    const GLOBAL: u32 = 0x011f_4460;
    e.mem.set_u8(GLOBAL, value);
}

// Typed from 004505d0
pub fn tes_write_global_u32_4(e: &mut Engine, callback: u32) {
    const GLOBAL: u32 = 0x0126_7b68;
    e.mem.set_u32(GLOBAL, callback);
}

// Typed from 004505e0
pub fn tes_write_global_u32_5(e: &mut Engine, callback: u32) {
    const GLOBAL: u32 = 0x0126_7b64;
    e.mem.set_u32(GLOBAL, callback);
}

// Typed from 00450670
pub fn tes_write_global_f32_11(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011b_0128;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450680
pub fn tes_write_global_f32_12(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x011b_0150;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 00450690
pub fn tes_write_global_f32_13(e: &mut Engine, value: f32) {
    const GLOBAL: u32 = 0x0126_7bc0;
    e.mem.set_f32(GLOBAL, value);
}

// Typed from 004506a0
pub fn tes_write_global_u32_6(e: &mut Engine, callback: u32) {
    const GLOBAL: u32 = 0x0120_2e08;
    e.mem.set_u32(GLOBAL, callback);
}

// Typed from 00450b40
pub fn tes_write_u8_at_61d(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x61d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00450fd0
pub fn tes_read_u8_at_26(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x26;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00451520
pub fn tes_write_grid_flag_1(e: &mut Engine, value: u8) {
    const GRID_FLAG: u32 = 0x0118_9184;
    e.mem.set_u8(GRID_FLAG, value);
}

// Typed from 00451590
pub fn tes_write_grid_flag_2(e: &mut Engine, value: u8) {
    const GRID_FLAG: u32 = 0x011a_d86c;
    e.mem.set_u8(GRID_FLAG, value);
}

// Typed from 004516b0
pub fn tes_data_handler_read_u8_at_61a(e: &mut Engine, data_handler: Ptr) -> u8 {
    const FIELD: u32 = 0x61a;
    e.mem.u8(data_handler.addr().wrapping_add(FIELD))
}

// Typed from 00451cd0
pub fn tes_read_u8_at_54(e: &mut Engine, cell: Ptr) -> u8 {
    const FIELD: u32 = 0x54;
    e.mem.u8(cell.addr().wrapping_add(FIELD))
}

// Typed from 00452370
pub fn tes_test_bit_24_at_8(e: &mut Engine, form: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x0100_0000;
    e.mem.u32(form.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004a0350
pub fn bgsdecalmanager_read_u8_at_2d(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x2d;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004a0d90
pub fn bgsdecalmanager_read_f32_at_11c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x11c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 004a0db0
pub fn bgsdecalmanager_read_f32_at_120(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x120;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 004a0ea0
pub fn bgsdecalmanager_read_texture_manager(e: &mut Engine) -> u32 {
    const TEXTURE_MANAGER: u32 = 0x011f_91a8;
    e.mem.u32(TEXTURE_MANAGER)
}

// Typed from 004a0f50
pub fn bs_culling_process_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const CULLING_PROCESS_RTTI: u32 = 0x0120_30a8;
    CULLING_PROCESS_RTTI
}

// Typed from 004a1020
pub fn bgsdecalmanager_write_u32_at_194(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x194;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004a1040
pub fn bgsdecalmanager_write_u32_at_19c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x19c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 004a2c60
pub fn bgsdecalmanager_read_skin_node_value(e: &mut Engine) -> u32 {
    const SKIN_NODE_VALUE: u32 = 0x011c_61d0;
    e.mem.u32(SKIN_NODE_VALUE)
}

// Typed from 004a3ae0
pub fn bgsdecalmanager_write_collector_base_vtable(e: &mut Engine, this: Ptr) {
    const COLLECTOR_BASE_VTABLE: u32 = 0x0101_e594;
    e.mem.set_u32(this.addr(), COLLECTOR_BASE_VTABLE);
}

// Typed from 004a4120
pub fn test_bit_0_at_1d(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1d;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004a4160
pub fn test_bit_1_at_1d(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1d;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004a41a0
pub fn test_bit_2_at_1d(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1d;
    const MASK: u8 = 4;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004a60e0
pub fn bs_occlusion_plane_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_OCCLUSION_PLANE: u32 = 0x0120_2804;
    RTTI_OCCLUSION_PLANE
}

// Typed from 004a6100
pub fn bs_occlusion_plane_q_debug_geom_shape_size(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x1e;
    RESULT
}

// Typed from 004a62c0
pub fn bs_portal_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_PORTAL: u32 = 0x0120_30b0;
    RTTI_PORTAL
}

// Typed from 004a7020
pub fn bs_multi_bound_aabb_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_MULTI_BOUND_AABB: u32 = 0x0120_2820;
    RTTI_MULTI_BOUND_AABB
}

// Typed from 004a7030
pub fn bs_multi_bound_aabb_q_debug_geom_shape_size(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x24;
    RESULT
}

// Typed from 004a70f0
pub fn bs_multi_bound_obb_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_MULTI_BOUND_OBB: u32 = 0x0120_2818;
    RTTI_MULTI_BOUND_OBB
}

// Typed from 004a7b90
pub fn bs_multi_bound_sphere_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_MULTI_BOUND_SPHERE: u32 = 0x0120_3108;
    RTTI_MULTI_BOUND_SPHERE
}

// Typed from 004ab220
pub fn bipedanim_read_extra_data_key(e: &mut Engine) -> Ptr {
    const EXTRA_DATA_KEY: u32 = 0x011c_61e4;
    Ptr::new(e.mem.u32(EXTRA_DATA_KEY))
}

// Typed from 004ab730
pub fn bipedanim_test_bit_4_at_100(e: &mut Engine, form: Ptr) -> bool {
    const FIELD: u32 = 0x100;
    const MASK: u8 = 0x10;
    e.mem.u8(form.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004ad010
pub fn bipedanim_test_bit_2_at_100(e: &mut Engine, form: Ptr) -> bool {
    const FIELD: u32 = 0x100;
    const MASK: u8 = 4;
    e.mem.u8(form.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 004ad1b0
pub fn bipedanim_read_clone_copy_type(e: &mut Engine) -> u32 {
    const CLONE_COPY_TYPE: u32 = 0x011f_4300;
    e.mem.u32(CLONE_COPY_TYPE)
}

// Typed from 004ad1c0
pub fn bipedanim_read_clone_append_char(e: &mut Engine) -> u8 {
    const CLONE_APPEND_CHAR: u32 = 0x011a_94a8;
    e.mem.u8(CLONE_APPEND_CHAR)
}

// Typed from 004ae780
pub fn bipedanim_read_parent_node_key(e: &mut Engine) -> Ptr {
    const PARENT_NODE_KEY: u32 = 0x011c_61e8;
    Ptr::new(e.mem.u32(PARENT_NODE_KEY))
}

// Typed from 004ae8f0
pub fn bipedanim_read_u8_at_14(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x14;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 004af340
pub fn bipedanim_return_constant_1(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 5;
    RESULT
}

// Typed from 004af350
pub fn bipedanim_return_constant_2(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 2;
    RESULT
}

// Typed from 004af860
pub fn bipedanim_return_false(_e: &mut Engine, _this: Ptr) -> bool {
    false
}

// Typed from 004da650
pub fn renderer_member_address_at_204(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x204;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 004dc010
pub fn renderer_write_global_u8_1(e: &mut Engine, value: u8) {
    const FLAG: u32 = 0x011f_4508;
    e.mem.set_u8(FLAG, value);
}

// Typed from 004dc020
pub fn renderer_read_u32_at_288(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x288;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 004dc040
pub fn renderer_read_direct3d_object(e: &mut Engine) -> u32 {
    const DIRECT3D_OBJECT: u32 = 0x0126_f0d8;
    e.mem.u32(DIRECT3D_OBJECT)
}

// Typed from 004dc050
pub fn renderer_write_global_u8_2(e: &mut Engine, value: u8) {
    const FLAG: u32 = 0x011a_9594;
    e.mem.set_u8(FLAG, value);
}

// Typed from 004dc090
pub fn renderer_write_refraction(e: &mut Engine, value: u8) {
    const REFRACTION: u32 = 0x011f_9180;
    e.mem.set_u8(REFRACTION, value);
}

// Typed from 004dc0a0
pub fn renderer_read_refraction(e: &mut Engine) -> u8 {
    const REFRACTION: u32 = 0x011f_9180;
    e.mem.u8(REFRACTION)
}

// Typed from 004dc0b0
pub fn renderer_read_vendor(e: &mut Engine) -> i32 {
    const VENDOR: u32 = 0x011f_94b8;
    e.mem.i32(VENDOR)
}

// Typed from 004dc100
pub fn renderer_write_actor_shadow_pair_result(e: &mut Engine, value: u32) {
    const ACTOR_SHADOW_PAIR_RESULT: u32 = 0x011f_916c;
    e.mem.set_u32(ACTOR_SHADOW_PAIR_RESULT, value);
}

// Typed from 004dc110
pub fn renderer_return_constant_1(_e: &mut Engine) -> u32 {
    const INFO_DIRECTORY: u32 = 0x0120_2fa0;
    INFO_DIRECTORY
}

// Typed from 004dc1c0
pub fn renderer_read_u32_at_4(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 004dc1e0
pub fn renderer_read_render_window(e: &mut Engine) -> u32 {
    const RENDER_WINDOW: u32 = 0x011c_6fbc;
    e.mem.u32(RENDER_WINDOW)
}

// Typed from 004dc1f0
pub fn renderer_read_render_width(e: &mut Engine) -> i32 {
    const RENDER_WIDTH: u32 = 0x0118_947c;
    e.mem.i32(RENDER_WIDTH)
}

// Typed from 004dc200
pub fn renderer_read_render_height(e: &mut Engine) -> i32 {
    const RENDER_HEIGHT: u32 = 0x0118_9480;
    e.mem.i32(RENDER_HEIGHT)
}

// Typed from 004dc220
pub fn renderer_read_display_flags(e: &mut Engine) -> u32 {
    const DISPLAY_FLAGS: u32 = 0x0118_9478;
    e.mem.u32(DISPLAY_FLAGS)
}

// Typed from 004dc230
pub fn renderer_read_renderer_arg_1(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x011c_70d4;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc240
pub fn renderer_read_renderer_arg_2(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x011c_70d8;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc250
pub fn renderer_read_renderer_arg_3(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x0118_9464;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc260
pub fn renderer_read_renderer_arg_4(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x011c_70d0;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc270
pub fn renderer_read_renderer_arg_5(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x0118_9470;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc280
pub fn renderer_read_renderer_arg_6(e: &mut Engine) -> u32 {
    const RENDERER_ARG: u32 = 0x0118_9474;
    e.mem.u32(RENDERER_ARG)
}

// Typed from 004dc290
pub fn renderer_read_multisample_type(e: &mut Engine) -> u32 {
    const MULTISAMPLE_TYPE: u32 = 0x011c_70cc;
    e.mem.u32(MULTISAMPLE_TYPE)
}

// Typed from 004dc2a0
pub fn renderer_read_present_interval(e: &mut Engine) -> u32 {
    const PRESENT_INTERVAL: u32 = 0x011c_6fb0;
    e.mem.u32(PRESENT_INTERVAL)
}

// Typed from 004dc2c0
pub fn renderer_return_constant_2(_e: &mut Engine) -> u32 {
    const TABLE: u32 = 0x011c_74b8;
    TABLE
}

// Typed from 004dcd60
pub fn renderer_read_u8_at_140(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x140;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 004dcd80
pub fn renderer_read_shader_manager_word_a(e: &mut Engine) -> u32 {
    const SHADER_MANAGER_WORD_A: u32 = 0x0118_9468;
    e.mem.u32(SHADER_MANAGER_WORD_A)
}

// Typed from 004dcd90
pub fn renderer_read_shader_manager_word_b(e: &mut Engine) -> u32 {
    const SHADER_MANAGER_WORD_B: u32 = 0x0118_946c;
    e.mem.u32(SHADER_MANAGER_WORD_B)
}

// Typed from 004dd220
pub fn renderer_read_u32_at_5c8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x5c8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 004de070
pub fn renderer_read_eyefinity_flag(e: &mut Engine) -> u8 {
    const EYEFINITY_FLAG: u32 = 0x011c_70ed;
    e.mem.u8(EYEFINITY_FLAG)
}

// Typed from 004de0e0
pub fn renderer_read_eyefinity_view_width(e: &mut Engine) -> f32 {
    const EYEFINITY_VIEW_WIDTH: u32 = 0x0118_9494;
    engine_core::x87::x87_quiet(e.mem.f32(EYEFINITY_VIEW_WIDTH))
}

// Typed from 004dead0
pub fn screencustomsplatter_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x011c_7820;
    RESULT
}

// Typed from 004e0530
pub fn bs_splatter_extra_data_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const SPLATTER_EXTRA_DATA_RTTI: u32 = 0x011c_7844;
    SPLATTER_EXTRA_DATA_RTTI
}

// Typed from 004e3260
pub fn teswater_return_constant_1(_e: &mut Engine) -> u32 {
    const WATER_OBJECT: u32 = 0x011c_a13c;
    WATER_OBJECT
}

// Typed from 004e3c20
pub fn teswater_write_u32_at_10(e: &mut Engine, list: Ptr) {
    const FIELD: u32 = 0x10;
    e.mem.set_u32(list.addr().wrapping_add(FIELD), 0);
}

// Typed from 004e3c40
pub fn teswater_read_water_flag(e: &mut Engine) -> u8 {
    const WATER_FLAG: u32 = 0x011c_7a58;
    e.mem.u8(WATER_FLAG)
}

// Typed from 004e4680
pub fn teswater_read_flush_object(e: &mut Engine) -> u32 {
    const FLUSH_OBJECT: u32 = 0x011f_fe44;
    e.mem.u32(FLUSH_OBJECT)
}

// Typed from 004e4690
pub fn teswater_read_u8_at_2b8(e: &mut Engine, object: u32) -> u8 {
    const FIELD: u32 = 0x2b8;
    e.mem.u8(object.wrapping_add(FIELD))
}

// Typed from 004e6560
pub fn teswater_read_u16_at_110(e: &mut Engine, this: u32) -> u16 {
    const FIELD: u32 = 0x110;
    e.mem.u16(this.wrapping_add(FIELD))
}

// Typed from 004e69d0
pub fn teswater_read_water_render_object(e: &mut Engine) -> u32 {
    const WATER_RENDER_OBJECT: u32 = 0x011f_f370;
    e.mem.u32(WATER_RENDER_OBJECT)
}

// Typed from 004e6a60
pub fn teswater_read_water_object(e: &mut Engine) -> u32 {
    const WATER_OBJECT: u32 = 0x011f_fff8;
    e.mem.u32(WATER_OBJECT)
}

// Typed from 004e6a70
pub fn teswater_read_water_fft_effect(e: &mut Engine) -> u32 {
    const WATER_FFT_EFFECT: u32 = 0x0120_006c;
    e.mem.u32(WATER_FFT_EFFECT)
}

// Typed from 004e9530
pub fn teswater_read_u32_at_200(e: &mut Engine, this: u32) -> u32 {
    const FIELD: u32 = 0x200;
    e.mem.u32(this.wrapping_add(FIELD))
}

// Typed from 004ea860
pub fn teswater_write_u8_at_164(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0x164;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 004ea950
pub fn sky_member_address_at_60(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x60;
    this.wrapping_add(OFFSET)
}

// Typed from 004ea970
pub fn teswater_return_constant_2(_e: &mut Engine) -> u32 {
    const MT_RENDERING_SYSTEM: u32 = 0x0120_0088;
    MT_RENDERING_SYSTEM
}

// Typed from 004ec7b0
pub fn teswater_return_constant_3(_e: &mut Engine) -> u32 {
    const EXTRA_DEPTH_OBJECT_LIST: u32 = 0x011c_a144;
    EXTRA_DEPTH_OBJECT_LIST
}

// Typed from 004ec7c0
pub fn teswater_write_u8_at_165(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0x165;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 004ecaf0
pub fn teswater_read_u32_at_8b8(e: &mut Engine, this: u32) -> u32 {
    const FIELD: u32 = 0x8b8;
    e.mem.u32(this.wrapping_add(FIELD))
}

// Typed from 004ed180
pub fn ni_point3_return_constant(_e: &mut Engine) -> u32 {
    const EYE_POSITION: u32 = 0x011f_474c;
    EYE_POSITION
}

// Typed from 004ed1f0
pub fn teswater_member_address_at_980(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x980;
    this.wrapping_add(OFFSET)
}

// Typed from 004ed210
pub fn teswater_member_address_at_9c0(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x9c0;
    this.wrapping_add(OFFSET)
}

// Typed from 004ed270
pub fn teswater_test_bit_2_at_eb(e: &mut Engine, this: u32) -> bool {
    const FIELD: u32 = 0xeb;
    const MASK: u8 = 4;
    e.mem.u8(this.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00528790
pub fn exteriorcellloader_read_u8_at_60(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x60;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00528800
pub fn exteriorcellloader_install_vtable(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_d078;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00529530
pub fn ni_object_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const NI_OBJECT_RTTI: u32 = 0x011f_4418;
    NI_OBJECT_RTTI
}

// Typed from 00529ea0
pub fn imagespacemodifierinstance_read_u8_at_20(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x20;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00539f40
pub fn tesland_read_extra_data_key(e: &mut Engine) -> u32 {
    const EXTRA_DATA_KEY: u32 = 0x011f_94bc;
    e.mem.u32(EXTRA_DATA_KEY)
}

// Typed from 005407b0
pub fn tesland_write_u8(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr(), value);
}

// Typed from 00542d20
pub fn tesobjectcell_read_u8_at_619(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x619;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005454d0
pub fn tesobjectcell_read_u32_at_760(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x760;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005468d0
pub fn tesobjectcell_write_u32_at_b0(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xb0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00546950
pub fn tesobjectcell_test_bit_4_at_244(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x244;
    const MASK: u32 = 0x10;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00546a90
pub fn tesobjectcell_read_owner_excluded_form(e: &mut Engine) -> u32 {
    const OWNER_EXCLUDED_FORM: u32 = 0x011c_9520;
    e.mem.u32(OWNER_EXCLUDED_FORM)
}

// Typed from 00549580
pub fn tesobjectcell_test_bit_6_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00552490
pub fn tesobjectcell_read_u8_at_41(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x41;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005524b0
pub fn tesobjectcell_read_u8_at_8c(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x8c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00552ba0
pub fn tesobjectcell_read_render_singleton(e: &mut Engine) -> u32 {
    const RENDER_SINGLETON: u32 = 0x011d_6e2c;
    e.mem.u32(RENDER_SINGLETON)
}

// Typed from 00552bb0
pub fn tesobjectcell_read_u8_at_210(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x210;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00552da0
pub fn tesobjectcell_read_u8_at_26(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x26;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00554650
pub fn tesobjectcell_write_entity_listener_vtable(e: &mut Engine, this: Ptr) {
    const ENTITY_LISTENER_VTABLE: u32 = 0x0102_f13c;
    e.mem.set_u32(this.addr(), ENTITY_LISTENER_VTABLE);
}

// Typed from 005570b0
pub fn tesobjectcell_read_u32(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr()) != 0
}

// Typed from 005578e0
pub fn tesobjectcell_return_zero(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    0
}

// Typed from 00557d30
pub fn tes_object_cell_all3d_with_visible_distant_fading_in(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xd0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0055abe0
pub fn tesobjectrefr_test_bit_22_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x0040_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0055ac00
pub fn tesobjectrefr_member_address_at_94(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x94;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 0055ac20
pub fn tesobjectrefr_write_u32_at_638(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x638;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0055ac70
pub fn tesobjectrefr_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL_LAST_REFR: u32 = 0x011d_ea24;
    e.mem.u32(GLOBAL_LAST_REFR)
}

// Typed from 0055b9a0
pub fn tesobjectrefr_read_u8_at_2a(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x2a;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0055f5b0
pub fn tes_save_load_game_read_u32_at_48(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x48;
    e.mem.u32(this.addr().wrapping_add(FIELD)) == 0
}

// Typed from 005609f0
pub fn tesobjectrefr_read_i8(e: &mut Engine, this: Ptr) -> bool {
    e.mem.i8(this.addr()) != 0
}

// Typed from 00560cf0
pub fn tesobjectrefr_write_f32_at_8(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005621d0
pub fn tesobjectrefr_test_bit_2_at_244(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x244;
    const MASK: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00562d00
pub fn tesobjectrefr_test_bit_2_at_28(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x28;
    const MASK: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00568ab0
pub fn tesobjectrefr_write_u8_at_e(e: &mut Engine, this: Ptr, kind: u8) {
    const FIELD: u32 = 0xe;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), kind);
}

// Typed from 00569910
pub fn tesobjectrefr_return_constant_1(_e: &mut Engine) -> u32 {
    const DEFAULT_HALF_EXTENT: u32 = 0x011c_3ae4;
    DEFAULT_HALF_EXTENT
}

// Typed from 0056e350
pub fn tesobjectrefr_write_u8_at_14(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x14;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 0056e410
pub fn bhk_phantom_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_PHANTOM: u32 = 0x0126_823c;
    RTTI_BHK_PHANTOM
}

// Typed from 0056e450
pub fn bhk_shape_phantom_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_SHAPE_PHANTOM: u32 = 0x0126_8224;
    RTTI_BHK_SHAPE_PHANTOM
}

// Typed from 0056e490
pub fn bhk_simple_shape_phantom_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_SIMPLE_SHAPE_PHANTOM: u32 = 0x0126_8230;
    RTTI_BHK_SIMPLE_SHAPE_PHANTOM
}

// Typed from 0056e4a0
pub fn tesobjectrefr_return_constant_2(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x60;
    RESULT
}

// Typed from 0056e5d0
pub fn bhk_aabb_phantom_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_AABB_PHANTOM: u32 = 0x0126_8248;
    RTTI_BHK_AABB_PHANTOM
}

// Typed from 0056e730
pub fn bhk_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_SHAPE: u32 = 0x0126_8100;
    RTTI_BHK_SHAPE
}

// Typed from 0056e770
pub fn bhk_sphere_rep_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_SPHERE_REP_SHAPE: u32 = 0x0126_8278;
    RTTI_BHK_SPHERE_REP_SHAPE
}

// Typed from 0056e7b0
pub fn bhk_convex_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_CONVEX_SHAPE: u32 = 0x0126_8254;
    RTTI_BHK_CONVEX_SHAPE
}

// Typed from 0056e7f0
pub fn bhk_box_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_BOX_SHAPE: u32 = 0x0126_8264;
    RTTI_BHK_BOX_SHAPE
}

// Typed from 0056e800
pub fn tesobjectrefr_return_constant_3(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x20;
    RESULT
}

// Typed from 0056e9f0
pub fn bhk_sphere_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI_BHK_SPHERE_SHAPE: u32 = 0x0126_8288;
    RTTI_BHK_SPHERE_SHAPE
}

// Typed from 00572fa0
pub fn tes_data_handler_read_u8_at_61f(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x61f;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 005737e0
pub fn tesobjectrefr_read_u8_at_64c(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x64c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00573f20
pub fn tesobjectrefr_write_f32_at_544(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x544;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 005743f0
pub fn tesobjectrefr_write_global_u8_1(e: &mut Engine) {
    const GLOBAL: u32 = 0x011d_d435;
    e.mem.set_u8(GLOBAL, 0);
}

// Typed from 00575c90
pub fn tesobjectrefr_write_global_u8_2(e: &mut Engine, value: u8) {
    const GLOBAL: u32 = 0x011c_7a58;
    e.mem.set_u8(GLOBAL, value);
}

// Typed from 005760e0
pub fn tesobjectrefr_test_bit_26_at_8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 8;
    const MASK: u32 = 0x0400_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00577310
pub fn tesobjectrefr_read_f32_at_e04(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xe04;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00578770
pub fn tesobjectrefr_test_bit_9_at_34(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x34;
    const MASK: u32 = 0x200;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00579200
pub fn tesobjectrefr_test_bit_3_at_25(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x25;
    const MASK: u8 = 8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0057a9d0
pub fn tesobjectrefr_write_vtable_anim_note_receiver_base(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_ANIM_NOTE_RECEIVER_BASE: u32 = 0x0101_fc80;
    e.mem.set_u32(this.addr(), VTABLE_ANIM_NOTE_RECEIVER_BASE);
    this
}

// Typed from 0057bd60
pub fn tesobjectrefr_write_u32_at_70(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x70;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00712380
pub fn queued_file_load_get_file_index(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x34;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_5dd0, extradataobjects_read_hit_clock() -> f32),
        entry!(0x0043_7b90, extradataobjects_test_u32_at_8(Ptr) -> bool),
        entry!(0x0043_8220, extradataobjects_return_constant() -> u32),
        entry!(0x0043_b1d0, modelloader_read_u32(Ptr) -> u32),
        entry!(0x0043_b290, modelloader_return_constant_1() -> u32),
        entry!(0x0043_bce0, modelloader_read_message_sink_1() -> bool),
        entry!(0x0043_bd00, modelloader_read_message_sink_2() -> u32),
        entry!(0x0043_c030, modelloader_read_u32_at_1c8(Ptr) -> u32),
        entry!(0x0043_c470, modelloader_read_u8_at_3(Ptr) -> u8),
        entry!(0x0043_c490, modelloader_member_address_at_58(Ptr) -> Ptr),
        entry!(0x0043_c4b0, modelloader_read_default_texture_setting() -> u32),
        entry!(0x0043_f010, modelloader_read_u32_at_2b0(Ptr) -> Ptr),
        entry!(0x0044_1b00, modelloader_test_bit_21_at_1c(Ptr) -> bool),
        entry!(0x0044_2a80, modelloader_write_u32_at_78(Ptr, u32)),
        entry!(0x0044_4d20, modelloader_test_bit_3_at_244(Ptr) -> bool),
        entry!(0x0044_6ef0, modelloader_return_constant_2() -> u32),
        entry!(0x0044_8a20, modelloader_test_bit_7_at_8(Ptr) -> bool),
        entry!(0x0044_8a80, modelloader_read_addon_node_name() -> u32),
        entry!(0x0044_ada0, modelloader_write_task_manager_flag(u8)),
        entry!(
            0x0044_b4b0,
            modelloader_write_interfaced_class_vtable_1(Ptr)
        ),
        entry!(0x0044_d7f0, modelloader_write_interfaced_class_vtable_2(Ptr) -> Ptr),
        entry!(0x0045_0430, tes_write_global_u32_1(u32)),
        entry!(0x0045_0440, tes_write_global_u8_1(u8)),
        entry!(0x0045_0450, tes_write_global_u32_2(u32)),
        entry!(0x0045_0460, tes_write_global_f32_1(f32)),
        entry!(0x0045_0490, tes_write_global_u8_2(u8)),
        entry!(0x0045_04a0, tes_write_global_f32_2(f32)),
        entry!(0x0045_04b0, tes_write_global_f32_3(f32)),
        entry!(0x0045_04c0, tes_write_global_f32_4(f32)),
        entry!(0x0045_04d0, tes_write_global_f32_5(f32)),
        entry!(0x0045_04e0, tes_write_global_u32_3(u32)),
        entry!(0x0045_0510, tes_write_global_f32_6(f32)),
        entry!(0x0045_0520, tes_write_global_f32_7(f32)),
        entry!(0x0045_0530, tes_write_global_f32_8(f32)),
        entry!(0x0045_0540, tes_write_global_f32_9(f32)),
        entry!(0x0045_0550, tes_write_global_f32_10(f32)),
        entry!(0x0045_0560, tes_write_global_u8_3(u8)),
        entry!(0x0045_05d0, tes_write_global_u32_4(u32)),
        entry!(0x0045_05e0, tes_write_global_u32_5(u32)),
        entry!(0x0045_0670, tes_write_global_f32_11(f32)),
        entry!(0x0045_0680, tes_write_global_f32_12(f32)),
        entry!(0x0045_0690, tes_write_global_f32_13(f32)),
        entry!(0x0045_06a0, tes_write_global_u32_6(u32)),
        entry!(0x0045_0b40, tes_write_u8_at_61d(Ptr, u8)),
        entry!(0x0045_0fd0, tes_read_u8_at_26(Ptr) -> u8),
        entry!(0x0045_1520, tes_write_grid_flag_1(u8)),
        entry!(0x0045_1590, tes_write_grid_flag_2(u8)),
        entry!(0x0045_16b0, tes_data_handler_read_u8_at_61a(Ptr) -> u8),
        entry!(0x0045_1cd0, tes_read_u8_at_54(Ptr) -> u8),
        entry!(0x0045_2370, tes_test_bit_24_at_8(Ptr) -> bool),
        entry!(0x004a_0350, bgsdecalmanager_read_u8_at_2d(Ptr) -> u8),
        entry!(0x004a_0d90, bgsdecalmanager_read_f32_at_11c(Ptr) -> f32),
        entry!(0x004a_0db0, bgsdecalmanager_read_f32_at_120(Ptr) -> f32),
        entry!(0x004a_0ea0, bgsdecalmanager_read_texture_manager() -> u32),
        entry!(0x004a_0f50, bs_culling_process_get_rtti(Ptr) -> u32),
        entry!(0x004a_1020, bgsdecalmanager_write_u32_at_194(Ptr, u32)),
        entry!(0x004a_1040, bgsdecalmanager_write_u32_at_19c(Ptr, u32)),
        entry!(0x004a_2c60, bgsdecalmanager_read_skin_node_value() -> u32),
        entry!(
            0x004a_3ae0,
            bgsdecalmanager_write_collector_base_vtable(Ptr)
        ),
        entry!(0x004a_4120, test_bit_0_at_1d(Ptr) -> bool),
        entry!(0x004a_4160, test_bit_1_at_1d(Ptr) -> bool),
        entry!(0x004a_41a0, test_bit_2_at_1d(Ptr) -> bool),
        entry!(0x004a_60e0, bs_occlusion_plane_get_rtti(Ptr) -> u32),
        entry!(0x004a_6100, bs_occlusion_plane_q_debug_geom_shape_size(Ptr) -> u32),
        entry!(0x004a_62c0, bs_portal_get_rtti(Ptr) -> u32),
        entry!(0x004a_7020, bs_multi_bound_aabb_get_rtti(Ptr) -> u32),
        entry!(0x004a_7030, bs_multi_bound_aabb_q_debug_geom_shape_size(Ptr) -> u32),
        entry!(0x004a_70f0, bs_multi_bound_obb_get_rtti(Ptr) -> u32),
        entry!(0x004a_7b90, bs_multi_bound_sphere_get_rtti(Ptr) -> u32),
        entry!(0x004a_b220, bipedanim_read_extra_data_key() -> Ptr),
        entry!(0x004a_b730, bipedanim_test_bit_4_at_100(Ptr) -> bool),
        entry!(0x004a_d010, bipedanim_test_bit_2_at_100(Ptr) -> bool),
        entry!(0x004a_d1b0, bipedanim_read_clone_copy_type() -> u32),
        entry!(0x004a_d1c0, bipedanim_read_clone_append_char() -> u8),
        entry!(0x004a_e780, bipedanim_read_parent_node_key() -> Ptr),
        entry!(0x004a_e8f0, bipedanim_read_u8_at_14(Ptr) -> u8),
        entry!(0x004a_f340, bipedanim_return_constant_1() -> u32),
        entry!(0x004a_f350, bipedanim_return_constant_2() -> u32),
        entry!(0x004a_f860, bipedanim_return_false(Ptr) -> bool),
        entry!(0x004d_a650, renderer_member_address_at_204(Ptr) -> Ptr),
        entry!(0x004d_c010, renderer_write_global_u8_1(u8)),
        entry!(0x004d_c020, renderer_read_u32_at_288(Ptr) -> Ptr),
        entry!(0x004d_c040, renderer_read_direct3d_object() -> u32),
        entry!(0x004d_c050, renderer_write_global_u8_2(u8)),
        entry!(0x004d_c090, renderer_write_refraction(u8)),
        entry!(0x004d_c0a0, renderer_read_refraction() -> u8),
        entry!(0x004d_c0b0, renderer_read_vendor() -> i32),
        entry!(0x004d_c100, renderer_write_actor_shadow_pair_result(u32)),
        entry!(0x004d_c110, renderer_return_constant_1() -> u32),
        entry!(0x004d_c1c0, renderer_read_u32_at_4(Ptr) -> bool),
        entry!(0x004d_c1e0, renderer_read_render_window() -> u32),
        entry!(0x004d_c1f0, renderer_read_render_width() -> i32),
        entry!(0x004d_c200, renderer_read_render_height() -> i32),
        entry!(0x004d_c220, renderer_read_display_flags() -> u32),
        entry!(0x004d_c230, renderer_read_renderer_arg_1() -> u32),
        entry!(0x004d_c240, renderer_read_renderer_arg_2() -> u32),
        entry!(0x004d_c250, renderer_read_renderer_arg_3() -> u32),
        entry!(0x004d_c260, renderer_read_renderer_arg_4() -> u32),
        entry!(0x004d_c270, renderer_read_renderer_arg_5() -> u32),
        entry!(0x004d_c280, renderer_read_renderer_arg_6() -> u32),
        entry!(0x004d_c290, renderer_read_multisample_type() -> u32),
        entry!(0x004d_c2a0, renderer_read_present_interval() -> u32),
        entry!(0x004d_c2c0, renderer_return_constant_2() -> u32),
        entry!(0x004d_cd60, renderer_read_u8_at_140(Ptr) -> u8),
        entry!(0x004d_cd80, renderer_read_shader_manager_word_a() -> u32),
        entry!(0x004d_cd90, renderer_read_shader_manager_word_b() -> u32),
        entry!(0x004d_d220, renderer_read_u32_at_5c8(Ptr) -> u32),
        entry!(0x004d_e070, renderer_read_eyefinity_flag() -> u8),
        entry!(0x004d_e0e0, renderer_read_eyefinity_view_width() -> f32),
        entry!(0x004d_ead0, screencustomsplatter_return_constant(Ptr) -> u32),
        entry!(0x004e_0530, bs_splatter_extra_data_get_rtti(Ptr) -> u32),
        entry!(0x004e_3260, teswater_return_constant_1() -> u32),
        entry!(0x004e_3c20, teswater_write_u32_at_10(Ptr)),
        entry!(0x004e_3c40, teswater_read_water_flag() -> u8),
        entry!(0x004e_4680, teswater_read_flush_object() -> u32),
        entry!(0x004e_4690, teswater_read_u8_at_2b8(u32) -> u8),
        entry!(0x004e_6560, teswater_read_u16_at_110(u32) -> u16),
        entry!(0x004e_69d0, teswater_read_water_render_object() -> u32),
        entry!(0x004e_6a60, teswater_read_water_object() -> u32),
        entry!(0x004e_6a70, teswater_read_water_fft_effect() -> u32),
        entry!(0x004e_9530, teswater_read_u32_at_200(u32) -> u32),
        entry!(0x004e_a860, teswater_write_u8_at_164(u32, u8)),
        entry!(0x004e_a950, sky_member_address_at_60(u32) -> u32),
        entry!(0x004e_a970, teswater_return_constant_2() -> u32),
        entry!(0x004e_c7b0, teswater_return_constant_3() -> u32),
        entry!(0x004e_c7c0, teswater_write_u8_at_165(u32, u8)),
        entry!(0x004e_caf0, teswater_read_u32_at_8b8(u32) -> u32),
        entry!(0x004e_d180, ni_point3_return_constant() -> u32),
        entry!(0x004e_d1f0, teswater_member_address_at_980(u32) -> u32),
        entry!(0x004e_d210, teswater_member_address_at_9c0(u32) -> u32),
        entry!(0x004e_d270, teswater_test_bit_2_at_eb(u32) -> bool),
        entry!(0x0052_8790, exteriorcellloader_read_u8_at_60(Ptr) -> u8),
        entry!(0x0052_8800, exteriorcellloader_install_vtable(Ptr)),
        entry!(0x0052_9530, ni_object_get_rtti(Ptr) -> u32),
        entry!(0x0052_9ea0, imagespacemodifierinstance_read_u8_at_20(Ptr) -> u8),
        entry!(0x0053_9f40, tesland_read_extra_data_key() -> u32),
        entry!(0x0054_07b0, tesland_write_u8(Ptr, u8)),
        entry!(0x0054_2d20, tesobjectcell_read_u8_at_619(Ptr) -> u8),
        entry!(0x0054_54d0, tesobjectcell_read_u32_at_760(Ptr) -> Ptr),
        entry!(0x0054_68d0, tesobjectcell_write_u32_at_b0(Ptr, u32)),
        entry!(0x0054_6950, tesobjectcell_test_bit_4_at_244(Ptr) -> bool),
        entry!(0x0054_6a90, tesobjectcell_read_owner_excluded_form() -> u32),
        entry!(0x0054_9580, tesobjectcell_test_bit_6_at_8(Ptr) -> bool),
        entry!(0x0055_2490, tesobjectcell_read_u8_at_41(Ptr) -> u8),
        entry!(0x0055_24b0, tesobjectcell_read_u8_at_8c(Ptr) -> u8),
        entry!(0x0055_2ba0, tesobjectcell_read_render_singleton() -> u32),
        entry!(0x0055_2bb0, tesobjectcell_read_u8_at_210(Ptr) -> u8),
        entry!(0x0055_2da0, tesobjectcell_read_u8_at_26(Ptr) -> u8),
        entry!(0x0055_4650, tesobjectcell_write_entity_listener_vtable(Ptr)),
        entry!(0x0055_70b0, tesobjectcell_read_u32(Ptr) -> bool),
        entry!(0x0055_78e0, tesobjectcell_return_zero(Ptr, u32, u32, u32) -> u32),
        entry!(0x0055_7d30, tes_object_cell_all3d_with_visible_distant_fading_in(Ptr) -> u8),
        entry!(0x0055_abe0, tesobjectrefr_test_bit_22_at_8(Ptr) -> bool),
        entry!(0x0055_ac00, tesobjectrefr_member_address_at_94(Ptr) -> Ptr),
        entry!(0x0055_ac20, tesobjectrefr_write_u32_at_638(Ptr)),
        entry!(0x0055_ac70, tesobjectrefr_read_global_u32() -> u32),
        entry!(0x0055_b9a0, tesobjectrefr_read_u8_at_2a(Ptr) -> u8),
        entry!(0x0055_f5b0, tes_save_load_game_read_u32_at_48(Ptr) -> bool),
        entry!(0x0056_09f0, tesobjectrefr_read_i8(Ptr) -> bool),
        entry!(0x0056_0cf0, tesobjectrefr_write_f32_at_8(Ptr, f32)),
        entry!(0x0056_21d0, tesobjectrefr_test_bit_2_at_244(Ptr) -> bool),
        entry!(0x0056_2d00, tesobjectrefr_test_bit_2_at_28(Ptr) -> bool),
        entry!(0x0056_8ab0, tesobjectrefr_write_u8_at_e(Ptr, u8)),
        entry!(0x0056_9910, tesobjectrefr_return_constant_1() -> u32),
        entry!(0x0056_e350, tesobjectrefr_write_u8_at_14(Ptr)),
        entry!(0x0056_e410, bhk_phantom_get_rtti(Ptr) -> u32),
        entry!(0x0056_e450, bhk_shape_phantom_get_rtti(Ptr) -> u32),
        entry!(0x0056_e490, bhk_simple_shape_phantom_get_rtti(Ptr) -> u32),
        entry!(0x0056_e4a0, tesobjectrefr_return_constant_2(Ptr) -> u32),
        entry!(0x0056_e5d0, bhk_aabb_phantom_get_rtti(Ptr) -> u32),
        entry!(0x0056_e730, bhk_shape_get_rtti(Ptr) -> u32),
        entry!(0x0056_e770, bhk_sphere_rep_shape_get_rtti(Ptr) -> u32),
        entry!(0x0056_e7b0, bhk_convex_shape_get_rtti(Ptr) -> u32),
        entry!(0x0056_e7f0, bhk_box_shape_get_rtti(Ptr) -> u32),
        entry!(0x0056_e800, tesobjectrefr_return_constant_3(Ptr) -> u32),
        entry!(0x0056_e9f0, bhk_sphere_shape_get_rtti(Ptr) -> u32),
        entry!(0x0057_2fa0, tes_data_handler_read_u8_at_61f(Ptr) -> u8),
        entry!(0x0057_37e0, tesobjectrefr_read_u8_at_64c(Ptr) -> u8),
        entry!(0x0057_3f20, tesobjectrefr_write_f32_at_544(Ptr, f32)),
        entry!(0x0057_43f0, tesobjectrefr_write_global_u8_1()),
        entry!(0x0057_5c90, tesobjectrefr_write_global_u8_2(u8)),
        entry!(0x0057_60e0, tesobjectrefr_test_bit_26_at_8(Ptr) -> bool),
        entry!(0x0057_7310, tesobjectrefr_read_f32_at_e04(Ptr) -> f32),
        entry!(0x0057_8770, tesobjectrefr_test_bit_9_at_34(Ptr) -> bool),
        entry!(0x0057_9200, tesobjectrefr_test_bit_3_at_25(Ptr) -> bool),
        entry!(0x0057_a9d0, tesobjectrefr_write_vtable_anim_note_receiver_base(Ptr) -> Ptr),
        entry!(0x0057_bd60, tesobjectrefr_write_u32_at_70(Ptr, u32)),
        entry!(0x0071_2380, queued_file_load_get_file_index(Ptr) -> u8),
    ]
}
