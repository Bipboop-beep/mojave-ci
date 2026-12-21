//! `NiGeometry`: constructors, destructor, RTTI, copying, properties, transforms,
//! consistency, renderer purging, streaming and viewer strings (`OnVisible`, `RenderImmediate`
//! and `UpdateWorldBound` live in `culling` and `dispatch`).

use super::helpers::{
    add_ref, append_viewer_class_name, append_viewer_text, assign_ref_counted, empty_fixed_string,
    enter_spin_lock, leave_spin_lock, name_release, ni_new, ni_sized_delete, release_ref,
    stream_io_one,
};
use super::quaternion::{fst, ld};
use super::{av_object, geometry_data, matrix3, object, object_net};
use crate::geometry::{low_byte, low_half};
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiGeometry` vtable, size, RTTI record and globals.
const GEOMETRY_VTABLE: u32 = 0x0109_e04c;
const GEOMETRY_SIZE: u32 = 0xc4;
const GEOMETRY_RTTI: u32 = 0x011f_4acc;
const SHADER_RTTI: u32 = 0x011f_5d08;
const SHADER_SIZE: u32 = 0x14;
const LIGHT_LISTENER_GLOBAL: u32 = 0x011f_4748;
const PROPERTY_LOCK: u32 = 0x011f_42a0;
const PROPERTY_LOCK_COUNT: u32 = 0x011f_42a4;

/// `NiAVObject` / `NiGeometry` PC field offsets.
const FIELD_CONTROLLERS: u32 = 0x0c;
const FIELD_COLLISION: u32 = 0x1c;
const FIELD_PROPERTY_LIST: u32 = 0x24;
const FIELD_PROPERTY_COUNT: u32 = 0x2c;
const FIELD_FLAGS: u32 = 0x30;
const FIELD_LOCAL_TRANSFORM: u32 = 0x34;
const FIELD_LOCAL_ROTATE: u32 = 0x34;
const FIELD_LOCAL_TRANSLATE: u32 = 0x58;
const FIELD_LOCAL_SCALE: u32 = 0x64;
const FIELD_PROPERTY_STATE: u32 = 0x9c;
const FIELD_MODEL_DATA: u32 = 0xb8;
const FIELD_SKIN_INSTANCE: u32 = 0xbc;
const FIELD_SHADER: u32 = 0xc0;
const LOCAL_TRANSFORM_WORDS: u32 = 0x0d;

/// Related object field offsets and flag bits.
const CONTROLLER_NEXT: u32 = 0x30;
const RENDERER_PROPERTY_STATE: u32 = 0x0c;
const MODEL_DATA_BOUND: u32 = 0x10;
const MODEL_DATA_VERTICES: u32 = 0x20;
const MODEL_DATA_NORMALS: u32 = 0x24;
const SKIN_PARTITIONS: u32 = 0x0c;
const PARTITIONS_COUNT: u32 = 0x08;
const LIST_TAIL: u32 = 0x04;
const NODE_PREV: u32 = 0x04;
const NODE_ITEM: u32 = 0x08;
const FLAG_SELECTIVE_UPDATE: u32 = 0x0000_0002;
const FLAG_SELECTIVE_TRANSFORMS: u32 = 0x0000_0004;
const FLAG_CLONED_BIT_19: u32 = 0x0008_0000;
const STATIC_CONSISTENCY: u32 = 0x4000;
const HARDWARE_SKINNING_CAP_BIT: u32 = 2;
const MAX_CLONED_PROPERTY_TYPE: i32 = 7;
const MAX_STATE_PROPERTY_TYPE: i32 = 7;

/// `NiStream` offsets and file version thresholds.
const STREAM_FILE_VERSION: u32 = 0xd8;
const LEGACY_SHADER_VERSION: u32 = 0x0500_0015;
const FIXED_STRING_VERSION: u32 = 0x1401_0001;
const MATERIAL_ARRAY_VERSION: u32 = 0x1402_0005;
const DIRTY_BYTE_VERSION: u32 = 0x1402_0007;

/// Vtable slots.
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_SAVE_LINK_ID: u32 = 0x30;
const SLOT_CREATE_CLONE: u32 = 0x48;
const SLOT_SHADER_SETUP_CLONE: u32 = 0x50;
const SLOT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_IS_EQUAL: u32 = 0x5c;
const SLOT_PROCESS_CLONE: u32 = 0x68;
const SLOT_PROPERTY_TYPE: u32 = 0x8c;
const SLOT_COLLISION_UPDATE: u32 = 0x90;
const SLOT_DATA_VERTEX_COUNT: u32 = 0x90;
const SLOT_COLLISION_CLEAR: u32 = 0x94;
const SLOT_SET_MATERIAL_NEEDS_UPDATE: u32 = 0x94;
const SLOT_CALCULATE_NORMALS: u32 = 0xa0;
const SLOT_CONTROLLER_IS_DYNAMIC: u32 = 0xa0;
const SLOT_LISTENER_CAPS: u32 = 0xa0;
const SLOT_CONTROLLER_RENDER: u32 = 0xa8;
const SLOT_CLONE_UPDATE_PROPERTIES: u32 = 0xb0;
const SLOT_PURGE_GEOMETRY_DATA: u32 = 0xf0;
const SLOT_PURGE_SKIN_PARTITIONS: u32 = 0x100;
const SLOT_PURGE_SKIN_INSTANCE: u32 = 0x104;

/// Callees not yet native and viewer-string labels.
const TEXT_GEOM_DATA: u32 = 0x0109_e154;
const TEXT_SHADER: u32 = 0x0109_e14c;
const TEXT_SKIN_PARTITIONS: u32 = 0x0109_e13c;

/// Multiplies a 3x3 matrix by a 3-vector in the exe's x87 order: `(m[1]*y + m[0]*x) + m[2]*z`.
fn rows_times<R: Real>(e: &Engine, matrix: u32, vector: u32) -> [R; 3] {
    let mut out = [R::ZERO; 3];
    for (row, slot) in (0u32..).zip(&mut out) {
        let m = matrix + 12 * row;
        let a = ld::<R>(e, m + 4) * ld::<R>(e, vector + 4);
        let b = ld::<R>(e, m) * ld::<R>(e, vector);
        let sum = a + b;
        *slot = sum + ld::<R>(e, m + 8) * ld::<R>(e, vector + 8);
    }
    out
}

/// Transforms `count` normals by the columns of the inverse 3x3 matrix at `inverse`.
fn transform_normals<R: Real>(
    e: &mut Engine,
    normals: u32,
    count: u32,
    inverse: u32,
    locals: u32,
    loads_normal: bool,
) {
    let b = |e: &Engine, i: u32| ld::<R>(e, inverse + 4 * i);
    let (b4, b5, b6, b7, b8) = (b(e, 4), b(e, 5), b(e, 6), b(e, 7), b(e, 8));
    let by_memory = |e: &Engine, word: u32, i: u32| {
        if loads_normal {
            ld::<R>(e, word) * ld::<R>(e, inverse + 4 * i)
        } else {
            ld::<R>(e, inverse + 4 * i) * ld::<R>(e, word)
        }
    };
    let by_held = |e: &Engine, word: u32, held: R| {
        if loads_normal {
            ld::<R>(e, word) * held
        } else {
            held * ld::<R>(e, word)
        }
    };
    for index in 0..count {
        let n = normals + 12 * index;
        let (x, y, z) = (n, n + 4, n + 8);
        let s = by_memory(e, y, 3) + by_memory(e, x, 0);
        let first = s + b6 * ld::<R>(e, z);
        fst(e, locals + 0x34, first);
        let s = by_memory(e, x, 1) + by_held(e, y, b4);
        let second = s + b7 * ld::<R>(e, z);
        fst(e, locals + 0x38, second);
        let s = by_memory(e, x, 2) + by_held(e, y, b5);
        let last = b8 * ld::<R>(e, z);
        let word = e.mem.u32(locals + 0x34);
        e.mem.set_u32(x, word);
        let word = e.mem.u32(locals + 0x38);
        e.mem.set_u32(y, word);
        fst(e, locals + 0x3c, s + last);
        let word = e.mem.u32(locals + 0x3c);
        e.mem.set_u32(z, word);
    }
}

/// Applies `(matrix, translation)` to `this`'s vertices and normals at x87 precision `R`.
fn apply_transform_in<R: Real>(
    e: &mut Engine,
    this: Ptr,
    matrix: Ptr,
    translation: Ptr,
    model_space: u32,
) {
    let t = this.addr();
    let data = e.mem.u32(t + FIELD_MODEL_DATA);
    let count = u32::from(low_half(
        e.vcall(data, SLOT_DATA_VERTEX_COUNT, &args![]).u32(),
    ));
    let data = e.mem.u32(t + FIELD_MODEL_DATA);
    let vertices = e.mem.u32(data + MODEL_DATA_VERTICES);
    let normals = e.mem.u32(data + MODEL_DATA_NORMALS);
    let m = matrix.addr();
    let v = translation.addr();
    e.with_stack(0x88, |e, frame| {
        let f = frame.addr();
        if low_byte(model_space) == 0 {
            if vertices != 0 {
                for index in 0..count {
                    let p = vertices + 12 * index;
                    let (x, y, z) = (p, p + 4, p + 8);
                    let s = ld::<R>(e, m + 4) * ld::<R>(e, y) + ld::<R>(e, m) * ld::<R>(e, x);
                    let a = s + ld::<R>(e, z) * ld::<R>(e, m + 8);
                    let s =
                        ld::<R>(e, m + 0x10) * ld::<R>(e, y) + ld::<R>(e, x) * ld::<R>(e, m + 0x0c);
                    let b = s + ld::<R>(e, z) * ld::<R>(e, m + 0x14);
                    let s =
                        ld::<R>(e, m + 0x18) * ld::<R>(e, x) + ld::<R>(e, y) * ld::<R>(e, m + 0x1c);
                    let c = s + ld::<R>(e, z) * ld::<R>(e, m + 0x20);
                    fst(e, f + 0x34, a);
                    fst(e, f + 0x38, b);
                    fst(e, f + 0x3c, c);
                    let nx = ld::<R>(e, v) + ld::<R>(e, f + 0x34);
                    fst(e, f + 0x28, nx);
                    let ny = ld::<R>(e, f + 0x38) + ld::<R>(e, v + 4);
                    fst(e, f + 0x2c, ny);
                    let nz = ld::<R>(e, f + 0x3c) + ld::<R>(e, v + 8);
                    for (offset, local) in [(0u32, 0x28u32), (4, 0x2c)] {
                        let word = e.mem.u32(f + local);
                        e.mem.set_u32(p + offset, word);
                    }
                    fst(e, f + 0x30, nz);
                    let word = e.mem.u32(f + 0x30);
                    e.mem.set_u32(p + 8, word);
                }
            }
            if normals != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x004b_46a0,
                    crate::scene::maths::inverse_into(e, Ptr::new(m), Ptr::new(f + 0x64))
                );
                transform_normals::<R>(e, normals, count, f + 0x64, f, false);
            }
        } else {
            let rotate = t + FIELD_LOCAL_ROTATE;
            let product = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_f8d0,
                crate::dispatch::math::multiply(
                    e,
                    Ptr::new(m),
                    Ptr::new(f + 0x64),
                    Ptr::new(rotate)
                )
            );
            typed_call!(
                super::FAMILY,
                0x00a5_88a0,
                matrix3::transpose_times(e, Ptr::new(rotate), Ptr::new(f + 0x40), product.cast())
            );
            let moved = rows_times::<R>(e, m, t + FIELD_LOCAL_TRANSLATE);
            for (i, value) in (0u32..).zip(moved) {
                fst(e, f + 0x1c + 4 * i, value);
            }
            for i in 0..3u32 {
                let sum = ld::<R>(e, v + 4 * i) + ld::<R>(e, f + 0x1c + 4 * i);
                fst(e, f + 0x28 + 4 * i, sum);
            }
            for i in 0..3u32 {
                let offset =
                    ld::<R>(e, f + 0x28 + 4 * i) - ld::<R>(e, t + FIELD_LOCAL_TRANSLATE + 4 * i);
                fst(e, f + 0x1c + 4 * i, offset);
            }
            let r = |e: &Engine, i: u32| ld::<R>(e, rotate + 4 * i);
            let (d0, d1, d2) = (
                ld::<R>(e, f + 0x1c),
                ld::<R>(e, f + 0x20),
                ld::<R>(e, f + 0x24),
            );
            let s = r(e, 0) * d0 + r(e, 3) * d1;
            fst(e, f + 0x28, r(e, 6) * d2 + s);
            let s = r(e, 4) * d1 + r(e, 1) * d0;
            fst(e, f + 0x2c, s + r(e, 7) * d2);
            let s = d0 * r(e, 2) + d1 * r(e, 5);
            fst(e, f + 0x30, s + d2 * ld::<R>(e, rotate + 0x20));
            let reciprocal = R::ONE / ld::<R>(e, t + FIELD_LOCAL_SCALE);
            fst(e, f + 0x18, reciprocal);
            let k = ld::<R>(e, f + 0x18);
            fst(e, f + 0x1c, k * ld::<R>(e, f + 0x28));
            fst(e, f + 0x20, ld::<R>(e, f + 0x2c) * k);
            fst(e, f + 0x24, k * ld::<R>(e, f + 0x30));
            if vertices != 0 && count != 0 {
                let a = |e: &Engine, i: u32| ld::<R>(e, f + 0x40 + 4 * i);
                let (a4, a5, a6, a7, a8) = (a(e, 4), a(e, 5), a(e, 6), a(e, 7), a(e, 8));
                for index in 0..count {
                    let p = vertices + 12 * index;
                    let (x, y, z) = (p, p + 4, p + 8);
                    let s =
                        ld::<R>(e, x) * ld::<R>(e, f + 0x40) + ld::<R>(e, y) * ld::<R>(e, f + 0x44);
                    fst(e, f + 0x28, s + ld::<R>(e, z) * ld::<R>(e, f + 0x48));
                    let s = ld::<R>(e, x) * ld::<R>(e, f + 0x4c) + ld::<R>(e, y) * a4;
                    fst(e, f + 0x2c, s + ld::<R>(e, z) * a5);
                    let s = ld::<R>(e, x) * a6 + ld::<R>(e, y) * a7;
                    fst(e, f + 0x30, s + ld::<R>(e, z) * a8);
                    for i in 0..3u32 {
                        let sum = ld::<R>(e, f + 0x28 + 4 * i) + ld::<R>(e, f + 0x1c + 4 * i);
                        fst(e, f + 0x34 + 4 * i, sum);
                        let word = e.mem.u32(f + 0x34 + 4 * i);
                        e.mem.set_u32(p + 4 * i, word);
                    }
                }
            }
            if normals != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x004b_46a0,
                    crate::scene::maths::inverse_into(e, Ptr::new(f + 0x40), Ptr::new(f + 0x64))
                );
                transform_normals::<R>(e, normals, count, f + 0x64, f, true);
            }
        }
    });
    let data = e.mem.u32(t + FIELD_MODEL_DATA);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_ee30,
        crate::geometry::bound::compute_from_data(
            e,
            Ptr::new(data.wrapping_add(MODEL_DATA_BOUND)),
            count as i32,
            Ptr::new(vertices)
        )
    );
}

// Typed from 00a5abe0
pub fn clone_property_list(e: &mut Engine, _unused_this: Ptr, copy: Ptr, list: Ptr, cloning: Ptr) {
    enter_spin_lock(e, PROPERTY_LOCK);
    let mut node = e.mem.u32(list.addr() + LIST_TAIL);
    while node != 0 {
        let property = e.mem.u32(node + NODE_ITEM);
        node = e.mem.u32(node + NODE_PREV);
        if property == 0
            || e.vcall(property, SLOT_PROPERTY_TYPE, &args![]).i32() >= MAX_CLONED_PROPERTY_TYPE
        {
            continue;
        }
        let clone = typed_call!(
            super::FAMILY,
            0x00a5_d3f0,
            object::find_or_create_clone(e, Ptr::new(property), cloning)
        )
        .addr();
        if e.vcall(clone, SLOT_PROPERTY_TYPE, &args![]).i32() >= MAX_CLONED_PROPERTY_TYPE {
            continue;
        }
        add_ref(e, clone);
        e.with_stack(4, |e, held| {
            e.mem.set_u32(held.addr(), clone);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9fd0,
                crate::cell_refs::lifecycle::ni_property_pointer_list_add_head(
                    e,
                    Ptr::new(copy.addr() + FIELD_PROPERTY_LIST),
                    held
                )
            );
        });
        release_ref(e, clone);
    }
    leave_spin_lock(e, PROPERTY_LOCK, PROPERTY_LOCK_COUNT);
}

// Typed from 00a5ac90
pub fn av_object_copy_members(e: &mut Engine, this: Ptr, copy: Ptr, cloning: Ptr) {
    let base = this.addr();
    let dest = copy.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_c290,
        object_net::copy_members(e, this.cast(), copy.cast(), cloning)
    );
    let flags = e.mem.u32(base + FIELD_FLAGS) | FLAG_CLONED_BIT_19;
    e.mem.set_u32(dest + FIELD_FLAGS, flags);
    for index in 0..LOCAL_TRANSFORM_WORDS {
        let word = e.mem.u32(base + FIELD_LOCAL_TRANSFORM + 4 * index);
        e.mem
            .set_u32(dest + FIELD_LOCAL_TRANSFORM + 4 * index, word);
    }
    if e.mem.u32(base + FIELD_PROPERTY_COUNT) != 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_abe0,
            clone_property_list(e, this, copy, Ptr::new(base + FIELD_PROPERTY_LIST), cloning)
        );
    }
    let collision = e.mem.u32(base + FIELD_COLLISION);
    if collision != 0 {
        let clone = e.vcall(collision, SLOT_CREATE_CLONE, &args![cloning]).u32();
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_bc90,
            crate::env::collision::set_collision(e, crate::word_as(copy), crate::word_as(clone))
        );
    }
}

// Typed from 00a7fdb0
pub fn set_bound(e: &mut Engine, this: Ptr, bound: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9dc0,
        crate::scene::node::set_bound(e, this, bound)
    );
}

// Typed from 00a7fdc0
pub fn post_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_c6a0,
        object_net::post_link_object(e, this.cast(), stream)
    );
}

// Typed from 00a7ff60
pub fn calculate_normals(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr() + FIELD_MODEL_DATA);
    e.vcall(data, SLOT_CALCULATE_NORMALS, &args![]);
}

// Typed from 00a7ff70
pub fn apply_transform(e: &mut Engine, this: Ptr, matrix: Ptr, translation: Ptr, model_space: u32) {
    if float_precision() {
        apply_transform_in::<Main24>(e, this, matrix, translation, model_space);
    } else {
        apply_transform_in::<f64>(e, this, matrix, translation, model_space);
    }
}

// Typed from 00a80430
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_9f00,
        av_object::register_streamables(e, this.cast(), stream)
    ) {
        return false;
    }
    let data = e.mem.u32(this.addr() + FIELD_MODEL_DATA);
    e.vcall(data, SLOT_REGISTER_STREAMABLES, &args![stream]);
    let skin = e.mem.u32(this.addr() + FIELD_SKIN_INSTANCE);
    if skin != 0 {
        e.vcall(skin, SLOT_REGISTER_STREAMABLES, &args![stream]);
    }
    true
}

// Typed from 00a80470
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    if !typed_call!(
        super::FAMILY,
        0x00a5_a260,
        av_object::is_equal(e, this.cast(), other.cast())
    ) {
        return 0;
    }
    let mine = e.mem.u32(this.addr() + FIELD_SKIN_INSTANCE);
    let theirs = e.mem.u32(other.addr().wrapping_add(FIELD_SKIN_INSTANCE));
    if (theirs == 0) != (mine == 0) {
        return 0;
    }
    if mine != 0 && !e.vcall(mine, SLOT_IS_EQUAL, &args![theirs]).bool() {
        return 0;
    }
    let data = e.mem.u32(this.addr() + FIELD_MODEL_DATA);
    let other_data = e.mem.u32(other.addr().wrapping_add(FIELD_MODEL_DATA));
    e.vcall(data, SLOT_IS_EQUAL, &args![other_data]).u8()
}

// Typed from 00a804e0
pub fn construct_with_data(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, this)
    );
    e.mem.set_u32(base, GEOMETRY_VTABLE);
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9ab0,
        crate::scene::properties::state_new(e, Ptr::new(base + FIELD_PROPERTY_STATE))
    );
    e.mem.set_u32(base + FIELD_MODEL_DATA, data.addr());
    if !data.is_null() {
        add_ref(e, data.addr());
    }
    e.mem.set_u32(base + FIELD_SKIN_INSTANCE, 0);
    e.mem.set_u32(base + FIELD_SHADER, 0);
    this
}

// Typed from 00a80530
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(GEOMETRY_RTTI)
}

// Typed from 00a80540
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_aa20,
        crate::scene::node::object_new(e, this)
    );
    e.mem.set_u32(base, GEOMETRY_VTABLE);
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9ab0,
        crate::scene::properties::state_new(e, Ptr::new(base + FIELD_PROPERTY_STATE))
    );
    e.mem.set_u32(base + FIELD_MODEL_DATA, 0);
    e.mem.set_u32(base + FIELD_SKIN_INSTANCE, 0);
    e.mem.set_u32(base + FIELD_SHADER, 0);
    this
}

// Typed from 00a80580
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, GEOMETRY_VTABLE);
    let data = e.mem.u32(base + FIELD_MODEL_DATA);
    if data != 0 {
        release_ref(e, data);
        e.mem.set_u32(base + FIELD_MODEL_DATA, 0);
    }
    for offset in [FIELD_SKIN_INSTANCE, FIELD_MODEL_DATA] {
        let object = e.mem.u32(base + offset);
        if object != 0 {
            release_ref(e, object);
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9890,
        crate::scene::properties::state_drop(e, Ptr::new(base + FIELD_PROPERTY_STATE))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a390,
        crate::scene::node::object_drop(e, this)
    );
}

// Typed from 00a80650
pub fn only_render_immediate(e: &mut Engine, this: Ptr, target: Ptr) {
    e.mem.set_u32(
        target.addr().wrapping_add(RENDERER_PROPERTY_STATE),
        this.addr() + FIELD_PROPERTY_STATE,
    );
    let mut controller = e.mem.u32(this.addr() + FIELD_CONTROLLERS);
    while controller != 0 {
        e.vcall(controller, SLOT_CONTROLLER_RENDER, &args![]);
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
}

// Typed from 00a80680
pub fn set_model_data(e: &mut Engine, this: Ptr, data: Ptr) {
    let base = this.addr();
    if data.is_null() {
        return;
    }
    if e.mem.u32(base + FIELD_COLLISION) != 0 {
        let collision = e.mem.u32(base + FIELD_COLLISION);
        e.vcall(collision, SLOT_COLLISION_CLEAR, &args![]);
        let collision = e.mem.u32(base + FIELD_COLLISION);
        e.with_stack(0x0c, |e, local| {
            e.mem.set_u32(local.addr(), 0.0f32.to_bits());
            for offset in 4..9u32 {
                e.mem.set_u8(local.addr() + offset, 0);
            }
            e.vcall(collision, SLOT_COLLISION_UPDATE, &args![local.addr()]);
        });
    }
    assign_ref_counted(e, base + FIELD_MODEL_DATA, data.addr());
}

// Typed from 00a80820
pub fn update_properties_downward(e: &mut Engine, this: Ptr, state: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a140,
        crate::scene::properties::object_properties_downward(e, this, state.addr())
    );
    enter_spin_lock(e, PROPERTY_LOCK);
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9900,
        crate::scene::properties::state_assign(e, Ptr::new(base + FIELD_PROPERTY_STATE), state)
    );
    let mut node = e.mem.u32(base + FIELD_PROPERTY_LIST);
    while node != 0 {
        let property = e.mem.u32(node + NODE_ITEM);
        node = e.mem.u32(node);
        if property == 0
            || e.vcall(property, SLOT_PROPERTY_TYPE, &args![]).i32() > MAX_STATE_PROPERTY_TYPE
        {
            continue;
        }
        let kind = e.vcall(property, SLOT_PROPERTY_TYPE, &args![]).u32();
        let slot = base
            .wrapping_add(kind.wrapping_mul(4))
            .wrapping_add(FIELD_PROPERTY_STATE);
        assign_ref_counted(e, slot, property);
    }
    leave_spin_lock(e, PROPERTY_LOCK, PROPERTY_LOCK_COUNT);
    e.vcall(base, SLOT_SET_MATERIAL_NEEDS_UPDATE, &args![1u32]);
}

// Typed from 00a808f0
pub fn set_selective_update_flags(
    e: &mut Engine,
    this: Ptr,
    selective_update: Ptr,
    selective_update_transforms: u32,
    rigid: Ptr,
) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a450,
        crate::scene::node::object_selective_flags(
            e,
            this,
            selective_update,
            crate::word_as(selective_update_transforms),
            rigid
        );
        registers this, selective_update, selective_update_transforms, rigid
    );
    if e.mem.u32(base + FIELD_SKIN_INSTANCE) != 0 {
        let flags = e.mem.u32(base + FIELD_FLAGS) | FLAG_SELECTIVE_TRANSFORMS;
        e.mem.set_u32(base + FIELD_FLAGS, flags);
        e.mem.set_u8(selective_update.addr(), 1);
        let flags = e.mem.u32(base + FIELD_FLAGS) | FLAG_SELECTIVE_UPDATE;
        e.mem.set_u32(base + FIELD_FLAGS, flags);
        e.mem.set_u8(rigid.addr(), 0);
    }
}

// Typed from 00a80930
pub fn calculate_consistency(e: &mut Engine, this: Ptr, force: u32) {
    let base = this.addr();
    let mut consistency = STATIC_CONSISTENCY;
    let mut controller = e.mem.u32(base + FIELD_CONTROLLERS);
    while controller != 0 {
        if e.vcall(controller, SLOT_CONTROLLER_IS_DYNAMIC, &args![])
            .bool()
        {
            consistency = 0;
            break;
        }
        controller = e.mem.u32(controller + CONTROLLER_NEXT);
    }
    let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
    if skin != 0 {
        let partitions = e.mem.u32(skin + SKIN_PARTITIONS);
        if partitions == 0 {
            consistency = 0;
        } else if low_byte(force) == 0 {
            let listener = e.mem.u32(LIGHT_LISTENER_GLOBAL);
            if listener != 0
                && e.vcall(listener, SLOT_LISTENER_CAPS, &args![]).u32() & HARDWARE_SKINNING_CAP_BIT
                    == 0
            {
                consistency = 0;
            }
        }
    }
    let data = e.mem.u32(base + FIELD_MODEL_DATA);
    typed_call!(
        super::FAMILY,
        0x00a6_7050,
        geometry_data::set_consistency(e, Ptr::new(data), consistency)
    );
}

// Typed from 00a809b0
pub fn purge_renderer_data(e: &mut Engine, this: Ptr, renderer: Ptr) {
    let base = this.addr();
    let r = renderer.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_9e50,
        av_object::purge_renderer_data(e, this.cast(), renderer)
    );
    let data = e.mem.u32(base + FIELD_MODEL_DATA);
    e.vcall(r, SLOT_PURGE_GEOMETRY_DATA, &args![data]);
    let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
    if skin != 0 {
        e.vcall(r, SLOT_PURGE_SKIN_INSTANCE, &args![skin]);
        let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
        let partitions = e.mem.u32(skin + SKIN_PARTITIONS);
        e.vcall(r, SLOT_PURGE_SKIN_PARTITIONS, &args![partitions]);
    }
}

// Typed from 00a80a10
pub fn process_clone(e: &mut Engine, this: Ptr, cloning: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_9ec0,
        av_object::process_clone(e, this.cast(), cloning)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(cloning.addr());
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), base, slot)
        );
        let clone = e.mem.u32(slot.addr());
        let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
        if skin != 0 {
            let map = e.mem.u32(cloning.addr());
            if typed_call!(
                crate::animation::FAMILY,
                0x00a5_3c30,
                crate::animation::sequence_map::pointer_map_get_at(e, Ptr::new(map), skin, slot)
            ) {
                let found = e.mem.u32(slot.addr());
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        Ptr::new(clone + FIELD_SKIN_INSTANCE),
                        Ptr::new(found)
                    )
                );
            } else {
                let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
                let copy = e.vcall(skin, SLOT_CREATE_CLONE, &args![cloning]).u32();
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        Ptr::new(clone + FIELD_SKIN_INSTANCE),
                        Ptr::new(copy)
                    )
                );
                let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
                e.vcall(skin, SLOT_PROCESS_CLONE, &args![cloning]);
            }
        }
        let shader = e.mem.u32(base + FIELD_SHADER);
        if shader == 0 {
            return;
        }
        if e.vcall(shader, SLOT_GET_RTTI, &args![]).u32() == SHADER_RTTI {
            let block = ni_new(e, SHADER_SIZE);
            let made = if block != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a8_f440,
                    crate::dispatch::lifecycle::ni_shader_construct(e, Ptr::new(block))
                )
                .addr()
            } else {
                0
            };
            let shader = e.mem.u32(base + FIELD_SHADER);
            let name = typed_call!(
                crate::animation::FAMILY,
                0x00a6_2660,
                crate::animation::bspline::degree3_basis(e, Ptr::new(shader))
            );
            typed_call!(
                super::FAMILY,
                0x00a5_b950,
                object_net::set_name(e, Ptr::new(made), name)
            );
            let shader = e.mem.u32(base + FIELD_SHADER);
            let program = typed_call!(
                crate::shader::FAMILY,
                0x00cc_0760,
                crate::shader::program_creator_hlsl::get_name(e, Ptr::new(shader))
            );
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_3760,
                crate::shader::misc::set_word_at_c(e, Ptr::new(made), program)
            );
            e.mem.set_u32(clone + FIELD_SHADER, made);
        } else {
            let shader = e.mem.u32(base + FIELD_SHADER);
            e.mem.set_u32(clone + FIELD_SHADER, shader);
            let shader = e.mem.u32(base + FIELD_SHADER);
            e.vcall(shader, SLOT_SHADER_SETUP_CLONE, &args![clone]);
            enter_spin_lock(e, PROPERTY_LOCK);
            e.vcall(
                clone,
                SLOT_CLONE_UPDATE_PROPERTIES,
                &args![base + FIELD_PROPERTY_STATE],
            );
            leave_spin_lock(e, PROPERTY_LOCK, PROPERTY_LOCK_COUNT);
        }
    });
}

// Typed from 00a80b50
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a7f0,
        av_object::link_object(e, this.cast(), stream)
    );
    for offset in [FIELD_MODEL_DATA, FIELD_SKIN_INSTANCE] {
        let object = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        assign_ref_counted(e, base + offset, object);
    }
}

// Typed from 00a80bf0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let s = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a510,
        av_object::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    e.with_stack(0x14, |e, locals| {
        let l = locals.addr();
        let argument = l + 0x10;
        e.mem.set_u32(argument, s);
        let version = e.mem.u32(s + STREAM_FILE_VERSION);
        if version >= MATERIAL_ARRAY_VERSION {
            e.mem.set_u32(argument, 0);
            stream_io_one(e, stream, false, argument, 4, l, 4);
            let mut index = 0u32;
            while index < e.mem.u32(argument) {
                let empty = empty_fixed_string(e);
                e.mem.set_u32(l, empty);
                typed_call!(
                    super::FAMILY,
                    0x00a6_4df0,
                    super::stream::load_fixed_string(e, stream.cast(), Ptr::new(l))
                );
                stream_io_one(e, stream, false, l + 8, 4, l + 4, 4);
                let handle = e.mem.u32(l);
                name_release(e, handle);
                index += 1;
            }
            stream_io_one(e, stream, false, l + 0x0c, 4, l + 4, 4);
        } else if version >= LEGACY_SHADER_VERSION {
            e.mem.set_u8(argument, 0);
            stream_io_one(e, stream, false, argument, 1, l + 4, 1);
            if e.mem.u8(argument) != 0 {
                let empty = empty_fixed_string(e);
                e.mem.set_u32(l, empty);
                if e.mem.u32(s + STREAM_FILE_VERSION) < FIXED_STRING_VERSION {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4ea0,
                        super::stream::load_c_string_as_fixed_string(e, stream.cast(), Ptr::new(l))
                    );
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4df0,
                        super::stream::load_fixed_string(e, stream.cast(), Ptr::new(l))
                    );
                }
                typed_call!(
                    crate::anim_keys::FAMILY,
                    0x00a2_6df0,
                    crate::anim_keys::key_ops::stream_read_u32(e, stream, Ptr::new(l + 0x0c))
                );
                let handle = e.mem.u32(l);
                name_release(e, handle);
            }
        }
        if e.mem.u32(s + STREAM_FILE_VERSION) >= DIRTY_BYTE_VERSION {
            e.mem.set_u8(argument, 0);
            stream_io_one(e, stream, false, argument, 1, l + 4, 1);
        }
    });
}

// Typed from 00a80db0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let s = stream.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_a900,
        av_object::save_binary(e, this.cast(), stream)
    );
    let data = e.mem.u32(base + FIELD_MODEL_DATA);
    e.vcall(s, SLOT_SAVE_LINK_ID, &args![data]);
    let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
    e.vcall(s, SLOT_SAVE_LINK_ID, &args![skin]);
    e.with_stack(0x10, |e, locals| {
        let l = locals.addr();
        e.mem.set_u32(l + 0x0c, s);
        for (data_slot, size_slot) in [(l + 4, l), (l + 8, l)] {
            e.mem.set_u32(data_slot, 0);
            stream_io_one(e, stream, true, data_slot, 4, size_slot, 4);
        }
        e.mem.set_u8(l + 0x0c, 0);
        stream_io_one(e, stream, true, l + 0x0c, 1, l + 8, 1);
    });
}

// Typed from 00a80e70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_ad00,
        av_object::get_viewer_strings(e, this.cast(), strings.cast())
    );
    append_viewer_class_name(e, GEOMETRY_RTTI, strings);
    let data = e.mem.u32(base + FIELD_MODEL_DATA);
    let text = super::helpers::viewer_ptr(e, TEXT_GEOM_DATA, data);
    append_viewer_text(e, strings, text);
    let shader = e.mem.u32(base + FIELD_SHADER);
    if shader != 0 {
        let handle = e.vcall(shader, SLOT_GET_RTTI, &args![]).u32();
        let handle = e.mem.u32(handle);
        let text = super::helpers::viewer_str(e, TEXT_SHADER, Ptr::new(handle));
        append_viewer_text(e, strings, text);
    }
    let skin = e.mem.u32(base + FIELD_SKIN_INSTANCE);
    if skin != 0 {
        let partitions = e.mem.u32(skin + SKIN_PARTITIONS);
        if partitions != 0 {
            let count = e.mem.u32(partitions + PARTITIONS_COUNT);
            let text = super::helpers::viewer_u32(e, TEXT_SKIN_PARTITIONS, count);
            append_viewer_text(e, strings, text);
        }
    }
}

// Typed from 00a9b1c0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a8_0580, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), GEOMETRY_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a5_abe0, clone_property_list(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a5_ac90, av_object_copy_members(Ptr, Ptr, Ptr)),
        entry!(0x00a7_fdb0, set_bound(Ptr, Ptr)),
        entry!(0x00a7_fdc0, post_link_object(Ptr, Ptr)),
        entry!(0x00a7_ff60, calculate_normals(Ptr)),
        entry!(0x00a7_ff70, apply_transform(Ptr, Ptr, Ptr, u32)),
        entry!(0x00a8_0430, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a8_0470, is_equal(Ptr, Ptr) -> u8),
        entry!(0x00a8_04e0, construct_with_data(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_0530, get_rtti() -> Ptr),
        entry!(0x00a8_0540, construct(Ptr) -> Ptr),
        entry!(0x00a8_0580, destruct(Ptr)),
        entry!(0x00a8_0650, only_render_immediate(Ptr, Ptr)),
        entry!(0x00a8_0680, set_model_data(Ptr, Ptr)),
        entry!(0x00a8_0820, update_properties_downward(Ptr, Ptr)),
        entry!(0x00a8_08f0, set_selective_update_flags(Ptr, Ptr, u32, Ptr)),
        entry!(0x00a8_0930, calculate_consistency(Ptr, u32)),
        entry!(0x00a8_09b0, purge_renderer_data(Ptr, Ptr)),
        entry!(0x00a8_0a10, process_clone(Ptr, Ptr)),
        entry!(0x00a8_0b50, link_object(Ptr, Ptr)),
        entry!(0x00a8_0bf0, load_binary(Ptr, Ptr)),
        entry!(0x00a8_0db0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_0e70, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_b1c0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
    ]
}
