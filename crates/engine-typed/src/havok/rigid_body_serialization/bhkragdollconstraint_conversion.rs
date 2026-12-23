use crate::havok::actions::count_up as increment_count;
use crate::havok::actions::enter_scope;
use crate::havok::ragdoll_motion::push_viewer_string;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;

const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;

pub(in crate::havok) fn new_constraint(e: &mut Engine) -> u32 {
    let object = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x10u32)); registers 0x10u32).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, VTABLE_CONSTRAINT);
    e.mem.set_u32(object + 0xc, 0);
    increment_count(e, COUNT_CONSTRAINT);
    e.mem.set_u32(object, VTABLE_RAGDOLL_CONSTRAINT);
    increment_count(e, COUNT_RAGDOLL_CONSTRAINT);
    object
}

const COUNT_CONSTRAINT: u32 = 0x0126_8188;

const VTABLE_CONSTRAINT: u32 = 0x0108_febc;

pub(in crate::havok) fn stream_transfer(
    e: &mut Engine,
    owner: u32,
    field: u32,
    slot: u32,
    buffer: u32,
    size: u32,
) {
    let stream = e.mem.u32(owner + field);
    let callback = e.mem.u32(stream + slot);
    e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), size);
        let done = e
            .call(callback, &args![stream, buffer, size, count, 1u32])
            .u32();
        let position = e.mem.u32(stream + 4);
        e.mem.set_u32(stream + 4, position.wrapping_add(done));
    });
}

const ANGLE_NAMES: [(u32, u32); 5] = [
    (0x11c, 0x010c_9c40),
    (0x12c, 0x010c_9c30),
    (0x130, 0x010c_9c20),
    (0x104, 0x010c_9c10),
    (0x108, 0x010c_9c00),
];

const DEGREES_PER_RADIAN: u32 = 0x0102_f248;

const FRICTION_TORQUE_NAME: u32 = 0x010c_8340;

const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const VECTOR_NAMES: [(u32, u32); 6] = [
    (0x50, 0x010c_839c),
    (0x30, 0x010c_9c74),
    (0x20, 0x010c_9c68),
    (0x90, 0x010c_8390),
    (0x70, 0x010c_9c5c),
    (0x60, 0x010c_9c50),
];

// Typed from 00cc69d0
pub fn bhk_ragdoll_constraint_create_clone(e: &mut Engine, this: Ptr, options: u32) -> Ptr {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = new_constraint(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(options)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    Ptr::new(clone)
}

// Typed from 00cc6ef0
pub fn hk_ragdoll_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, writer: Ptr) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(writer)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in [
        (0x20, 0x40),
        (0x60, 0x40),
        (0x11c, 4),
        (0x12c, 4),
        (0x130, 4),
        (0x104, 4),
        (0x108, 4),
        (0xf8, 4),
    ] {
        stream_transfer(e, writer.addr(), 0x250, 0xc, data + offset, size);
    }
    let motor = e.mem.u32(data + 0xe0);
    // `00c8a4b0` is stdcall (RET 8, `(motor, stream)`) and does not read the ECX (this)
    // the caller sets.
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a4b0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_motor(
            e,
            crate::word_as(motor),
            crate::word_as(writer)
        )
    );
    if e.mem.u32(data + 0xe0) != 0 {
        stream_transfer(e, writer.addr(), 0x250, 0xc, data + 0xa2, 1);
    }
}

// Typed from 00cc7090
pub fn hk_ragdoll_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_a560,
        crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    if data == 0 {
        return;
    }
    e.with_stack(12, |e, point| {
        for (offset, name) in VECTOR_NAMES {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_3970, crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(e,crate::word_as(point),crate::word_as(data + offset)));
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(point),crate::word_as(name)); registers point, name)
                .u32();
            push_viewer_string(e, strings, text);
        }
    });
    let degrees: f64 = e.global(DEGREES_PER_RADIAN);
    for (offset, name) in ANGLE_NAMES {
        let radians = f64::from(e.mem.f32(data + offset));
        let shown = x87_quiet((x87_step(radians) * degrees).single());
        let text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![name, shown.to_bits()])
            .u32();
        push_viewer_string(e, strings, text);
    }
    let torque = x87_quiet_bits(e.mem.u32(data + 0xf8));
    let text = e
        .call(
            NI_GET_VIEWER_STRING_FLOAT,
            &args![FRICTION_TORQUE_NAME, torque],
        )
        .u32();
    push_viewer_string(e, strings, text);
}
