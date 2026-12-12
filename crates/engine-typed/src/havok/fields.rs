//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00c661c0
pub fn bhk_world_return_second_argument(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    value: u32,
) -> u32 {
    value
}

// Typed from 00c66230
pub fn bhk_world_set_pick_count_override(e: &mut Engine, enabled: u8) {
    const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
    e.mem.set_u8(GLOBAL_PICK_COUNT_OVERRIDE, enabled);
}

// Typed from 00c86420
pub fn hkp_motion_set_deactivation_class(e: &mut Engine, this: Ptr, class: u8) {
    const FIELD: u32 = 0xbe;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), class);
}

// Typed from 00c9db70
pub fn hkp_box_shape_get_num_collision_spheres_impl(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 8;
    RESULT
}

// Typed from 00c9db80
pub fn hkpboxshape_write_global_u32(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00c9e1e0
#[allow(clippy::too_many_arguments)]
pub fn weld_contact_point_impl(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> u32 {
    const RESULT: u32 = 2;
    RESULT
}

// Typed from 00c9e3d0
pub fn hkp_phantom_callback_shape_cast_ray_impl(
    e: &mut Engine,
    _this: Ptr,
    result: u32,
    _input: u32,
    _output: u32,
) -> u32 {
    e.mem.set_u8(result, 0);
    result
}

// Typed from 00c9e810
pub fn hkp_shape_phantom_get_motion_state(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xb0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00cb0a70
pub fn hkstringptr_return_self(_e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    this
}

// Typed from 00cb15b0
pub fn hk_stream_reader_mark_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00cb15c0
pub fn hk_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 0);
    out
}

// Typed from 00cb15f0
pub fn hk_stream_writer_seek_tell_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 0);
    out
}

// Typed from 00cb3060
pub fn bhk_rigid_body_t_get_r_t_t_i(_e: &mut Engine) -> u32 {
    const CLASS_RTTI: u32 = 0x0126_83c8;
    CLASS_RTTI
}

// Typed from 00cb8a70
pub fn hkp_limited_hinge_constraint_data_set_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
    impulse: f32,
) {
    const FIELD: u32 = 0xd8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(impulse),
    );
}

// Typed from 00cb8a80
pub fn hkp_limited_hinge_constraint_data_get_max_linear_impulse(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xd8;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00cb8b30
pub fn hkp_limited_hinge_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 2;
    RESULT
}

// Typed from 00cbbfb0
pub fn hkmemorysystem_write_memory_system_instance(e: &mut Engine, instance: u32) {
    const MEMORY_SYSTEM_INSTANCE: u32 = 0x0126_8418;
    e.mem.set_u32(MEMORY_SYSTEM_INSTANCE, instance);
}

// Typed from 00cbbfc0
pub fn hk_memory_system_get_instance(e: &mut Engine) -> u32 {
    const MEMORY_SYSTEM_INSTANCE: u32 = 0x0126_8418;
    e.mem.u32(MEMORY_SYSTEM_INSTANCE)
}

// Typed from 00cbbfe0
pub fn hk_memory_system_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_8efc;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00cbe190
pub fn hkp_hinge_constraint_data_set_max_linear_impulse(e: &mut Engine, this: Ptr, impulse: f32) {
    const FIELD: u32 = 0xa8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(impulse),
    );
}

// Typed from 00cbe1a0
pub fn hkp_hinge_constraint_data_get_max_linear_impulse(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xa8;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00cbf1a0
pub fn install_vtable_2(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_3b30;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00cd29f0
pub fn hkpworldobject_write_u32_at_88(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x88;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00cd2a00
pub fn hkpworldobject_read_u32_at_88(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x88;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00cd8800
pub fn hka_raycast_interface_cast_ray(
    e: &mut Engine,
    _this: Ptr,
    hit: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> Ptr {
    e.mem.set_u8(hit.addr(), 0);
    hit
}

// Typed from 00cd8810
#[allow(clippy::too_many_arguments)]
pub fn hka_raycast_interface_cast_ray_ov2(
    e: &mut Engine,
    _this: Ptr,
    hit: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> Ptr {
    e.mem.set_u8(hit.addr(), 0);
    hit
}

// Typed from 00cdf6c0
pub fn hkp_malleable_constraint_data_get_wrapped_constraint_data(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0xc;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00cdf6d0
pub fn hkpmalleableconstraintdata_read_u32_at_c(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0xc;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00ce25f0
pub fn hkaragdollinstance_install_vtable(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const VTABLE: u32 = 0x010c_b830;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00ce5360
pub fn return_self_1(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00cf45f0
pub fn bhk_spring_damper_constraint_motor_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const CLASS_RTTI: u32 = 0x0126_8740;
    CLASS_RTTI
}

// Typed from 00cf58f0
pub fn get_container(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x10;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00cf86d0
pub fn install_vtable_3(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00cfb050
pub fn write_u8_1(e: &mut Engine, _unused_0: u32, entry: Ptr, data: u32) -> u32 {
    e.mem.set_u8(entry.addr(), 0);
    data
}

// Typed from 00cfb070
pub fn return_self_2(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    data: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    data
}

// Typed from 00cfb1e0
pub fn write_u8_at_1e23(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1e23;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00cfc590
pub fn install_vtable_4(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00cfcc60
pub fn hkp_simple_constraint_contact_mgr_get_constraint_instance(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const OFFSET: u32 = 0x44;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00d0a1e0
pub fn read_u8_at_68(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x68;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00d0a1f0
pub fn write_u8_at_68(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x68;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00d0a290
pub fn write_u8_at_c(e: &mut Engine, this: Ptr, _unused_1: u32) {
    const FIELD: u32 = 0xc;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00d0ad80
pub fn read_u8_at_20(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x20;
    e.mem.u8(this.addr().wrapping_add(FIELD)) == 0
}

// Typed from 00d1f210
pub fn hkp_single_shape_container_get_child_shape(
    e: &mut Engine,
    this: Ptr,
    _key: u32,
    _buffer: Ptr,
) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d21a50
pub fn hkp_constraint_data_get_solver_results(_e: &mut Engine, _this: Ptr, runtime: Ptr) -> Ptr {
    runtime
}

// Typed from 00d24660
pub fn install_vtable_5(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00d2bd10
pub fn hk_stdio_stream_reader_mark_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d2bd20
pub fn hk_stdio_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d2bee0
pub fn hk_stdio_stream_writer_mark_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d2bef0
pub fn hk_stdio_stream_writer_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d2ce30
pub fn hk_cpu_job_thread_pool_is_processing(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x13c;
    e.mem.u8(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 00d2ce40
pub fn hk_cpu_job_thread_pool_get_num_threads(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x130;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d32ac0
pub fn get_agent_1n_track(_e: &mut Engine, _unused_0: u32, entry: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    entry.wrapping_add(OFFSET)
}

// Typed from 00d32ad0
pub fn get_agent_1n_track_ov2(_e: &mut Engine, _unused_0: u32, entry: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    entry.wrapping_add(OFFSET)
}

// Typed from 00d46d40
pub fn hk_class_get_name(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

// Typed from 00d46d50
pub fn hk_class_get_parent(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d46d60
pub fn hk_class_get_parent_ov2(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d46e20
pub fn hkclass_read_i32_at_c(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0xc;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d46ef0
pub fn hkclass_read_i32_at_14(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x14;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d46f70
pub fn hk_class_get_num_declared_members(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x1c;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d470d0
pub fn hk_class_get_object_size(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 8;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d470e0
pub fn hkclass_write_i32_at_8(e: &mut Engine, this: Ptr, size: i32) {
    const FIELD: u32 = 8;
    e.mem.set_i32(this.addr().wrapping_add(FIELD), size);
}

// Typed from 00d47120
pub fn hk_class_get_described_version(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x2c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d47280
pub fn hk_class_get_flags(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x28;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00d47a00
pub fn hk_default_builtin_type_registry_get_type_info_registry(e: &mut Engine) -> u32 {
    const TYPE_INFO_REGISTRY: u32 = 0x0126_9b18;
    e.mem.u32(TYPE_INFO_REGISTRY)
}

// Typed from 00d47a10
pub fn hk_default_builtin_type_registry_get_class_name_registry(e: &mut Engine) -> u32 {
    const CLASS_NAME_REGISTRY: u32 = 0x0126_9b14;
    e.mem.u32(CLASS_NAME_REGISTRY)
}

// Typed from 00d47a20
pub fn hk_default_builtin_type_registry_get_vtable_class_registry(e: &mut Engine) -> u32 {
    const VTABLE_CLASS_REGISTRY: u32 = 0x0126_9b10;
    e.mem.u32(VTABLE_CLASS_REGISTRY)
}

// Typed from 00d48320
pub fn return_self_3(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00d49c40
pub fn install_vtable_6(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const VTABLE: u32 = 0x010c_fd10;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00d4a170
pub fn hkpstorageextendedmeshshape_write_triangles_storage_vtable(
    e: &mut Engine,
    this: Ptr,
    _flag: u32,
) -> Ptr {
    const TRIANGLES_STORAGE_VTABLE: u32 = 0x010c_fd84;
    e.mem.set_u32(this.addr(), TRIANGLES_STORAGE_VTABLE);
    this
}

// Typed from 00d4b3b0
pub fn install_vtable_7(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const VTABLE: u32 = 0x010d_052c;
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00d4e5b0
pub fn hkp_wheel_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 9;
    RESULT
}

// Typed from 00d4f0e0
pub fn hkp_stiff_spring_constraint_data_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 8;
    RESULT
}

// Typed from 00d4f8c0
pub fn prismatic_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 6;
    RESULT
}

// Typed from 00d504f0
pub fn get_scheme(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x18;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00d50500
pub fn is_valid(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00d50510
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xa;
    RESULT
}

// Typed from 00d541d0
pub fn hkp_ball_and_socket_constraint_data_set_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
    impulse: f32,
) {
    const FIELD: u32 = 0x44;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(impulse),
    );
}

// Typed from 00d541e0
pub fn hkp_ball_and_socket_constraint_data_get_max_linear_impulse(
    e: &mut Engine,
    this: Ptr,
) -> f32 {
    const FIELD: u32 = 0x44;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00d54270
pub fn hkp_ball_and_socket_constraint_data_is_valid(e: &mut Engine, _this: Ptr, valid: Ptr) -> Ptr {
    e.mem.set_u8(valid.addr(), 1);
    valid
}

// Typed from 00d55520
pub fn get_num_child_shapes_in_shapes_subpart(e: &mut Engine, part: u32) -> u32 {
    const FIELD: u32 = 0x18;
    e.mem.u32(part.wrapping_add(FIELD))
}

// Typed from 00d571a0
pub fn hkp_cylinder_shape_get_cylinder_radius(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x14;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d58d50
pub fn hkp_convex_vertices_shape_get_plane_equations(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x54;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00d5d760
pub fn hkp_convex_transform_shape_get_container(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x14;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00d5e0c0
pub fn read_u8_at_40(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x40;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00d5e2d0
pub fn read_u32_at_34(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x34;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d5fba0
pub fn hk_free_list_allocator_get_memory_soft_limit(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xa94;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d60530
pub fn write_u8_2(
    e: &mut Engine,
    _this: Ptr,
    out: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
    e.mem.set_u8(out.addr(), 0);
}

// Typed from 00d60540
pub fn hk_memory_block_server_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    const BLOCK_SERVER_VTABLE: u32 = 0x010c_ad0c;
    e.mem.set_u32(this.addr(), BLOCK_SERVER_VTABLE);
    this
}

// Typed from 00d60800
pub fn hk_oarchive_get_stream_writer(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d61210
pub fn read_viewer_process_id(e: &mut Engine) -> u32 {
    const VIEWER_PROCESS_ID: u32 = 0x0126_8fb8;
    e.mem.u32(VIEWER_PROCESS_ID)
}

// Typed from 00d61470
pub fn return_self_4(_e: &mut Engine, this: Ptr) -> Ptr {
    this
}

// Typed from 00d62e80
pub fn hkpweldingviewer_read_process_id(e: &mut Engine) -> u32 {
    const PROCESS_ID: u32 = 0x0126_8fbc;
    e.mem.u32(PROCESS_ID)
}

// Typed from 00d63420
pub fn read_memory_viewer_process_id(e: &mut Engine) -> u32 {
    const MEMORY_VIEWER_PROCESS_ID: u32 = 0x0126_8fc8;
    e.mem.u32(MEMORY_VIEWER_PROCESS_ID)
}

// Typed from 00d63dc0
pub fn read_vehicle_viewer_process_id(e: &mut Engine) -> u32 {
    const VEHICLE_VIEWER_PROCESS_ID: u32 = 0x0126_8fcc;
    e.mem.u32(VEHICLE_VIEWER_PROCESS_ID)
}

// Typed from 00d64970
pub fn read_swept_viewer_process_id(e: &mut Engine) -> u32 {
    const SWEPT_VIEWER_PROCESS_ID: u32 = 0x0126_8fd0;
    e.mem.u32(SWEPT_VIEWER_PROCESS_ID)
}

// Typed from 00d651e0
pub fn hkpsimulationislandviewer_read_viewer_process_tag(e: &mut Engine) -> u32 {
    const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
    e.mem.u32(VIEWER_PROCESS_TAG)
}

// Typed from 00d661d0
pub fn hkp_shape_display_viewer_read_shape_viewer_process_id(e: &mut Engine) -> u32 {
    const SHAPE_VIEWER_PROCESS_ID: u32 = 0x0126_8fe0;
    e.mem.u32(SHAPE_VIEWER_PROCESS_ID)
}

// Typed from 00d66b10
pub fn read_phantoms_process_id(e: &mut Engine) -> u32 {
    const PHANTOMS_PROCESS_ID: u32 = 0x0126_8ff0;
    e.mem.u32(PHANTOMS_PROCESS_ID)
}

// Typed from 00d66ed0
pub fn read_mouse_picking_process_id(e: &mut Engine) -> u32 {
    const MOUSE_PICKING_PROCESS_ID: u32 = 0x0126_8ff8;
    e.mem.u32(MOUSE_PICKING_PROCESS_ID)
}

// Typed from 00d678e0
pub fn read_inertia_process_id(e: &mut Engine) -> u32 {
    const INERTIA_PROCESS_ID: u32 = 0x0126_8ffc;
    e.mem.u32(INERTIA_PROCESS_ID)
}

// Typed from 00d67960
pub fn read_toi_count_process_id(e: &mut Engine) -> u32 {
    const TOI_COUNT_PROCESS_ID: u32 = 0x0126_9000;
    e.mem.u32(TOI_COUNT_PROCESS_ID)
}

// Typed from 00d68260
pub fn hkp_toi_contact_point_viewer_get_process_tag(e: &mut Engine) -> u32 {
    const PROCESS_TAG: u32 = 0x0126_9004;
    e.mem.u32(PROCESS_TAG)
}

// Typed from 00d687b0
pub fn member_address_at_34(_e: &mut Engine, _this: Ptr, base: u32) -> u32 {
    const OFFSET: u32 = 0x34;
    base.wrapping_add(OFFSET)
}

// Typed from 00d68820
pub fn read_inactive_process_id(e: &mut Engine) -> u32 {
    const INACTIVE_PROCESS_ID: u32 = 0x0126_9008;
    e.mem.u32(INACTIVE_PROCESS_ID)
}

// Typed from 00d68880
pub fn member_address_at_28(_e: &mut Engine, _this: Ptr, base: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    base.wrapping_add(OFFSET)
}

// Typed from 00d688f0
pub fn read_active_process_id(e: &mut Engine) -> u32 {
    const ACTIVE_PROCESS_ID: u32 = 0x0126_900c;
    e.mem.u32(ACTIVE_PROCESS_ID)
}

// Typed from 00d69180
pub fn hk_process_read_global_u32(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x0126_9010;
    e.mem.u32(GLOBAL)
}

// Typed from 00d69ab0
pub fn viewer_process_id(e: &mut Engine) -> u32 {
    const PROCESS_ID: u32 = 0x0126_901c;
    e.mem.u32(PROCESS_ID)
}

// Typed from 00d6a1a0
pub fn read_centre_of_mass_process_id(e: &mut Engine) -> u32 {
    const CENTRE_OF_MASS_PROCESS_ID: u32 = 0x0126_9020;
    e.mem.u32(CENTRE_OF_MASS_PROCESS_ID)
}

// Typed from 00d6a870
pub fn hkpmidphaseviewer_read_process_id(e: &mut Engine) -> u32 {
    const PROCESS_ID: u32 = 0x0126_9024;
    e.mem.u32(PROCESS_ID)
}

// Typed from 00d6ad60
pub fn hkpbroadphaseviewer_read_process_id(e: &mut Engine) -> u32 {
    const PROCESS_ID: u32 = 0x0126_9028;
    e.mem.u32(PROCESS_ID)
}

// Typed from 00d74ed0
pub fn hkgpconvexhull_member_address_at_10(_e: &mut Engine, vertex: Ptr) -> Ptr {
    const OFFSET: u32 = 0x10;
    Ptr::new(vertex.addr().wrapping_add(OFFSET))
}

// Typed from 00d75120
pub fn hkgpconvexhull_read_u32_1(e: &mut Engine, node: Ptr) -> u32 {
    e.mem.u32(node.addr())
}

// Typed from 00d75200
pub fn hkgpconvexhull_read_u32_2(e: &mut Engine, node: Ptr) -> u32 {
    e.mem.u32(node.addr())
}

// Typed from 00d86910
pub fn hk_class_member_get_struct_class(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d86920
pub fn hk_class_member_get_class(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d86930
pub fn hkclassmember_read_u32_at_8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d87200
pub fn hk_class_member_accessor_get_address(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr())
}

// Typed from 00d87370
pub fn hk_class_member_accessor_get_class_member(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00d88040
pub fn hk_set_out_of_memory_state(e: &mut Engine, state: u32) {
    const OUT_OF_MEMORY_STATE: u32 = 0x0126_9200;
    e.mem.set_u32(OUT_OF_MEMORY_STATE, state);
}

// Typed from 00d92800
pub fn hkp_simple_contact_constraint_data_is_valid(e: &mut Engine, _this: Ptr, valid: Ptr) -> Ptr {
    e.mem.set_u8(valid.addr(), 1);
    valid
}

// Typed from 00d9fb30
pub fn install_vtable_8(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 00d9fb40
pub fn hkpdefaulttoiresourcemgr_write_u8(
    e: &mut Engine,
    _this: Ptr,
    flag: Ptr,
    _unused_2: u32,
) -> Ptr {
    e.mem.set_u8(flag.addr(), 1);
    flag
}

// Typed from 00da0840
pub fn hk_simple_localframe_get_parent_frame(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x5c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00da0850
pub fn hk_simple_localframe_set_parent_frame(e: &mut Engine, this: Ptr, frame: u32) {
    const FIELD: u32 = 0x5c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), frame);
}

// Typed from 00da0890
pub fn hk_simple_localframe_get_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x64;
    const MASK: u32 = 0xffff_fffe;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 00dafc80
pub fn hkp_flag_cd_body_pair_collector_add_cd_body_pair(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) {
    const FIELD: u32 = 4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00db7890
pub fn hk_crc32_stream_writer_is_ok(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00db7a70
pub fn hk_static_class_name_registry_get_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00db7c70
pub fn return_self_5(_e: &mut Engine, _this: Ptr, _unused_0: u32, value: u32) -> u32 {
    value
}

// Typed from 00dbb610
pub fn hk_data_world_native_get_type(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u32(out.addr(), 0);
    out
}

// Typed from 00dbba20
pub fn hk_data_array_impl_as_half(e: &mut Engine, _this: Ptr, out: Ptr, _unused_2: u32) -> Ptr {
    e.mem.set_u16(out.addr(), 0);
    out
}

// Typed from 00dc0ec0
pub fn hk_native_resource_read_u32_at_14(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    const FIELD: u32 = 0x14;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00dc9e60
pub fn return_constant_9(_e: &mut Engine) -> u32 {
    const RESULT: u32 = 0xa;
    RESULT
}

// Typed from 00dd13b0
pub fn member_address_at_10_1(_e: &mut Engine, base: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    base.wrapping_add(OFFSET)
}

// Typed from 00dd13c0
pub fn member_address_at_10_2(_e: &mut Engine, base: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    base.wrapping_add(OFFSET)
}

// Typed from 00dd13d0
pub fn member_address_at_20(_e: &mut Engine, base: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    base.wrapping_add(OFFSET)
}

// Typed from 00dd5290
pub fn hkp_mopp_shape_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xc;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00dd5660
pub fn hkp_mopp_cached_shape_mediator_get_num_primitives(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x18;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00dd5ea0
pub fn hkp_convex_translate_shape_get_container(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x14;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00ddbeb0
pub fn read_global_u32_2(e: &mut Engine) -> u32 {
    const GLOBAL_WORD: u32 = 0x0126_9cd4;
    e.mem.u32(GLOBAL_WORD)
}

// Typed from 00ddc820
pub fn hk_process_read_registered_process_tag(e: &mut Engine) -> u32 {
    const REGISTERED_PROCESS_TAG: u32 = 0x0126_9cd8;
    e.mem.u32(REGISTERED_PROCESS_TAG)
}

// Typed from 00ddcbe0
pub fn read_global_u32_3(e: &mut Engine) -> u32 {
    const GLOBAL_WORD: u32 = 0x0126_9cdc;
    e.mem.u32(GLOBAL_WORD)
}

// Typed from 00ddfbb0
pub fn hkpshapedisplaybuilder_write_u32_at_10(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x10;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00de1150
pub fn member_address_at_60_1(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x60;
    this.wrapping_add(OFFSET)
}

// Typed from 00de1160
pub fn member_address_at_70_1(_e: &mut Engine, this: u32) -> u32 {
    const OFFSET: u32 = 0x70;
    this.wrapping_add(OFFSET)
}

// Typed from 00de3090
pub fn hkpconvexradiusbuilder_write_u32_at_c(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00de48e0
pub fn read_f32_at_90(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x90;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00de48f0
pub fn read_f32_at_94(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x94;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00de4900
pub fn read_f32_at_98(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x98;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00de4910
pub fn read_i32_at_9c(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x9c;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00de4de0
pub fn member_address_at_60_2(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x60;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00de4df0
pub fn member_address_at_70_2(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x70;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00de4e00
pub fn member_address_at_80(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x80;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00de4e10
pub fn member_address_at_90(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x90;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00de5340
pub fn read_f32_at_88(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x88;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00de5350
pub fn read_f32_at_84(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x84;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00de5360
pub fn read_i32_at_80(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x80;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00dee6b0
pub fn hk_geometry_processing_const_function_evaluate(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> f32 {
    const FIELD: u32 = 4;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00dee740
pub fn point_to_path_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 3;
    RESULT
}

// Typed from 00df3110
pub fn hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(
    e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const FIELD: u32 = 0x100;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
    this
}

// Typed from 00df6680
pub fn hk_simple_localframe_get_num_child_frames(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x54;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00df8920
pub fn read_f32_at_10(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x10;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00e01500
pub fn hk_memory_mesh_shape_get_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x2c;
    const MASK: u32 = 0xffff_fffe;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 00e02ee0
pub fn hk_offset_only_stream_writer_tell(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e02f10
pub fn hk_offset_only_stream_writer_is_ok(e: &mut Engine, _unused_0: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e02f20
pub fn hk_offset_only_stream_writer_seek_tell_supported(
    e: &mut Engine,
    _unused_0: Ptr,
    out: Ptr,
) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e03160
pub fn hk_object_copier_destructor(e: &mut Engine, this: Ptr) {
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00e05100
pub fn write_u32_at_8(e: &mut Engine, this: Ptr, value: u32, _unused_1: u32) {
    const FIELD: u32 = 8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00e05240
pub fn hkpackfiledata_read_u32_at_20(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 00e05a00
pub fn hk_memory_stream_reader_seek_tell_supported(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e05a70
pub fn hk_memory_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0xc;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e09630
pub fn hkpmoppdefaultassembler_read_u32_at_40(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x40;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e09bd0
pub fn hkpmoppdefaultsplitter_write_vtable_base(e: &mut Engine, this: Ptr) {
    const VTABLE_BASE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE_BASE);
}

// Typed from 00e0f700
pub fn hkmonitorstreamanalyzer_return_self(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00e10a00
pub fn write_u32(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    this
}

// Typed from 00e10a10
pub fn hkp_primitive_drawer_set_display_handler(e: &mut Engine, this: Ptr, handler: Ptr) {
    e.mem.set_u32(this.addr(), handler.addr());
}

// Typed from 00e114a0
pub fn hkgpmesh_read_u32_at_e4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xe4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e114f0
pub fn hkgpmesh_write_u8_at_100_1(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    const FIELD: u32 = 0x100;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00e11500
pub fn hkgpmesh_write_u8_at_100_2(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const FIELD: u32 = 0x100;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00e11510
pub fn hkgpmesh_write_u8_at_100_3(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const FIELD: u32 = 0x100;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00e11520
pub fn hkgpmesh_write_u8_at_100_4(e: &mut Engine, this: Ptr, _unused_1: u32, _unused_2: u32) {
    const FIELD: u32 = 0x100;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 00e2df50
pub fn hk_memory_resource_handle_get_object(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e2df60
pub fn hk_memory_resource_container_get_name(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const FIELD: u32 = 8;
    const MASK: u32 = 0xffff_fffe;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 00e2df70
pub fn hk_memory_resource_container_get_num_containers(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x20;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e2f8b0
pub fn hka_wavelet_compressed_animation_get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x28;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e32ec0
pub fn hka_spline_compressed_animation_get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x28;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e32ed0
pub fn hka_spline_compressed_animation_get_num_data_chunks(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    const RESULT: u32 = 3;
    RESULT
}

// Typed from 00e34990
pub fn get_num_original_frames(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x28;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e370a0
pub fn hkp_vehicle_instance_calc_rpm(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xb8;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00e39e80
pub fn hkptyremarksinfo_read_f32_at_1c(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x1c;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00e3b490
pub fn hkpstiffspringchaindata_write_u8(e: &mut Engine, _this: Ptr, out: Ptr) -> Ptr {
    e.mem.set_u8(out.addr(), 1);
    out
}

// Typed from 00e3c260
pub fn write_u8_at_40(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x40;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00e3c610
pub fn hkp_multi_ray_shape_cast_ray_impl(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 0);
    result
}

// Typed from 00e3d0d0
pub fn write_u8_at_2c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x2c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00e3df50
pub fn hkx_vertex_description_return_self(_e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    this
}

// Typed from 00e3f510
pub fn hkxenvironment_write_environment_vtable(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const ENVIRONMENT_VTABLE: u32 = 0x010e_bab8;
    e.mem.set_u32(this.addr(), ENVIRONMENT_VTABLE);
    this
}

// Typed from 00e40ca0
pub fn hkafootstepanalysisinfo_constructor(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const INFO_VTABLE: u32 = 0x010e_bd64;
    e.mem.set_u32(this.addr(), INFO_VTABLE);
    this
}

// Typed from 00e41080
pub fn hka_default_animated_reference_frame_get_duration(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x30;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00e46780
#[allow(clippy::too_many_arguments)]
pub fn hkp_disable_entity_collision_filter_is_collision_enabled_ov3(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e46790
pub fn hkpdisableentitycollisionfilter_write_u8(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e467a0
#[allow(clippy::too_many_arguments)]
pub fn hkp_disable_entity_collision_filter_is_collision_enabled_ov4(
    e: &mut Engine,
    _this: Ptr,
    result: Ptr,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> Ptr {
    e.mem.set_u8(result.addr(), 1);
    result
}

// Typed from 00e467b0
pub fn write_u8_3(e: &mut Engine, _this: Ptr, out: u32, _unused_2: u32, _unused_3: u32) -> u32 {
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00e48260
pub fn hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    const FIELD: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e4a030
pub fn hk_memory_mesh_shape_get_num_sections(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0xc;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00e60650
pub fn read_u32_at_1c(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x1c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_61c0, bhk_world_return_second_argument(Ptr, u32, u32) -> u32),
        entry!(0x00c6_6230, bhk_world_set_pick_count_override(u8)),
        entry!(0x00c8_6420, hkp_motion_set_deactivation_class(Ptr, u8)),
        entry!(0x00c9_db70, hkp_box_shape_get_num_collision_spheres_impl(Ptr) -> u32),
        entry!(0x00c9_db80, hkpboxshape_write_global_u32(Ptr)),
        entry!(0x00c9_e1e0, weld_contact_point_impl(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00c9_e3d0, hkp_phantom_callback_shape_cast_ray_impl(Ptr, u32, u32, u32) -> u32),
        entry!(0x00c9_e810, hkp_shape_phantom_get_motion_state(Ptr) -> Ptr),
        entry!(0x00cb_0a70, hkstringptr_return_self(Ptr, u32) -> Ptr),
        entry!(0x00cb_15b0, hk_stream_reader_mark_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_15c0, hk_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00cb_15f0, hk_stream_writer_seek_tell_supported(Ptr, u32) -> u32),
        entry!(0x00cb_3060, bhk_rigid_body_t_get_r_t_t_i() -> u32),
        entry!(
            0x00cb_8a70,
            hkp_limited_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
        ),
        entry!(0x00cb_8a80, hkp_limited_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32),
        entry!(0x00cb_8b30, hkp_limited_hinge_constraint_data_get_type(Ptr) -> u32),
        entry!(
            0x00cb_bfb0,
            hkmemorysystem_write_memory_system_instance(u32)
        ),
        entry!(0x00cb_bfc0, hk_memory_system_get_instance() -> u32),
        entry!(0x00cb_bfe0, hk_memory_system_destructor(Ptr)),
        entry!(
            0x00cb_e190,
            hkp_hinge_constraint_data_set_max_linear_impulse(Ptr, f32)
        ),
        entry!(0x00cb_e1a0, hkp_hinge_constraint_data_get_max_linear_impulse(Ptr) -> f32),
        entry!(0x00cb_f1a0, install_vtable_2(Ptr)),
        entry!(0x00cd_29f0, hkpworldobject_write_u32_at_88(Ptr, u32)),
        entry!(0x00cd_2a00, hkpworldobject_read_u32_at_88(Ptr) -> u32),
        entry!(0x00cd_8800, hka_raycast_interface_cast_ray(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00cd_8810, hka_raycast_interface_cast_ray_ov2(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00cd_f6c0, hkp_malleable_constraint_data_get_wrapped_constraint_data(Ptr) -> Ptr),
        entry!(0x00cd_f6d0, hkpmalleableconstraintdata_read_u32_at_c(Ptr) -> Ptr),
        entry!(0x00ce_25f0, hkaragdollinstance_install_vtable(Ptr, u32) -> Ptr),
        entry!(0x00ce_5360, return_self_1(Ptr, u32) -> Ptr),
        entry!(0x00cf_45f0, bhk_spring_damper_constraint_motor_get_rtti(Ptr) -> u32),
        entry!(0x00cf_58f0, get_container(Ptr) -> u32),
        entry!(0x00cf_86d0, install_vtable_3(Ptr)),
        entry!(0x00cf_b050, write_u8_1(u32, Ptr, u32) -> u32),
        entry!(0x00cf_b070, return_self_2(u32, u32, u32, u32, u32) -> u32),
        entry!(0x00cf_b1e0, write_u8_at_1e23(Ptr, u8)),
        entry!(0x00cf_c590, install_vtable_4(Ptr)),
        entry!(0x00cf_cc60, hkp_simple_constraint_contact_mgr_get_constraint_instance(Ptr) -> Ptr),
        entry!(0x00d0_a1e0, read_u8_at_68(Ptr) -> u8),
        entry!(0x00d0_a1f0, write_u8_at_68(Ptr, u8)),
        entry!(0x00d0_a290, write_u8_at_c(Ptr, u32)),
        entry!(0x00d0_ad80, read_u8_at_20(Ptr) -> bool),
        entry!(0x00d1_f210, hkp_single_shape_container_get_child_shape(Ptr, u32, Ptr) -> u32),
        entry!(0x00d2_1a50, hkp_constraint_data_get_solver_results(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_4660, install_vtable_5(Ptr)),
        entry!(0x00d2_bd10, hk_stdio_stream_reader_mark_supported(Ptr, u32) -> u32),
        entry!(0x00d2_bd20, hk_stdio_stream_reader_seek_tell_supported(Ptr, u32) -> u32),
        entry!(0x00d2_bee0, hk_stdio_stream_writer_mark_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_bef0, hk_stdio_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00d2_ce30, hk_cpu_job_thread_pool_is_processing(Ptr) -> bool),
        entry!(0x00d2_ce40, hk_cpu_job_thread_pool_get_num_threads(Ptr) -> u32),
        entry!(0x00d3_2ac0, get_agent_1n_track(u32, u32) -> u32),
        entry!(0x00d3_2ad0, get_agent_1n_track_ov2(u32, u32) -> u32),
        entry!(0x00d4_6d40, hk_class_get_name(Ptr) -> u32),
        entry!(0x00d4_6d50, hk_class_get_parent(Ptr) -> u32),
        entry!(0x00d4_6d60, hk_class_get_parent_ov2(Ptr) -> u32),
        entry!(0x00d4_6e20, hkclass_read_i32_at_c(Ptr) -> i32),
        entry!(0x00d4_6ef0, hkclass_read_i32_at_14(Ptr) -> i32),
        entry!(0x00d4_6f70, hk_class_get_num_declared_members(Ptr) -> i32),
        entry!(0x00d4_70d0, hk_class_get_object_size(Ptr) -> i32),
        entry!(0x00d4_70e0, hkclass_write_i32_at_8(Ptr, i32)),
        entry!(0x00d4_7120, hk_class_get_described_version(Ptr) -> u32),
        entry!(0x00d4_7280, hk_class_get_flags(Ptr) -> u32),
        entry!(0x00d4_7a00, hk_default_builtin_type_registry_get_type_info_registry() -> u32),
        entry!(0x00d4_7a10, hk_default_builtin_type_registry_get_class_name_registry() -> u32),
        entry!(0x00d4_7a20, hk_default_builtin_type_registry_get_vtable_class_registry() -> u32),
        entry!(0x00d4_8320, return_self_3(Ptr, u32) -> Ptr),
        entry!(0x00d4_9c40, install_vtable_6(Ptr, u32) -> Ptr),
        entry!(0x00d4_a170, hkpstorageextendedmeshshape_write_triangles_storage_vtable(Ptr, u32) -> Ptr),
        entry!(0x00d4_b3b0, install_vtable_7(Ptr, u32) -> Ptr),
        entry!(0x00d4_e5b0, hkp_wheel_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d4_f0e0, hkp_stiff_spring_constraint_data_get_type(Ptr) -> u32),
        entry!(0x00d4_f8c0, prismatic_get_type(Ptr) -> u32),
        entry!(0x00d5_04f0, get_scheme(Ptr) -> Ptr),
        entry!(0x00d5_0500, is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00d5_0510, get_type(Ptr) -> u32),
        entry!(
            0x00d5_41d0,
            hkp_ball_and_socket_constraint_data_set_max_linear_impulse(Ptr, f32)
        ),
        entry!(0x00d5_41e0, hkp_ball_and_socket_constraint_data_get_max_linear_impulse(Ptr) -> f32),
        entry!(0x00d5_4270, hkp_ball_and_socket_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00d5_5520, get_num_child_shapes_in_shapes_subpart(u32) -> u32),
        entry!(0x00d5_71a0, hkp_cylinder_shape_get_cylinder_radius(Ptr) -> f32),
        entry!(0x00d5_8d50, hkp_convex_vertices_shape_get_plane_equations(Ptr) -> Ptr),
        entry!(0x00d5_d760, hkp_convex_transform_shape_get_container(Ptr) -> u32),
        entry!(0x00d5_e0c0, read_u8_at_40(Ptr) -> u8),
        entry!(0x00d5_e2d0, read_u32_at_34(Ptr) -> u32),
        entry!(0x00d5_fba0, hk_free_list_allocator_get_memory_soft_limit(Ptr) -> u32),
        entry!(0x00d6_0530, write_u8_2(Ptr, Ptr, u32, u32, u32, u32)),
        entry!(0x00d6_0540, hk_memory_block_server_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00d6_0800, hk_oarchive_get_stream_writer(Ptr) -> u32),
        entry!(0x00d6_1210, read_viewer_process_id() -> u32),
        entry!(0x00d6_1470, return_self_4(Ptr) -> Ptr),
        entry!(0x00d6_2e80, hkpweldingviewer_read_process_id() -> u32),
        entry!(0x00d6_3420, read_memory_viewer_process_id() -> u32),
        entry!(0x00d6_3dc0, read_vehicle_viewer_process_id() -> u32),
        entry!(0x00d6_4970, read_swept_viewer_process_id() -> u32),
        entry!(0x00d6_51e0, hkpsimulationislandviewer_read_viewer_process_tag() -> u32),
        entry!(0x00d6_61d0, hkp_shape_display_viewer_read_shape_viewer_process_id() -> u32),
        entry!(0x00d6_6b10, read_phantoms_process_id() -> u32),
        entry!(0x00d6_6ed0, read_mouse_picking_process_id() -> u32),
        entry!(0x00d6_78e0, read_inertia_process_id() -> u32),
        entry!(0x00d6_7960, read_toi_count_process_id() -> u32),
        entry!(0x00d6_8260, hkp_toi_contact_point_viewer_get_process_tag() -> u32),
        entry!(0x00d6_87b0, member_address_at_34(Ptr, u32) -> u32),
        entry!(0x00d6_8820, read_inactive_process_id() -> u32),
        entry!(0x00d6_8880, member_address_at_28(Ptr, u32) -> u32),
        entry!(0x00d6_88f0, read_active_process_id() -> u32),
        entry!(0x00d6_9180, hk_process_read_global_u32() -> u32),
        entry!(0x00d6_9ab0, viewer_process_id() -> u32),
        entry!(0x00d6_a1a0, read_centre_of_mass_process_id() -> u32),
        entry!(0x00d6_a870, hkpmidphaseviewer_read_process_id() -> u32),
        entry!(0x00d6_ad60, hkpbroadphaseviewer_read_process_id() -> u32),
        entry!(0x00d7_4ed0, hkgpconvexhull_member_address_at_10(Ptr) -> Ptr),
        entry!(0x00d7_5120, hkgpconvexhull_read_u32_1(Ptr) -> u32),
        entry!(0x00d7_5200, hkgpconvexhull_read_u32_2(Ptr) -> u32),
        entry!(0x00d8_6910, hk_class_member_get_struct_class(Ptr) -> u32),
        entry!(0x00d8_6920, hk_class_member_get_class(Ptr) -> u32),
        entry!(0x00d8_6930, hkclassmember_read_u32_at_8(Ptr) -> u32),
        entry!(0x00d8_7200, hk_class_member_accessor_get_address(Ptr) -> u32),
        entry!(0x00d8_7370, hk_class_member_accessor_get_class_member(Ptr) -> u32),
        entry!(0x00d8_8040, hk_set_out_of_memory_state(u32)),
        entry!(0x00d9_2800, hkp_simple_contact_constraint_data_is_valid(Ptr, Ptr) -> Ptr),
        entry!(0x00d9_fb30, install_vtable_8(Ptr)),
        entry!(0x00d9_fb40, hkpdefaulttoiresourcemgr_write_u8(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00da_0840, hk_simple_localframe_get_parent_frame(Ptr) -> u32),
        entry!(0x00da_0850, hk_simple_localframe_set_parent_frame(Ptr, u32)),
        entry!(0x00da_0890, hk_simple_localframe_get_name(Ptr) -> u32),
        entry!(
            0x00da_fc80,
            hkp_flag_cd_body_pair_collector_add_cd_body_pair(Ptr, u32, u32)
        ),
        entry!(0x00db_7890, hk_crc32_stream_writer_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00db_7a70, hk_static_class_name_registry_get_name(Ptr) -> u32),
        entry!(0x00db_7c70, return_self_5(Ptr, u32, u32) -> u32),
        entry!(0x00db_b610, hk_data_world_native_get_type(Ptr, Ptr) -> Ptr),
        entry!(0x00db_ba20, hk_data_array_impl_as_half(Ptr, Ptr, u32) -> Ptr),
        entry!(0x00dc_0ec0, hk_native_resource_read_u32_at_14(Ptr, u32, u32) -> u32),
        entry!(0x00dc_9e60, return_constant_9() -> u32),
        entry!(0x00dd_13b0, member_address_at_10_1(u32) -> u32),
        entry!(0x00dd_13c0, member_address_at_10_2(u32) -> u32),
        entry!(0x00dd_13d0, member_address_at_20(u32) -> u32),
        entry!(0x00dd_5290, hkp_mopp_shape_mediator_get_num_primitives(Ptr) -> u32),
        entry!(0x00dd_5660, hkp_mopp_cached_shape_mediator_get_num_primitives(Ptr) -> u32),
        entry!(0x00dd_5ea0, hkp_convex_translate_shape_get_container(Ptr) -> u32),
        entry!(0x00dd_beb0, read_global_u32_2() -> u32),
        entry!(0x00dd_c820, hk_process_read_registered_process_tag() -> u32),
        entry!(0x00dd_cbe0, read_global_u32_3() -> u32),
        entry!(0x00dd_fbb0, hkpshapedisplaybuilder_write_u32_at_10(Ptr)),
        entry!(0x00de_1150, member_address_at_60_1(u32) -> u32),
        entry!(0x00de_1160, member_address_at_70_1(u32) -> u32),
        entry!(0x00de_3090, hkpconvexradiusbuilder_write_u32_at_c(Ptr)),
        entry!(0x00de_48e0, read_f32_at_90(Ptr) -> f32),
        entry!(0x00de_48f0, read_f32_at_94(Ptr) -> f32),
        entry!(0x00de_4900, read_f32_at_98(Ptr) -> f32),
        entry!(0x00de_4910, read_i32_at_9c(Ptr) -> i32),
        entry!(0x00de_4de0, member_address_at_60_2(Ptr) -> Ptr),
        entry!(0x00de_4df0, member_address_at_70_2(Ptr) -> Ptr),
        entry!(0x00de_4e00, member_address_at_80(Ptr) -> Ptr),
        entry!(0x00de_4e10, member_address_at_90(Ptr) -> Ptr),
        entry!(0x00de_5340, read_f32_at_88(Ptr) -> f32),
        entry!(0x00de_5350, read_f32_at_84(Ptr) -> f32),
        entry!(0x00de_5360, read_i32_at_80(Ptr) -> i32),
        entry!(0x00de_e6b0, hk_geometry_processing_const_function_evaluate(Ptr, u32) -> f32),
        entry!(0x00de_e740, point_to_path_get_type(Ptr) -> u32),
        entry!(0x00df_3110, hk_kd_tree_builder_sparse_writer_hk_kd_tree_builder_sparse_writer(Ptr) -> Ptr),
        entry!(0x00df_6680, hk_simple_localframe_get_num_child_frames(Ptr) -> i32),
        entry!(0x00df_8920, read_f32_at_10(Ptr) -> f32),
        entry!(0x00e0_1500, hk_memory_mesh_shape_get_name(Ptr) -> u32),
        entry!(0x00e0_2ee0, hk_offset_only_stream_writer_tell(Ptr) -> u32),
        entry!(0x00e0_2f10, hk_offset_only_stream_writer_is_ok(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_2f20, hk_offset_only_stream_writer_seek_tell_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_3160, hk_object_copier_destructor(Ptr)),
        entry!(0x00e0_5100, write_u32_at_8(Ptr, u32, u32)),
        entry!(0x00e0_5240, hkpackfiledata_read_u32_at_20(Ptr) -> bool),
        entry!(0x00e0_5a00, hk_memory_stream_reader_seek_tell_supported(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_5a70, hk_memory_stream_reader_tell(Ptr) -> i32),
        entry!(0x00e0_9630, hkpmoppdefaultassembler_read_u32_at_40(Ptr) -> u32),
        entry!(0x00e0_9bd0, hkpmoppdefaultsplitter_write_vtable_base(Ptr)),
        entry!(0x00e0_f700, hkmonitorstreamanalyzer_return_self(Ptr, u32) -> Ptr),
        entry!(0x00e1_0a00, write_u32(Ptr) -> Ptr),
        entry!(
            0x00e1_0a10,
            hkp_primitive_drawer_set_display_handler(Ptr, Ptr)
        ),
        entry!(0x00e1_14a0, hkgpmesh_read_u32_at_e4(Ptr) -> u32),
        entry!(0x00e1_14f0, hkgpmesh_write_u8_at_100_1(Ptr, u32, u32, u32)),
        entry!(0x00e1_1500, hkgpmesh_write_u8_at_100_2(Ptr, u32, u32)),
        entry!(0x00e1_1510, hkgpmesh_write_u8_at_100_3(Ptr, u32, u32)),
        entry!(0x00e1_1520, hkgpmesh_write_u8_at_100_4(Ptr, u32, u32)),
        entry!(0x00e2_df50, hk_memory_resource_handle_get_object(Ptr) -> u32),
        entry!(0x00e2_df60, hk_memory_resource_container_get_name(Ptr, u32) -> u32),
        entry!(0x00e2_df70, hk_memory_resource_container_get_num_containers(Ptr) -> u32),
        entry!(0x00e2_f8b0, hka_wavelet_compressed_animation_get_num_original_frames(Ptr) -> u32),
        entry!(0x00e3_2ec0, hka_spline_compressed_animation_get_num_original_frames(Ptr) -> u32),
        entry!(0x00e3_2ed0, hka_spline_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32),
        entry!(0x00e3_4990, get_num_original_frames(Ptr) -> u32),
        entry!(0x00e3_70a0, hkp_vehicle_instance_calc_rpm(Ptr) -> f32),
        entry!(0x00e3_9e80, hkptyremarksinfo_read_f32_at_1c(Ptr) -> f32),
        entry!(0x00e3_b490, hkpstiffspringchaindata_write_u8(Ptr, Ptr) -> Ptr),
        entry!(0x00e3_c260, write_u8_at_40(Ptr, u8)),
        entry!(0x00e3_c610, hkp_multi_ray_shape_cast_ray_impl(Ptr, Ptr, u32, u32) -> Ptr),
        entry!(0x00e3_d0d0, write_u8_at_2c(Ptr, u8)),
        entry!(0x00e3_df50, hkx_vertex_description_return_self(Ptr, u32) -> Ptr),
        entry!(0x00e3_f510, hkxenvironment_write_environment_vtable(Ptr, u32) -> Ptr),
        entry!(0x00e4_0ca0, hkafootstepanalysisinfo_constructor(Ptr, u32) -> Ptr),
        entry!(0x00e4_1080, hka_default_animated_reference_frame_get_duration(Ptr) -> f32),
        entry!(0x00e4_6780, hkp_disable_entity_collision_filter_is_collision_enabled_ov3(Ptr, Ptr, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_6790, hkpdisableentitycollisionfilter_write_u8(Ptr, Ptr, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_67a0, hkp_disable_entity_collision_filter_is_collision_enabled_ov4(Ptr, Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr),
        entry!(0x00e4_67b0, write_u8_3(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e4_8260, hkp_default_world_memory_watch_dog_get_amount_of_free_heap_memory_requested(Ptr) -> u32),
        entry!(0x00e4_a030, hk_memory_mesh_shape_get_num_sections(Ptr) -> i32),
        entry!(0x00e6_0650, read_u32_at_1c(Ptr) -> u32),
    ]
}
