use crate::havok::actions::enter_scope;
use crate::havok::agents::copy_float;
use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::components::component_increment as increment_count;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;

const COUNT_CONSTRAINT: u32 = 0x0126_8188;

const COUNT_LIMITED_HINGE: u32 = 0x0126_8318;

const VTABLE_CONSTRAINT: u32 = 0x0108_febc;

const VTABLE_LIMITED_HINGE: u32 = 0x010c_5ce4;

const DATA_SIZE: u32 = 0xe0;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

pub(in crate::havok) fn allocate_sized(e: &mut Engine, size: u32) -> u32 {
    let heap = allocator(e);
    let block = e.vcall(heap, 4, &args![size]).u32();
    e.mem.set_u16(
        block + 4,
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}

const DEFAULT_MAX_FRICTION: u32 = 0x0101_6410;

pub(in crate::havok) fn stream_transfer(
    e: &mut Engine,
    io: u32,
    offset: u32,
    buffer: u32,
    size: u32,
    counted: bool,
) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}

const NAME_ANGLE: u32 = 0x010c_832c;

const NAME_AXLE_IN_B: u32 = 0x010c_8388;

const NAME_MAX_ANGLE: u32 = 0x010c_8350;

const NAME_MAX_FRICTION: u32 = 0x010c_8340;

const NAME_MIN_ANGLE: u32 = 0x010c_835c;

const NAME_MOTOR: u32 = 0x010c_8338;

const NAME_PERP_AXIS_IN_A: u32 = 0x010c_8378;

const NAME_PERP_AXIS_IN_B: u32 = 0x010c_8368;

const NAME_PIVOT_IN_A: u32 = 0x010c_839c;

const NAME_PIVOT_IN_B: u32 = 0x010c_8390;

const TEXT_ACTIVE: u32 = 0x0109_c938;

const TEXT_INACTIVE: u32 = 0x010c_66e4;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

fn degrees_bits(e: &mut Engine, value: u32) -> u32 {
    let factor = e.global::<f64>(DEGREES_FACTOR);
    let product = (x87_step(f64::from(f32::from_bits(value))) * factor).single();
    x87_quiet_bits(product.to_bits())
}

const DEGREES_FACTOR: u32 = 0x0102_f248;

// Typed from 00caa250
pub fn clone_data_copies_the_blocks_and_the_floats(
    e: &mut Engine,
    this: Ptr,
    target: u32,
    info: u32,
) {
    let (word, saved) = enter_scope(e);
    let data = e.mem.u32(this.addr() + 4);
    let mut target = target;
    if target == 0 {
        let block = allocate_sized(e, DATA_SIZE);
        target = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9090, crate::havok::inertia_vectors::hkp_limited_hinge_constraint_data_construct(e, crate::word_as(block)); registers block).u32();
    }
    for block in 2..10u32 {
        let bytes = e.mem.bytes(data + block * 0x10, 0x10);
        e.mem.write(target + block * 0x10, &bytes);
    }
    copy_float(e, data + 0xbc, target + 0xbc);
    copy_float(e, data + 0xc4, target + 0xc4);
    copy_float(e, data + 0xc8, target + 0xc8);
    let scale = x87_quiet_bits(e.mem.u32(info + 0x10));
    if f32::from_bits(scale) != 1.0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_d9e0, crate::havok::rigid_body_serialization::bhkragdollconstraint_dispatch::hk_hinge_constraint_cinfo_apply_scale(e,crate::word_as(scale),crate::word_as(target)));
    }
    let motor = e.mem.u32(data + 0xb0);
    if motor != 0 {
        let clone = e.vcall(motor, 0xc, &args![]).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_8ac0, crate::havok::methods::hkp_limited_hinge_constraint_data_set_motor(e, crate::word_as(target), crate::word_as(clone)); words target, clone);
        e.call(REMOVE_REFERENCE, &args![clone]);
        let active = e.mem.u8(data + 0xa2);
        e.mem.set_u8(target + 0xa2, active);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a1b0, crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(e, crate::word_as(this), crate::word_as(target), crate::word_as(info)); words this, target, info);
    e.mem.set_u32(word, saved);
}

// Typed from 00caa4a0
pub fn bhk_limited_hinge_constraint_create_clone(
    e: &mut Engine,
    this: Ptr,
    process_info: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, crate::word_as(0x10u32)); registers 0x10u32).u32();
    let clone = if clone == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x00c8_7c30,
            crate::havok::lifecycle::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, VTABLE_CONSTRAINT);
        e.mem.set_u32(clone + 0xc, 0);
        increment_count(e, COUNT_CONSTRAINT);
        e.mem.set_u32(clone, VTABLE_LIMITED_HINGE);
        increment_count(e, COUNT_LIMITED_HINGE);
        clone
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9730, crate::havok::bhk_constraint::bhk_constraint_copy_members(e, crate::word_as(this), crate::word_as(clone), crate::word_as(process_info)); words this, clone, process_info);
    let me = this.addr();
    let hk_object = if me != 0 { e.mem.u32(me + 8) } else { 0 };
    let data = if hk_object != 0 {
        Some(e.mem.u32(hk_object + 0xc))
    } else {
        let info = e.mem.u32(me + 0xc);
        if info != 0 {
            Some(e.mem.u32(info))
        } else {
            None
        }
    };
    if let Some(data) = data {
        if data != 0 && e.mem.u32(data + 0xb0) != 0 {
            let info = e.with_stack(4, |e, created| e.vcall(me, 0xb4, &args![created]).u32());
            let cinfo = if info != 0 { info.wrapping_sub(4) } else { 0 };
            e.vcall(cinfo, 4, &args![0u32, process_info]);
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00caa6a0
pub fn load_binary_reads_the_blocks_and_defaults_a_zero_friction(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a230, crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    let data = e.mem.u32(this.addr() + 4);
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, data + 0x20, 0x40, false);
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, data + 0x60, 0x40, false);
    for offset in [0xc4, 0xc8, 0xbc] {
        let io = e.mem.u32(stream + 0x24c);
        stream_transfer(e, io, 8, data + offset, 4, true);
    }
    if e.mem.u8(stream + 0x1e5) != 1 {
        for (block, first) in [(data + 0x20, data + 0x50), (data + 0x60, data + 0x90)] {
            for word in 0..4 {
                let value = e.mem.u32(first + 4 * word);
                e.mem.set_u32(first + 4 * word, value.swap_bytes());
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cdb0, crate::havok::world_shapes::bhkrigidbody_initialize_count(e, crate::word_as(block)); words block);
        }
    }
    if e.mem.u32(stream + 4) > 0x1d {
        let motor = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a330, crate::havok::bhk_constraint::fn_00c8a330(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u32();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_8ac0, crate::havok::methods::hkp_limited_hinge_constraint_data_set_motor(e, crate::word_as(data), crate::word_as(motor)); words data, motor);
        if motor != 0 {
            let io = e.mem.u32(stream + 0x24c);
            stream_transfer(e, io, 8, data + 0xa2, 1, true);
            e.call(REMOVE_REFERENCE, &args![motor]);
        }
    }
    if e.mem.f32(data + 0xbc) == 0.0 {
        copy_float(e, DEFAULT_MAX_FRICTION, data + 0xbc);
    }
}

// Typed from 00caa960
pub fn get_viewer_strings_lists_the_points_angles_and_motor_state(
    e: &mut Engine,
    this: Ptr,
    strings: u32,
) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a560, crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let data = e.mem.u32(this.addr() + 4);
    if data != 0 {
        for (offset, name) in [
            (0x50, NAME_PIVOT_IN_A),
            (0x90, NAME_PIVOT_IN_B),
            (0x60, NAME_AXLE_IN_B),
            (0x30, NAME_PERP_AXIS_IN_A),
            (0x40, NAME_PERP_AXIS_IN_B),
        ] {
            let text = e.with_stack(12, |e, point| {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3970, crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e, crate::word_as(point), crate::word_as(data + offset)); words point, data + offset);
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e, crate::word_as(point), crate::word_as(name)); registers point, name).u32()
            });
            push_viewer_string(e, strings, text);
        }
        let bits = e.mem.u32(data + 0xc4);
        let value = degrees_bits(e, bits);
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MIN_ANGLE, value])
            .u32();
        push_viewer_string(e, strings, text);
        let bits = e.mem.u32(data + 0xc8);
        let value = degrees_bits(e, bits);
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MAX_ANGLE, value])
            .u32();
        push_viewer_string(e, strings, text);
        let value = x87_quiet_bits(e.mem.u32(data + 0xbc));
        let text = e
            .call(VIEWER_STRING_FLOAT, &args![NAME_MAX_FRICTION, value])
            .u32();
        push_viewer_string(e, strings, text);
        let state = if e.mem.u8(data + 0xa2) != 0 {
            TEXT_ACTIVE
        } else {
            TEXT_INACTIVE
        };
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5e0, crate::nimain::viewer_strings::str_value(e, crate::word_as(NAME_MOTOR), crate::word_as(state)); registers NAME_MOTOR, state).u32();
        push_viewer_string(e, strings, text);
        let bits = x87_quiet_bits(e.mem.u32(data + 0xac));
        let value = degrees_bits(e, bits);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e, crate::word_as(NAME_ANGLE), crate::word_as(value)); registers NAME_ANGLE, value).u32();
        push_viewer_string(e, strings, text);
    }
    e.mem.set_u32(word, saved);
}
