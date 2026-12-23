use engine_core::x87::x87_step;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

pub(super) fn component_projectile_at(e: &mut Engine, gun: u32, index: u32) -> u32 {
    const FIELD_2C: u32 = 0x2c;
    const VALUE: u32 = 4;
    let array = e.mem.u32(gun + FIELD_2C);
    e.mem.u32(array + VALUE * index)
}

pub(super) fn component_router_field(e: &mut Engine, offset: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + offset)
}

fn component_constraint_at(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    const FIELD_B0: u32 = 0xb0;
    const FIELD_AC: u32 = 0xac;
    const STRIDE: u32 = 0x30;
    const ENTITY_SLAVES_DATA: u32 = 0xb4;
    const STRIDE_2: u32 = 4;
    let me = this.addr();
    let masters = i32::from(e.mem.u16(me + FIELD_B0));
    if index < masters {
        let data = e.mem.u32(me + FIELD_AC);
        e.mem.u32(
            ((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(STRIDE)).wrapping_add(data),
        )
    } else {
        let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
        e.mem.u32(data.wrapping_add(
            (u32::from_ne_bytes((index - masters).to_ne_bytes())).wrapping_mul(STRIDE_2),
        ))
    }
}

fn component_key(e: &mut Engine, record: u32, offset: u32) -> u32 {
    const STEP: u32 = 0xcc;
    const STEP_2: u32 = 0x20;
    let object = e.mem.u32(record.wrapping_add(offset));
    let group = e.mem.u32(object.wrapping_add(STEP));
    u32::from(e.mem.u16(group.wrapping_add(STEP_2)))
}

fn component_release_tree(e: &mut Engine, tree: u32) {
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 8;
    const ARGUMENT_2: u32 = 0x50;
    if tree != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_7850,
            crate::havok::methods::hk_kd_tree_destructor(e, crate::word_as(tree))
        );
        let heap = component_router_field(e, ARGUMENT);
        e.vcall(heap, SLOT, &args![tree, ARGUMENT_2]);
    }
}

fn component_new_tree(e: &mut Engine, cinfo: u32) -> u32 {
    const ARGUMENT: u32 = 0x10;
    const SLOT: u32 = 4;
    const ARGUMENT_2: u32 = 0x50;
    let heap = component_router_field(e, ARGUMENT);
    let block = e.vcall(heap, SLOT, &args![ARGUMENT_2]).u32();
    if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_7970,
            crate::havok::operations::hk_kd_tree_hk_kd_tree(
                e,
                crate::word_as(block),
                crate::word_as(cinfo)
            )
        )
        .addr()
    } else {
        0
    }
}

fn component_pass_is_due(e: &mut Engine, this: u32, step: u32) -> bool {
    const FIELD_C: u32 = 0xc;
    let interval = e.mem.f32(this + FIELD_C);
    let reached = e.mem.f32(step);
    interval <= reached
}

fn component_key_2(e: &mut Engine, list: u32) -> u32 {
    const STEP: u32 = 0x1a;
    const STRIDE: u32 = 4;
    const STEP_2: u32 = 4;
    const STEP_3: u32 = 0xd4;
    let index = u32::from(e.mem.u8(list.wrapping_add(STEP)));
    let object = e.mem.u32(
        list.wrapping_add(index.wrapping_mul(STRIDE))
            .wrapping_add(STEP_2),
    );
    e.mem.u32(object.wrapping_add(STEP_3))
}

fn component_begin_commands(e: &mut Engine, this: u32) {
    const FIELD_8: u32 = 8;
    let section = e.mem.u32(this + FIELD_8);
    e.call(0x00fd_f05c, &args![section]);
}

fn component_end_commands(e: &mut Engine, this: u32) -> u32 {
    const FIELD_4: u32 = 4;
    const BLOCK_BYTES: u32 = 8;
    const FIELD_8: u32 = 8;
    let archive = e.mem.u32(this + FIELD_4);
    let mut ok = false;
    if archive != 0 {
        let scratch = e.mem.alloc(BLOCK_BYTES);
        let answer = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d6_07e0,
            crate::havok::methods::hk_oarchive_is_ok(
                e,
                crate::word_as(archive),
                crate::word_as(scratch)
            )
        );
        ok = e.mem.u8(answer) != 0;
        e.mem.free(scratch);
    }
    let section = e.mem.u32(this + FIELD_8);
    e.call(0x00fd_f100, &args![section]);
    u32::from(!ok)
}

fn component_compare_flags(a: f64, b: f64) -> u8 {
    const VALUE: u8 = 0x45;
    const VALUE_2: u8 = 0x40;
    if a.is_nan() || b.is_nan() {
        VALUE
    } else if a > b {
        0
    } else if a < b {
        1
    } else {
        VALUE_2
    }
}

fn component_entity_of(e: &mut Engine, handle: u32) -> u32 {
    const FIELD_18: u32 = 0x18;
    const FIELD_10: u32 = 0x10;
    if e.mem.u8(handle + FIELD_18) == 1 {
        handle.wrapping_add(u32::from_ne_bytes(
            i32::from(e.mem.i8(handle + FIELD_10)).to_ne_bytes(),
        ))
    } else {
        0
    }
}

fn component_word(source: u32, e: &mut Engine, index: u32) -> f32 {
    const VALUE: u32 = 2;
    f32::from(e.mem.u16(source + VALUE * index))
}

fn component_fcom_ah(st0: f64, st1: f64) -> u8 {
    const VALUE: u8 = 0x45;
    const VALUE_2: u8 = 0x40;
    if st0.is_nan() || st1.is_nan() {
        VALUE
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        1
    } else {
        VALUE_2
    }
}

fn component_copy_bits(from: u32, to: u32, e: &mut Engine, offset: u32) {
    let word = e.mem.u32(from + offset);
    e.mem.set_u32(to + offset, word);
}

fn component_copy_float(from: u32, to: u32, e: &mut Engine, offset: u32) {
    let word = e.mem.u32(from + offset);
    e.mem
        .set_u32(to + offset, engine_core::x87::x87_quiet_bits(word));
}

fn component_pedal(e: &mut Engine, this: Ptr, instance: Ptr, status: Ptr) -> f32 {
    const FIELD_CC: u32 = 0xcc;
    const M_AUTO_REVERSE: u32 = 0x14;
    const M_POSITION_Y: u32 = 0xc;
    let reversing = (e.mem.u8(instance.addr() + FIELD_CC)) != 0;
    let auto = e.mem.u8(this.byte_add(M_AUTO_REVERSE).addr()) != 0;
    let value = engine_core::x87::x87_quiet(e.mem.f32(status.byte_add(M_POSITION_Y).addr()));
    if reversing && auto {
        -value
    } else {
        value
    }
}

// Typed from 00c9c390
pub fn hkpentity_get(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    component_constraint_at(e, this, index)
}

// Typed from 00c9c3c0
pub fn hkpentity_get_2(e: &mut Engine, this: Ptr, index: i32) -> u32 {
    component_constraint_at(e, this, index)
}

// Typed from 00cb3f90
pub fn hkpworldoperationutil_release(e: &mut Engine, result: Ptr, a: Ptr, b: Ptr) -> Ptr {
    const ISLAND_ENTITIES: u32 = 0x48;
    const FIELD_D4: u32 = 0xd4;
    let before = if b.addr() == 0 {
        false
    } else if a.addr() == 0 {
        true
    } else {
        let first_of_a = e.mem.u32(e.mem.u32(a.addr() + ISLAND_ENTITIES));
        let first_of_b = e.mem.u32(e.mem.u32(b.addr() + ISLAND_ENTITIES));
        e.mem.u32(first_of_a + FIELD_D4) < e.mem.u32(first_of_b + FIELD_D4)
    };
    e.mem.set_u8(result.addr(), u8::from(before));
    result
}

// Typed from 00cd8190
pub fn hkp_sphere_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    const PROFILE_BEGIN_CAST_RAY: u32 = 0x010c_b5f4;
    const M_RADIUS: u32 = 0x10;
    const PROFILE_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, PROFILE_BEGIN_CAST_RAY);
    let radius = engine_core::x87::x87_quiet(e.mem.f32(this.byte_add(M_RADIUS).addr()));
    e.inline_helper()
        .call(0x00cd_85c0, &args![result, radius, input, output]);
    super::sdk::monitor_record(e, PROFILE_END);
    result
}

// Typed from 00ce1500
pub fn initialize(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    const VALUE: u32 = 4;
    const STEP: u32 = 2;
    const STEP_2: u32 = 3;
    const LENGTH_EPSILON: u32 = 0x0104_da4c;
    let lanes = [
        e.mem.f32(this.addr()),
        e.mem.f32(this.addr() + VALUE),
        e.mem.f32(this.addr() + VALUE * STEP),
        e.mem.f32(this.addr() + VALUE * STEP_2),
    ];
    let squares = [
        (lanes[0]) * (lanes[0]),
        (lanes[1]) * (lanes[1]),
        (lanes[2]) * (lanes[2]),
        (lanes[3]) * (lanes[3]),
    ];
    let length = ((squares[2]) + ((squares[1]) + (squares[0]))).sqrt();
    let epsilon = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(LENGTH_EPSILON),
    )));
    let longer = epsilon < f64::from(length);
    e.mem.set_u8(out.addr(), u8::from(longer));
    out
}

// Typed from 00cf74e0
pub fn get_u32(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 8;
    let first_key = component_key(e, first.addr(), ARGUMENT);
    let second_key = component_key(e, second.addr(), ARGUMENT);
    let less = if first_key < second_key {
        true
    } else if first_key != second_key {
        false
    } else {
        component_key(e, first.addr(), ARGUMENT_2) < component_key(e, second.addr(), ARGUMENT_2)
    };
    e.mem.set_u8(out.addr(), u8::from(less));
    out.addr()
}

// Typed from 00d01d20
pub fn hkp_world_memory_util_watch_heap_memory(e: &mut Engine, world: Ptr) {
    const SLOT: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const SLOT_2: u32 = 0x24;
    const PROFILE_WATCH_DOG: u32 = 0x010c_cb6c;
    const SLOT_3: u32 = 0x10;
    const PROFILE_END: u32 = 0x010c_41f8;
    const OUT_OF_MEMORY_FLAG: u32 = 0x0126_9200;
    let w = world.addr();
    if engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3570,
        crate::havok::hkpworld_a::memory_watch_dog(e, crate::word_as(w))
    )
    .addr()
        == 0
    {
        return;
    }
    let watch_dog = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_3570,
        crate::havok::hkpworld_a::memory_watch_dog(e, crate::word_as(w))
    )
    .addr();
    let size = e.vcall(watch_dog, SLOT, &args![]).u32();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    if !e.vcall(allocator, SLOT_2, &args![size]).bool() {
        super::sdk::monitor_record(e, PROFILE_WATCH_DOG);
        let watch_dog = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, crate::word_as(w))
        )
        .addr();
        e.vcall(watch_dog, SLOT_3, &args![w]);
        super::sdk::monitor_record(e, PROFILE_END);
    }
    if e.mem.u32(OUT_OF_MEMORY_FLAG) != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_8040,
            crate::havok::fields::hk_set_out_of_memory_state(e, 0u32)
        );
    }
}

// Typed from 00d0a560
pub fn build_tree_single_threaded(e: &mut Engine, this: Ptr, tree_slot: Ptr, collidables: Ptr) {
    const FRAME_BYTES: u32 = 0x70;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_24: u32 = 0x24;
    const FIELD_30: u32 = 0x30;
    const FIELD_58: u32 = 0x58;
    const SLOT: u32 = 0x40;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const FIELD_5: u32 = 5;
    const LABEL_BUILD_SINGLE: u32 = 0x010c_d2a4;
    const PROFILE_END: u32 = 0x010c_41f8;
    let this = this.addr();
    let slot = tree_slot.addr();
    let collidables = collidables.addr();
    e.with_stack(FRAME_BYTES, |e, frame| {
        let base = frame.addr();
        let (buffers, mediator, cinfo) = (base + FIELD_1C, base + FIELD_24, base + FIELD_30);
        let world = e.mem.u32(this + FIELD_1C);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_df50, crate::havok::collision_utilities::hkpcollidablemediator_scene::hkp_collidable_mediator_ctor(e,crate::word_as(mediator),crate::word_as(collidables),crate::word_as(world)));
        let old = e.mem.u32(slot);
        component_release_tree(e, old);
        let count = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_e000,
            crate::havok::methods::hkp_collidable_mediator_get_num_primitives(
                e,
                crate::word_as(mediator)
            )
        );
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_76d0,
            crate::havok::data_containers::hk_kd_tree_cinfo_hk_kd_tree_cinfo(
                e,
                crate::word_as(cinfo)
            )
        ))
        .ptr::<()>();
        let world = e.mem.u32(this + FIELD_1C);
        let broad_phase = e.mem.u32(world + FIELD_58);
        e.vcall(
            broad_phase,
            SLOT,
            &args![cinfo + FIELD_10, cinfo + FIELD_20],
        );
        e.mem.set_u32(cinfo, count);
        e.mem.set_u8(cinfo + FIELD_5, 0);
        let tree = component_new_tree(e, cinfo);
        e.mem.set_u32(slot, tree);
        super::sdk::monitor_record(e, LABEL_BUILD_SINGLE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_d800,
            crate::havok::components::hk_kd_tree_building_utils_allocate_buffers(
                e,
                crate::word_as(buffers),
                crate::word_as(count)
            )
        );
        let projected = e.mem.u32(buffers);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_dab0, crate::havok::kdtree_and_streams::hkkdtreebuildingutils_dispatch::hk_kd_tree_building_utils_project_primitives(e,crate::word_as(mediator),crate::word_as(0u32),crate::word_as(count),crate::word_as(projected)));
        let tree = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_db30,
            crate::havok::operations::hk_kd_tree_building_utils_build_tree_ov2(
                e,
                crate::word_as(buffers),
                crate::word_as(tree)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_d840,
            crate::havok::components::hk_kd_tree_building_utils_deallocate_buffers(
                e,
                crate::word_as(buffers),
                crate::word_as(count)
            )
        );
        super::sdk::monitor_record(e, PROFILE_END);
    });
}

// Typed from 00d0b280
pub fn hkp_default_world_maintenance_mgr_perform_maintenance(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    const LABEL_FIRST: u32 = 0x010c_d380;
    const LABEL_MAINTENANCE: u32 = 0x010c_d378;
    const LABEL_NO_SPLIT: u32 = 0x010c_d36c;
    const LABEL_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_FIRST, LABEL_MAINTENANCE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb6f30,
        crate::havok::world_simulation::split_simulation_islands(e, crate::word_as(world))
    );
    if component_pass_is_due(e, this.addr(), step.addr()) {
        super::sdk::monitor_record(e, LABEL_NO_SPLIT);
        e.inline_helper()
            .call(0x00d0_b3e0, &args![this, world, step]);
    }
    super::sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d0b350
pub fn hkp_default_world_maintenance_mgr_perform_maintenance_no_split(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    step: Ptr,
) {
    const LABEL_FIRST: u32 = 0x010c_d380;
    const LABEL_NO_SPLIT: u32 = 0x010c_d36c;
    const LABEL_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_FIRST, LABEL_NO_SPLIT);
    if component_pass_is_due(e, this.addr(), step.addr()) {
        e.inline_helper()
            .call(0x00d0_b3e0, &args![this, world, step]);
    }
    super::sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d0bc80
pub fn hkpcontinuoussimulation_get_step(e: &mut Engine, out: Ptr, first: Ptr, second: Ptr) -> u32 {
    const STEP: u32 = 0x30;
    let first_list = e.mem.u32(first.addr().wrapping_add(STEP));
    let second_list = e.mem.u32(second.addr().wrapping_add(STEP));
    let less = if component_key_2(e, first_list) < component_key_2(e, second_list) {
        true
    } else if component_key_2(e, first_list) == component_key_2(e, second_list) {
        first_list < second_list
    } else {
        false
    };
    e.mem.set_u8(out.addr(), u8::from(less));
    out.addr()
}

// Typed from 00d0ed10
pub fn hkp_continuous_simulation_advance_time_internal(e: &mut Engine, this: Ptr) -> u32 {
    const PROFILE_TT_PHYSICS: u32 = 0x010c_c568;
    const WORD_28: u32 = 0x28;
    const PROFILE_TT_RECOLLIDE_AFTER_STEP_FAILURE: u32 = 0x010c_d4f8;
    const PROFILE_END: u32 = 0x010c_41f8;
    const EVENT_COUNT: u32 = 0x34;
    const PROFILE_TT_TOIS: u32 = 0x010c_d4f0;
    const FLOAT_14: u32 = 0x14;
    super::sdk::monitor_record(e, PROFILE_TT_PHYSICS);
    if e.mem.u32(this.byte_add(WORD_28).addr()) != 0 {
        super::sdk::monitor_record(e, PROFILE_TT_RECOLLIDE_AFTER_STEP_FAILURE);
        let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_8820, crate::havok::simple_contacts::hkpsimulation_dispatch::hkp_simulation_re_collide_after_step_failure(e,crate::word_as(this)); registers this).u32();
        if result != 0 {
            super::sdk::monitor_record(e, PROFILE_END);
            super::sdk::monitor_record(e, PROFILE_END);
            return result;
        }
        super::sdk::monitor_record(e, PROFILE_END);
    }
    let target = engine_core::x87::x87_quiet(engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_89c0, crate::havok::simple_contacts::hkpsimulation_callback::hkp_simulation_snap_simulate_time_and_get_time_to_advance_to(e,crate::word_as(this)); registers this).f32());
    if e.mem.i32(this.byte_add(EVENT_COUNT).addr()) != 0 {
        super::sdk::monitor_record(e, PROFILE_TT_TOIS);
        let result = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_e9c0, crate::havok::world_simulation::handle_all_tois_till(e, crate::word_as(this), crate::word_as(target)); inline)).u32();
        if result != 0 {
            e.mem.set_u32(this.byte_add(WORD_28).addr(), result);
            super::sdk::monitor_record(e, PROFILE_END);
            super::sdk::monitor_record(e, PROFILE_END);
            return result;
        }
        super::sdk::monitor_record(e, PROFILE_END);
    }
    e.mem.set_u32(this.byte_add(WORD_28).addr(), 0);
    e.mem.set_f32(this.byte_add(FLOAT_14).addr(), target);
    super::sdk::monitor_record(e, PROFILE_END);
    0
}

// Typed from 00d0fe00
pub fn hkp_continuous_simulation_advance_time(e: &mut Engine, this: Ptr) -> u32 {
    const FLOAT_20: u32 = 0x20;
    const FLOAT_14: u32 = 0x14;
    const SIM_ENTITIES_MAP: u32 = 0x3c;
    const FIELD_4: u32 = 4;
    const MASK: u32 = 0x7fff_ffff;
    const WORLD: u32 = 0xc;
    const WORLD_COLLISION_INPUT: u32 = 0x78;
    const SLOT: u32 = 0x40;
    const ABORT_FLAG: u32 = 0x0126_9200;
    const VALUE: u32 = 3;
    const WORLD_POST_SIMULATION_LISTENER_COUNT: u32 = 0x168;
    const PROFILE_TT_POST_SIM_CB: u32 = 0x010c_c540;
    const PROFILE_END: u32 = 0x010c_41f8;
    let result = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_ed10,
        crate::havok::simulation_operations::hkp_continuous_simulation_advance_time_internal(
            e,
            crate::word_as(this)
        ); inline);
    let target = e.mem.f32(this.byte_add(FLOAT_20).addr());
    let current = e.mem.f32(this.byte_add(FLOAT_14).addr());
    if target <= current {
        if ((e.mem.u32((this.addr() + SIM_ENTITIES_MAP) + FIELD_4)) & MASK) != 0 {
            let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()))).addr();
            let input = e.mem.u32(world + WORLD_COLLISION_INPUT);
            e.vcall(
                this.addr(),
                SLOT,
                &args![input, this.addr() + SIM_ENTITIES_MAP],
            );
        }
        if e.mem.u32(ABORT_FLAG) == 1 {
            return VALUE;
        }
        let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()))).addr();
        if e.mem.u32(world + WORLD_POST_SIMULATION_LISTENER_COUNT) != 0 {
            super::sdk::monitor_record(e, PROFILE_TT_POST_SIM_CB);
            let world = (Ptr::<()>::new(e.mem.u32(this.byte_add(WORLD).addr()))).addr();
            engine_core::typed_call!(
                super::FAMILY,
                0x00d0_1380,
                super::listeners::world_post_simulation(e, Ptr::new(world))
            );
            super::sdk::monitor_record(e, PROFILE_END);
        }
    }
    result
}

// Typed from 00d216e0
pub fn hkp_shape_collection_get_maximum_projection(
    e: &mut Engine,
    this: Ptr,
    direction: Ptr,
) -> f32 {
    const LABEL_MAXIMUM_PROJECTION: u32 = 0x010c_e228;
    const MINIMUM_FLOAT: u32 = 0x0104_e148;
    const FIELD_10: u32 = 0x10;
    const FRAME_BYTES: u32 = 0x210;
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0x14;
    const SLOT_3: u32 = 0xc;
    const LABEL_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_MAXIMUM_PROJECTION);
    let mut maximum = engine_core::x87::x87_quiet(e.mem.f32(MINIMUM_FLOAT));
    let container = this.addr() + FIELD_10;
    e.with_stack(FRAME_BYTES, |e, buffer| {
        let mut key = e.vcall(container, SLOT, &args![]).u32();
        while key != u32::MAX {
            let child = e.vcall(container, SLOT_2, &args![key, buffer]).u32();
            let projection = e.vcall(child, SLOT_3, &args![direction]).f32();
            if projection.partial_cmp(&maximum) != Some(core::cmp::Ordering::Less) {
                maximum = engine_core::x87::x87_quiet(projection);
            }
            key = e.vcall(container, SLOT_3, &args![key]).u32();
        }
    });
    super::sdk::monitor_record(e, LABEL_END);
    maximum
}

// Typed from 00d217d0
pub fn update_in_order(e: &mut Engine, this: Ptr, input: Ptr, parent_body: Ptr, collector: Ptr) {
    const LABEL_RAY_CAST_COLLECT: u32 = 0x010c_e1f8;
    const FIELD_10: u32 = 0x10;
    const FIELD_24: u32 = 0x24;
    const VALUE_2: u32 = 0x20;
    const SHAPE_BUFFER_SIZE: u32 = 0x200;
    const FIELD_20: u32 = 0x20;
    const SLOT: u32 = 8;
    const SLOT_2: u32 = 0;
    const SLOT_3: u32 = 0x14;
    const FIELD_8: u32 = 8;
    const FIELD_4: u32 = 4;
    const FIELD_C: u32 = 0xc;
    const SLOT_4: u32 = 0x24;
    const SLOT_5: u32 = 0xc;
    const LABEL_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_RAY_CAST_COLLECT);
    let container = this.addr() + FIELD_10;
    let filter = e.mem.u32(input.addr() + FIELD_24);
    e.with_stack(VALUE_2 + SHAPE_BUFFER_SIZE, |e, frame| {
        let body = frame.addr();
        let answer = frame.addr() + FIELD_10;
        let buffer = frame.addr() + FIELD_20;
        let mut key = e.vcall(container, SLOT, &args![]).i32();
        while key != (-1) {
            let wanted = if filter == 0 {
                true
            } else {
                let verdict = e
                    .vcall(filter, SLOT_2, &args![answer, input, this, container, key])
                    .u32();
                e.mem.u8(verdict) != 0
            };
            if wanted {
                let child = e.vcall(container, SLOT_3, &args![key, buffer]).u32();
                let parent_motion = e.mem.u32(parent_body.addr() + FIELD_8);
                e.mem.set_u32(body, child);
                e.mem.set_i32(body + FIELD_4, key);
                e.mem.set_u32(body + FIELD_8, parent_motion);
                e.mem.set_u32(body + FIELD_C, parent_body.addr());
                e.vcall(child, SLOT_4, &args![input, body, collector]);
            }
            key = e.vcall(container, SLOT_5, &args![key]).i32();
        }
    });
    super::sdk::monitor_record(e, LABEL_END);
}

// Typed from 00d43aa0
pub fn hkp_shape_collection_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    entry: Ptr,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
) {
    const LABEL_SHAPE_COLLECTION: u32 = 0x010c_f300;
    const SLOT: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const VALUE_2: u32 = 0x20;
    const CHILD_SHAPE_BUFFER: u32 = 0x200;
    const FIELD_20: u32 = 0x20;
    const SLOT_2: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const STEP: u32 = 8;
    const PROFILE_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(entry.addr());
    let collection = e.vcall(owner, SLOT, &args![]).u32();
    let entry_word = e.mem.u32(entry.addr() + FIELD_8);
    let mut remaining = (e.mem.i32(this.addr() + FIELD_10)).wrapping_sub(1);
    let mut pair = e.mem.u32(this.addr() + FIELD_C);
    e.with_stack(VALUE_2 + CHILD_SHAPE_BUFFER, |e, frame| {
        let record = frame.addr();
        let buffer = frame.addr() + FIELD_20;
        while remaining >= 0 {
            let key = e.mem.u32(pair);
            let child = e.vcall(collection, SLOT_2, &args![key, buffer]).u32();
            e.mem.set_u32(record, child);
            e.mem.set_u32(record + FIELD_4, key);
            e.mem.set_u32(record + FIELD_8, entry_word);
            e.mem.set_u32(record + FIELD_C, entry.addr());
            let agent = e.mem.u32(pair + FIELD_4);
            e.vcall(agent, SLOT_2, &args![record, a, b, c, d]);
            pair = pair.wrapping_add(STEP);
            remaining -= 1;
        }
    });
    super::sdk::monitor_record(e, PROFILE_END);
}

// Typed from 00d43cd0
pub fn hkp_shape_collection_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: u32,
    input: u32,
    output: u32,
) {
    const LABEL_SHAPE_COLLECTION: u32 = 0x010c_f300;
    const SLOT: u32 = 0x10;
    const FIELD_8: u32 = 8;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const VALUE_2: u32 = 0x20;
    const CHILD_SHAPE_BUFFER: u32 = 0x200;
    const FIELD_20: u32 = 0x20;
    const SLOT_2: u32 = 0x14;
    const FIELD_4: u32 = 4;
    const SLOT_3: u32 = 0xc;
    const STEP: u32 = 8;
    const PROFILE_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_SHAPE_COLLECTION);
    let owner = e.mem.u32(body_a.addr());
    let collection = e.vcall(owner, SLOT, &args![]).u32();
    let entry_word = e.mem.u32(body_a.addr() + FIELD_8);
    let mut remaining = (e.mem.i32(this.addr() + FIELD_10)).wrapping_sub(1);
    let mut pair = e.mem.u32(this.addr() + FIELD_C);
    e.with_stack(VALUE_2 + CHILD_SHAPE_BUFFER, |e, frame| {
        let record = frame.addr();
        let buffer = frame.addr() + FIELD_20;
        e.mem.set_u32(record + FIELD_8, entry_word);
        e.mem.set_u32(record + FIELD_C, body_a.addr());
        while remaining >= 0 {
            let key = e.mem.u32(pair);
            let child = e.vcall(collection, SLOT_2, &args![key, buffer]).u32();
            e.mem.set_u32(record + FIELD_4, key);
            e.mem.set_u32(record, child);
            let agent = e.mem.u32(pair + FIELD_4);
            e.vcall(agent, SLOT_3, &args![record, body_b, input, output]);
            if e.mem.u8(output + FIELD_4) != 0 {
                break;
            }
            pair = pair.wrapping_add(STEP);
            remaining -= 1;
        }
    });
    super::sdk::monitor_record(e, PROFILE_END);
}

// Typed from 00d48420
pub fn hkserializeutil_get_limit(e: &mut Engine, text: u32) -> u32 {
    const LIMIT: u8 = 0x20;
    let mut at = text;
    while e.mem.u8(at) == LIMIT {
        at = at.wrapping_add(1);
    }
    at
}

// Typed from 00d48440
pub fn find_text_value(e: &mut Engine, haystack: u32, needle: u32, destination: u32) -> u32 {
    const LIMIT: u8 = 0x3d;
    const LIMIT_2: u8 = 0x22;
    const ARGUMENT: u32 = 0x22;
    let found = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1130,
        crate::dispatch::forward::hk_string_str_str(
            e,
            crate::word_as(haystack),
            crate::word_as(needle)
        )
    )
    .addr();
    if found == 0 {
        return 0;
    }
    let length = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_10d0, crate::havok::streams_and_strings::hkstring_dispatch::hk_string_str_len(e,crate::word_as(needle)); registers needle).u32();
    let after_key = found.wrapping_add(length);
    let equals = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_8420,
        crate::havok::simulation_operations::hkserializeutil_get_limit(e, crate::word_as(after_key)); inline);
    if e.mem.u8(equals) != LIMIT {
        return 0;
    }
    let quote = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d4_8420,
        crate::havok::simulation_operations::hkserializeutil_get_limit(e, crate::word_as(equals.wrapping_add(1))); inline);
    if e.mem.u8(quote) != LIMIT_2 {
        return 0;
    }
    let start = quote.wrapping_add(1);
    let end = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1140,
        crate::dispatch::forward::hk_string_str_chr(
            e,
            crate::word_as(start),
            crate::word_as(ARGUMENT)
        )
    )
    .addr();
    if end == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c50,
        crate::havok::operations::hk_string_ptr_set(
            e,
            crate::word_as(destination),
            crate::word_as(start),
            crate::word_as(end.wrapping_sub(start))
        )
    );
    1
}

// Typed from 00d4da60
pub fn hkp_dashpot_action_apply_action(e: &mut Engine, this: Ptr, step_info: Ptr) {
    const PROFILE_BEGIN: u32 = 0x010d_09c0;
    const FIELD_8: u32 = 8;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const TIME_SCALE: u32 = 0x010d_09b8;
    const FRAME_BYTES: u32 = 0x30;
    const FIELD_10: u32 = 0x10;
    const FIELD_20: u32 = 0x20;
    const ENTITY_TRANSFORM: u32 = 0xf0;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const ENTITY_LINEAR_VELOCITY: u32 = 0x1b0;
    const FIELD_44: u32 = 0x44;
    const FIELD_50: u32 = 0x50;
    const MINUS_ONE: u32 = 0x0101_2054;
    const ENTITY_MOTION: u32 = 0xe0;
    const SLOT: u32 = 0x50;
    const PROFILE_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, PROFILE_BEGIN);
    let me = this.addr();
    let delta = e.mem.f32(step_info.addr() + FIELD_8);
    let (entity_a, entity_b) = (e.mem.u32(me + FIELD_18), e.mem.u32(me + FIELD_1C));
    let time_scale = e.mem.f64(TIME_SCALE);
    let scaled = (x87_step(f64::from(delta)) * time_scale).single();
    e.with_stack(FRAME_BYTES, |e, block| {
        let (world_b, world_a, reaction) = (
            block.addr(),
            block.addr() + FIELD_10,
            block.addr() + FIELD_20,
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(world_a),
                crate::word_as(entity_a + ENTITY_TRANSFORM),
                crate::word_as(me + FIELD_20)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(world_b),
                crate::word_as(entity_b + ENTITY_TRANSFORM),
                crate::word_as(me + FIELD_30)
            )
        );
        let spring = e.mem.f32(me + FIELD_40);
        let spring_step = crate::native::to_float(f64::from(spring) * f64::from(scaled));
        let velocity_a = super::sdk::load4(e, entity_a + ENTITY_LINEAR_VELOCITY);
        let velocity_b = super::sdk::load4(e, entity_b + ENTITY_LINEAR_VELOCITY);
        let relative_velocity = super::sdk::sub4(velocity_a, velocity_b);
        let damping = e.mem.f32(me + FIELD_44);
        let damping_step = crate::native::to_float(f64::from(scaled) * f64::from(damping));
        let separation =
            super::sdk::sub4(super::sdk::load4(e, world_a), super::sdk::load4(e, world_b));
        let pull = separation.map(|lane| spring_step * lane);
        super::sdk::store4(e, me + FIELD_50, pull);
        let drag = relative_velocity.map(|lane| damping_step * lane);
        let impulse = super::sdk::add4(drag, pull);
        super::sdk::store4(e, me + FIELD_50, impulse);
        let minus_one = e.mem.f32(MINUS_ONE);
        super::sdk::store4(e, reaction, impulse.map(|lane| minus_one * lane));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, crate::word_as(entity_a))
        );
        e.vcall(entity_a + ENTITY_MOTION, SLOT, &args![reaction, world_a]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, crate::word_as(entity_b))
        );
        e.vcall(
            entity_b + ENTITY_MOTION,
            SLOT,
            &args![me + FIELD_50, world_b],
        );
    });
    super::sdk::monitor_record(e, PROFILE_END);
}

// Typed from 00d65520
pub fn hkp_shape_display_viewer_post_simulation_callback(e: &mut Engine, this: Ptr, world: u32) {
    const LABEL_VIEWER: u32 = 0x010d_1a70;
    const FIELD_34: u32 = 0x34;
    const STEP: u32 = 0x14;
    const STEP_2: u32 = 0x2c;
    const SLOT: u32 = 0x10;
    const PROFILE_END: u32 = 0x010c_41f8;
    let this = this.addr();
    super::sdk::monitor_record(e, LABEL_VIEWER);
    if e.mem.u8(this + FIELD_34) != 0 {
        let target = e.mem.u32(this - STEP);
        e.vcall(this - STEP_2, SLOT, &args![target, world]);
    }
    super::sdk::monitor_record(e, PROFILE_END);
}

// Typed from 00d94340
pub fn hk_cpu_split_simulation_island_job(
    e: &mut Engine,
    _owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    const LABEL_TT_SPLIT_ISLE: u32 = 0x010d_3e78;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const STEP: u32 = 0x5c;
    const PROFILE_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_TT_SPLIT_ISLE);
    let job = job.addr();
    let first = e.mem.u32(job + FIELD_14);
    let island = e.mem.u32(job + FIELD_18);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_42f0,
        crate::havok::data_containers::hk_cpu_split_simulation_island_job_update_island_call(
            e,
            crate::word_as(first),
            crate::word_as(island.wrapping_add(STEP))
        )
    );
    super::sdk::monitor_record(e, PROFILE_END);
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0)
    )
}

// Typed from 00d944d0
pub fn hk_cpu_solve_apply_gravity_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
    const LABEL_ST_APP_GRAV: u32 = 0x010d_3e98;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const STEP: u32 = 0x1e0;
    const LABEL_JOB_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_APP_GRAV);
    let job = job.addr();
    let state = e.mem.u32(owner.addr());
    let first = e.mem.u32(job + FIELD_20);
    let second_word = e.mem.u32(job + FIELD_24);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d8_9ed0,
        crate::havok::island_solver::hkpsolver_vector::solver_elements_are_cleared_by_type(
            e,
            crate::word_as(state.wrapping_add(STEP)),
            crate::word_as(first),
            crate::word_as(second_word)
        )
    );
    super::sdk::monitor_record(e, LABEL_JOB_END);
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0)
    )
}

// Typed from 00d94670
pub fn hk_cpu_solve_integrate_velocities_job(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
    const LABEL_ST_INT_VEL: u32 = 0x010d_3eac;
    const FRAME_BYTES: u32 = 4;
    const STEP: u32 = 0x1e0;
    const FIELD_28: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_2C: u32 = 0x2c;
    const LABEL_JOB_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_INT_VEL);
    let job = job.addr();
    let state = e.mem.u32(owner.addr());
    let flag = e.with_stack(FRAME_BYTES, |e, cell| {
        let words = [
            state.wrapping_add(STEP),
            e.mem.u32(job + FIELD_28),
            e.mem.u32(job + FIELD_20),
            e.mem.u32(job + FIELD_24),
        ];
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d8_9f80, crate::havok::island_solver::hkpsolver_link::solver_integration_limits_and_advances_each_element_type(e,crate::word_as(words[0]),crate::word_as(words[1]),crate::word_as(words[2]),crate::word_as(words[3]),crate::word_as(cell)));
        e.mem.u8(cell.addr())
    });
    e.mem.set_u8(job + FIELD_2C, flag);
    super::sdk::monitor_record(e, LABEL_JOB_END);
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0)
    )
}

// Typed from 00d94730
pub fn hkpcpusolveconstraintsjobs_query_export_impulses_and_rhs(
    e: &mut Engine,
    owner: Ptr,
    second: u32,
    job: Ptr,
) -> u32 {
    const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
    const LABEL_ST_SOLVER_EXPORT: u32 = 0x010d_3eb8;
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const STEP: u32 = 0x1e0;
    const LABEL_JOB_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_SOLVER_EXPORT);
    let job = job.addr();
    let block = e.mem.u32(job + FIELD_20);
    let state = e.mem.u32(owner.addr());
    let words = [
        e.mem.u32(block + FIELD_10),
        e.mem.u32(block + FIELD_C),
        e.mem.u32(block + FIELD_8),
    ];
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00df_0680,
        crate::dispatch::forward::hk_export_impulses_and_rhs(
            e,
            crate::word_as(state.wrapping_add(STEP)),
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2])
        )
    );
    super::sdk::monitor_record(e, LABEL_JOB_END);
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0)
    )
}

// Typed from 00d94df0
pub fn hk_cpu_build_accumulators_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    const LABEL_LT_INTEGRATE: u32 = 0x010c_c5c4;
    const LABEL_ST_BUILD_ACCUMULATORS: u32 = 0x010d_3ef4;
    const FIELD_24: u32 = 0x24;
    const FIELD_18: u32 = 0x18;
    const FIELD_1: u32 = 1;
    const STEP: u32 = 7;
    const FIELD_30: u32 = 0x30;
    const FIELD_20: u32 = 0x20;
    const STRIDE: u32 = 4;
    const FIELD_26: u32 = 0x26;
    const STEP_2: u32 = 0xe0;
    const ARGUMENT: u32 = 0xe0;
    const LABEL_JOB_END: u32 = 0x0107_6f38;
    super::sdk::monitor_start_record(e, LABEL_LT_INTEGRATE, LABEL_ST_BUILD_ACCUMULATORS);
    let job = job.addr();
    let index = u32::from(e.mem.u16(job + FIELD_24));
    let set = e.mem.u32(job + FIELD_18);
    let accumulators =
        ((index + FIELD_1).wrapping_shl(STEP)).wrapping_add(e.mem.u32(set + FIELD_30));
    let motions = e
        .mem
        .u32(job + FIELD_20)
        .wrapping_add(index.wrapping_mul(STRIDE));
    let count = u32::from(e.mem.u16(job + FIELD_26));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_9830,
        crate::havok::motion::apply_forces_and_build_accumulators(
            e,
            crate::word_as(owner.addr().wrapping_add(STEP_2)),
            crate::word_as(motions),
            crate::word_as(count),
            crate::word_as(ARGUMENT),
            crate::word_as(accumulators)
        )
    );
    super::sdk::monitor_record(e, LABEL_JOB_END);
    typed_call!(
        super::FAMILY,
        0x00d0_4e80,
        super::object_patches::get_next_job(e, Ptr::new(second), job, Ptr::new(job), 0)
    )
}

// Typed from 00dac9e0
pub fn hkp_gsk_base_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    const LABEL_START: u32 = 0x010c_f22c;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x100;
    const FIELD_80: u32 = 0x80;
    const FIELD_24: u32 = 0x24;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_28: u32 = 0x28;
    const FIELD_20: u32 = 0x20;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_C: u32 = 0xc;
    const FIELD_40: u32 = 0x40;
    const FIELD_30: u32 = 0x30;
    const COUNT: u32 = 4;
    const VALUE_2: u32 = 4;
    const FIELD_50: u32 = 0x50;
    const FIELD_60: u32 = 0x60;
    const FIELD_70: u32 = 0x70;
    const FIELD_74: u32 = 0x74;
    const SLOT: u32 = 4;
    const LABEL_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_START);
    let (a, b) = (body_a.addr(), body_b.addr());
    let motion_b = e.mem.u32(b + FIELD_8);
    let motion_a = e.mem.u32(a + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, frame| {
        let x = frame.addr();
        let transform = x + FIELD_80;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(transform),
                crate::word_as(motion_a),
                crate::word_as(motion_b)
            )
        );
        let shape_a = e.mem.u32(a);
        let shape_b = e.mem.u32(b);
        e.mem.set_u32(x + FIELD_24, shape_a);
        e.mem.set_u32(x + FIELD_1C, transform);
        e.mem.set_u32(x + FIELD_28, shape_b);
        let tolerance = engine_core::x87::x87_quiet(e.mem.f32(input.addr() + FIELD_8));
        e.mem.set_u32(x + FIELD_20, e.mem.u32(a + FIELD_8));
        e.mem.set_f32(x + FIELD_2C, tolerance);
        let missed = e
            .call(
                0x00da_bca0,
                &args![
                    x + FIELD_1C,
                    this.addr() + FIELD_C,
                    x + FIELD_40,
                    x + FIELD_30
                ],
            )
            .u32();
        if missed == 0 {
            for i in 0..COUNT {
                let first = e.mem.u32((x + FIELD_30) + VALUE_2 * i);
                e.mem.set_u32((x + FIELD_50) + VALUE_2 * i, first);
            }
            for i in 0..COUNT {
                let second = e.mem.u32((x + FIELD_40) + VALUE_2 * i);
                e.mem.set_u32((x + FIELD_60) + VALUE_2 * i, second);
            }
            e.mem.set_u32(x + FIELD_70, a);
            e.mem.set_u32(x + FIELD_74, b);
            e.vcall(collector.addr(), SLOT, &args![x + FIELD_50]);
        }
    });
    super::sdk::monitor_record(e, LABEL_END);
}

// Typed from 00dd97e0
pub fn hk_server_debug_display_handler_add_geometry_instance(
    e: &mut Engine,
    this: u32,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
) -> u32 {
    component_begin_commands(e, this);
    component_end_commands(e, this)
}

// Typed from 00ddcda0
pub fn hk_bool_get_offset(e: &mut Engine, out: u32, a: u32, b: u32) -> u32 {
    const FIELD_8: u32 = 8;
    const MASK: u8 = 0x41;
    let first = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(a + FIELD_8),
    )));
    let second = f64::from(f32::from_bits(engine_core::x87::x87_quiet_bits(
        e.mem.u32(b + FIELD_8),
    )));
    let flags = component_compare_flags(second, first);
    e.mem.set_u8(out, u8::from((flags & MASK) == 0));
    out
}

// Typed from 00def450
pub fn hkp_pair_collision_filter_is_collision_enabled_ov2(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    const FIELD_34: u32 = 0x34;
    const FRAME_BYTES: u32 = 4;
    const FIELD_8: u32 = 8;
    const SLOT: u32 = 4;
    const STEP: u32 = 8;
    let me = this.addr();
    let object = e.mem.u32(me + FIELD_34);
    if object != 0 {
        let enabled = e.with_stack(FRAME_BYTES, |e, scratch| {
            let result = e.vcall(object + FIELD_8, SLOT, &args![scratch, a, b]).u32();
            e.mem.u8(result) != 0
        });
        if !enabled {
            e.mem.set_u8(out, 0);
            return out;
        }
    }
    let first = component_entity_of(e, a);
    let second = component_entity_of(e, b);
    e.inline_helper().call(
        0x00de_f3d0,
        &args![Ptr::<()>::new(me.wrapping_sub(STEP)), out, first, second],
    );
    out
}

// Typed from 00df3170
pub fn hkkdtreebuilder_initialize_scale_float(e: &mut Engine, source: u32, destination: u32) {
    const SCALE_FLOAT: u32 = 0x010c_d644;
    const COUNT: u32 = 4;
    const FIELD_4: u32 = 4;
    const VALUE: u32 = 4;
    let scale = engine_core::x87::x87_quiet(e.mem.f32(SCALE_FLOAT));
    let high_times_scale = 0.0f32 * scale;
    for lane in 0..COUNT {
        let upper = high_times_scale + component_word(source, e, lane + FIELD_4);
        let lower = high_times_scale + component_word(source, e, lane);
        e.mem.set_f32(destination + VALUE * lane, upper - lower);
    }
}

// Typed from 00dfaac0
#[allow(clippy::too_many_arguments)]
pub fn hk_calculate_penetration_depth(
    e: &mut Engine,
    arg1: u32,
    arg2: u32,
    transform: Ptr,
    radius: f32,
    arg5: u32,
    arg6: u32,
    arg7: u32,
    arg8: u32,
    arg9: u32,
) -> i32 {
    const LABEL_PENETRATION: u32 = 0x010d_bb48;
    const FRAME_BYTES: u32 = 0x70;
    const LIMIT: i32 = 3;
    const LABEL_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_PENETRATION);
    let outcome = e.with_stack(FRAME_BYTES, |e, state| {
        e.inline_helper().call(
            0x00df_b1e0,
            &args![
                state,
                arg1,
                arg2,
                transform,
                engine_core::x87::x87_quiet(radius),
                arg5,
                arg6,
                arg7,
                arg8
            ],
        );
        let mut outcome = e
            .inline_helper()
            .call(0x00df_a940, &args![state, arg9])
            .i32();
        if outcome == LIMIT {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e2_db70,
                crate::havok::mesh_support::transpose_vertex_pairs::refine_support_direction(
                    e,
                    crate::word_as(arg1),
                    crate::word_as(arg2),
                    crate::word_as(transform),
                    crate::word_as(arg5),
                    crate::word_as(arg6),
                    crate::word_as(arg9)
                )
            );
            outcome = 1;
        }
        outcome
    });
    super::sdk::monitor_record(e, LABEL_END);
    outcome
}

// Typed from 00e221e0
pub fn hkgp_mesh_nearest_feature_policy_add_leaf(e: &mut Engine, this: Ptr, node: Ptr) -> f32 {
    const FIELD_20: u32 = 0x20;
    const FIELD_10: u32 = 0x10;
    const FIELD_C: u32 = 0xc;
    const FIELD_8: u32 = 8;
    const FRAME_BYTES: u32 = 0x20;
    const VERTEX_POSITION: u32 = 0x10;
    const MASK: u8 = 0x41;
    const FIELD_30: u32 = 0x30;
    const FIELD_40: u32 = 0x40;
    const FIELD_50: u32 = 0x50;
    let t = this.addr();
    let triangle = e.mem.u32(node.addr() + FIELD_20);
    let v2 = e.mem.u32(triangle + FIELD_10);
    let v1 = e.mem.u32(triangle + FIELD_C);
    let v0 = e.mem.u32(triangle + FIELD_8);
    e.with_stack(FRAME_BYTES, |e, locals| {
        let result = engine_core::typed_call!(crate::havok::FAMILY, 0x00de_9f10, crate::havok::geometry_and_allocators::hkgeometryprocessing_face_selection::hk_geometry_processing_squared_distance_from_point_to_triangle(e,crate::word_as(t + FIELD_10),crate::word_as(v0 + VERTEX_POSITION),crate::word_as(v1 + VERTEX_POSITION),crate::word_as(v2 + VERTEX_POSITION),crate::word_as(locals),crate::word_as(locals.addr() + FIELD_10)); registers t + FIELD_10,
                    v0 + VERTEX_POSITION,
                    v1 + VERTEX_POSITION,
                    v2 + VERTEX_POSITION,
                    locals,
                    locals.addr() + FIELD_10)
            .f32();
        let result = engine_core::x87::x87_quiet(result);
        let best = engine_core::x87::x87_quiet(e.mem.f32(t + FIELD_20));
        let condition = component_fcom_ah(f64::from(best), f64::from(result));
        if (condition & MASK) == 0 {
            e.mem.set_f32(t + FIELD_20, result);
            super::capsule_triangle_agent::copy_vec(e, locals.addr(), t + FIELD_30);
            super::capsule_triangle_agent::copy_vec(e, locals.addr() + FIELD_10, t + FIELD_40);
            e.mem.set_u32(t + FIELD_50, triangle);
        }
    });
    engine_core::x87::x87_quiet(e.mem.f32(t + FIELD_20))
}

// Typed from 00e39300
pub fn initialize_offset(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    const FIELD_0: u32 = 0;
    const FIELD_4: u32 = 4;
    const FIELD_8: u32 = 8;
    const FIELD_C: u32 = 0xc;
    const FIELD_10: u32 = 0x10;
    const FIELD_14: u32 = 0x14;
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const ARGUMENT: u32 = 0x20;
    const FIELD_24: u32 = 0x24;
    const FIELD_28: u32 = 0x28;
    const FIELD_2C: u32 = 0x2c;
    const FIELD_30: u32 = 0x30;
    const FIELD_34: u32 = 0x34;
    const FIELD_38: u32 = 0x38;
    const FIELD_3C: u32 = 0x3c;
    const FIELD_40: u32 = 0x40;
    const FIELD_44: u32 = 0x44;
    const FIELD_50: u32 = 0x50;
    const FIELD_54: u32 = 0x54;
    const FIELD_58: u32 = 0x58;
    const FIELD_5C: u32 = 0x5c;
    const FIELD_60: u32 = 0x60;
    const FIELD_64: u32 = 0x64;
    const FIELD_68: u32 = 0x68;
    const FIELD_6C: u32 = 0x6c;
    const ARGUMENT_2: u32 = 0x70;
    const LIMIT: u32 = 0x80;
    const LIMIT_2: u32 = 0xc0;
    const STRIDE: u32 = 4;
    const FIELD_C0: u32 = 0xc0;
    const FIELD_C4: u32 = 0xc4;
    const FIELD_C8: u32 = 0xc8;
    const FIELD_CC: u32 = 0xcc;
    const FIELD_D0: u32 = 0xd0;
    const FIELD_D4: u32 = 0xd4;
    let (to, from) = (this.addr(), source.addr());
    for offset in [
        FIELD_0, FIELD_4, FIELD_8, FIELD_C, FIELD_10, FIELD_14, FIELD_18, FIELD_1C,
    ] {
        component_copy_bits(from, to, e, offset);
    }
    component_copy_float(from, to, e, ARGUMENT);
    for offset in [
        FIELD_24, FIELD_28, FIELD_2C, FIELD_30, FIELD_34, FIELD_38, FIELD_3C, FIELD_40, FIELD_44,
    ] {
        component_copy_bits(from, to, e, offset);
    }
    for offset in [
        FIELD_50, FIELD_54, FIELD_58, FIELD_5C, FIELD_60, FIELD_64, FIELD_68, FIELD_6C,
    ] {
        component_copy_bits(from, to, e, offset);
    }
    component_copy_float(from, to, e, ARGUMENT_2);
    for offset in (LIMIT..LIMIT_2).step_by(STRIDE as usize) {
        component_copy_bits(from, to, e, offset);
    }
    for offset in [FIELD_C0, FIELD_C4, FIELD_C8, FIELD_CC, FIELD_D0, FIELD_D4] {
        component_copy_float(from, to, e, offset);
    }
    this
}

// Typed from 00e42960
pub fn step_vehicles_synchronously(
    e: &mut Engine,
    this: Ptr,
    world: Ptr,
    thread_pool: Ptr,
    job_queue: Ptr,
    fourth: u32,
) {
    const LABEL_STEP: u32 = 0x010e_be9c;
    const SLOT: u32 = 0x1c;
    const SLOT_2: u32 = 0x20;
    const STEP: u32 = 0x7f;
    const MASK: u32 = 0xffff_ff80;
    const FIELD_10: u32 = 0x10;
    const ARGUMENT: u32 = 4;
    const ARGUMENT_2: u32 = 0x80;
    const ARGUMENT_3: u32 = 0x3e8;
    const SLOT_3: u32 = 0x24;
    const SLOT_4: u32 = 0xc;
    const ARGUMENT_4: u32 = 0xb;
    const SLOT_5: u32 = 0x10;
    const SLOT_6: u32 = 0x28;
    const FIELD_1D0: u32 = 0x1d0;
    const LABEL_END: u32 = 0x010c_41f8;
    super::sdk::monitor_record(e, LABEL_STEP);
    e.vcall(this.addr(), SLOT, &args![]);
    let needed = e.vcall(this.addr(), SLOT_2, &args![fourth]).u32();
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let scratch = e.mem.u32(router);
    let taken = needed.wrapping_add(STEP) & MASK;
    e.mem.set_u32(router, taken.wrapping_add(scratch));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    let semaphore = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5620, crate::havok::matrix_and_memory_ops::hkmemoryrouter_sdk::hk_memory_router_aligned_alloc(e,crate::word_as(allocator),crate::word_as(ARGUMENT),crate::word_as(ARGUMENT_2)); registers allocator, ARGUMENT, ARGUMENT_2)
        .u32();
    if semaphore != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_4350,
            crate::havok::lifecycle::hk_semaphore_hk_semaphore(
                e,
                crate::word_as(semaphore),
                0u32,
                crate::word_as(ARGUMENT_3)
            )
        );
    }
    let flag = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e4_2940,
        crate::havok::methods::hkpvehiclecastbatchingmanager_get_offset(e, crate::word_as(world))
    );
    e.vcall(
        this.addr(),
        SLOT_3,
        &args![world, flag, fourth, job_queue, semaphore, scratch],
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_11a0,
        crate::havok::hkpworld_a::nothing_11a0(e, crate::word_as(world))
    );
    e.vcall(thread_pool.addr(), SLOT_4, &args![job_queue, ARGUMENT_4]);
    typed_call!(
        super::FAMILY,
        0x00d0_51b0,
        super::object_patches::hk_job_queue_process_all_jobs(e, job_queue)
    );
    e.vcall(thread_pool.addr(), SLOT_5, &args![]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4380,
        crate::havok::lifecycle::hk_semaphore_acquire(e, crate::word_as(semaphore))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_11b0,
        crate::havok::hkpworld_d::unlock_read_only(e, crate::word_as(world))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_4370,
        crate::havok::lifecycle::hk_semaphore_destructor(e, crate::word_as(semaphore))
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + FIELD_10);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5660,
        crate::havok::world_shapes::hk_memory_router_aligned_free(
            e,
            crate::word_as(allocator),
            crate::word_as(semaphore)
        )
    );
    e.vcall(
        this.addr(),
        SLOT_6,
        &args![world.addr() + FIELD_1D0, fourth, scratch],
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, scratch);
    super::sdk::monitor_record(e, LABEL_END);
}

// Typed from 00e435a0
pub fn calc_brake_input(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    instance: Ptr,
    status: Ptr,
    _unused_4: u32,
) -> f32 {
    let value = component_pedal(e, this, instance, status);
    if value < 0.0f32 {
        0.0f32
    } else {
        value
    }
}

// Typed from 00e43f70
pub fn calc_main_steering_angle(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    instance: Ptr,
    input: Ptr,
    output: Ptr,
) {
    const FIELD_18: u32 = 0x18;
    const FIELD_1C: u32 = 0x1c;
    const FIELD_8: u32 = 8;
    const M_MAX_STEERING_ANGLE: u32 = 8;
    const FRAME_BYTES: u32 = 0x10;
    const FIELD_F0: u32 = 0xf0;
    const FIELD_40: u32 = 0x40;
    const VALUE: u32 = 4;
    const STEP: u32 = 2;
    const STEP_2: u32 = 3;
    const FIELD_1B0: u32 = 0x1b0;
    const M_MAX_SPEED_FULL_STEERING_ANGLE: u32 = 0xc;
    let body = e.mem.u32(instance.addr() + FIELD_18);
    let data = e.mem.u32(instance.addr() + FIELD_1C);
    let steer = f64::from(engine_core::x87::x87_quiet(
        e.mem.f32(input.addr() + FIELD_8),
    ));
    let max_angle = f64::from(e.mem.f32(this.byte_add(M_MAX_STEERING_ANGLE).addr()));
    e.mem
        .set_f32(output.addr(), crate::native::to_float(steer * max_angle));
    let direction = e.with_stack(FRAME_BYTES, |e, frame| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f700,
            crate::havok::maths::set_rotated_dir(
                e,
                crate::word_as(frame),
                crate::word_as(body + FIELD_F0),
                crate::word_as(data + FIELD_40)
            )
        );
        [
            e.mem.f32(frame.addr()),
            e.mem.f32(frame.addr() + VALUE),
            e.mem.f32(frame.addr() + VALUE * STEP),
            e.mem.f32(frame.addr() + VALUE * STEP_2),
        ]
    });
    let body = e.mem.u32(instance.addr() + FIELD_18);
    let product = [
        (e.mem.f32(body + FIELD_1B0)) * (direction[0]),
        (e.mem.f32((body + FIELD_1B0) + VALUE)) * (direction[1]),
        (e.mem.f32((body + FIELD_1B0) + VALUE * STEP)) * (direction[2]),
        (e.mem.f32((body + FIELD_1B0) + VALUE * STEP_2)) * (direction[3]),
    ];
    let speed = ((product[1]) + (product[0])) + (product[2]);
    let max_speed = e
        .mem
        .f32(this.byte_add(M_MAX_SPEED_FULL_STEERING_ANGLE).addr());
    if max_speed < speed {
        let scale = crate::native::to_float(
            f64::from(engine_core::x87::x87_quiet(max_speed))
                / f64::from(engine_core::x87::x87_quiet(speed)),
        );
        let angle = f64::from(engine_core::x87::x87_quiet(e.mem.f32(output.addr())));
        let scaled = ((x87_step(angle) * f64::from(scale)) * f64::from(scale)).single();
        e.mem.set_f32(output.addr(), scaled);
    }
}

// Typed from 00e44da0
pub fn hkpprojectilegun_invoke_offset(e: &mut Engine, this: Ptr, limit: f32) {
    const FIELD_30: u32 = 0x30;
    const FIELD_14: u32 = 0x14;
    let gun = this.addr();
    let count = e.mem.i32(gun + FIELD_30);
    for index in 0..count {
        let projectile = component_projectile_at(e, gun, u32::from_ne_bytes(index.to_ne_bytes()));
        let age = f64::from(engine_core::x87::x87_quiet(
            e.mem.f32(projectile + FIELD_14),
        ));
        if f64::from(engine_core::x87::x87_quiet(limit)) < age {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e4_4c70,
                crate::havok::methods::hkpprojectilegun_set_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(projectile))
                )
            );
        }
    }
}

fn clone_atoms(
    e: &mut Engine,
    source: Ptr,
    size: u16,
    offset: u32,
    length: u32,
    construct_atoms: impl FnOnce(&mut Engine, Ptr) -> Ptr,
) -> Ptr {
    const ALLOCATE: u32 = 4;
    const SIZE_WORD: u32 = 4;
    let heap = super::character_point_collector::allocator(e);
    let block = e.vcall(heap, ALLOCATE, &args![u32::from(size)]).u32();
    e.mem.set_u16(block + SIZE_WORD, size);
    let object = construct_atoms(e, Ptr::new(block));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(object.addr() + offset),
            crate::word_as(source.addr() + offset),
            crate::word_as(length)
        )
    );
    object
}

// Typed from 00d85360
pub fn copy_constraint_atoms_ball_and_socket(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0x50;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x38;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_4290, crate::havok::box_contacts::hkpballandsocketconstraintdata_sdk::hkp_ball_and_socket_constraint_data_construct(e,crate::word_as(block)); registers block).ptr::<()>()
    })
}

// Typed from 00d853a0
pub fn copy_constraint_atoms_hinge(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xb0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x9c;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_e7b0,
            crate::havok::inertia_vectors::hkp_hinge_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d853f0
pub fn copy_constraint_atoms_limited_hinge(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xe0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0xcc;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_9090,
            crate::havok::inertia_vectors::hkp_limited_hinge_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d85440
pub fn copy_constraint_atoms_point_to_path(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xb0;
    const ATOMS: u32 = 0xc;
    const BYTES: u32 = 0xc;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_e750,
            crate::havok::geometry_vectors::point_to_path_construct(e, crate::word_as(block))
        ))
        .ptr::<()>()
    })
}

// Typed from 00d85490
pub fn copy_constraint_atoms_prismatic(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xd0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0xc0;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_fe80,
            crate::havok::geometry_vectors::prismatic_constructor(e, crate::word_as(block))
        ))
        .ptr::<()>()
    })
}

// Typed from 00d854e0
pub fn copy_constraint_atoms_ragdoll(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0x140;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x130;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_f2f0,
            crate::havok::ragdoll::ragdoll_constructor(e, crate::word_as(block))
        ))
        .ptr::<()>()
    })
}

// Typed from 00d85530
pub fn copy_constraint_atoms_stiff_spring(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0x50;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x38;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_f0f0,
            crate::havok::collision_agents::hkp_stiff_spring_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d85570
pub fn copy_constraint_atoms_wheel(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0x160;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x124;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_edc0,
            crate::havok::geometry_vectors::hkp_wheel_constraint_data_constructor(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d855c0
pub fn copy_constraint_atoms_dual_transform(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xb0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x94;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d8_4bd0,
            crate::havok::allocator_tables::hkpconstraintdatacloningutil_construct(
                e,
                crate::word_as(block)
            ); inline)
    })
}

// Typed from 00d85610
pub fn copy_constraint_atoms_short_block(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0x80;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x70;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00de_efd0,
            crate::havok::data_containers::hkp_pulley_constraint_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d85660
pub fn copy_constraint_atoms_hinge_limits(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xa0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0x84;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d5_2fc0,
            crate::havok::collision_agents::hkp_hinge_limits_data_construct(
                e,
                crate::word_as(block)
            )
        ))
        .ptr::<()>()
    })
}

// Typed from 00d856b0
pub fn copy_constraint_atoms_ragdoll_limits(e: &mut Engine, source: Ptr) -> Ptr {
    const SIZE: u16 = 0xc0;
    const ATOMS: u32 = 0x10;
    const BYTES: u32 = 0xac;
    clone_atoms(e, source, SIZE, ATOMS, BYTES, |e, block| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_f2a0,
            crate::havok::ragdoll::ragdoll_limits_construct(e, crate::word_as(block))
        ))
        .ptr::<()>()
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00d8_5360, copy_constraint_atoms_ball_and_socket(Ptr) -> Ptr),
        entry!(0x00d8_53a0, copy_constraint_atoms_hinge(Ptr) -> Ptr),
        entry!(0x00d8_53f0, copy_constraint_atoms_limited_hinge(Ptr) -> Ptr),
        entry!(0x00d8_5440, copy_constraint_atoms_point_to_path(Ptr) -> Ptr),
        entry!(0x00d8_5490, copy_constraint_atoms_prismatic(Ptr) -> Ptr),
        entry!(0x00d8_54e0, copy_constraint_atoms_ragdoll(Ptr) -> Ptr),
        entry!(0x00d8_5530, copy_constraint_atoms_stiff_spring(Ptr) -> Ptr),
        entry!(0x00d8_5570, copy_constraint_atoms_wheel(Ptr) -> Ptr),
        entry!(0x00d8_55c0, copy_constraint_atoms_dual_transform(Ptr) -> Ptr),
        entry!(0x00d8_5610, copy_constraint_atoms_short_block(Ptr) -> Ptr),
        entry!(0x00d8_5660, copy_constraint_atoms_hinge_limits(Ptr) -> Ptr),
        entry!(0x00d8_56b0, copy_constraint_atoms_ragdoll_limits(Ptr) -> Ptr),
        entry!(0x00c9_c390, hkpentity_get(Ptr, i32) -> u32),
        entry!(0x00c9_c3c0, hkpentity_get_2(Ptr, i32) -> u32),
        entry!(0x00cb_3f90, hkpworldoperationutil_release(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00cd_8190, hkp_sphere_shape_cast_ray_impl(Ptr, Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ce_1500, initialize(Ptr, Ptr) -> Ptr),
        entry!(0x00cf_74e0, get_u32(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d0_1d20, hkp_world_memory_util_watch_heap_memory(Ptr)),
        entry!(0x00d0_a560, build_tree_single_threaded(Ptr, Ptr, Ptr)),
        entry!(
            0x00d0_b280,
            hkp_default_world_maintenance_mgr_perform_maintenance(Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d0_b350,
            hkp_default_world_maintenance_mgr_perform_maintenance_no_split(Ptr, Ptr, Ptr)
        ),
        entry!(0x00d0_bc80, hkpcontinuoussimulation_get_step(Ptr, Ptr, Ptr) -> u32),
        entry!(0x00d0_ed10, hkp_continuous_simulation_advance_time_internal(Ptr) -> u32),
        entry!(0x00d0_fe00, hkp_continuous_simulation_advance_time(Ptr) -> u32),
        entry!(0x00d2_16e0, hkp_shape_collection_get_maximum_projection(Ptr, Ptr) -> f32),
        entry!(0x00d2_17d0, update_in_order(Ptr, Ptr, Ptr, Ptr)),
        entry!(
            0x00d4_3aa0,
            hkp_shape_collection_agent_linear_cast(Ptr, Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_3cd0,
            hkp_shape_collection_agent_get_penetrations(Ptr, Ptr, u32, u32, u32)
        ),
        entry!(0x00d4_8420, hkserializeutil_get_limit(u32) -> u32),
        entry!(0x00d4_8440, find_text_value(u32, u32, u32) -> u32),
        entry!(0x00d4_da60, hkp_dashpot_action_apply_action(Ptr, Ptr)),
        entry!(
            0x00d6_5520,
            hkp_shape_display_viewer_post_simulation_callback(Ptr, u32)
        ),
        entry!(0x00d9_4340, hk_cpu_split_simulation_island_job(Ptr, u32, Ptr) -> u32),
        entry!(0x00d9_44d0, hk_cpu_solve_apply_gravity_job(Ptr, u32, Ptr) -> u32),
        entry!(0x00d9_4670, hk_cpu_solve_integrate_velocities_job(Ptr, u32, Ptr) -> u32),
        entry!(0x00d9_4730, hkpcpusolveconstraintsjobs_query_export_impulses_and_rhs(Ptr, u32, Ptr) -> u32),
        entry!(0x00d9_4df0, hk_cpu_build_accumulators_job(Ptr, u32, Ptr) -> u32),
        entry!(
            0x00da_c9e0,
            hkp_gsk_base_agent_get_closest_points(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00dd_97e0, hk_server_debug_display_handler_add_geometry_instance(u32, u32, u32, u32, u32, u32) -> u32),
        entry!(0x00dd_cda0, hk_bool_get_offset(u32, u32, u32) -> u32),
        entry!(0x00de_f450, hkp_pair_collision_filter_is_collision_enabled_ov2(Ptr, u32, u32, u32) -> u32),
        entry!(
            0x00df_3170,
            hkkdtreebuilder_initialize_scale_float(u32, u32)
        ),
        entry!(0x00df_aac0, hk_calculate_penetration_depth(u32, u32, Ptr, f32, u32, u32, u32, u32, u32) -> i32),
        entry!(0x00e2_21e0, hkgp_mesh_nearest_feature_policy_add_leaf(Ptr, Ptr) -> f32),
        entry!(0x00e3_9300, initialize_offset(Ptr, Ptr) -> Ptr),
        entry!(
            0x00e4_2960,
            step_vehicles_synchronously(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(0x00e4_35a0, calc_brake_input(Ptr, u32, Ptr, Ptr, u32) -> f32),
        entry!(
            0x00e4_3f70,
            calc_main_steering_angle(Ptr, u32, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e4_4da0, hkpprojectilegun_invoke_offset(Ptr, f32)),
    ]
}
