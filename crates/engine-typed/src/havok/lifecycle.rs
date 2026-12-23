//! Object initialization, teardown, and member access.

use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

// Typed from 00c66300
pub fn bhk_world_increment_batch_add(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    const OFFSET_1: u32 = 1;
    let count = e.mem.u32(this.addr() + OFFSET_18);
    e.mem
        .set_u32(this.addr() + OFFSET_18, count.wrapping_add(OFFSET_1));
}

// Typed from 00c66310
pub fn bhk_world_increment_batch_remove(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_1: u32 = 1;
    let count = e.mem.u32(this.addr() + FIELD_1C);
    e.mem
        .set_u32(this.addr() + FIELD_1C, count.wrapping_add(OFFSET_1));
}

// Typed from 00c66540
pub fn bhk_memory_allocator_delete(e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    const ALLOCATOR_VTABLE: u32 = 0x010c_3af8;
    e.mem.set_u32(this.addr(), ALLOCATOR_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::install_vtable_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00c66560
pub fn hk_memory_allocator_delete(e: &mut Engine, this: Ptr, _unused_0: u32) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::install_vtable_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00c67fc0
pub fn bhkworld_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5770,
        crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
            e,
            crate::word_as(this.addr() + OFFSET_4)
        )
    );
    this
}

// Typed from 00c67fe0
pub fn bhkworld_destruct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x2c;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 0x00c6_7fc0;
    const ARGUMENT_5: u32 = 0x00a2_9680;
    const FIELD_2D8: u32 = 0x2d8;
    e.call(0x00fd_f054, &args![this]);
    e.call(
        0x00ec_782f,
        &args![
            this.addr() + OFFSET_18,
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5
        ],
    );
    e.mem.set_u32(this.addr() + FIELD_2D8, 0);
    this
}

// Typed from 00c68150
pub fn bhkworld_destruct_2(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 0x2c;
    const ARGUMENT_3: u32 = 0x10;
    const ARGUMENT_4: u32 = 0x00a2_9680;
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + OFFSET_18),
            crate::word_as(ARGUMENT_2),
            crate::word_as(ARGUMENT_3),
            crate::word_as(ARGUMENT_4)
        )
    );
    e.call(0x00fd_f058, &args![this]);
}

// Typed from 00c6a620
pub fn bhkworld_update_reference_owner_notify(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_24: u32 = 0x24;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_33f0,
        crate::cell_refs::reference_lifecycle::tesobjectcell_update_holder_get_world(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    e.mem.set_u32(this.addr() + OFFSET_24, value);
}

// Typed from 00c75f60
pub fn bhkragdollcontroller_initialize_field_4(
    e: &mut Engine,
    _this: u32,
    item: Ptr,
    key: u32,
    value: u32,
) {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(item.addr() + OFFSET_4, key);
    e.mem
        .set_u16(item.addr() + OFFSET_8, crate::crt::low_half(value));
}

// Typed from 00c76010
pub fn bhkragdollcontroller_update_memory_deallocate(e: &mut Engine, _this: u32, item: Ptr) {
    const OFFSET_8: u32 = 8;
    const MEMORY_MANAGER: u32 = 0x011f_6238;
    e.mem.set_u16(item.addr() + OFFSET_8, 0);
    e.call(0x00aa_4060, &args![MEMORY_MANAGER, item]);
}

// Typed from 00c7fb20
pub fn bhkutilfunctions_install_table(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_STIFF_SPRING_CINFO: u32 = 0x010c_5398;
    let me = this.addr();
    e.mem.set_u32(me + OFFSET_4, 0);
    e.mem.set_u32(me + OFFSET_8, 1);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + OFFSET_10, 0);
    e.mem.set_u32(me, VTABLE_STIFF_SPRING_CINFO);
    me
}

// Typed from 00c81550
pub fn destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_53dc;
    const OBJECT_COUNT: u32 = 0x0126_7e60;
    e.mem.set_u32(this.addr(), VTABLE);
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_c290,
        crate::havok::components::bhknicollisionobject_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c84c50
pub fn bhk_shape_destructor(e: &mut Engine, this: Ptr) {
    const SHAPE_VTABLE: u32 = 0x0103_0bf4;
    const SHAPE_COUNT: u32 = 0x0126_80f8;
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(SHAPE_COUNT);
    e.mem.set_u32(SHAPE_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_77b0,
        crate::havok::world_shapes::bhk_serializable_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c85730
pub fn hk_memory_router_replace_instance(e: &mut Engine, router: u32) -> u32 {
    const TLS_INDEX: u32 = 0x0126_8108;
    let index = e.mem.u32(TLS_INDEX);
    e.call(0x00fd_f04c, &args![index, router]).u32()
}

// Typed from 00c85760
pub fn hk_memory_router_get_instance_ptr(e: &mut Engine) -> u32 {
    const TLS_INDEX: u32 = 0x0126_8108;
    let index = e.mem.u32(TLS_INDEX);
    e.call(0x00fd_f044, &args![index]).u32()
}

// Typed from 00c86cb0
pub fn bhk_mouse_spring_action_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MOUSE_SPRING_ACTION: u32 = 0x0101_ffcc;
    const COUNT_MOUSE_SPRING_ACTION: u32 = 0x0126_8124;
    e.mem.set_u32(this.addr(), VTABLE_MOUSE_SPRING_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_MOUSE_SPRING_ACTION);
    e.mem
        .set_u32(COUNT_MOUSE_SPRING_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6720,
        crate::havok::unary_action::destructor(e, crate::word_as(this))
    );
}

// Typed from 00c87c30
pub fn construct(e: &mut Engine, this: Ptr) -> u32 {
    const VTABLE: u32 = 0x010c_5b54;
    const OFFSET_8: u32 = 8;
    let me = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + OFFSET_8, 0);
    me
}

// Typed from 00c88430
pub fn weaponobject_install_table(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const CINFO_VTABLE: u32 = 0x010c_5dc0;
    e.mem.set_u32(this + OFFSET_4, 0);
    e.mem.set_u32(this + OFFSET_8, 1);
    e.mem.set_u32(this + FIELD_C, 0);
    e.mem.set_u32(this + OFFSET_10, 0);
    e.mem.set_u32(this, CINFO_VTABLE);
    this
}

// Typed from 00c8adf0
pub fn bhk_list_shape_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_LIST_SHAPE: u32 = 0x010c_485c;
    const COUNT_LIST_SHAPE: u32 = 0x0126_81a0;
    e.mem.set_u32(this.addr(), VTABLE_LIST_SHAPE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_LIST_SHAPE);
    e.mem.set_u32(COUNT_LIST_SHAPE, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2de0,
        crate::havok::lifecycle::bhk_shape_collection_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c90830
pub fn destruct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OBJECT_VTABLE: u32 = 0x010c_6334;
    const OFFSET_14: u32 = 0x14;
    const VALUE: u16 = 0x8000;
    const OFFSET_10: u32 = 0x10;
    const VALUE_2: u32 = 0xffff_fff1;
    const OFFSET_18: u32 = 0x18;
    const ARGUMENT_2: u32 = 0xfa0;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base, OBJECT_VTABLE);
    e.mem.set_u16(base + OFFSET_14, VALUE);
    e.mem.set_u32(base + OFFSET_10, VALUE_2);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            crate::word_as(base + OFFSET_18),
            crate::word_as(ARGUMENT_2)
        )
    );
    e.mem.set_u32(base + OFFSET_8, 1);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6d30,
        crate::havok::operations::initialize_offset(e, crate::word_as(base + OFFSET_10))
    );
    e.mem.set_u32(base + FIELD_C, 0);
    this
}

// Typed from 00c9e3f0
pub fn hkp_shape_calc_size_for_spu(
    _e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) -> u32 {
    u32::MAX
}

// Typed from 00c9eb30
pub fn bhk_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    const SHAPE_PHANTOM_VTABLE: u32 = 0x0103_06b4;
    const SHAPE_PHANTOM_COUNT: u32 = 0x0126_8208;
    e.mem.set_u32(this.addr(), SHAPE_PHANTOM_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(SHAPE_PHANTOM_COUNT);
    e.mem.set_u32(SHAPE_PHANTOM_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_f3b0,
        crate::havok::world_shapes::bhk_phantom_destruct(e, crate::word_as(this))
    );
}

// Typed from 00c9eec0
pub fn bhk_simple_shape_phantom_destructor(e: &mut Engine, this: Ptr) {
    const SIMPLE_SHAPE_PHANTOM_VTABLE: u32 = 0x0103_05dc;
    const SIMPLE_SHAPE_PHANTOM_COUNT: u32 = 0x0126_822c;
    e.mem.set_u32(this.addr(), SIMPLE_SHAPE_PHANTOM_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(SIMPLE_SHAPE_PHANTOM_COUNT);
    e.mem
        .set_u32(SIMPLE_SHAPE_PHANTOM_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_eb30,
        crate::havok::lifecycle::bhk_shape_phantom_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca0540
pub fn bhk_sphere_rep_shape_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0103_0b0c;
    const OBJECT_COUNT: u32 = 0x0126_8274;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4c50,
        crate::havok::lifecycle::bhk_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca0660
pub fn bhk_sphere_shape_destructor(e: &mut Engine, this: Ptr) {
    const SPHERE_SHAPE_VTABLE: u32 = 0x0103_0cdc;
    const SPHERE_SHAPE_COUNT: u32 = 0x0126_8280;
    e.mem.set_u32(this.addr(), SPHERE_SHAPE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(SPHERE_SHAPE_COUNT);
    e.mem.set_u32(SPHERE_SHAPE_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb00,
        crate::havok::convex_shape::bhk_convex_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca4490
pub fn hknitristripsshape_destruct(e: &mut Engine, this: u32) {
    const SHAPE_VTABLE: u32 = 0x010c_75c4;
    const OFFSET_10: u32 = 0x10;
    const CONTAINER_VTABLE: u32 = 0x010c_75a4;
    const OFFSET_98: u32 = 0x98;
    const OFFSET_94: u32 = 0x94;
    const ARRAY_ENDED_VTABLE: u32 = 0x010c_759c;
    const BASE_VTABLE: u32 = 0x010c_6fb0;
    const SHAPE_ENDED_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this, SHAPE_VTABLE);
    e.mem.set_u32(this + OFFSET_10, CONTAINER_VTABLE);
    let block = e.mem.u32(this + OFFSET_98);
    e.mem.set_u32(this + OFFSET_94, ARRAY_ENDED_VTABLE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
    e.mem.set_u32(this + OFFSET_10, BASE_VTABLE);
    e.mem.set_u32(this, SHAPE_ENDED_VTABLE);
}

// Typed from 00ca5290
pub fn bhk_packed_ni_tri_strips_shape_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_761c;
    const OBJECT_COUNT: u32 = 0x0126_82d8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2de0,
        crate::havok::lifecycle::bhk_shape_collection_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca6590
pub fn bhk_ni_tri_strips_shape_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_771c;
    const OBJECT_COUNT: u32 = 0x0126_82e4;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2de0,
        crate::havok::lifecycle::bhk_shape_collection_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca9860
pub fn bhk_malleable_constraint_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MALLEABLE: u32 = 0x010c_81ac;
    const COUNT_MALLEABLE: u32 = 0x0126_830c;
    e.mem.set_u32(this.addr(), VTABLE_MALLEABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_MALLEABLE);
    e.mem.set_u32(COUNT_MALLEABLE, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00ca9a80
pub fn bhkmalleableconstraint_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_CINFO: u32 = 0x010c_8288;
    let me = this.addr();
    e.mem.set_u32(me + OFFSET_4, 0);
    e.mem.set_u32(me + OFFSET_8, 1);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + OFFSET_10, 0);
    e.mem.set_u32(me, VTABLE_CINFO);
    this
}

// Typed from 00caa140
pub fn bhk_limited_hinge_constraint_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_LIMITED_HINGE: u32 = 0x010c_5ce4;
    const COUNT_LIMITED_HINGE: u32 = 0x0126_8318;
    e.mem.set_u32(this.addr(), VTABLE_LIMITED_HINGE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_LIMITED_HINGE);
    e.mem.set_u32(COUNT_LIMITED_HINGE, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cb0da0
pub fn hk_monitor_stream_reset(e: &mut Engine, stream: Ptr) {
    const OFFSET_4: u32 = 4;
    let start = e.mem.u32(stream.addr());
    e.mem.set_u32(stream.addr() + OFFSET_4, start);
}

// Typed from 00cb2d70
pub fn hk_rotation_is_ok(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00cd_4af0,
        crate::havok::constraint_context::hk_matrix3_is_ok(e, this, crate::word_as(result))
    );
    result
}

// Typed from 00cb3c80
pub fn hkp_world_operation_util_add_constraint_to_critical_locked_island(
    e: &mut Engine,
    world: Ptr,
    constraint: Ptr,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_7ac0, crate::havok::world_utilities::hkpworldconstraintutil_agent::hkp_world_constraint_util_add_constraint(e,crate::word_as(world),crate::word_as(constraint)));
    typed_call!(
        super::FAMILY,
        0x00d0_0960,
        super::listeners::world_constraint_added(e, world, constraint.addr())
    );
}

// Typed from 00cb78b0
pub fn bhk_multi_sphere_shape_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MULTI_SPHERE_SHAPE: u32 = 0x0106_6c5c;
    const COUNT_MULTI_SPHERE_SHAPE: u32 = 0x0126_83dc;
    e.mem.set_u32(this.addr(), VTABLE_MULTI_SPHERE_SHAPE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_MULTI_SPHERE_SHAPE);
    e.mem
        .set_u32(COUNT_MULTI_SPHERE_SHAPE, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_0540,
        crate::havok::lifecycle::bhk_sphere_rep_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cb83f0
pub fn bhk_orient_hinged_body_action_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_8914;
    const OBJECT_COUNT: u32 = 0x0126_83e8;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6720,
        crate::havok::unary_action::destructor(e, crate::word_as(this))
    );
}

// Typed from 00cb8b10
pub fn hkp_limited_hinge_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    info: Ptr,
) {
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 0x50;
    e.mem.set_u32(info.addr() + OFFSET_4, VALUE);
    e.mem.set_u32(info.addr(), VALUE_2);
}

// Typed from 00cb9900
pub fn destruct_3(e: &mut Engine, this: u32) {
    const COLLECTOR_VTABLE: u32 = 0x0108_4e54;
    e.mem.set_u32(this, COLLECTOR_VTABLE);
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_d4b0,
        crate::env::trap::destroy_all_pairs(e, crate::word_as(this))
    );
}

// Typed from 00cbaf20
pub fn bhkragdolltemplate_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_TEMPLATE: u32 = 0x010c_8dcc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const FIELD_C: u32 = 0xc;
    const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;
    let me = this.addr();
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, this)
    );
    e.mem.set_u32(me, VTABLE_TEMPLATE);
    e.mem.set_u32(me + OFFSET_10, 0);
    e.mem.set_u32(me + OFFSET_14, 0);
    e.mem.set_u32(me + OFFSET_18, 0);
    e.mem.set_u32(me + FIELD_C, VTABLE_TEMPLATE_ARRAY);
    this
}

// Typed from 00cbb1c0
pub fn hkp_mouse_spring_action_entity_removed_callback(e: &mut Engine, this: Ptr, entity: u32) {
    const OFFSET_18: u32 = 0x18;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_b1f0,
        crate::havok::methods::entity_removed_callback_2(
            e,
            crate::word_as(this),
            crate::word_as(entity)
        )
    );
    e.mem.set_u32(this.addr() + OFFSET_18, 0);
}

// Typed from 00cbb930
pub fn hk_base_system_init_thread(e: &mut Engine, router: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5730,
        crate::havok::lifecycle::hk_memory_router_replace_instance(e, crate::word_as(router))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0db0,
        crate::havok::methods::hk_monitor_stream_init(e)
    );
    0u32
}

// Typed from 00cbbfa0
pub fn hk_memory_system_frame_info_frame_info(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: i32 = 0x0003_2000;
    const M_SOLVER_BUFFER_SIZE: u32 = 4;
    const VALUE_2: i32 = 0x0060_0000;
    e.mem.set_i32(this.addr(), VALUE);
    e.mem.set_i32(this.addr() + M_SOLVER_BUFFER_SIZE, VALUE_2);
    this
}

// Typed from 00cbc450
pub fn hk_memory_system_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfe0,
        crate::havok::fields::hk_memory_system_destructor(e, crate::word_as(this))
    );
    this
}

// Typed from 00cbc720
pub fn bhkliquidaction_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_TI_MAP_BASE: u32 = 0x010c_91a8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00cbc740
pub fn bhkliquidaction_destruct_2(e: &mut Engine, this: Ptr) {
    const VTABLE_TI_MAP: u32 = 0x010c_91c8;
    const VTABLE_TI_MAP_BASE: u32 = 0x010c_91a8;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_TI_MAP_BASE);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(this)
        )
    );
    let buckets = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 00cbd500
pub fn ni_t_map_delete_item(e: &mut Engine, _this: Ptr, item: u32) {
    const OFFSET_8: u32 = 8;
    const POOL: u32 = 0x011f_6238;
    e.mem.set_u32(item + OFFSET_8, 0);
    e.call(0x00aa_4060, &args![POOL, item]);
}

// Typed from 00cbf400
pub fn bhk_multithreaded_system_bhk_multithreaded_system(e: &mut Engine, this: Ptr) -> Ptr {
    const NUM_THREADS_SETTING_NAME: u32 = 0x010c_9244;
    const UI_MT_RESOURCE_OWNER: u32 = 0xc;
    const P_CURRENT_MT_WORLD: u32 = 0x10;
    const P_JOB_QUEUE: u32 = 0x14;
    const P_JOB_THREAD_POOL: u32 = 0x18;
    engine_core::typed_call!(
        crate::game_update::FAMILY,
        0x0045_cfe0,
        crate::game_update::tes_settings::ini_setting_word(
            e,
            crate::word_as(this),
            crate::word_as(NUM_THREADS_SETTING_NAME),
            1u32
        )
    );
    e.mem.set_u32(this.addr() + UI_MT_RESOURCE_OWNER, 0);
    e.mem.set_u32(this.addr() + P_CURRENT_MT_WORLD, 0);
    e.mem.set_u32(this.addr() + P_JOB_QUEUE, 0);
    e.mem.set_u32(this.addr() + P_JOB_THREAD_POOL, 0);
    this
}

// Typed from 00cbfba0
pub fn construct_2(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x010c_3b98;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_3: u32 = 0x010c_3bac;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_4: u32 = 0x010c_3b8c;
    const VTABLE_5: u32 = 0x010c_92d4;
    const VTABLE_6: u32 = 0x010c_92c8;
    const VTABLE_7: u32 = 0x010c_92b4;
    const VTABLE_8: u32 = 0x010c_92a8;
    const VTABLE_9: u32 = 0x010c_929c;
    const OFFSET_20: u32 = 0x20;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base + OFFSET_8, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_10, VTABLE_3);
    e.mem.set_u32(base + OFFSET_14, VTABLE_4);
    e.mem.set_u32(base, VTABLE_5);
    e.mem.set_u32(base + OFFSET_8, VTABLE_6);
    e.mem.set_u32(base + FIELD_C, VTABLE_7);
    e.mem.set_u32(base + OFFSET_10, VTABLE_8);
    e.mem.set_u32(base + OFFSET_14, VTABLE_9);
    e.mem.set_u32(base + OFFSET_20, 0);
    this
}

// Typed from 00cc1970
pub fn bhk_extra_data_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b4a0,
        crate::nimain::extra_data::load_binary(e, this, crate::word_as(stream))
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, Ptr::new(stream))
    );
}

// Typed from 00cc2ac0
pub fn bhk_spring_action_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_SPRING_ACTION: u32 = 0x010c_955c;
    const COUNT_SPRING_ACTION: u32 = 0x0126_85ac;
    e.mem.set_u32(this.addr(), VTABLE_SPRING_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_SPRING_ACTION);
    e.mem.set_u32(COUNT_SPRING_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a720,
        crate::havok::actions::bhk_binary_action_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc3270
pub fn bhk_motor_action_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MOTOR_ACTION: u32 = 0x010c_9634;
    const COUNT_MOTOR_ACTION: u32 = 0x0126_85b8;
    e.mem.set_u32(this.addr(), VTABLE_MOTOR_ACTION);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_MOTOR_ACTION);
    e.mem.set_u32(COUNT_MOTOR_ACTION, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_6720,
        crate::havok::unary_action::destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc58c0
pub fn bhk_stiff_spring_constraint_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_STIFF_SPRING: u32 = 0x010c_52bc;
    const COUNT_STIFF_SPRING: u32 = 0x0126_85f4;
    e.mem.set_u32(this.addr(), VTABLE_STIFF_SPRING);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_STIFF_SPRING);
    e.mem.set_u32(COUNT_STIFF_SPRING, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc7450
pub fn bhk_prismatic_constraint_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_9c84;
    const OBJECT_COUNT: u32 = 0x0126_8618;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(OBJECT_COUNT);
    e.mem.set_u32(OBJECT_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc9c60
pub fn bhk_mopp_bv_tree_shape_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_MOPP: u32 = 0x010c_a24c;
    const COUNT_MOPP: u32 = 0x0126_8654;
    e.mem.set_u32(this.addr(), VTABLE_MOPP);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COUNT_MOPP);
    e.mem.set_u32(COUNT_MOPP, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4da0,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cd06a0
pub fn hk_thread_memory_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    const THREAD_MEMORY_VTABLE: u32 = 0x010c_acd0;
    e.mem.set_u32(this.addr(), THREAD_MEMORY_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_c7a0, crate::havok::strings_and_transforms::hkthreadmemory_thread_cache::hk_thread_memory_release_cached_memory(e,crate::word_as(this)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::install_vtable_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00cd06c0
pub fn hkfreelistmemorysystem_initialize_field_4(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_4: u32 = 4;
    const OFFSET_18: u32 = 0x18;
    e.mem.set_u32(this.addr() + OFFSET_4, value);
    e.mem.set_u32(this.addr() + OFFSET_18, value);
}

// Typed from 00cd0c50
pub fn hk_leak_detect_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    const OFFSET_18: u32 = 0x18;
    e.call(0x00fd_f058, &args![this.addr() + OFFSET_18]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::install_vtable_2(e, crate::word_as(this))
    );
    this
}

// Typed from 00cd2de0
pub fn bhk_shape_collection_destructor(e: &mut Engine, this: Ptr) {
    const COLLECTION_VTABLE: u32 = 0x010c_44e4;
    const COLLECTION_COUNT: u32 = 0x0126_86d0;
    e.mem.set_u32(this.addr(), COLLECTION_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(COLLECTION_COUNT);
    e.mem.set_u32(COLLECTION_COUNT, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4c50,
        crate::havok::lifecycle::bhk_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cd4260
pub fn construct_character_state_1(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010c_b398;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00cd44c0
pub fn construct_character_state_5(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010c_b3c4;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00cd47e0
pub fn construct_character_state_0(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010c_b3f0;
    const OFFSET_8: u32 = 8;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u8(this + OFFSET_8, 1);
    this
}

// Typed from 00cda4b0
pub fn hka_pose_access_synced_pose_model_space(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x00cd_a340,
        super::animation_tracks::hka_pose_sync_model_space(e, this)
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_9fe0, crate::havok::runtime_helpers::support_90_sets_every_word_to_one_and_flags_the_object_sdk::sets_every_word_to_one_and_flags_the_object(e,crate::word_as(this)); registers this).u32()
}

// Typed from 00cda8d0
pub fn hka_pose_get_synced_pose_model_space(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_10: u32 = 0x10;
    engine_core::typed_call!(
        super::FAMILY,
        0x00cd_a340,
        super::animation_tracks::hka_pose_sync_model_space(e, this)
    );
    this.addr() + OFFSET_10
}

// Typed from 00cdb0a0
pub fn hkapose_query_sync_local_space(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        super::FAMILY,
        0x00cd_a690,
        super::animation_tracks::hka_pose_sync_local_space(e, this)
    );
    engine_core::typed_call!(
        super::FAMILY,
        0x00cd_9fb0,
        super::animation_tracks::local_transform(e, this)
    )
}

// Typed from 00cdb290
pub fn hka_pose_get_synced_pose_local_space(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        super::FAMILY,
        0x00cd_a690,
        super::animation_tracks::hka_pose_sync_local_space(e, this)
    );
    this.addr() + OFFSET_4
}

// Typed from 00cdb3e0
pub fn hka_ragdoll_rigid_body_controller_reinitialize(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_18: u32 = 0x18;
    let states = e.mem.u32(this.addr() + FIELD_2C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_b4b0,
        crate::havok::geometry_vectors::hka_key_frame_hierarchy_utility_initialize(
            e,
            crate::word_as(this.addr() + OFFSET_18),
            crate::word_as(states)
        )
    );
}

// Typed from 00cdf7a0
pub fn hkpmalleableconstraintdata_destruct(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x010c_82a4;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let me = this.addr();
    let wrapped = e.mem.u32(me + FIELD_C);
    e.mem.set_u32(me, VTABLE);
    e.call(0x00c9_05b0, &args![wrapped]);
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00ce29e0
pub fn hkaskeletonmapper_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010c_b864;
    const OFFSET_10: u32 = 0x10;
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5370, crate::havok::runtime_helpers::support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(e,crate::word_as(this.addr() + OFFSET_10)));
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00ce4a20
pub fn hkaskeletonmapper_copy_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010c_b864;
    const OFFSET_10: u32 = 0x10;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ce_5310,
        crate::havok::inertia_vectors::hk_array_initialize_offset(
            e,
            crate::word_as(me + OFFSET_10)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_4ae0, crate::havok::animation_and_ragdoll::hkaskeletonmapper_numeric::assigning_to_empty_data_takes_the_skeletons_makes_room_and_copies_everything(e,crate::word_as(me + OFFSET_10),crate::word_as(source)));
    this
}

// Typed from 00cf3f40
pub fn construct_empty_instance(e: &mut Engine, this: Ptr, priority: u8) -> Ptr {
    const VTABLE: u32 = 0x010c_c040;
    const OFFSET_8: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_6: u32 = 6;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_1D: u32 = 0x1d;
    const FIELD_1E: u32 = 0x1e;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_26: u32 = 0x26;
    const VALUE: u16 = 0x8000;
    const OFFSET_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const VALUE_2: u32 = 0xffff_fff0;
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + OFFSET_8, 0);
    e.mem.set_u32(at + OFFSET_10, 0);
    e.mem.set_u16(at + OFFSET_6, 1);
    e.mem.set_u8(at + FIELD_1C, priority);
    e.mem.set_u8(at + FIELD_1D, 1);
    e.mem.set_u8(at + FIELD_1E, 0);
    e.mem.set_u32(at + OFFSET_20, 0);
    e.mem.set_u16(at + OFFSET_24, 0);
    e.mem.set_u16(at + OFFSET_26, VALUE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(at + OFFSET_28))
    );
    e.mem.set_u32(at + FIELD_2C, 0);
    e.mem.set_u32(at + OFFSET_30, 0);
    e.mem.set_u32(at + OFFSET_34, VALUE_2);
    this
}

// Typed from 00cf45d0
pub fn construct_6(e: &mut Engine, this: u32) -> u32 {
    const VTABLE: u32 = 0x010c_c164;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6220,
        crate::havok::methods::construct_6(e, crate::word_as(this))
    );
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00cf6da0
pub fn hk_critical_section_hk_critical_section(e: &mut Engine, this: Ptr, spin_count: u32) -> Ptr {
    e.call(0x00fd_f130, &args![this, spin_count]);
    this
}

// Typed from 00cf7060
pub fn install_table(e: &mut Engine, this: Ptr) {
    const OFFSET_108: u32 = 0x108;
    const VTABLE: u32 = 0x010c_63bc;
    const OFFSET_100: u32 = 0x100;
    const BASE_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this.addr() + OFFSET_108, VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_100, BASE_VTABLE);
}

// Typed from 00cfa860
pub fn destruct_4(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const VTABLE: u32 = 0x010c_3b8c;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_2: u32 = 0x010c_3bac;
    const FIELD_C: u32 = 0xc;
    const VTABLE_3: u32 = 0x010c_3b98;
    const OFFSET_8: u32 = 8;
    const VTABLE_4: u32 = 0x010c_3b80;
    const VTABLE_5: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_14, VTABLE);
    e.mem.set_u32(base + OFFSET_10, VTABLE_2);
    e.mem.set_u32(base + FIELD_C, VTABLE_3);
    e.mem.set_u32(base + OFFSET_8, VTABLE_4);
    e.mem.set_u32(base, VTABLE_5);
}

// Typed from 00cfd450
pub fn hkpsimpleconstraintcontactmgr_construct(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010c_c8e4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, word);
    this
}

// Typed from 00d01a60
pub fn hkp_collidable_bounding_volume_data_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_20: u32 = 0x20;
    const OFFSET_22: u32 = 0x22;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    const OFFSET_10: u32 = 0x10;
    let address = this.addr();
    e.mem.set_u16(address + OFFSET_20, 0);
    e.mem.set_u16(address + OFFSET_22, 0);
    e.mem.set_u32(address + OFFSET_24, 0);
    e.mem.set_u32(address + OFFSET_28, 0);
    e.mem.set_u32(address, 1);
    e.mem.set_u32(address + OFFSET_10, 0);
    this
}

// Typed from 00d021e0
pub fn get_multithread_config(e: &mut Engine, this: Ptr, out: u32) {
    const SIM_CONFIG: u32 = 0xb4;
    let config = e.mem.u32(this.addr() + SIM_CONFIG);
    e.mem.set_u32(out, config);
}

// Typed from 00d021f0
pub fn set_multithread_config(e: &mut Engine, this: Ptr, config: u32, _unused: u32) {
    const SIM_CONFIG: u32 = 0xb4;
    let value = e.mem.u32(config);
    e.mem.set_u32(this.addr() + SIM_CONFIG, value);
}

// Typed from 00d04350
pub fn hk_semaphore_hk_semaphore(e: &mut Engine, this: Ptr, initial: u32, maximum: u32) -> Ptr {
    let handle = e
        .call(0x00fd_f0b4, &args![0u32, initial, maximum, 0u32])
        .u32();
    e.mem.set_u32(this.addr(), handle);
    this
}

// Typed from 00d04370
pub fn hk_semaphore_destructor(e: &mut Engine, this: Ptr) {
    let handle = e.mem.u32(this.addr());
    e.call(0x00fd_f07c, &args![handle]);
}

// Typed from 00d04380
pub fn hk_semaphore_acquire(e: &mut Engine, this: Ptr) {
    const ARGUMENT_2: u32 = 0xffff_ffff;
    let handle = e.mem.u32(this.addr());
    e.call(0x00fd_f1c8, &args![handle, ARGUMENT_2]);
}

// Typed from 00d04390
pub fn hk_semaphore_release(e: &mut Engine, this: Ptr, count: u32) {
    let handle = e.mem.u32(this.addr());
    e.call(0x00fd_f1b4, &args![handle, count, 0u32]);
}

// Typed from 00d04400
pub fn hk_job_queue_lock_queue(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const OFFSET_18: u32 = 0x18;
    e.call(0x00fd_f05c, &args![this]);
    e.mem.u32(this.addr() + OFFSET_18)
}

// Typed from 00d065e0
pub fn physics_system_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const PHYSICS_SYSTEM_VTABLE: u32 = 0x010c_ce28;
    const OFFSET_6: u32 = 6;
    const OFFSET_10: u32 = 0x10;
    const DONT_DEALLOCATE: u32 = 0x8000_0000;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const NAME: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_40: u32 = 0x40;
    let this_addr = this.addr();
    e.mem.set_u32(this_addr, PHYSICS_SYSTEM_VTABLE);
    e.mem.set_u16(this_addr + OFFSET_6, 1);
    e.mem.set_u32(this_addr + OFFSET_10, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + OFFSET_8, 0);
    e.mem.set_u32(this_addr + FIELD_C, 0);
    e.mem.set_u32(this_addr + OFFSET_14, 0);
    e.mem.set_u32(this_addr + OFFSET_18, 0);
    e.mem.set_u32(this_addr + FIELD_1C, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + OFFSET_20, 0);
    e.mem.set_u32(this_addr + OFFSET_24, 0);
    e.mem.set_u32(this_addr + OFFSET_28, DONT_DEALLOCATE);
    e.mem.set_u32(this_addr + FIELD_2C, 0);
    e.mem.set_u32(this_addr + OFFSET_30, 0);
    e.mem.set_u32(this_addr + OFFSET_34, DONT_DEALLOCATE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b80,
        crate::havok::operations::hk_string_ptr_hk_string_ptr_ov2(
            e,
            crate::word_as(this_addr + NAME),
            engine_core::Ptr::new(0)
        )
    );
    e.mem.set_u32(this_addr + FIELD_3C, 0);
    e.mem.set_u8(this_addr + OFFSET_40, 1);
    this
}

// Typed from 00d06f50
pub fn hk_statistics_collector_constructor(e: &mut Engine, this: Ptr, class_finder: u32) -> Ptr {
    const OFFSET_6: u32 = 6;
    const COLLECTOR_VTABLE: u32 = 0x010c_ce98;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base, COLLECTOR_VTABLE);
    e.mem.set_u32(base + FIELD_C, class_finder);
    e.mem.set_u8(base + OFFSET_10, 0);
    this
}

// Typed from 00d06f70
pub fn hk_base_object_destruct(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_8, 0);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}

// Typed from 00d081d0
pub fn hkp_linked_collidable_get_collision_entries_deterministic_unchecked(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const M_COLLISION_ENTRIES: u32 = 0x50;
    this.byte_add(M_COLLISION_ENTRIES)
}

// Typed from 00d081e0
pub fn hkp_linked_collidable_get_collision_entries_deterministic_unchecked_ov2(
    _e: &mut Engine,
    this: Ptr,
) -> Ptr {
    const M_COLLISION_ENTRIES: u32 = 0x50;
    this.byte_add(M_COLLISION_ENTRIES)
}

// Typed from 00d08550
pub fn hkpaabbtreeworldmanager_clear(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_69: u32 = 0x69;
    const OFFSET_50: u32 = 0x50;
    e.mem.set_u8(this.addr() + OFFSET_69, 0);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this.addr() + OFFSET_50)); registers this.addr() + OFFSET_50).u32()
}

// Typed from 00d08560
pub fn hkpaabbtreeworldmanager_initialize_field_48(e: &mut Engine, this: Ptr) {
    const OFFSET_48: u32 = 0x48;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_69: u32 = 0x69;
    e.mem.set_u32(this.addr() + OFFSET_48, 0);
    e.mem.set_u8(this.addr() + FIELD_2C, 0);
    e.mem.set_u8(this.addr() + OFFSET_69, 0);
}

// Typed from 00d0a270
pub fn invoke_field_10(e: &mut Engine, this: Ptr, value: u32) {
    const OFFSET_10: u32 = 0x10;
    let inner = e.mem.u32(this.addr().wrapping_add(OFFSET_10));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_7710,
        crate::havok::geometry_vectors::hkkdtree_initialize_offset(
            e,
            crate::word_as(inner),
            crate::word_as(value.wrapping_add(OFFSET_10))
        )
    );
}

// Typed from 00d0a2d0
pub fn construct_7(e: &mut Engine, this: Ptr, owner: u32, flag: u8) -> Ptr {
    const OFFSET_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const VTABLE: u32 = 0x0102_f13c;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_2: u32 = 0x0104_e3d0;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE_3: u32 = 0x010c_d278;
    const VTABLE_4: u32 = 0x010c_d25c;
    const VTABLE_5: u32 = 0x010c_d244;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_21: u32 = 0x21;
    const OFFSET_8: u32 = 8;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base + FIELD_C, 0);
    e.mem.set_u32(base + OFFSET_10, 0);
    e.mem.set_u32(base + OFFSET_14, VTABLE);
    e.mem.set_u32(base + OFFSET_18, VTABLE_2);
    e.mem.set_u32(base + FIELD_1C, owner);
    e.mem.set_u32(base, VTABLE_3);
    e.mem.set_u32(base + OFFSET_14, VTABLE_4);
    e.mem.set_u32(base + OFFSET_18, VTABLE_5);
    e.mem.set_u8(base + OFFSET_20, 1);
    e.mem.set_u8(base + OFFSET_21, flag);
    e.mem.set_u32(base + OFFSET_8, 0);
    let owner = e.mem.u32(base + FIELD_1C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3820,
        crate::havok::hkpworld_b::push_entity_listener(
            e,
            crate::word_as(owner),
            crate::word_as(base + OFFSET_14)
        )
    );
    let owner = e.mem.u32(base + FIELD_1C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3860,
        crate::havok::hkpworld_b::push_phantom_listener(
            e,
            crate::word_as(owner),
            crate::word_as(base + OFFSET_18)
        )
    );
    this
}

// Typed from 00d0b180
pub fn construct_8(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_b1e4;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x010c_b1c4;
    const VTABLE_3: u32 = 0x010c_d33c;
    const VTABLE_4: u32 = 0x010c_d31c;
    const VTABLE_5: u32 = 0x010c_d30c;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base + OFFSET_8, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base, VTABLE_3);
    e.mem.set_u32(base + OFFSET_8, VTABLE_4);
    e.mem.set_u32(base + FIELD_C, VTABLE_5);
    e.mem.set_u32(base + OFFSET_10, 1);
    let part = base + OFFSET_14;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_e860,
        crate::havok::data_containers::hkp_end_of_step_callback_util_construct(
            e,
            crate::word_as(part)
        )
    );
    this
}

// Typed from 00d107b0
pub fn hk_referenced_object_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_d54c;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00d107d0
pub fn hk_referenced_object_construct_2(e: &mut Engine, this: Ptr, link: u32) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_63bc;
    const VTABLE_2: u32 = 0x010c_d598;
    const VTABLE_3: u32 = 0x010c_d588;
    const FIELD_C: u32 = 0xc;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base + OFFSET_8, VTABLE);
    e.mem.set_u32(base, VTABLE_2);
    e.mem.set_u32(base + OFFSET_8, VTABLE_3);
    e.mem.set_u32(base + FIELD_C, link);
    this
}

// Typed from 00d1e160
pub fn hkp_fixed_rigid_motion_construct(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
    rotation: Ptr,
) -> Ptr {
    const FIXED_MOTION_VTABLE: u32 = 0x010c_6cdc;
    const OFFSET_8: u32 = 8;
    const VALUE: u8 = 5;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d1_dfa0, crate::havok::linear_casting::hkpkeyframedrigidmotion_sdk::hkp_keyframed_rigid_motion_construct(e,crate::word_as(this),crate::word_as(position),crate::word_as(rotation)));
    e.mem.set_u32(this.addr(), FIXED_MOTION_VTABLE);
    e.mem.set_u8(this.addr() + OFFSET_8, VALUE);
    this
}

// Typed from 00d1f730
pub fn hkp_shape_phantom_construct(
    e: &mut Engine,
    this: Ptr,
    shape: u32,
    transform: u32,
    collision_filter_info: u32,
) -> Ptr {
    const SIMPLE_SHAPE_PHANTOM_VTABLE: u32 = 0x010c_e15c;
    const OFFSET_160: u32 = 0x160;
    const OFFSET_164: u32 = 0x164;
    const OFFSET_168: u32 = 0x168;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_16C: u32 = 0x16c;
    const FIELD_2C: u32 = 0x2c;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_ea40,
        crate::havok::entity_simulation::hkpshapephantom_construct(
            e,
            crate::word_as(this),
            crate::word_as(shape),
            crate::word_as(transform)
        )
    );
    e.mem.set_u32(base, SIMPLE_SHAPE_PHANTOM_VTABLE);
    e.mem.set_u32(base + OFFSET_160, 0);
    e.mem.set_u32(base + OFFSET_164, 0);
    e.mem.set_u32(base + OFFSET_168, RECORD);
    e.mem.set_u8(base + FIELD_16C, 0);
    e.mem.set_u32(base + FIELD_2C, collision_filter_info);
    this
}

// Typed from 00d213e0
pub fn hkp_shape_collection_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    const CONTENT_CLASS_RECORD: u32 = 0x0126_8910;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(CONTENT_CLASS_RECORD)
        )
    );
}

// Typed from 00d21410
pub fn hkp_shape_collection_constructor(
    e: &mut Engine,
    this: Ptr,
    shape_type: u32,
    collection_type: u8,
) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const CONTAINER_VTABLE_FIRST: u32 = 0x010c_6fb0;
    const COLLECTION_VTABLE: u32 = 0x010c_c364;
    const CONTAINER_VTABLE_FINAL: u32 = 0x010c_c344;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_15: u32 = 0x15;
    let at = this.addr();
    e.mem.set_u16(at + OFFSET_6, 1);
    e.mem.set_u32(at + OFFSET_8, 0);
    e.mem.set_u32(at + FIELD_C, shape_type);
    e.mem.set_u32(at + OFFSET_10, CONTAINER_VTABLE_FIRST);
    e.mem.set_u32(at, COLLECTION_VTABLE);
    e.mem.set_u32(at + OFFSET_10, CONTAINER_VTABLE_FINAL);
    e.mem.set_u8(at + OFFSET_14, 0);
    e.mem.set_u8(at + OFFSET_15, collection_type);
    this
}

// Typed from 00d21930
pub fn hkp_thin_box_motion_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const THIN_BOX_MOTION_VTABLE: u32 = 0x010c_6e34;
    const MOTION_TYPE: u32 = 8;
    const MOTION_THIN_BOX_INERTIA: u8 = 6;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d1_e690,
        crate::havok::collision_agents::hkpboxmotion_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), THIN_BOX_MOTION_VTABLE);
    e.mem
        .set_u8(this.addr() + MOTION_TYPE, MOTION_THIN_BOX_INERTIA);
    this
}

// Typed from 00d21ce0
pub fn hkp_bridge_constraint_atom_init(e: &mut Engine, this: Ptr, data: Ptr) {
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 0x00d2_1cc0;
    e.mem.set_u32(this.addr() + OFFSET_8, data.addr());
    e.mem.set_u32(this.addr() + OFFSET_4, VALUE);
}

// Typed from 00d26b50
pub fn hkptrisampledheightfieldbvtreeshape_construct(
    e: &mut Engine,
    this: Ptr,
    collection: Ptr,
    want_rejection_test: u8,
) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const VALUE: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    const SHAPE_VTABLE: u32 = 0x010c_e404;
    const OFFSET_14: u32 = 0x14;
    const CONTAINER_VTABLE: u32 = 0x010c_6fd0;
    const M_CHILD_SHAPE: u32 = 0x18;
    const M_WANT_AABB_REJECTION_TEST: u32 = 0x20;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, VALUE);
    e.mem.set_u8(this.addr() + OFFSET_10, 1);
    e.mem.set_u32(this.addr(), SHAPE_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_14, CONTAINER_VTABLE);
    e.mem
        .set_u32(this.addr() + M_CHILD_SHAPE, collection.addr());
    e.call(0x00c9_0510, &args![collection]);
    e.mem.set_u8(
        this.addr() + M_WANT_AABB_REJECTION_TEST,
        want_rejection_test,
    );
    this
}

// Typed from 00d2b330
pub fn query_argument_2(e: &mut Engine, source: u32, buffer: Ptr) -> u32 {
    const ARGUMENT_2: u32 = 0x2f;
    const ARGUMENT_3: u32 = 0x5c;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_1c10,
        crate::havok::streams_and_strings::hkstringbuf_dispatch::hk_string_buf_operator_assign(
            e,
            crate::word_as(buffer),
            crate::word_as(source)
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_1840, crate::havok::array_growth_helpers::support_94_replaces_the_first_or_every_match_object::replaces_the_first_or_every_match(e,crate::word_as(buffer),crate::word_as(ARGUMENT_2),crate::word_as(ARGUMENT_3),crate::word_as(1u32)));
    e.mem.u32(buffer.addr())
}

// Typed from 00d2b5b0
pub fn hk_default_error_section_end(e: &mut Engine, this: Ptr) {
    const OFFSET_18: u32 = 0x18;
    let size = e.mem.u32(this.addr() + OFFSET_18);
    e.mem.set_u32(this.addr() + OFFSET_18, size.wrapping_sub(1));
}

// Typed from 00d2bd00
pub fn hk_stdio_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    const OFFSET_10: u32 = 0x10;
    let ok = e.mem.u8(this.addr() + OFFSET_10);
    e.mem.set_u8(out, ok);
    out
}

// Typed from 00d2bd50
pub fn hk_stdio_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD_C: u32 = 0xc;
    let file = e.mem.u32(this.addr() + FIELD_C);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b562,
        crate::crt::stdio_b::ftell(e, crate::word_as(file))
    ))
    .i32()
}

// Typed from 00d2bf20
pub fn hk_stdio_stream_writer_tell(e: &mut Engine, this: Ptr) -> i32 {
    const FILE: u32 = 8;
    let file = Ptr::<()>::new(e.mem.u32(this.addr() + FILE));
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_b562,
        crate::crt::stdio_b::ftell(e, crate::word_as(file))
    ))
    .i32()
}

// Typed from 00d2cd80
pub fn hkcpujobthreadpool_query_semaphore_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const ARGUMENT_3: u32 = 6;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4350,
        crate::havok::lifecycle::hk_semaphore_hk_semaphore(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            0u32,
            crate::word_as(ARGUMENT_3)
        )
    );
    this
}

// Typed from 00d2cda0
pub fn hkcpujobthreadpool_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_18: u32 = 0x18;
    const RECORD: u32 = 0xffff_ffff;
    let r = this.addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00d8_7910,
        crate::dispatch::lifecycle::hk_semaphore_clear(e, crate::word_as(r + OFFSET_8))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4350,
        crate::havok::lifecycle::hk_semaphore_hk_semaphore(
            e,
            crate::word_as(r + OFFSET_24),
            0u32,
            1u32
        )
    );
    e.mem.set_u32(r + OFFSET_28, 0);
    e.mem.set_u32(r + FIELD_2C, 0);
    e.mem.set_u8(r + OFFSET_20, 0);
    e.mem.set_u32(r + OFFSET_18, RECORD);
    e.mem.set_u32(r, 0);
    this
}

// Typed from 00d2d380
pub fn hk_cpu_job_thread_pool_cinfo_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 0x003d_0900;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const VALUE_2: u32 = 0x8000_0000;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE: u32 = 0x010c_e7b0;
    const OFFSET_8: u32 = 8;
    let info = this.addr();
    e.mem.set_u32(info, 1);
    e.mem.set_u32(info + OFFSET_4, VALUE);
    e.mem.set_u32(info + FIELD_C, 0);
    e.mem.set_u32(info + OFFSET_10, 0);
    e.mem.set_u32(info + OFFSET_14, 0);
    e.mem.set_u32(info + OFFSET_18, VALUE_2);
    e.mem.set_u32(info + FIELD_1C, VTABLE);
    e.mem.set_u32(info + OFFSET_8, 0);
    this
}

// Typed from 00d2f220
pub fn hkpmoppagent_construct(e: &mut Engine, this: Ptr, value: u32) -> Ptr {
    const VTABLE_AGENT: u32 = 0x010c_e930;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_f980,
        crate::havok::bv_tree_agent::construct_agent(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    e.mem.set_u32(this.addr(), VTABLE_AGENT);
    this
}

// Typed from 00d33850
pub fn hkpconvexlistagent_update_machine_clear_and_destroy(e: &mut Engine, this: Ptr, word: u32) {
    const OFFSET_8: u32 = 8;
    const OFFSET_80: u32 = 0x80;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_84: u32 = 0x84;
    let this = this.addr();
    let owner = e.mem.u32(this + OFFSET_8);
    let key = e.mem.u32(this + OFFSET_80);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_42b0,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::hk_agent1n_machine_destroy(
            e,
            crate::word_as(this + OFFSET_30),
            crate::word_as(key),
            crate::word_as(owner),
            crate::word_as(word)
        )
    );
    e.mem.set_u32(this + OFFSET_30, 0);
    e.mem.set_u8(this + OFFSET_84, 1);
}

// Typed from 00d367b0
pub fn update(e: &mut Engine, object: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const VALUE: u32 = 0x00d3_65d0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_6fd0,
        crate::havok::data_containers::hk_list_agent3_initialize(e, crate::word_as(object))
    );
    e.mem.set_u32(object.addr() + FIELD_2C, VALUE);
}

// Typed from 00d368a0
pub fn hkp_list_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    const OFFSET_8: u32 = 8;
    const OFFSET_10: u32 = 0x10;
    let word = e.mem.u32(collector.addr() + OFFSET_8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_7250, crate::havok::box_contacts::hkpagentmachineutil_sdk::hkp_agent_machine_util_calc_1n_statistics(e,crate::word_as(this.addr() + OFFSET_10),crate::word_as(word),crate::word_as(collector)));
}

// Typed from 00d36920
pub fn hkp_shape_collection_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_47d0,
        crate::havok::collision_agents::hkpconvexlistagent_install_table_and_call_2(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d36990
pub fn hkp_shape_collection_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d3_4790,
        crate::havok::collision_agents::hkpconvexlistagent_install_table_and_call(
            e,
            crate::word_as(body_a),
            crate::word_as(body_b),
            crate::word_as(input),
            crate::word_as(collector)
        )
    );
}

// Typed from 00d36b20
pub fn hkplistagent_construct(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    third: Ptr,
    fourth: u32,
) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_8: u32 = 8;
    const LIST_AGENT_VTABLE: u32 = 0x010c_ed34;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me + OFFSET_8, fourth);
    e.mem.set_u32(me, LIST_AGENT_VTABLE);
    e.mem.set_u32(me + OFFSET_10, 0);
    e.mem.set_u32(me + OFFSET_14, 0);
    e.mem.set_u32(me + OFFSET_18, RECORD);
    let word = e.mem.u32(third.addr());
    e.mem.set_u32(me + FIELD_C, word);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_4430,
        crate::havok::packfile_agents::hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(
            e,
            crate::word_as(me + OFFSET_10)
        )
    );
    this
}

// Typed from 00d36bb0
pub fn hkplistagent_initialize(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d3_6b70;
    const OFFSET_4: u32 = 4;
    const VALUE_2: u32 = 0x00d3_4790;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 0x00d3_47d0;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00d3_4810;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_11: u32 = 0x11;
    let at = record.addr();
    e.mem.set_u32(at, VALUE);
    e.mem.set_u32(at + OFFSET_4, VALUE_2);
    e.mem.set_u32(at + OFFSET_8, VALUE_3);
    e.mem.set_u32(at + FIELD_C, VALUE_4);
    e.mem.set_u8(at + OFFSET_10, 0);
    e.mem.set_u8(at + OFFSET_11, 1);
}

// Typed from 00d36c30
pub fn hkplistagent_initialize_2(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d3_6be0;
    const OFFSET_4: u32 = 4;
    const VALUE_2: u32 = 0x00d4_3dc0;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 0x00d4_3960;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00d4_3b90;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_11: u32 = 0x11;
    let at = record.addr();
    e.mem.set_u32(at, VALUE);
    e.mem.set_u32(at + OFFSET_4, VALUE_2);
    e.mem.set_u32(at + OFFSET_8, VALUE_3);
    e.mem.set_u32(at + FIELD_C, VALUE_4);
    e.mem.set_u8(at + OFFSET_10, 1);
    e.mem.set_u8(at + OFFSET_11, 1);
}

// Typed from 00d3fce0
pub fn initialize(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d3_f620;
    const OFFSET_4: u32 = 4;
    const VALUE_2: u32 = 0x00d3_f6a0;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 0x00d3_fb20;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00da_f8e0;
    let r = record.addr();
    e.mem.set_u32(r, VALUE);
    e.mem.set_u32(r + OFFSET_4, VALUE_2);
    e.mem.set_u32(r + OFFSET_8, VALUE_3);
    e.mem.set_u32(r + FIELD_C, VALUE_4);
}

// Typed from 00d400f0
pub fn initialize_2(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d3_fdf0;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_2: u32 = 0x00d3_fe90;
    const OFFSET_28: u32 = 0x28;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 0x00d3_fe10;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00d3_fd60;
    const OFFSET_10: u32 = 0x10;
    const VALUE_5: u32 = 0x00d3_fda0;
    const OFFSET_14: u32 = 0x14;
    const VALUE_6: u32 = 0x00d3_fde0;
    const OFFSET_18: u32 = 0x18;
    const OFFSET_4: u32 = 4;
    const VALUE_7: u32 = 0x00d3_fe70;
    const OFFSET_30: u32 = 0x30;
    let r = record.addr();
    e.mem.set_u32(r, VALUE);
    e.mem.set_u32(r + FIELD_2C, VALUE_2);
    e.mem.set_u32(r + OFFSET_28, 0);
    e.mem.set_u32(r + OFFSET_8, VALUE_3);
    e.mem.set_u32(r + FIELD_C, VALUE_4);
    e.mem.set_u32(r + OFFSET_10, VALUE_5);
    e.mem.set_u32(r + OFFSET_14, VALUE_6);
    e.mem.set_u32(r + OFFSET_18, 0);
    e.mem.set_u32(r + OFFSET_4, VALUE_7);
    e.mem.set_u8(r + OFFSET_30, 0);
}

// Typed from 00d408e0
pub fn initialize_3(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d4_01d0;
    const OFFSET_4: u32 = 4;
    const VALUE_2: u32 = 0x00d4_06c0;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 0x00da_c450;
    const FIELD_C: u32 = 0xc;
    const VALUE_4: u32 = 0x00da_f8e0;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_11: u32 = 0x11;
    let r = record.addr();
    e.mem.set_u32(r, VALUE);
    e.mem.set_u32(r + OFFSET_4, VALUE_2);
    e.mem.set_u32(r + OFFSET_8, VALUE_3);
    e.mem.set_u32(r + FIELD_C, VALUE_4);
    e.mem.set_u8(r + OFFSET_10, 0);
    e.mem.set_u8(r + OFFSET_11, 0);
}

// Typed from 00d41ec0
pub fn initialize_4(e: &mut Engine, record: Ptr) {
    const VALUE: u32 = 0x00d4_18d0;
    const FIELD_2C: u32 = 0x2c;
    const VALUE_2: u32 = 0x00d4_1a30;
    const OFFSET_28: u32 = 0x28;
    const VALUE_3: u32 = 0x00d4_1930;
    const OFFSET_8: u32 = 8;
    const VALUE_4: u32 = 0x00d4_1860;
    const FIELD_C: u32 = 0xc;
    const VALUE_5: u32 = 0x00d4_17b0;
    const OFFSET_10: u32 = 0x10;
    const VALUE_6: u32 = 0x00d4_17f0;
    const OFFSET_14: u32 = 0x14;
    const VALUE_7: u32 = 0x00d4_1830;
    const OFFSET_4: u32 = 4;
    const VALUE_8: u32 = 0x00d4_18b0;
    const OFFSET_30: u32 = 0x30;
    let r = record.addr();
    e.mem.set_u32(r, VALUE);
    e.mem.set_u32(r + FIELD_2C, VALUE_2);
    e.mem.set_u32(r + OFFSET_28, VALUE_3);
    e.mem.set_u32(r + OFFSET_8, VALUE_4);
    e.mem.set_u32(r + FIELD_C, VALUE_5);
    e.mem.set_u32(r + OFFSET_10, VALUE_6);
    e.mem.set_u32(r + OFFSET_14, VALUE_7);
    e.mem.set_u32(r + OFFSET_4, VALUE_8);
    e.mem.set_u8(r + OFFSET_30, 1);
}

// Typed from 00d466e0
pub fn construct_array_stream_writer(e: &mut Engine, this: Ptr, track: u32, owns: u32) -> Ptr {
    const OFFSET_6: u32 = 6;
    const WRITER_VTABLE: u32 = 0x010c_f734;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let t = this.addr();
    e.mem.set_u16(t + OFFSET_6, 1);
    e.mem.set_u32(t, WRITER_VTABLE);
    e.mem.set_u32(t + OFFSET_10, owns);
    e.mem.set_u32(t + OFFSET_8, track);
    e.mem.set_u32(t + FIELD_C, 0);
    this
}

// Typed from 00d478e0
pub fn hk_type_info_registry_register_type_info(e: &mut Engine, this: Ptr, type_info: u32) {
    const OFFSET_8: u32 = 8;
    let name = e.mem.u32(type_info);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_74d0,
        crate::havok::strings_and_transforms::hkstringmap_native_data::hk_cached_hash_map_insert(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(name),
            crate::word_as(type_info)
        )
    );
}

// Typed from 00d47c40
pub fn hk_vtable_class_registry_get_class_from_virtual_instance(
    e: &mut Engine,
    this: Ptr,
    instance: u32,
) -> u32 {
    const OFFSET_8: u32 = 8;
    let vtable = e.mem.u32(instance);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this.addr() + OFFSET_8),crate::word_as(vtable),crate::word_as(0u32)); registers this.addr() + OFFSET_8, vtable, 0u32)
        .u32()
}

// Typed from 00d48300
pub fn hk_string_ptr_query_field_4(e: &mut Engine, this: Ptr, finishing: u32) -> Ptr {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.addr()),
            crate::word_as(finishing)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.addr() + OFFSET_4),
            crate::word_as(finishing)
        )
    );
    this
}

// Typed from 00d4c220
pub fn hkpphysicsdata_construct(e: &mut Engine, this: Ptr) {
    const OFFSET_6: u32 = 6;
    const PHYSICS_DATA_VTABLE: u32 = 0x010c_f9a4;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const RECORD: u32 = 0x8000_0000;
    const OFFSET_8: u32 = 8;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me, PHYSICS_DATA_VTABLE);
    e.mem.set_u32(me + FIELD_C, 0);
    e.mem.set_u32(me + OFFSET_10, 0);
    e.mem.set_u32(me + OFFSET_14, RECORD);
    e.mem.set_u32(me + OFFSET_8, 0);
}

// Typed from 00d4f8a0
pub fn prismatic_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_0: u32, info: Ptr) {
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 8;
    const VALUE_2: u32 = 0x48;
    e.mem.set_u32(info.addr() + OFFSET_4, VALUE);
    e.mem.set_u32(info.addr(), VALUE_2);
}

// Typed from 00d4ff60
pub fn hkpprismaticconstraintdata_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u16 = 2;
    const OFFSET_90: u32 = 0x90;
    const VALUE_2: u16 = 0xb;
    const OFFSET_92: u32 = 0x92;
    const OFFSET_94: u32 = 0x94;
    const OFFSET_96: u32 = 0x96;
    const FIELD_A2: u32 = 0xa2;
    const FIELD_A0: u32 = 0xa0;
    const VALUE_3: u16 = 0xa;
    const FIELD_A8: u32 = 0xa8;
    const VALUE_4: u16 = 0xd;
    const FIELD_AC: u32 = 0xac;
    const VALUE_5: u16 = 7;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B4: u32 = 0xb4;
    const VALUE_6: u16 = 9;
    let atoms = this.addr();
    e.mem.set_u16(atoms, VALUE);
    e.mem.set_u16(atoms + OFFSET_90, VALUE_2);
    e.mem.set_u8(atoms + OFFSET_92, 1);
    e.mem.set_u16(atoms + OFFSET_94, 0);
    e.mem.set_u16(atoms + OFFSET_96, 0);
    e.mem.set_u8(atoms + FIELD_A2, 1);
    e.mem.set_u16(atoms + FIELD_A0, VALUE_3);
    e.mem.set_u16(atoms + FIELD_A8, VALUE_4);
    e.mem.set_u16(atoms + FIELD_AC, VALUE_5);
    e.mem.set_u16(atoms + FIELD_B0, VALUE_5);
    e.mem.set_u16(atoms + FIELD_B4, VALUE_6);
    this
}

// Typed from 00d503a0
pub fn get_runtime_info(e: &mut Engine, this: Ptr, _unused: u32, info: Ptr) {
    const OFFSET_20: u32 = 0x20;
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 8;
    let rows = e.mem.u32(this.addr() + OFFSET_20);
    e.mem.set_u32(info.addr() + OFFSET_4, rows);
    e.mem.set_u32(info.addr(), rows.wrapping_mul(VALUE));
}

// Typed from 00d52f30
pub fn hkp_hinge_limits_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    info: Ptr,
) {
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 3;
    const VALUE_2: u32 = 0x1c;
    e.mem.set_u32(info.addr() + OFFSET_4, VALUE);
    e.mem.set_u32(info.addr(), VALUE_2);
}

// Typed from 00d544f0
pub fn hkpmoppbvtreeshape_construct(e: &mut Engine, this: Ptr, child: Ptr, code: Ptr) -> Ptr {
    const ARGUMENT_2: u32 = 0xa;
    const VTABLE_MOPP_SHAPE: u32 = 0x010d_0dac;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_CONTAINER: u32 = 0x010c_6fd0;
    const OFFSET_34: u32 = 0x34;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_4490,
        crate::havok::collision_agents::hkpmoppbvtreeshape_construct(
            e,
            crate::word_as(this),
            crate::word_as(ARGUMENT_2),
            crate::word_as(code)
        )
    );
    e.mem.set_u32(me, VTABLE_MOPP_SHAPE);
    e.mem.set_u32(me + OFFSET_30, VTABLE_CONTAINER);
    e.mem.set_u32(me + OFFSET_34, child.addr());
    e.call(0x00c9_0510, &args![child]);
    this
}

// Typed from 00d5e940
pub fn hksolverallocator_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010d_1110;
    const OFFSET_124: u32 = 0x124;
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.call(0x00fd_f058, &args![base + OFFSET_124]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::install_vtable_2(e, crate::word_as(this))
    );
}

// Typed from 00d5ed80
pub fn invoke(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32, fourth: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d5_ecc0,
        crate::havok::serialization_and_statistics::hksolverallocator_callback::allocator(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32),
            crate::word_as(third),
            crate::word_as(fourth)
        )
    );
}

// Typed from 00d5fb70
pub fn hk_free_list_allocator_set_memory_soft_limit(e: &mut Engine, this: Ptr, limit: u32) {
    const OFFSET_4: u32 = 4;
    const FIELD_A94: u32 = 0xa94;
    let section = this.addr() + OFFSET_4;
    e.call(0x00fd_f05c, &args![section]);
    e.mem.set_u32(this.addr() + FIELD_A94, limit);
    e.call(0x00fd_f100, &args![section]);
}

// Typed from 00d60590
pub fn hk_oarchive_destructor(e: &mut Engine, this: Ptr) {
    const OFFSET_8: u32 = 8;
    const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
    const BASE_VTABLE: u32 = 0x0102_e388;
    let writer = e.mem.u32(this.addr() + OFFSET_8);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.call(0x00c9_05b0, &args![writer]);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00d60830
pub fn hk_oarchive_constructor(e: &mut Engine, this: Ptr, writer: Ptr, swap: u8) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, writer.addr());
    e.mem.set_u8(this.addr() + FIELD_C, swap);
    e.call(0x00c9_0510, &args![writer]);
    this
}

// Typed from 00d60b90
pub fn hkp_world_viewer_base_get_consumable_commands(
    e: &mut Engine,
    _this: Ptr,
    first: u32,
    second: u32,
) {
    e.mem.set_u32(first, 0);
    e.mem.set_u32(second, 0);
}

// Typed from 00d60bf0
pub fn hkserverprocesshandler_install_table(e: &mut Engine, _this: u32, commands: u32, count: u32) {
    const CONSUMED_COMMANDS: u32 = 0x011b_5d38;
    const VALUE: u32 = 2;
    e.mem.set_u32(commands, CONSUMED_COMMANDS);
    e.mem.set_u32(count, VALUE);
}

// Typed from 00d60d10
pub fn hk_process_handler_query_oarchive_write_32(e: &mut Engine, this: u32, value: u32) -> u32 {
    const OFFSET_10: u32 = 0x10;
    const ARGUMENT_2: u32 = 5;
    const ARGUMENT_2_2: u32 = 0xc1;
    let archive = e.mem.u32(this + OFFSET_10);
    typed_call!(
        crate::havok::FAMILY,
        0x00d6_0940,
        crate::havok::display_streams::hk_oarchive_write32(
            e,
            crate::word_as(archive),
            crate::word_as(ARGUMENT_2)
        )
    );
    let archive = e.mem.u32(this + OFFSET_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_05d0,
        crate::havok::memory_and_packfiles::hkoarchive_callback::writes_the_low_byte(
            e,
            crate::word_as(archive),
            crate::word_as(ARGUMENT_2_2)
        )
    );
    let archive = e.mem.u32(this + OFFSET_10);
    typed_call!(
        crate::havok::FAMILY,
        0x00d6_0940,
        crate::havok::display_streams::hk_oarchive_write32(
            e,
            crate::word_as(archive),
            crate::word_as(value)
        )
    );
    0u32
}

// Typed from 00d61420
pub fn hk_process_register_util_register_all_common_processes(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_cbc0,
        crate::havok::methods::hk_debug_display_process_register_process(e)
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_c1a0,
        crate::havok::lifecycle::hk_statistics_process_register_process(e)
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_b750, crate::havok::methods::hk_inspect_process_register_process(e); registers ).u32()
}

// Typed from 00d62ef0
pub fn hkp_world_viewer_base_construct(e: &mut Engine, this: Ptr, contexts: Ptr, flag: u8) -> Ptr {
    const VTABLE_VIEWER: u32 = 0x010d_1720;
    const OFFSET_8: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_1700;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_FILTER: u32 = 0x010d_16f0;
    const OFFSET_28: u32 = 0x28;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts)
        )
    );
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(OFFSET_8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(OFFSET_20), VTABLE_FILTER);
    e.mem.set_u8(at.wrapping_add(OFFSET_28), flag);
    this
}

// Typed from 00d62fe0
pub fn hkp_world_viewer_base_destruct(e: &mut Engine, this: Ptr) -> u32 {
    const VTABLE_VIEWER: u32 = 0x010d_1720;
    const OFFSET_8: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_1700;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_FILTER: u32 = 0x010d_16f0;
    let at = this.addr();
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(OFFSET_8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(OFFSET_20), VTABLE_FILTER);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_cc60, crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00d63280
pub fn hkp_world_memory_viewer_construct(
    e: &mut Engine,
    this: Ptr,
    collector_arg: u32,
    process_contexts: Ptr,
) -> Ptr {
    const VTABLE_PRIMARY: u32 = 0x010d_1794;
    const OFFSET_8: u32 = 8;
    const VTABLE_SECONDARY: u32 = 0x010d_1774;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_STREAM: u32 = 0x010d_1764;
    const OFFSET_28: u32 = 0x28;
    const COLLECTOR_LIMIT: u32 = 0x0007_a120;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(process_contexts)
        )
    );
    e.mem.set_u32(me, VTABLE_PRIMARY);
    e.mem.set_u32(me + OFFSET_8, VTABLE_SECONDARY);
    e.mem.set_u32(me + OFFSET_20, VTABLE_STREAM);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_f170, crate::havok::streams_and_strings::hkstreamstatisticscollector_scene::hk_stream_statistics_collector_hk_stream_statistics_collector(e,crate::word_as(me + OFFSET_28),crate::word_as(collector_arg),crate::word_as(COLLECTOR_LIMIT)));
    this
}

// Typed from 00d63340
pub fn hkpworldmemoryviewer_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE_PRIMARY: u32 = 0x010d_1794;
    const OFFSET_8: u32 = 8;
    const VTABLE_SECONDARY: u32 = 0x010d_1774;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_STREAM: u32 = 0x010d_1764;
    const OFFSET_28: u32 = 0x28;
    let me = this.addr();
    e.mem.set_u32(me, VTABLE_PRIMARY);
    e.mem.set_u32(me + OFFSET_8, VTABLE_SECONDARY);
    e.mem.set_u32(me + OFFSET_20, VTABLE_STREAM);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_f240,
        crate::havok::components::hk_stream_statistics_collector_dtor(
            e,
            crate::word_as(me + OFFSET_28)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this))
    );
}

// Typed from 00d63400
pub fn hkp_world_memory_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010d_1750;
    const PROCESS_CREATE: u32 = 0x00d6_32c0;
    const PROCESS_ID: u32 = 0x0126_8fc8;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATE)); registers factory, PROCESS_NAME, PROCESS_CREATE)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d63c50
pub fn hkp_world_viewer_base_construct_2(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const BASE_VTABLE_28: u32 = 0x010c_b1d4;
    const FIELD_2C: u32 = 0x2c;
    const BASE_VTABLE_2C: u32 = 0x010c_cf7c;
    const VIEWER_VTABLE: u32 = 0x010d_1854;
    const OFFSET_8: u32 = 8;
    const VIEWER_VTABLE_8: u32 = 0x010d_1834;
    const OFFSET_20: u32 = 0x20;
    const VIEWER_VTABLE_20: u32 = 0x010d_1824;
    const VIEWER_VTABLE_28: u32 = 0x010d_1814;
    const VIEWER_VTABLE_2C: u32 = 0x010d_1804;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const RECORD: u32 = 0x8000_0000;
    let t = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(t),
            crate::word_as(world)
        )
    );
    e.mem.set_u32(t + OFFSET_28, BASE_VTABLE_28);
    e.mem.set_u32(t + FIELD_2C, BASE_VTABLE_2C);
    e.mem.set_u32(t, VIEWER_VTABLE);
    e.mem.set_u32(t + OFFSET_8, VIEWER_VTABLE_8);
    e.mem.set_u32(t + OFFSET_20, VIEWER_VTABLE_20);
    e.mem.set_u32(t + OFFSET_28, VIEWER_VTABLE_28);
    e.mem.set_u32(t + FIELD_2C, VIEWER_VTABLE_2C);
    e.mem.set_u32(t + OFFSET_30, 0);
    e.mem.set_u32(t + OFFSET_34, 0);
    e.mem.set_u32(t + OFFSET_38, RECORD);
    this
}

// Typed from 00d64260
pub fn hkpswepttransformdisplayviewer_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const VTABLE: u32 = 0x0102_f13c;
    const FIELD_2C: u32 = 0x2c;
    const VTABLE_2: u32 = 0x010c_cf7c;
    const VTABLE_3: u32 = 0x010d_1918;
    const OFFSET_8: u32 = 8;
    const VTABLE_4: u32 = 0x010d_18f8;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_5: u32 = 0x010d_18e8;
    const VTABLE_6: u32 = 0x010d_18cc;
    const VTABLE_7: u32 = 0x010d_18bc;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const RECORD: u32 = 0x8000_0000;
    let object = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(world)
        )
    );
    e.mem.set_u32(object + OFFSET_28, VTABLE);
    e.mem.set_u32(object + FIELD_2C, VTABLE_2);
    e.mem.set_u32(object, VTABLE_3);
    e.mem.set_u32(object + OFFSET_8, VTABLE_4);
    e.mem.set_u32(object + OFFSET_20, VTABLE_5);
    e.mem.set_u32(object + OFFSET_28, VTABLE_6);
    e.mem.set_u32(object + FIELD_2C, VTABLE_7);
    e.mem.set_u32(object + OFFSET_30, 0);
    e.mem.set_u32(object + OFFSET_34, 0);
    e.mem.set_u32(object + OFFSET_38, RECORD);
    this
}

// Typed from 00d64630
pub fn hkp_swept_transform_display_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const PROCESS_NAME: u32 = 0x010d_1880;
    const PROCESS_CREATOR: u32 = 0x00d6_45f0;
    const DISPLAY_TAG: u32 = 0x0126_8fd0;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(PROCESS_NAME),crate::word_as(PROCESS_CREATOR)); registers factory, PROCESS_NAME, PROCESS_CREATOR)
        .u32();
    e.mem.set_u32(DISPLAY_TAG, id);
}

// Typed from 00d66430
pub fn hkp_phantom_display_viewer_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
    const FIELD_2C: u32 = 0x2c;
    const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
    const VTABLE_VIEWER: u32 = 0x010d_1bdc;
    const OFFSET_8: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_1bbc;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_FILTER: u32 = 0x010d_1bac;
    const VTABLE_PHANTOM_LISTENER: u32 = 0x010d_1b94;
    const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1b84;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const RECORD: u32 = 0x8000_0000;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts)
        )
    );
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), PHANTOM_LISTENER_BASE_VTABLE);
    e.mem.set_u32(
        at.wrapping_add(FIELD_2C),
        POST_SIMULATION_LISTENER_BASE_VTABLE,
    );
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(OFFSET_8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(OFFSET_20), VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), VTABLE_PHANTOM_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(FIELD_2C), VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(at.wrapping_add(OFFSET_30), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_34), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_38), RECORD);
    this
}

// Typed from 00d66bd0
pub fn hkp_mouse_picking_viewer_install_table(e: &mut Engine, _this: Ptr, first: Ptr, second: Ptr) {
    const VTABLE: u32 = 0x011b_5ff0;
    const VALUE: u32 = 3;
    e.mem.set_u32(first.addr(), VTABLE);
    e.mem.set_u32(second.addr(), VALUE);
}

// Typed from 00d66c90
pub fn hkp_mouse_picking_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const VIEWER_NAME: u32 = 0x010d_1ca0;
    const VIEWER_CREATOR: u32 = 0x00d6_6c50;
    const PROCESS_ID: u32 = 0x0126_8ff8;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(VIEWER_NAME),crate::word_as(VIEWER_CREATOR)); registers factory, VIEWER_NAME, VIEWER_CREATOR)
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}

// Typed from 00d671f0
pub fn hkp_rigid_body_inertia_viewer_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
    const FIELD_2C: u32 = 0x2c;
    const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
    const INERTIA_VTABLE_VIEWER: u32 = 0x010d_1d80;
    const OFFSET_8: u32 = 8;
    const INERTIA_VTABLE_PROCESS: u32 = 0x010d_1d60;
    const OFFSET_20: u32 = 0x20;
    const INERTIA_VTABLE_FILTER: u32 = 0x010d_1d50;
    const INERTIA_VTABLE_ENTITY_LISTENER: u32 = 0x010d_1d34;
    const INERTIA_VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1d24;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_3C: u32 = 0x3c;
    const OFFSET_40: u32 = 0x40;
    const OFFSET_44: u32 = 0x44;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts)
        )
    );
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), ENTITY_LISTENER_BASE_VTABLE);
    e.mem.set_u32(
        at.wrapping_add(FIELD_2C),
        POST_SIMULATION_LISTENER_BASE_VTABLE,
    );
    e.mem.set_u32(at, INERTIA_VTABLE_VIEWER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_8), INERTIA_VTABLE_PROCESS);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_20), INERTIA_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), INERTIA_VTABLE_ENTITY_LISTENER);
    e.mem.set_u32(
        at.wrapping_add(FIELD_2C),
        INERTIA_VTABLE_POST_SIMULATION_LISTENER,
    );
    e.mem.set_u32(at.wrapping_add(OFFSET_30), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_34), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_38), RECORD);
    e.mem.set_u32(at.wrapping_add(FIELD_3C), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_40), 0);
    e.mem.set_u32(at.wrapping_add(OFFSET_44), RECORD);
    this
}

// Typed from 00d67e10
pub fn hkp_toi_count_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const ARGUMENT_2: u32 = 0x010d_1de0;
    const ARGUMENT_3: u32 = 0x00d6_7d60;
    const PROCESS_TAG: u32 = 0x0126_9000;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(ARGUMENT_2),crate::word_as(ARGUMENT_3)); registers factory, ARGUMENT_2, ARGUMENT_3)
        .u32();
    e.mem.set_u32(PROCESS_TAG, id);
}

// Typed from 00d682d0
pub fn hkp_toi_contact_point_viewer_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const VTABLE: u32 = 0x0104_dd7c;
    const VTABLE_2: u32 = 0x010d_1f0c;
    const OFFSET_8: u32 = 8;
    const VTABLE_3: u32 = 0x010d_1eec;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_4: u32 = 0x010d_1edc;
    const VTABLE_5: u32 = 0x010d_1ebc;
    let object = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(this),
            crate::word_as(world)
        )
    );
    e.mem.set_u32(object + OFFSET_28, VTABLE);
    e.mem.set_u32(object, VTABLE_2);
    e.mem.set_u32(object + OFFSET_8, VTABLE_3);
    e.mem.set_u32(object + OFFSET_20, VTABLE_4);
    e.mem.set_u32(object + OFFSET_28, VTABLE_5);
    this
}

// Typed from 00d686f0
pub fn hkp_toi_contact_point_viewer_register_viewer(e: &mut Engine) {
    const PROCESS_FACTORY: u32 = 0x0126_9cd0;
    const ARGUMENT_2: u32 = 0x010d_1ea0;
    const ARGUMENT_3: u32 = 0x00d6_86b0;
    const PROCESS_TAG: u32 = 0x0126_9004;
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(factory),crate::word_as(ARGUMENT_2),crate::word_as(ARGUMENT_3)); registers factory, ARGUMENT_2, ARGUMENT_3)
        .u32();
    e.mem.set_u32(PROCESS_TAG, id);
}

// Typed from 00d68770
pub fn hkp_inactive_contact_point_viewer_construct(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
) -> Ptr {
    const ARGUMENT_3: u32 = 0xff00_8000;
    const INACTIVE_VTABLE_VIEWER: u32 = 0x010d_1fb0;
    const OFFSET_8: u32 = 8;
    const INACTIVE_VTABLE_PROCESS: u32 = 0x010d_1f90;
    const OFFSET_20: u32 = 0x20;
    const INACTIVE_VTABLE_FILTER: u32 = 0x010d_1f80;
    const OFFSET_28: u32 = 0x28;
    const INACTIVE_VTABLE_LISTENER: u32 = 0x010d_1f70;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_29b0,
        crate::havok::lifecycle::hkp_contact_point_viewer_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(at, INACTIVE_VTABLE_VIEWER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_8), INACTIVE_VTABLE_PROCESS);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_20), INACTIVE_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), INACTIVE_VTABLE_LISTENER);
    this
}

// Typed from 00d68840
pub fn hkp_active_contact_point_viewer_construct(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    const ARGUMENT_3: u32 = 0xff00_00ff;
    const ACTIVE_VTABLE_VIEWER: u32 = 0x010d_203c;
    const OFFSET_8: u32 = 8;
    const ACTIVE_VTABLE_PROCESS: u32 = 0x010d_201c;
    const OFFSET_20: u32 = 0x20;
    const ACTIVE_VTABLE_FILTER: u32 = 0x010d_200c;
    const OFFSET_28: u32 = 0x28;
    const ACTIVE_VTABLE_LISTENER: u32 = 0x010d_1ffc;
    let at = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_29b0,
        crate::havok::lifecycle::hkp_contact_point_viewer_construct(
            e,
            crate::word_as(this),
            crate::word_as(contexts),
            crate::word_as(ARGUMENT_3)
        )
    );
    e.mem.set_u32(at, ACTIVE_VTABLE_VIEWER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_8), ACTIVE_VTABLE_PROCESS);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_20), ACTIVE_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(OFFSET_28), ACTIVE_VTABLE_LISTENER);
    this
}

// Typed from 00d688d0
pub fn hkp_active_contact_point_viewer_register_viewer(e: &mut Engine) {
    const REGISTRY: u32 = 0x0126_9cd0;
    const VIEWER_TAG: u32 = 0x010d_1fe0;
    const VIEWER_CREATE: u32 = 0x00d6_8890;
    const VIEWER_ID: u32 = 0x0126_900c;
    let registry = e.mem.u32(REGISTRY);
    let id = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(registry),crate::word_as(VIEWER_TAG),crate::word_as(VIEWER_CREATE)); registers registry, VIEWER_TAG, VIEWER_CREATE)
        .u32();
    e.mem.set_u32(VIEWER_ID, id);
}

// Typed from 00d69a20
pub fn construct_one_geometry_drawer(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD_D0: u32 = 0xd0;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_4470,
        crate::havok::methods::hkp_constraint_viewer_construct(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00de_4a80, crate::havok::display_construction_helpers::support_101_the_default_constructor_zeroes_the_parameters_sdk::the_default_constructor_zeroes_the_parameters(e,crate::word_as(this.addr() + FIELD_D0)));
    this
}

// Typed from 00d72090
pub fn hk_simple_contact_constraint_data_add_a_little_surface_viscosity(e: &mut Engine, data: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_14: u32 = 0x14;
    const FIELD_1C: u32 = 0x1c;
    let base = data.addr();
    e.mem.set_f32(base + FIELD_C, 0.0);
    e.mem.set_f32(base + OFFSET_14, 0.0);
    e.mem.set_f32(base + FIELD_1C, 0.0);
}

// Typed from 00d733e0
pub fn construct_9(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr().wrapping_add(OFFSET_4), 0);
    e.mem.set_u8(this.addr().wrapping_add(OFFSET_8), 1);
    this
}

// Typed from 00d873b0
pub fn hkclassmemberaccessor_initialize_field_4(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), first);
    e.mem.set_u32(this.addr() + OFFSET_4, second);
    this
}

// Typed from 00d873d0
pub fn hk_class_accessor_construct(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    let first = e.mem.u32(source.addr());
    e.mem.set_u32(this.addr(), first);
    let second = e.mem.u32(source.addr() + OFFSET_4);
    e.mem.set_u32(this.addr() + OFFSET_4, second);
    this
}

// Typed from 00d873f0
pub fn hk_class_member_query_member_get_struct_class(
    e: &mut Engine,
    this: u32,
    destination: u32,
) -> u32 {
    const OFFSET_4: u32 = 4;
    let member = e.mem.u32(this + OFFSET_4);
    let class = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_6910,
        crate::havok::fields::hk_class_member_get_struct_class(e, crate::word_as(member))
    );
    let first = e.mem.u32(this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_73b0,
        crate::havok::lifecycle::hkclassmemberaccessor_initialize_field_4(
            e,
            crate::word_as(destination),
            crate::word_as(first),
            crate::word_as(class)
        )
    );
    destination
}

// Typed from 00d87bf0
pub fn hkpconstraintcollisionfilter_destruct(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x010d_3d18;
    const OFFSET_8: u32 = 8;
    const VTABLE_2: u32 = 0x010d_3d0c;
    const FIELD_C: u32 = 0xc;
    const VTABLE_3: u32 = 0x010d_3cf8;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_4: u32 = 0x010d_3cec;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_5: u32 = 0x010d_3ce0;
    const OFFSET_40: u32 = 0x40;
    const VTABLE_6: u32 = 0x010c_b1e4;
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + OFFSET_8, VTABLE_2);
    e.mem.set_u32(at + FIELD_C, VTABLE_3);
    e.mem.set_u32(at + OFFSET_10, VTABLE_4);
    e.mem.set_u32(at + OFFSET_14, VTABLE_5);
    e.mem.set_u32(at + OFFSET_40, VTABLE_6);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00de_f160,
        crate::havok::allocator_tables::hkppaircollisionfilter_destruct(e, this)
    );
}

// Typed from 00d921c0
pub fn hkpsolver_get(e: &mut Engine, destination: u32, source: u32) -> u32 {
    let value = e.mem.u8(source);
    e.mem.set_u8(destination, value);
    destination
}

// Typed from 00d927d0
pub fn hkp_simple_contact_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    info: Ptr,
) -> Ptr {
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(info.addr(), 0);
    e.mem.set_u32(info.addr() + OFFSET_4, 0);
    info
}

// Typed from 00d93310
pub fn hkpcpuagentsectorjob_initialize(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u32 = 0x10;
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const VALUE_2: u32 = 0x100;
    let me = this.addr();
    e.mem.set_u32(me, VALUE);
    e.mem.set_u32(me + OFFSET_4, 0);
    e.mem.set_u32(me + OFFSET_8, VALUE_2);
    this
}

// Typed from 00d97010
pub fn hkp3_axis_sweep_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010d_3f7c;
    const OFFSET_8: u32 = 8;
    const RECORD: u32 = 0xffff_fff1;
    const FIELD_C: u32 = 0xc;
    const VALUE_2: u16 = 0x8000;
    const OFFSET_10: u32 = 0x10;
    let this = this.addr();
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this + OFFSET_8, RECORD);
    e.mem.set_u16(this + FIELD_C, VALUE_2);
    e.mem.set_u32(this + OFFSET_10, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6d20,
        crate::havok::methods::set_offset(e, crate::word_as(this + OFFSET_8))
    );
    Ptr::<()>::new(this)
}

// Typed from 00d97050
pub fn hkp_broad_phase_lock_implementation(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    let section = e.mem.u32(this.addr() + OFFSET_10);
    e.call(0x00fd_f05c, &args![section]);
}

// Typed from 00d97060
pub fn hkp_broad_phase_unlock_implementation(e: &mut Engine, this: Ptr) {
    const OFFSET_10: u32 = 0x10;
    let section = e.mem.u32(this.addr() + OFFSET_10);
    e.call(0x00fd_f100, &args![section]);
}

// Typed from 00d9be20
pub fn hkaabbtree_initialize_field_4(e: &mut Engine, this: Ptr) {
    const OFFSET_4: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_10, 0);
}

// Typed from 00d9fb90
pub fn hkpdefaulttoiresourcemgr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010d_4310;
    const FIELD_C: u32 = 0xc;
    const START_SIZE: u32 = 0x0002_0000;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + FIELD_C, START_SIZE);
    this
}

// Typed from 00da2b90
pub fn hk_stack_tracer_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const STACK_TRACER_VTABLE: u32 = 0x010d_4de4;
    const OFFSET_8: u32 = 8;
    const STACK_TRACER_LOADER_STATE: u32 = 0x0126_9a9c;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base, STACK_TRACER_VTABLE);
    e.mem.set_u32(base + OFFSET_8, STACK_TRACER_LOADER_STATE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00da_2840, crate::havok::counted_block_helpers::support_97_a_directory_is_listed_with_files_timed_in_seconds_and_dots_skipped_sdk::the_library_is_loaded_and_its_entry_points_stored_in_order(e,crate::word_as(STACK_TRACER_LOADER_STATE)));
    this
}

// Typed from 00da3400
pub fn hk_cpu_mopp_aabb_query_job_update_job_type_register(e: &mut Engine, queue: u32) {
    const GLOBAL: u32 = 0x0126_9afc;
    const VALUE: u32 = 0x00df_79d0;
    const GLOBAL_2: u32 = 0x0126_9b00;
    const VALUE_2: u32 = 0x00df_7340;
    const GLOBAL_3: u32 = 0x0126_9af0;
    const VALUE_3: u32 = 0x00df_7010;
    const GLOBAL_4: u32 = 0x0126_9af4;
    const VALUE_4: u32 = 0x00df_6f80;
    const GLOBAL_5: u32 = 0x0126_9af8;
    const VALUE_5: u32 = 0x00df_6b50;
    const GLOBAL_6: u32 = 0x0126_9b04;
    const VALUE_6: u32 = 0x00df_6950;
    const GLOBAL_7: u32 = 0x0126_9b08;
    const VALUE_7: u32 = 0x00df_6850;
    const ARGUMENT_2: u32 = 2;
    const ARGUMENT_3: u32 = 0x0126_9af0;
    const ARGUMENT_4: u32 = 7;
    const ARGUMENT_5: u32 = 0x00df_7ad0;
    const ARGUMENT_6: u32 = 0x00df_7a90;
    e.mem.set_u32(GLOBAL, VALUE);
    e.mem.set_u32(GLOBAL_2, VALUE_2);
    e.mem.set_u32(GLOBAL_3, VALUE_3);
    e.mem.set_u32(GLOBAL_4, VALUE_4);
    e.mem.set_u32(GLOBAL_5, VALUE_5);
    e.mem.set_u32(GLOBAL_6, VALUE_6);
    e.mem.set_u32(GLOBAL_7, VALUE_7);
    typed_call!(
        super::FAMILY,
        0x00d0_44c0,
        super::object_patches::initialize_job_type(
            e,
            Ptr::new(queue),
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5,
            ARGUMENT_6
        )
    );
}

// Typed from 00da3480
pub fn hk_cpu_shape_ray_cast_job_update_job_type_register(e: &mut Engine, queue: u32) {
    const GLOBAL: u32 = 0x0126_9ad0;
    const VALUE: u32 = 0x00df_94b0;
    const GLOBAL_2: u32 = 0x0126_9ad4;
    const VALUE_2: u32 = 0x00df_8df0;
    const GLOBAL_3: u32 = 0x0126_9ad8;
    const VALUE_3: u32 = 0x00df_7d60;
    const GLOBAL_4: u32 = 0x0126_9adc;
    const VALUE_4: u32 = 0x00df_7e20;
    const GLOBAL_5: u32 = 0x0126_9ae0;
    const VALUE_5: u32 = 0x00df_8440;
    const GLOBAL_6: u32 = 0x0126_9ae4;
    const VALUE_6: u32 = 0x00df_8800;
    const GLOBAL_7: u32 = 0x0126_9ae8;
    const VALUE_7: u32 = 0x00df_8570;
    const GLOBAL_8: u32 = 0x0126_9aec;
    const VALUE_8: u32 = 0x00df_7c00;
    const ARGUMENT_2: u32 = 3;
    const ARGUMENT_3: u32 = 0x0126_9ad0;
    const ARGUMENT_4: u32 = 8;
    const ARGUMENT_5: u32 = 0x00df_9880;
    const ARGUMENT_6: u32 = 0x00df_9920;
    e.mem.set_u32(GLOBAL, VALUE);
    e.mem.set_u32(GLOBAL_2, VALUE_2);
    e.mem.set_u32(GLOBAL_3, VALUE_3);
    e.mem.set_u32(GLOBAL_4, VALUE_4);
    e.mem.set_u32(GLOBAL_5, VALUE_5);
    e.mem.set_u32(GLOBAL_6, VALUE_6);
    e.mem.set_u32(GLOBAL_7, VALUE_7);
    e.mem.set_u32(GLOBAL_8, VALUE_8);
    typed_call!(
        super::FAMILY,
        0x00d0_44c0,
        super::object_patches::initialize_job_type(
            e,
            Ptr::new(queue),
            ARGUMENT_2,
            ARGUMENT_3,
            ARGUMENT_4,
            ARGUMENT_5,
            ARGUMENT_6
        )
    );
}

// Typed from 00dacbd0
pub fn hkp_gskf_agent_construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    const GSKF_AGENT_VTABLE: u32 = 0x010d_5224;
    const OFFSET_30: u32 = 0x30;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00da_bf10,
        crate::havok::gsk_contacts::hkpgskbaseagent_sdk::hkp_gsk_base_agent_hkp_gsk_base_agent(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third)
        )
    );
    e.mem.set_u32(this.addr(), GSKF_AGENT_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_30, 0);
    this
}

// Typed from 00dacc70
pub fn hkpgskfagent_initialize_create_agent_function(e: &mut Engine, entry: Ptr) {
    const CREATE_AGENT_FUNCTION: u32 = 0x00da_cc00;
    const OFFSET_4: u32 = 4;
    const STATIC_GET_PENETRATIONS: u32 = 0x00da_c2b0;
    const OFFSET_8: u32 = 8;
    const STATIC_GET_CLOSEST_POINTS: u32 = 0x00da_c450;
    const FIELD_C: u32 = 0xc;
    const STATIC_LINEAR_CAST: u32 = 0x00da_f8e0;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_11: u32 = 0x11;
    let entry = entry.addr();
    e.mem.set_u32(entry, CREATE_AGENT_FUNCTION);
    e.mem.set_u32(entry + OFFSET_4, STATIC_GET_PENETRATIONS);
    e.mem.set_u32(entry + OFFSET_8, STATIC_GET_CLOSEST_POINTS);
    e.mem.set_u32(entry + FIELD_C, STATIC_LINEAR_CAST);
    e.mem.set_u8(entry + OFFSET_10, 0);
    e.mem.set_u8(entry + OFFSET_11, 0);
}

// Typed from 00db7ab0
pub fn hk_referenced_object_construct_3(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ptr {
    const OFFSET_6: u32 = 6;
    const FIELD_C: u32 = 0xc;
    const VTABLE: u32 = 0x010d_6014;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_8: u32 = 8;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr() + FIELD_C, first);
    e.mem.set_u32(this.addr(), VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_10, second);
    e.mem.set_u32(this.addr() + OFFSET_14, 1);
    e.mem.set_u32(this.addr() + OFFSET_8, third);
    this
}

// Typed from 00db7c90
pub fn hkversionpatchmanager_query_uid_version(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u32 {
    const OFFSET_8: u32 = 8;
    let cache = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_7c70,
        crate::havok::fields::return_self_5(
            e,
            crate::word_as(cache),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

// Typed from 00db7d40
pub fn hkversionpatchmanager_query_uid_class_name(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> u32 {
    const OFFSET_8: u32 = 8;
    let cache = e.mem.u32(this.addr() + OFFSET_8);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00db_7cf0,
        crate::havok::components::get_offset_2(
            e,
            crate::word_as(cache),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

// Typed from 00dbc6e0
pub fn destroy_binary_packfile_writer(e: &mut Engine, this: Ptr) {
    const WRITER_VTABLE: u32 = 0x010d_65bc;
    e.mem.set_u32(this.addr(), WRITER_VTABLE);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00db_df60, crate::havok::packfile_agents::hkpackfilewriter_dispatch::destruct_tears_down_every_member_in_order(e,crate::word_as(this)));
}

// Typed from 00dc1040
pub fn hkversionutil_construct(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    const PACKFILE_COPIER_VTABLE: u32 = 0x010d_6acc;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e0_3120,
        crate::havok::memory_and_packfiles::hkobjectcopier_scene::constructor_and_destructor(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(0u32)
        )
    );
    e.mem.set_u32(this.addr(), PACKFILE_COPIER_VTABLE);
    this
}

// Typed from 00dc1680
pub fn hk_structure_layout_hk_structure_layout_ov2(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let rules = e.mem.u32(other.addr());
    e.mem.set_u32(this.addr(), rules);
    this
}

// Typed from 00dc5d30
pub fn tagfile_reader_construct(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const TAGFILE_READER_VTABLE: u32 = 0x010d_6ce8;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, TAGFILE_READER_VTABLE);
    this
}

// Typed from 00dcc130
pub fn hk_istream_construct(e: &mut Engine, this: u32, reader: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const ISTREAM_VTABLE: u32 = 0x010d_7540;
    const OFFSET_8: u32 = 8;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, ISTREAM_VTABLE);
    e.mem.set_u32(this + OFFSET_8, reader);
    e.call(0x00c9_0510, &args![reader]);
    this
}

// Typed from 00dd51a0
pub fn hkpmoppcompiler_construct(e: &mut Engine, this: Ptr, settings: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE_SETTINGS: u32 = 0x010d_7ba8;
    const OFFSET_8: u32 = 8;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me, VTABLE_SETTINGS);
    let reset = me + OFFSET_8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_5150,
        crate::havok::data_containers::initialize_count_7(
            e,
            crate::word_as(reset),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_5170,
        crate::havok::data_containers::initialize_count_8(
            e,
            crate::word_as(this),
            crate::word_as(settings)
        )
    );
    this
}

// Typed from 00dd51d0
pub fn hk_base_object_install_table(e: &mut Engine, this: u32) {
    const OFFSET_8: u32 = 8;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    e.mem.set_u32(this + OFFSET_8, 0);
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}

// Typed from 00dd51f0
pub fn hkp_mopp_shape_mediator_get_primitive_properties(
    e: &mut Engine,
    _unused_0: Ptr,
    primitive: Ptr,
    properties: Ptr,
) -> u32 {
    const OFFSET_4: u32 = 4;
    let value = e.mem.u32(primitive.addr() + OFFSET_4);
    e.mem.set_u32(properties.addr(), value);
    1u32
}

// Typed from 00dd55d0
pub fn hkp_mopp_cached_shape_mediator_get_primitive_properties(
    e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    properties: Ptr,
) -> u32 {
    e.mem.set_u32(properties.addr(), 0);
    1u32
}

// Typed from 00dd9130
pub fn hk_i_archive_construct(e: &mut Engine, this: u32, reader: u32, flag: u32) -> u32 {
    const OFFSET_6: u32 = 6;
    const IARCHIVE_VTABLE: u32 = 0x010d_7c80;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u16(this + OFFSET_6, 1);
    e.mem.set_u32(this, IARCHIVE_VTABLE);
    e.mem.set_u32(this + OFFSET_8, reader);
    e.mem.set_u8(this + FIELD_C, crate::crt::low_byte(flag));
    e.call(0x00c9_0510, &args![reader]);
    this
}

// Typed from 00ddb2f0
pub fn install_table_2(e: &mut Engine, _this: u32, out_text: u32, out_length: u32) {
    const TEXT: u32 = 0x011b_845c;
    const VALUE: u32 = 5;
    e.mem.set_u32(out_text, TEXT);
    e.mem.set_u32(out_length, VALUE);
}

// Typed from 00ddc1a0
pub fn hk_statistics_process_register_process(e: &mut Engine) {
    const PROCESS_FACTORY_REGISTRY: u32 = 0x0126_9cd0;
    const STATISTICS_NAME: u32 = 0x010d_7e18;
    const STATISTICS_PROCESS_FACTORY: u32 = 0x00dd_c160;
    const REGISTERED_PROCESS_TAG: u32 = 0x0126_9cd8;
    let registry = e.mem.u32(PROCESS_FACTORY_REGISTRY);
    let tag = engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_9380, crate::havok::contact_storage::hkprocessfactory_scene::hk_process_factory_register_process(e,crate::word_as(registry),crate::word_as(STATISTICS_NAME),crate::word_as(STATISTICS_PROCESS_FACTORY)); registers registry, STATISTICS_NAME, STATISTICS_PROCESS_FACTORY)
        .u32();
    e.mem.set_u32(REGISTERED_PROCESS_TAG, tag);
}

// Typed from 00ddcb50
pub fn hk_debug_display_process_dtor(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    const PROCESS_VTABLE_ROOT: u32 = 0x010d_7ed0;
    const OFFSET_8: u32 = 8;
    const PROCESS_VTABLE_OBJECT: u32 = 0x010d_7eb0;
    const PROCESS_VTABLE_HANDLER: u32 = 0x010d_7e5c;
    const DEBUG_DISPLAY: u32 = 0x0126_81e0;
    const HANDLER_VTABLE: u32 = 0x010d_7cfc;
    const PROCESS_BASE_VTABLE: u32 = 0x010d_1508;
    const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
    let base = this.addr();
    let handler = base.wrapping_add(OFFSET_20);
    e.mem.set_u32(base, PROCESS_VTABLE_ROOT);
    e.mem
        .set_u32(base.wrapping_add(OFFSET_8), PROCESS_VTABLE_OBJECT);
    e.mem.set_u32(handler, PROCESS_VTABLE_HANDLER);
    let display = e.mem.u32(DEBUG_DISPLAY);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_9590, crate::havok::debug_display_ops::hkdebugdisplay_record::removing_the_last_handler_just_lowers_the_count(e,crate::word_as(display),crate::word_as(handler)));
    e.mem.set_u32(handler, HANDLER_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(OFFSET_8), PROCESS_BASE_VTABLE);
    e.mem.set_u32(base, BASE_OBJECT_VTABLE);
}

// Typed from 00ddf050
pub fn hkstreamstatisticscollector_clear(e: &mut Engine, this: Ptr) {
    const OFFSET_20: u32 = 0x20;
    const M_SIZE: u32 = 0x18;
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this.addr().wrapping_add(OFFSET_20))));
    e.mem.set_i32(this.addr() + M_SIZE, 0);
}

// Typed from 00ddfb70
pub fn hkp_shape_display_builder_environment_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VALUE: u32 = 8;
    const OFFSET_4: u32 = 4;
    e.mem.set_u32(this.addr(), VALUE);
    e.mem.set_u32(this.addr() + OFFSET_4, VALUE);
    this
}

// Typed from 00ddfb80
pub fn hkp_shape_display_builder_constructor(e: &mut Engine, this: Ptr, environment: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010d_8094;
    const OFFSET_8: u32 = 8;
    const OFFSET_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    let at = this.addr();
    e.mem.set_u16(at + OFFSET_6, 1);
    e.mem.set_u32(at, VTABLE);
    let first = e.mem.u32(environment.addr());
    e.mem.set_u32(at + OFFSET_8, first);
    let second = e.mem.u32(environment.addr() + OFFSET_4);
    e.mem.set_u32(at + FIELD_C, second);
    e.mem.set_u32(at + OFFSET_10, 0);
    this
}

// Typed from 00de29b0
pub fn hkp_contact_point_viewer_construct(
    e: &mut Engine,
    this: Ptr,
    contexts: u32,
    arg_2: u32,
) -> Ptr {
    const OFFSET_28: u32 = 0x28;
    const VTABLE_POST_SIMULATION_BASE: u32 = 0x010c_cf7c;
    const FIELD_2C: u32 = 0x2c;
    const VTABLE_VIEWER: u32 = 0x010d_8184;
    const OFFSET_8: u32 = 8;
    const VTABLE_PROCESS: u32 = 0x010d_8164;
    const OFFSET_20: u32 = 0x20;
    const VTABLE_CONTEXT_LISTENER: u32 = 0x010d_8154;
    const VTABLE_POST_SIMULATION: u32 = 0x010d_8144;
    const OFFSET_30: u32 = 0x30;
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00dd_ccb0,
        crate::havok::world_utilities::hkpworldviewerbase_sdk::hkp_world_viewer_base_construct(
            e,
            crate::word_as(me),
            crate::word_as(contexts)
        )
    );
    e.mem
        .set_u32(me.wrapping_add(OFFSET_28), VTABLE_POST_SIMULATION_BASE);
    e.mem.set_f32(me.wrapping_add(FIELD_2C), 0.0);
    e.mem.set_u32(me, VTABLE_VIEWER);
    e.mem.set_u32(me.wrapping_add(OFFSET_8), VTABLE_PROCESS);
    e.mem
        .set_u32(me.wrapping_add(OFFSET_20), VTABLE_CONTEXT_LISTENER);
    e.mem
        .set_u32(me.wrapping_add(OFFSET_28), VTABLE_POST_SIMULATION);
    e.mem.set_u32(me.wrapping_add(OFFSET_30), arg_2);
    this
}

// Typed from 00de3060
pub fn hkp_convex_radius_builder_construct(e: &mut Engine, this: Ptr, setup: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const CONVEX_RADIUS_BUILDER_VTABLE: u32 = 0x010d_8214;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    let me = this.addr();
    e.mem.set_u16(me.wrapping_add(OFFSET_6), 1);
    e.mem.set_u32(me, CONVEX_RADIUS_BUILDER_VTABLE);
    let first = e.mem.u32(setup.addr());
    e.mem.set_u32(me.wrapping_add(OFFSET_8), first);
    e.mem.set_u32(me.wrapping_add(FIELD_C), 0);
    this
}

// Typed from 00de8f10
pub fn initialize_field_2c(e: &mut Engine, this: Ptr) {
    const FIELD_2C: u32 = 0x2c;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_C: u32 = 0xc;
    const FIELD_3C: u32 = 0x3c;
    let me = this.addr();
    e.mem.set_f32(me.wrapping_add(FIELD_2C), 0.0);
    e.mem.set_f32(me.wrapping_add(FIELD_1C), 0.0);
    e.mem.set_f32(me.wrapping_add(FIELD_C), 0.0);
    e.mem.set_f32(me.wrapping_add(FIELD_3C), 1.0);
}

// Typed from 00dee720
pub fn point_to_path_get_runtime_info(e: &mut Engine, _this: Ptr, _unused_1: u32, info: u32) {
    const OFFSET_4: u32 = 4;
    const VALUE: u32 = 7;
    const VALUE_2: u32 = 0x3c;
    e.mem.set_u32(info + OFFSET_4, VALUE);
    e.mem.set_u32(info, VALUE_2);
}

// Typed from 00dee7f0
pub fn point_to_path_get_constraint_info(e: &mut Engine, this: Ptr, info: u32) {
    const OFFSET_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const OFFSET_14: u32 = 0x14;
    const VALUE: u32 = 0xc;
    const OFFSET_4: u32 = 4;
    const VALUE_2: u32 = 0x180;
    const OFFSET_8: u32 = 8;
    const VALUE_3: u32 = 7;
    const VALUE_4: u32 = 8;
    e.mem.set_u32(info + OFFSET_10, this.addr() + FIELD_C);
    e.mem.set_u32(info + OFFSET_14, VALUE);
    e.mem.set_u32(info, 0);
    e.mem.set_u32(info + OFFSET_4, VALUE_2);
    e.mem.set_u32(info + OFFSET_8, VALUE_3);
    e.mem.set_u32(info + FIELD_C, VALUE_4);
}

// Typed from 00df8910
pub fn initialize_field_14(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const OFFSET_14: u32 = 0x14;
    let value = e.mem.u8(this.addr() + OFFSET_14);
    e.mem.set_u8(out.addr(), value);
    out
}

// Typed from 00dfb490
pub fn hk_memory_resource_handle_external_link_cleanup_loaded_object(e: &mut Engine, object: Ptr) {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.addr() + OFFSET_4))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object))
    );
}

// Typed from 00dfc850
pub fn hk_array_construct(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_90: u32 = 0x90;
    const OFFSET_94: u32 = 0x94;
    const RECORD: u32 = 0x8000_0000;
    const OFFSET_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A0: u32 = 0xa0;
    const VTABLE: u32 = 0x010c_e15c;
    const OFFSET_160: u32 = 0x160;
    const OFFSET_164: u32 = 0x164;
    const OFFSET_168: u32 = 0x168;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2c50,
        crate::havok::methods::hkpworldobject_construct(
            e,
            crate::word_as(this),
            crate::word_as(extra)
        )
    );
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + OFFSET_90, 0);
    e.mem.set_u32(base + OFFSET_94, RECORD);
    e.mem.set_u32(base + OFFSET_98, 0);
    e.mem.set_u32(base + FIELD_9C, 0);
    e.mem.set_u32(base + FIELD_A0, RECORD);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_160, 0);
    e.mem.set_u32(base + OFFSET_164, 0);
    e.mem.set_u32(base + OFFSET_168, RECORD);
    this
}

// Typed from 00dfdab0
pub fn query_field_4(e: &mut Engine, object: Ptr) -> u32 {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c00,
        crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object.byte_add(OFFSET_4)))
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0c00, crate::havok::operations::hk_string_ptr_dtor(e, crate::word_as(object)); registers object).u32()
}

// Typed from 00dff8d0
pub fn construct_10(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x010c_3b98;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_3: u32 = 0x010c_3bac;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_4: u32 = 0x010c_3b8c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_5: u32 = 0x0102_f13c;
    const VTABLE_6: u32 = 0x010e_7700;
    const VTABLE_7: u32 = 0x010e_76f4;
    const VTABLE_8: u32 = 0x010e_76e0;
    const VTABLE_9: u32 = 0x010e_76d4;
    const VTABLE_10: u32 = 0x010e_76c8;
    const VTABLE_11: u32 = 0x010e_76ac;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_8, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_10, VTABLE_3);
    e.mem.set_u32(base + OFFSET_14, VTABLE_4);
    e.mem.set_u32(base + OFFSET_30, VTABLE_5);
    e.mem.set_u32(base, VTABLE_6);
    e.mem.set_u32(base + OFFSET_8, VTABLE_7);
    e.mem.set_u32(base + FIELD_C, VTABLE_8);
    e.mem.set_u32(base + OFFSET_10, VTABLE_9);
    e.mem.set_u32(base + OFFSET_14, VTABLE_10);
    e.mem.set_u32(base + OFFSET_30, VTABLE_11);
    this
}

// Typed from 00dffa90
pub fn construct_11(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const OFFSET_8: u32 = 8;
    const VTABLE: u32 = 0x010c_3b80;
    const FIELD_C: u32 = 0xc;
    const VTABLE_2: u32 = 0x010c_3b98;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_3: u32 = 0x010c_3bac;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_4: u32 = 0x010c_3b8c;
    const OFFSET_30: u32 = 0x30;
    const VTABLE_5: u32 = 0x010c_b1e4;
    const VTABLE_6: u32 = 0x010e_7874;
    const VTABLE_7: u32 = 0x010e_7868;
    const VTABLE_8: u32 = 0x010e_7854;
    const VTABLE_9: u32 = 0x010e_7848;
    const VTABLE_10: u32 = 0x010e_783c;
    const VTABLE_11: u32 = 0x010e_781c;
    let base = this.addr();
    e.mem.set_u32(base + OFFSET_8, VTABLE);
    e.mem.set_u32(base + FIELD_C, VTABLE_2);
    e.mem.set_u32(base + OFFSET_10, VTABLE_3);
    e.mem.set_u32(base + OFFSET_14, VTABLE_4);
    e.mem.set_u32(base + OFFSET_30, VTABLE_5);
    e.mem.set_u32(base, VTABLE_6);
    e.mem.set_u32(base + OFFSET_8, VTABLE_7);
    e.mem.set_u32(base + FIELD_C, VTABLE_8);
    e.mem.set_u32(base + OFFSET_10, VTABLE_9);
    e.mem.set_u32(base + OFFSET_14, VTABLE_10);
    e.mem.set_u32(base + OFFSET_30, VTABLE_11);
    this
}

// Typed from 00e003d0
pub fn hk_array_construct_2(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_90: u32 = 0x90;
    const OFFSET_94: u32 = 0x94;
    const RECORD: u32 = 0x8000_0000;
    const OFFSET_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A0: u32 = 0xa0;
    const VTABLE: u32 = 0x010d_087c;
    const OFFSET_160: u32 = 0x160;
    const OFFSET_164: u32 = 0x164;
    const OFFSET_168: u32 = 0x168;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2c50,
        crate::havok::methods::hkpworldobject_construct(
            e,
            crate::word_as(this),
            crate::word_as(extra)
        )
    );
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + OFFSET_90, 0);
    e.mem.set_u32(base + OFFSET_94, RECORD);
    e.mem.set_u32(base + OFFSET_98, 0);
    e.mem.set_u32(base + FIELD_9C, 0);
    e.mem.set_u32(base + FIELD_A0, RECORD);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_160, 0);
    e.mem.set_u32(base + OFFSET_164, 0);
    e.mem.set_u32(base + OFFSET_168, RECORD);
    this
}

// Typed from 00e004f0
pub fn hk_array_construct_3(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    const FIELD_8C: u32 = 0x8c;
    const OFFSET_90: u32 = 0x90;
    const OFFSET_94: u32 = 0x94;
    const RECORD: u32 = 0x8000_0000;
    const OFFSET_98: u32 = 0x98;
    const FIELD_9C: u32 = 0x9c;
    const FIELD_A0: u32 = 0xa0;
    const VTABLE: u32 = 0x010c_c004;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_D4: u32 = 0xd4;
    const FIELD_D8: u32 = 0xd8;
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_2c50,
        crate::havok::methods::hkpworldobject_construct(
            e,
            crate::word_as(this),
            crate::word_as(extra)
        )
    );
    e.mem.set_u32(base + FIELD_8C, 0);
    e.mem.set_u32(base + OFFSET_90, 0);
    e.mem.set_u32(base + OFFSET_94, RECORD);
    e.mem.set_u32(base + OFFSET_98, 0);
    e.mem.set_u32(base + FIELD_9C, 0);
    e.mem.set_u32(base + FIELD_A0, RECORD);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + FIELD_D0, 0);
    e.mem.set_u32(base + FIELD_D4, 0);
    e.mem.set_u32(base + FIELD_D8, RECORD);
    this
}

// Typed from 00e01140
pub fn hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) -> Ptr {
    const FIELD_6C: u32 = 0x6c;
    let flip = e.mem.u8(this.addr() + FIELD_6C);
    e.mem.set_u8(out.addr(), flip);
    out
}

// Typed from 00e02ef0
pub fn hk_offset_only_stream_writer_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const OFFSET_ONLY_WRITER_VTABLE: u32 = 0x010e_a388;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr(), OFFSET_ONLY_WRITER_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    this
}

// Typed from 00e04ea0
pub fn hk_object_resource_get_contents_type_name(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD_C: u32 = 0xc;
    let class = e.mem.u32(this.addr() + FIELD_C);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_6d40,
        crate::havok::fields::hk_class_get_name(e, crate::word_as(class))
    )
}

// Typed from 00e059d0
pub fn hk_memory_stream_reader_set_mark(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const POSITION: u32 = 0xc;
    const MARK: u32 = 0x14;
    let position = e.mem.u32(this.addr() + POSITION);
    e.mem.set_u32(this.addr() + MARK, position);
    0u32
}

// Typed from 00e0bf20
pub fn hk_monitor_stream_string_map_string_map(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(
            e,
            crate::word_as(this.addr() + OFFSET_8)
        )
    );
    this
}

// Typed from 00e0bf30
pub fn hkmonitorstreamanalyzer_query_field_8(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    const OFFSET_8: u32 = 8;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.addr().wrapping_add(OFFSET_8)),
            crate::word_as(extra)
        )
    );
    this
}

// Typed from 00e0f6e0
pub fn hkmonitorstreamanalyzer_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const NOT_OWNED: u32 = 0x8000_0000;
    e.mem.set_u32(this.addr(), 0);
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    e.mem.set_u32(this.addr() + OFFSET_8, NOT_OWNED);
    this
}

// Typed from 00e22c80
pub fn hkgpmesh_initialize_field_4(e: &mut Engine, this: Ptr, first: u32, pair: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    e.mem.set_u32(this.addr(), first);
    let low = e.mem.u32(pair.addr());
    let high = e.mem.u32(pair.addr() + OFFSET_4);
    e.mem.set_u32(this.addr() + OFFSET_4, low);
    e.mem.set_u32(this.addr() + OFFSET_8, high);
    this
}

// Typed from 00e247a0
pub fn hkgpmesh_get_field_4(e: &mut Engine, this: u32) -> u32 {
    const OFFSET_4: u32 = 4;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x8000_0004;
    e.mem.set_u8(this, 0);
    e.mem.set_u32(this + OFFSET_4, this + OFFSET_10);
    e.mem.set_u32(this + OFFSET_8, 0);
    e.mem.set_u32(this + FIELD_C, RECORD);
    this
}

// Typed from 00e2e9e0
pub fn hk_memory_resource_handle_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const MEMORY_HANDLE_VTABLE: u32 = 0x010e_b288;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const RECORD: u32 = 0x8000_0000;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    e.mem.set_u32(this.addr() + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(
            e,
            crate::word_as(this.addr() + FIELD_C)
        )
    );
    e.mem.set_u32(this.addr() + OFFSET_10, 0);
    e.mem.set_u32(this.addr() + OFFSET_14, 0);
    e.mem.set_u32(this.addr() + OFFSET_18, RECORD);
    this
}

// Typed from 00e2ea20
pub fn hkresourcehandle_construct(e: &mut Engine, this: Ptr, text: u32) -> Ptr {
    const MEMORY_HANDLE_VTABLE: u32 = 0x010e_b288;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), MEMORY_HANDLE_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(text)
        )
    );
    this
}

// Typed from 00e2eb70
pub fn hk_memory_resource_container_constructor(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    const OFFSET_6: u32 = 6;
    const MEMORY_CONTAINER_VTABLE: u32 = 0x010e_b2c4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_1C: u32 = 0x1c;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    e.mem.set_u16(this.addr() + OFFSET_6, 1);
    e.mem.set_u32(this.addr(), MEMORY_CONTAINER_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b80,
        crate::havok::operations::hk_string_ptr_hk_string_ptr_ov2(
            e,
            crate::word_as(this.addr() + OFFSET_8),
            crate::word_as(name)
        )
    );
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr() + OFFSET_10, 0);
    e.mem.set_u32(this.addr() + OFFSET_14, 0);
    e.mem.set_u32(this.addr() + OFFSET_18, RECORD);
    e.mem.set_u32(this.addr() + FIELD_1C, 0);
    e.mem.set_u32(this.addr() + OFFSET_20, 0);
    e.mem.set_u32(this.addr() + OFFSET_24, RECORD);
    this
}

// Typed from 00e347c0
pub fn hk_string_ptr_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010e_b770;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const RECORD: u32 = 0x8000_0000;
    const OFFSET_20: u32 = 0x20;
    const OFFSET_24: u32 = 0x24;
    const OFFSET_28: u32 = 0x28;
    let base = this.addr();
    e.mem.set_u16(base + OFFSET_6, 1);
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(base + FIELD_C))
    );
    e.mem.set_u32(base + OFFSET_10, 0);
    e.mem.set_u32(base + OFFSET_14, 0);
    e.mem.set_u32(base + OFFSET_18, 0);
    e.mem.set_u32(base + FIELD_1C, RECORD);
    e.mem.set_u32(base + OFFSET_20, 0);
    e.mem.set_u32(base + OFFSET_24, 0);
    e.mem.set_u32(base + OFFSET_28, RECORD);
    this
}

// Typed from 00e34800
pub fn hk_string_ptr_construct_2(e: &mut Engine, this: Ptr, extra: u32) -> Ptr {
    const VTABLE: u32 = 0x010e_b770;
    const FIELD_C: u32 = 0xc;
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.addr() + FIELD_C),
            crate::word_as(extra)
        )
    );
    this
}

// Typed from 00e3f8e0
pub fn hkx_attribute_hkx_attribute(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_4: u32 = 4;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + OFFSET_4, 0);
    this
}

// Typed from 00e3f900
pub fn query(e: &mut Engine, this: u32, word: u32) -> u32 {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    this
}

// Typed from 00e41ef0
pub fn hkp_vehicle_ray_cast_wheel_collide_add_to_world(e: &mut Engine, this: Ptr, world: u32) {
    const OFFSET_10: u32 = 0x10;
    let phantom = e.mem.u32(this.addr() + OFFSET_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_36a0,
        crate::havok::hkpworld_f::add_phantom(e, crate::word_as(world), crate::word_as(phantom))
    );
}

// Typed from 00e42550
pub fn hkpvehicleraycastwheelcollide_construct(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const WHEEL_COLLIDE_VTABLE: u32 = 0x010e_5ae4;
    const FIELD_C: u32 = 0xc;
    const OFFSET_10: u32 = 0x10;
    const FIELD_1A: u32 = 0x1a;
    const FIELD_1C: u32 = 0x1c;
    const VTABLE: u32 = 0x010c_925c;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_2: u32 = 0x010d_ebf4;
    const VTABLE_3: u32 = 0x010d_ebe4;
    const OFFSET_8: u32 = 8;
    const OFFSET_9: u32 = 9;
    let t = this.addr();
    e.mem.set_u16(t + OFFSET_6, 1);
    e.mem.set_u32(t, WHEEL_COLLIDE_VTABLE);
    e.mem.set_u32(t + FIELD_C, 0);
    e.mem.set_u32(t + OFFSET_10, 0);
    e.mem.set_u16(t + FIELD_1A, 1);
    e.mem.set_u32(t + FIELD_1C, VTABLE);
    e.mem.set_u32(t + OFFSET_14, VTABLE_2);
    e.mem.set_u32(t + FIELD_1C, VTABLE_3);
    e.mem.set_u8(t + OFFSET_8, 0);
    e.mem.set_u8(t + OFFSET_9, 1);
    this
}

// Typed from 00e45010
pub fn hkpprojectilegun_construct(e: &mut Engine, this: Ptr, word: u32) -> Ptr {
    const GUN_VTABLE: u32 = 0x010e_bfb0;
    const FIELD_2C: u32 = 0x2c;
    const OFFSET_30: u32 = 0x30;
    const OFFSET_34: u32 = 0x34;
    const RECORD: u32 = 0x8000_0000;
    let gun = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_66a0,
        crate::havok::methods::hk_string_ptr_construct(
            e,
            crate::word_as(this),
            crate::word_as(word)
        )
    );
    e.mem.set_u32(gun, GUN_VTABLE);
    e.mem.set_u32(gun + FIELD_2C, 0);
    e.mem.set_u32(gun + OFFSET_30, 0);
    e.mem.set_u32(gun + OFFSET_34, RECORD);
    this
}

// Typed from 00e46660
pub fn hkp_first_person_gun_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010e_c0e4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const DEFAULT_NAME: u32 = 0x0101_1584;
    const OFFSET_10: u32 = 0x10;
    const VALUE: u8 = 0x71;
    const OFFSET_14: u32 = 0x14;
    const OFFSET_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const EMPTY_CAPACITY: u32 = 0x8000_0000;
    let me = this.addr();
    e.mem.set_u16(me + OFFSET_6, 1);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u8(me + OFFSET_8, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0b80,
        crate::havok::operations::hk_string_ptr_hk_string_ptr_ov2(
            e,
            crate::word_as(me + FIELD_C),
            crate::word_as(DEFAULT_NAME)
        )
    );
    e.mem.set_u8(me + OFFSET_10, VALUE);
    e.mem.set_u32(me + OFFSET_14, 0);
    e.mem.set_u32(me + OFFSET_18, 0);
    e.mem.set_u32(me + FIELD_1C, EMPTY_CAPACITY);
    this
}

// Typed from 00e468b0
pub fn hk_array_construct_4(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_30: u32 = 0x30;
    const VTABLE: u32 = 0x0102_f13c;
    const VTABLE_2: u32 = 0x010e_7700;
    const OFFSET_8: u32 = 8;
    const VTABLE_3: u32 = 0x010e_76f4;
    const FIELD_C: u32 = 0xc;
    const VTABLE_4: u32 = 0x010e_76e0;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_5: u32 = 0x010e_76d4;
    const OFFSET_14: u32 = 0x14;
    const VTABLE_6: u32 = 0x010e_76c8;
    const VTABLE_7: u32 = 0x010e_76ac;
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const RECORD: u32 = 0x8000_0000;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_fba0,
        crate::havok::lifecycle::construct_2(e, crate::word_as(this))
    );
    e.mem.set_u32(this.wrapping_add(OFFSET_30), VTABLE);
    e.mem.set_u32(this, VTABLE_2);
    e.mem.set_u32(this.wrapping_add(OFFSET_8), VTABLE_3);
    e.mem.set_u32(this.wrapping_add(FIELD_C), VTABLE_4);
    e.mem.set_u32(this.wrapping_add(OFFSET_10), VTABLE_5);
    e.mem.set_u32(this.wrapping_add(OFFSET_14), VTABLE_6);
    e.mem.set_u32(this.wrapping_add(OFFSET_30), VTABLE_7);
    e.mem.set_u32(this.wrapping_add(OFFSET_34), 0);
    e.mem.set_u32(this.wrapping_add(OFFSET_38), 0);
    e.mem.set_u32(this.wrapping_add(FIELD_3C), RECORD);
    this
}

// Typed from 00e47400
pub fn hkp_linear_parametric_curve_is_closed_loop(e: &mut Engine, this: Ptr, result: Ptr) -> Ptr {
    const M_CLOSED_LOOP: u32 = 0xc;
    let closed = e.mem.u8(this.addr() + M_CLOSED_LOOP);
    e.mem.set_u8(result.addr(), closed);
    result
}

// Typed from 00e48a80
pub fn install_table_3(e: &mut Engine, this: Ptr) {
    const OFFSET_14: u32 = 0x14;
    const VTABLE: u32 = 0x010c_3b8c;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_2: u32 = 0x010c_3bac;
    const FIELD_C: u32 = 0xc;
    const VTABLE_3: u32 = 0x010c_3b98;
    const OFFSET_8: u32 = 8;
    const VTABLE_4: u32 = 0x010c_3b80;
    const VTABLE_5: u32 = 0x0102_e388;
    let this = this.addr();
    e.mem.set_u32(this.wrapping_add(OFFSET_14), VTABLE);
    e.mem.set_u32(this.wrapping_add(OFFSET_10), VTABLE_2);
    e.mem.set_u32(this.wrapping_add(FIELD_C), VTABLE_3);
    e.mem.set_u32(this.wrapping_add(OFFSET_8), VTABLE_4);
    e.mem.set_u32(this, VTABLE_5);
}

// Typed from 00e48de0
pub fn hkp_convex_vertices_connectivity_clear(e: &mut Engine, this: Ptr) {
    const FIELD_C: u32 = 0xc;
    const OFFSET_18: u32 = 0x18;
    e.mem.set_u32(this.addr() + FIELD_C, 0);
    e.mem.set_u32(this.addr() + OFFSET_18, 0);
}

// Typed from 00e490d0
pub fn destruct_5(e: &mut Engine, this: Ptr) {
    const FIELD_1C: u32 = 0x1c;
    const VTABLE: u32 = 0x010e_8e94;
    const OFFSET_10: u32 = 0x10;
    const VTABLE_2: u32 = 0x010e_8e74;
    const OFFSET_18: u32 = 0x18;
    const VTABLE_3: u32 = 0x010c_6fb0;
    const VTABLE_4: u32 = 0x0102_e388;
    let this = this.addr();
    let first = e.mem.u32(this.wrapping_add(FIELD_1C));
    e.mem.set_u32(this, VTABLE);
    e.mem.set_u32(this.wrapping_add(OFFSET_10), VTABLE_2);
    e.call(0x00c9_05b0, &args![first]);
    let second = e.mem.u32(this.wrapping_add(OFFSET_18));
    e.call(0x00c9_05b0, &args![second]);
    e.mem.set_u32(this.wrapping_add(OFFSET_10), VTABLE_3);
    e.mem.set_u32(this, VTABLE_4);
}

// Typed from 00e4a540
pub fn query_find_path(e: &mut Engine, this: Ptr, target: u32, path: u32) -> u32 {
    const OFFSET_14: u32 = 0x14;
    let node = e.mem.u32(this.addr().wrapping_add(OFFSET_14));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_ed00, crate::havok::mesh_support::tree_paths::path_to_a_node_stays_in_the_array(e,crate::word_as(node),crate::word_as(target),crate::word_as(path)); registers node, target, path).u32()
}

// Typed from 00e4ad00
pub fn install_table_4(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const VTABLE: u32 = 0x010e_c1dc;
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00e4ae80
pub fn install_table_5(e: &mut Engine, this: Ptr, _unused_1: u32) -> u32 {
    const VTABLE: u32 = 0x010e_c1ec;
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    this
}

// Typed from 00e4af60
pub fn construct_12(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_6: u32 = 6;
    const VTABLE: u32 = 0x010e_c1fc;
    const OFFSET_14: u32 = 0x14;
    let this = this.addr();
    e.mem.set_u16(this.wrapping_add(OFFSET_6), 1);
    e.mem.set_u32(this, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(
            e,
            crate::word_as(this.wrapping_add(OFFSET_14))
        )
    );
    this
}

// Typed from 00e4af80
pub fn construct_13(e: &mut Engine, this: Ptr, text: u32) -> u32 {
    const VTABLE: u32 = 0x010e_c1fc;
    const OFFSET_14: u32 = 0x14;
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a70,
        crate::havok::fields::hkstringptr_return_self(
            e,
            crate::word_as(this.wrapping_add(OFFSET_14)),
            crate::word_as(text)
        )
    );
    this
}

// Typed from 00e4e400
pub fn hk_array_construct_5(e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET_4: u32 = 4;
    const OFFSET_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const RECORD: u32 = 0x8000_0000;
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(this))
    );
    e.mem.set_u32(this.wrapping_add(OFFSET_4), 0);
    e.mem.set_u32(this.wrapping_add(OFFSET_8), 0);
    e.mem.set_u32(this.wrapping_add(FIELD_C), RECORD);
    this
}

// Typed from 00e65e70
pub fn initialize_field_34(e: &mut Engine, this: Ptr) {
    const OFFSET_34: u32 = 0x34;
    const OFFSET_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const RECORD: u32 = 0x8000_0000;
    const FIELD_B0: u32 = 0xb0;
    const FIELD_B4: u32 = 0xb4;
    const VALUE_2: u32 = 0xffff_ffff;
    const FIELD_B8: u32 = 0xb8;
    const FIELD_BC: u32 = 0xbc;
    let t = this.addr();
    e.mem.set_u32(t + OFFSET_34, 0);
    e.mem.set_u32(t + OFFSET_38, 0);
    e.mem.set_u32(t + FIELD_3C, RECORD);
    e.mem.set_u8(t + FIELD_B0, 0);
    e.mem.set_u32(t + FIELD_B4, VALUE_2);
    e.mem.set_u8(t + FIELD_B8, 0);
    e.mem.set_u32(t + FIELD_BC, 0);
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_6300, bhk_world_increment_batch_add(Ptr)),
        entry!(0x00c6_6310, bhk_world_increment_batch_remove(Ptr)),
        entry!(0x00c6_6540, bhk_memory_allocator_delete(Ptr, u32) -> Ptr),
        entry!(0x00c6_6560, hk_memory_allocator_delete(Ptr, u32) -> Ptr),
        entry!(0x00c6_7fc0, bhkworld_construct(Ptr) -> Ptr),
        entry!(0x00c6_7fe0, bhkworld_destruct(Ptr) -> Ptr),
        entry!(0x00c6_8150, bhkworld_destruct_2(Ptr)),
        entry!(
            0x00c6_a620,
            bhkworld_update_reference_owner_notify(Ptr, u32)
        ),
        entry!(
            0x00c7_5f60,
            bhkragdollcontroller_initialize_field_4(u32, Ptr, u32, u32)
        ),
        entry!(
            0x00c7_6010,
            bhkragdollcontroller_update_memory_deallocate(u32, Ptr)
        ),
        entry!(0x00c7_fb20, bhkutilfunctions_install_table(Ptr) -> u32),
        entry!(0x00c8_1550, destruct(Ptr)),
        entry!(0x00c8_4c50, bhk_shape_destructor(Ptr)),
        entry!(0x00c8_5730, hk_memory_router_replace_instance(u32) -> u32),
        entry!(0x00c8_5760, hk_memory_router_get_instance_ptr() -> u32),
        entry!(0x00c8_6cb0, bhk_mouse_spring_action_destruct(Ptr)),
        entry!(0x00c8_7c30, construct(Ptr) -> u32),
        entry!(0x00c8_8430, weaponobject_install_table(u32) -> u32),
        entry!(0x00c8_adf0, bhk_list_shape_destruct(Ptr)),
        entry!(0x00c9_0830, destruct_2(Ptr) -> Ptr),
        entry!(0x00c9_e3f0, hkp_shape_calc_size_for_spu(u32, u32, u32) -> u32),
        entry!(0x00c9_eb30, bhk_shape_phantom_destructor(Ptr)),
        entry!(0x00c9_eec0, bhk_simple_shape_phantom_destructor(Ptr)),
        entry!(0x00ca_0540, bhk_sphere_rep_shape_destructor(Ptr)),
        entry!(0x00ca_0660, bhk_sphere_shape_destructor(Ptr)),
        entry!(0x00ca_4490, hknitristripsshape_destruct(u32)),
        entry!(0x00ca_5290, bhk_packed_ni_tri_strips_shape_destructor(Ptr)),
        entry!(0x00ca_6590, bhk_ni_tri_strips_shape_destructor(Ptr)),
        entry!(0x00ca_9860, bhk_malleable_constraint_destruct(Ptr)),
        entry!(0x00ca_9a80, bhkmalleableconstraint_construct(Ptr) -> Ptr),
        entry!(0x00ca_a140, bhk_limited_hinge_constraint_destruct(Ptr)),
        entry!(0x00cb_0da0, hk_monitor_stream_reset(Ptr)),
        entry!(0x00cb_2d70, hk_rotation_is_ok(Ptr, u32) -> u32),
        entry!(
            0x00cb_3c80,
            hkp_world_operation_util_add_constraint_to_critical_locked_island(Ptr, Ptr)
        ),
        entry!(0x00cb_78b0, bhk_multi_sphere_shape_destruct(Ptr)),
        entry!(0x00cb_83f0, bhk_orient_hinged_body_action_destructor(Ptr)),
        entry!(
            0x00cb_8b10,
            hkp_limited_hinge_constraint_data_get_runtime_info(Ptr, u32, Ptr)
        ),
        entry!(0x00cb_9900, destruct_3(u32)),
        entry!(0x00cb_af20, bhkragdolltemplate_construct(Ptr) -> Ptr),
        entry!(
            0x00cb_b1c0,
            hkp_mouse_spring_action_entity_removed_callback(Ptr, u32)
        ),
        entry!(0x00cb_b930, hk_base_system_init_thread(u32) -> u32),
        entry!(0x00cb_bfa0, hk_memory_system_frame_info_frame_info(Ptr) -> Ptr),
        entry!(0x00cb_c450, hk_memory_system_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cb_c720, bhkliquidaction_destruct(Ptr)),
        entry!(0x00cb_c740, bhkliquidaction_destruct_2(Ptr)),
        entry!(0x00cb_d500, ni_t_map_delete_item(Ptr, u32)),
        entry!(0x00cb_f400, bhk_multithreaded_system_bhk_multithreaded_system(Ptr) -> Ptr),
        entry!(0x00cb_fba0, construct_2(Ptr) -> Ptr),
        entry!(0x00cc_1970, bhk_extra_data_load_binary(Ptr, u32)),
        entry!(0x00cc_2ac0, bhk_spring_action_destruct(Ptr)),
        entry!(0x00cc_3270, bhk_motor_action_destruct(Ptr)),
        entry!(0x00cc_58c0, bhk_stiff_spring_constraint_destruct(Ptr)),
        entry!(0x00cc_7450, bhk_prismatic_constraint_destructor(Ptr)),
        entry!(0x00cc_9c60, bhk_mopp_bv_tree_shape_destruct(Ptr)),
        entry!(0x00cd_06a0, hk_thread_memory_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cd_06c0,
            hkfreelistmemorysystem_initialize_field_4(Ptr, u32)
        ),
        entry!(0x00cd_0c50, hk_leak_detect_allocator_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00cd_2de0, bhk_shape_collection_destructor(Ptr)),
        entry!(0x00cd_4260, construct_character_state_1(u32) -> u32),
        entry!(0x00cd_44c0, construct_character_state_5(u32) -> u32),
        entry!(0x00cd_47e0, construct_character_state_0(u32) -> u32),
        entry!(0x00cd_a4b0, hka_pose_access_synced_pose_model_space(Ptr) -> u32),
        entry!(0x00cd_a8d0, hka_pose_get_synced_pose_model_space(Ptr) -> u32),
        entry!(0x00cd_b0a0, hkapose_query_sync_local_space(Ptr) -> u32),
        entry!(0x00cd_b290, hka_pose_get_synced_pose_local_space(Ptr) -> u32),
        entry!(
            0x00cd_b3e0,
            hka_ragdoll_rigid_body_controller_reinitialize(Ptr)
        ),
        entry!(0x00cd_f7a0, hkpmalleableconstraintdata_destruct(Ptr)),
        entry!(0x00ce_29e0, hkaskeletonmapper_destruct(Ptr)),
        entry!(0x00ce_4a20, hkaskeletonmapper_copy_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00cf_3f40, construct_empty_instance(Ptr, u8) -> Ptr),
        entry!(0x00cf_45d0, construct_6(u32) -> u32),
        entry!(0x00cf_6da0, hk_critical_section_hk_critical_section(Ptr, u32) -> Ptr),
        entry!(0x00cf_7060, install_table(Ptr)),
        entry!(0x00cf_a860, destruct_4(Ptr)),
        entry!(0x00cf_d450, hkpsimpleconstraintcontactmgr_construct(Ptr, u32) -> Ptr),
        entry!(0x00d0_1a60, hkp_collidable_bounding_volume_data_constructor(Ptr) -> Ptr),
        entry!(0x00d0_21e0, get_multithread_config(Ptr, u32)),
        entry!(0x00d0_21f0, set_multithread_config(Ptr, u32, u32)),
        entry!(0x00d0_4350, hk_semaphore_hk_semaphore(Ptr, u32, u32) -> Ptr),
        entry!(0x00d0_4370, hk_semaphore_destructor(Ptr)),
        entry!(0x00d0_4380, hk_semaphore_acquire(Ptr)),
        entry!(0x00d0_4390, hk_semaphore_release(Ptr, u32)),
        entry!(0x00d0_4400, hk_job_queue_lock_queue(Ptr, u32) -> u32),
        entry!(0x00d0_65e0, physics_system_construct(Ptr) -> Ptr),
        entry!(0x00d0_6f50, hk_statistics_collector_constructor(Ptr, u32) -> Ptr),
        entry!(0x00d0_6f70, hk_base_object_destruct(Ptr)),
        entry!(0x00d0_81d0, hkp_linked_collidable_get_collision_entries_deterministic_unchecked(Ptr) -> Ptr),
        entry!(0x00d0_81e0, hkp_linked_collidable_get_collision_entries_deterministic_unchecked_ov2(Ptr) -> Ptr),
        entry!(0x00d0_8550, hkpaabbtreeworldmanager_clear(Ptr) -> u32),
        entry!(
            0x00d0_8560,
            hkpaabbtreeworldmanager_initialize_field_48(Ptr)
        ),
        entry!(0x00d0_a270, invoke_field_10(Ptr, u32)),
        entry!(0x00d0_a2d0, construct_7(Ptr, u32, u8) -> Ptr),
        entry!(0x00d0_b180, construct_8(Ptr) -> Ptr),
        entry!(0x00d1_07b0, hk_referenced_object_construct(Ptr) -> Ptr),
        entry!(0x00d1_07d0, hk_referenced_object_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00d1_e160, hkp_fixed_rigid_motion_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d1_f730, hkp_shape_phantom_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x00d2_13e0,
            hkp_shape_collection_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(0x00d2_1410, hkp_shape_collection_constructor(Ptr, u32, u8) -> Ptr),
        entry!(0x00d2_1930, hkp_thin_box_motion_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00d2_1ce0, hkp_bridge_constraint_atom_init(Ptr, Ptr)),
        entry!(0x00d2_6b50, hkptrisampledheightfieldbvtreeshape_construct(Ptr, Ptr, u8) -> Ptr),
        entry!(0x00d2_b330, query_argument_2(u32, Ptr) -> u32),
        entry!(0x00d2_b5b0, hk_default_error_section_end(Ptr)),
        entry!(0x00d2_bd00, hk_stdio_stream_reader_is_ok(Ptr, u32) -> u32),
        entry!(0x00d2_bd50, hk_stdio_stream_reader_tell(Ptr) -> i32),
        entry!(0x00d2_bf20, hk_stdio_stream_writer_tell(Ptr) -> i32),
        entry!(0x00d2_cd80, hkcpujobthreadpool_query_semaphore_construct(Ptr) -> Ptr),
        entry!(0x00d2_cda0, hkcpujobthreadpool_initialize(Ptr) -> Ptr),
        entry!(0x00d2_d380, hk_cpu_job_thread_pool_cinfo_construct(Ptr) -> Ptr),
        entry!(0x00d2_f220, hkpmoppagent_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00d3_3850,
            hkpconvexlistagent_update_machine_clear_and_destroy(Ptr, u32)
        ),
        entry!(0x00d3_67b0, update(Ptr)),
        entry!(
            0x00d3_68a0,
            hkp_list_agent_calc_content_statistics(Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_6920,
            hkp_shape_collection_agent_static_get_closest_points(u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_6990,
            hkp_shape_collection_agent_static_get_penetrations(u32, u32, u32, u32)
        ),
        entry!(0x00d3_6b20, hkplistagent_construct(Ptr, u32, u32, Ptr, u32) -> Ptr),
        entry!(0x00d3_6bb0, hkplistagent_initialize(Ptr)),
        entry!(0x00d3_6c30, hkplistagent_initialize_2(Ptr)),
        entry!(0x00d3_fce0, initialize(Ptr)),
        entry!(0x00d4_00f0, initialize_2(Ptr)),
        entry!(0x00d4_08e0, initialize_3(Ptr)),
        entry!(0x00d4_1ec0, initialize_4(Ptr)),
        entry!(0x00d4_66e0, construct_array_stream_writer(Ptr, u32, u32) -> Ptr),
        entry!(
            0x00d4_78e0,
            hk_type_info_registry_register_type_info(Ptr, u32)
        ),
        entry!(0x00d4_7c40, hk_vtable_class_registry_get_class_from_virtual_instance(Ptr, u32) -> u32),
        entry!(0x00d4_8300, hk_string_ptr_query_field_4(Ptr, u32) -> Ptr),
        entry!(0x00d4_c220, hkpphysicsdata_construct(Ptr)),
        entry!(0x00d4_f8a0, prismatic_get_runtime_info(Ptr, u32, Ptr)),
        entry!(0x00d4_ff60, hkpprismaticconstraintdata_initialize(Ptr) -> Ptr),
        entry!(0x00d5_03a0, get_runtime_info(Ptr, u32, Ptr)),
        entry!(
            0x00d5_2f30,
            hkp_hinge_limits_data_get_runtime_info(Ptr, u32, Ptr)
        ),
        entry!(0x00d5_44f0, hkpmoppbvtreeshape_construct(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00d5_e940, hksolverallocator_destruct(Ptr)),
        entry!(0x00d5_ed80, invoke(Ptr, u32, u32, u32, u32)),
        entry!(
            0x00d5_fb70,
            hk_free_list_allocator_set_memory_soft_limit(Ptr, u32)
        ),
        entry!(0x00d6_0590, hk_oarchive_destructor(Ptr)),
        entry!(0x00d6_0830, hk_oarchive_constructor(Ptr, Ptr, u8) -> Ptr),
        entry!(
            0x00d6_0b90,
            hkp_world_viewer_base_get_consumable_commands(Ptr, u32, u32)
        ),
        entry!(
            0x00d6_0bf0,
            hkserverprocesshandler_install_table(u32, u32, u32)
        ),
        entry!(0x00d6_0d10, hk_process_handler_query_oarchive_write_32(u32, u32) -> u32),
        entry!(0x00d6_1420, hk_process_register_util_register_all_common_processes() -> u32),
        entry!(0x00d6_2ef0, hkp_world_viewer_base_construct(Ptr, Ptr, u8) -> Ptr),
        entry!(0x00d6_2fe0, hkp_world_viewer_base_destruct(Ptr) -> u32),
        entry!(0x00d6_3280, hkp_world_memory_viewer_construct(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d6_3340, hkpworldmemoryviewer_destruct(Ptr)),
        entry!(0x00d6_3400, hkp_world_memory_viewer_register_viewer()),
        entry!(0x00d6_3c50, hkp_world_viewer_base_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00d6_4260, hkpswepttransformdisplayviewer_construct(Ptr, u32) -> Ptr),
        entry!(
            0x00d6_4630,
            hkp_swept_transform_display_viewer_register_viewer()
        ),
        entry!(0x00d6_6430, hkp_phantom_display_viewer_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d6_6bd0,
            hkp_mouse_picking_viewer_install_table(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d6_6c90, hkp_mouse_picking_viewer_register_viewer()),
        entry!(0x00d6_71f0, hkp_rigid_body_inertia_viewer_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00d6_7e10, hkp_toi_count_viewer_register_viewer()),
        entry!(0x00d6_82d0, hkp_toi_contact_point_viewer_construct(Ptr, u32) -> Ptr),
        entry!(0x00d6_86f0, hkp_toi_contact_point_viewer_register_viewer()),
        entry!(0x00d6_8770, hkp_inactive_contact_point_viewer_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00d6_8840, hkp_active_contact_point_viewer_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00d6_88d0,
            hkp_active_contact_point_viewer_register_viewer()
        ),
        entry!(0x00d6_9a20, construct_one_geometry_drawer(Ptr) -> Ptr),
        entry!(
            0x00d7_2090,
            hk_simple_contact_constraint_data_add_a_little_surface_viscosity(Ptr)
        ),
        entry!(0x00d7_33e0, construct_9(Ptr) -> Ptr),
        entry!(0x00d8_73b0, hkclassmemberaccessor_initialize_field_4(Ptr, u32, u32) -> Ptr),
        entry!(0x00d8_73d0, hk_class_accessor_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00d8_73f0, hk_class_member_query_member_get_struct_class(u32, u32) -> u32),
        entry!(0x00d8_7bf0, hkpconstraintcollisionfilter_destruct(Ptr)),
        entry!(0x00d9_21c0, hkpsolver_get(u32, u32) -> u32),
        entry!(0x00d9_27d0, hkp_simple_contact_constraint_data_get_runtime_info(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00d9_3310, hkpcpuagentsectorjob_initialize(Ptr) -> Ptr),
        entry!(0x00d9_7010, hkp3_axis_sweep_construct(Ptr) -> Ptr),
        entry!(0x00d9_7050, hkp_broad_phase_lock_implementation(Ptr)),
        entry!(0x00d9_7060, hkp_broad_phase_unlock_implementation(Ptr)),
        entry!(0x00d9_be20, hkaabbtree_initialize_field_4(Ptr)),
        entry!(0x00d9_fb90, hkpdefaulttoiresourcemgr_construct(Ptr) -> Ptr),
        entry!(0x00da_2b90, hk_stack_tracer_constructor(Ptr) -> Ptr),
        entry!(
            0x00da_3400,
            hk_cpu_mopp_aabb_query_job_update_job_type_register(u32)
        ),
        entry!(
            0x00da_3480,
            hk_cpu_shape_ray_cast_job_update_job_type_register(u32)
        ),
        entry!(0x00da_cbd0, hkp_gskf_agent_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(
            0x00da_cc70,
            hkpgskfagent_initialize_create_agent_function(Ptr)
        ),
        entry!(0x00db_7ab0, hk_referenced_object_construct_3(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00db_7c90, hkversionpatchmanager_query_uid_version(Ptr, u32, u32) -> u32),
        entry!(0x00db_7d40, hkversionpatchmanager_query_uid_class_name(Ptr, u32, u32) -> u32),
        entry!(0x00db_c6e0, destroy_binary_packfile_writer(Ptr)),
        entry!(0x00dc_1040, hkversionutil_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00dc_1680, hk_structure_layout_hk_structure_layout_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00dc_5d30, tagfile_reader_construct(u32) -> u32),
        entry!(0x00dc_c130, hk_istream_construct(u32, u32) -> u32),
        entry!(0x00dd_51a0, hkpmoppcompiler_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00dd_51d0, hk_base_object_install_table(u32)),
        entry!(0x00dd_51f0, hkp_mopp_shape_mediator_get_primitive_properties(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00dd_55d0, hkp_mopp_cached_shape_mediator_get_primitive_properties(Ptr, u32, Ptr) -> u32),
        entry!(0x00dd_9130, hk_i_archive_construct(u32, u32, u32) -> u32),
        entry!(0x00dd_b2f0, install_table_2(u32, u32, u32)),
        entry!(0x00dd_c1a0, hk_statistics_process_register_process()),
        entry!(0x00dd_cb50, hk_debug_display_process_dtor(Ptr)),
        entry!(0x00dd_f050, hkstreamstatisticscollector_clear(Ptr)),
        entry!(0x00dd_fb70, hkp_shape_display_builder_environment_constructor(Ptr) -> Ptr),
        entry!(0x00dd_fb80, hkp_shape_display_builder_constructor(Ptr, Ptr) -> Ptr),
        entry!(0x00de_29b0, hkp_contact_point_viewer_construct(Ptr, u32, u32) -> Ptr),
        entry!(0x00de_3060, hkp_convex_radius_builder_construct(Ptr, Ptr) -> Ptr),
        entry!(0x00de_8f10, initialize_field_2c(Ptr)),
        entry!(0x00de_e720, point_to_path_get_runtime_info(Ptr, u32, u32)),
        entry!(0x00de_e7f0, point_to_path_get_constraint_info(Ptr, u32)),
        entry!(0x00df_8910, initialize_field_14(Ptr, Ptr) -> Ptr),
        entry!(
            0x00df_b490,
            hk_memory_resource_handle_external_link_cleanup_loaded_object(Ptr)
        ),
        entry!(0x00df_c850, hk_array_construct(Ptr, u32) -> Ptr),
        entry!(0x00df_dab0, query_field_4(Ptr) -> u32),
        entry!(0x00df_f8d0, construct_10(Ptr, u32) -> Ptr),
        entry!(0x00df_fa90, construct_11(Ptr, u32) -> Ptr),
        entry!(0x00e0_03d0, hk_array_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00e0_04f0, hk_array_construct_3(Ptr, u32) -> Ptr),
        entry!(0x00e0_1140, hkp_compressed_sampled_height_field_shape_get_triangle_flip_impl(Ptr, Ptr) -> Ptr),
        entry!(0x00e0_2ef0, hk_offset_only_stream_writer_constructor(Ptr) -> Ptr),
        entry!(0x00e0_4ea0, hk_object_resource_get_contents_type_name(Ptr) -> u32),
        entry!(0x00e0_59d0, hk_memory_stream_reader_set_mark(Ptr, u32) -> u32),
        entry!(0x00e0_bf20, hk_monitor_stream_string_map_string_map(Ptr) -> Ptr),
        entry!(0x00e0_bf30, hkmonitorstreamanalyzer_query_field_8(Ptr, u32) -> Ptr),
        entry!(0x00e0_f6e0, hkmonitorstreamanalyzer_construct(Ptr) -> Ptr),
        entry!(0x00e2_2c80, hkgpmesh_initialize_field_4(Ptr, u32, Ptr) -> Ptr),
        entry!(0x00e2_47a0, hkgpmesh_get_field_4(u32) -> u32),
        entry!(0x00e2_e9e0, hk_memory_resource_handle_constructor(Ptr) -> Ptr),
        entry!(0x00e2_ea20, hkresourcehandle_construct(Ptr, u32) -> Ptr),
        entry!(0x00e2_eb70, hk_memory_resource_container_constructor(Ptr, u32) -> Ptr),
        entry!(0x00e3_47c0, hk_string_ptr_construct(Ptr) -> Ptr),
        entry!(0x00e3_4800, hk_string_ptr_construct_2(Ptr, u32) -> Ptr),
        entry!(0x00e3_f8e0, hkx_attribute_hkx_attribute(Ptr) -> Ptr),
        entry!(0x00e3_f900, query(u32, u32) -> u32),
        entry!(
            0x00e4_1ef0,
            hkp_vehicle_ray_cast_wheel_collide_add_to_world(Ptr, u32)
        ),
        entry!(0x00e4_2550, hkpvehicleraycastwheelcollide_construct(Ptr) -> Ptr),
        entry!(0x00e4_5010, hkpprojectilegun_construct(Ptr, u32) -> Ptr),
        entry!(0x00e4_6660, hkp_first_person_gun_constructor(Ptr) -> Ptr),
        entry!(0x00e4_68b0, hk_array_construct_4(Ptr) -> u32),
        entry!(0x00e4_7400, hkp_linear_parametric_curve_is_closed_loop(Ptr, Ptr) -> Ptr),
        entry!(0x00e4_8a80, install_table_3(Ptr)),
        entry!(0x00e4_8de0, hkp_convex_vertices_connectivity_clear(Ptr)),
        entry!(0x00e4_90d0, destruct_5(Ptr)),
        entry!(0x00e4_a540, query_find_path(Ptr, u32, u32) -> u32),
        entry!(0x00e4_ad00, install_table_4(Ptr, u32) -> u32),
        entry!(0x00e4_ae80, install_table_5(Ptr, u32) -> u32),
        entry!(0x00e4_af60, construct_12(Ptr) -> u32),
        entry!(0x00e4_af80, construct_13(Ptr, u32) -> u32),
        entry!(0x00e4_e400, hk_array_construct_5(Ptr) -> u32),
        entry!(0x00e6_5e70, initialize_field_34(Ptr)),
    ]
}
