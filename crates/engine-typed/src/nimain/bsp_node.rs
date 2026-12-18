//! `NiBSPNode` (`gamebryo-024`, 11 functions):
//! RTTI, binary streaming, world-plane update, transform application, visibility culling,
//! equality, viewer strings, cloning, and teardown.

use super::helpers::{
    append_slot_viewer_text, copy_words, ni_new, ni_sized_delete, viewer_class_name,
};
use super::{node, plane};
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_BSP_NODE_RTTI: u32 = 0x011f_5f54;
const NI_BSP_NODE_VTABLE: u32 = 0x010a_1024;
const NI_BSP_NODE_SIZE: u32 = 0xcc;

const FIELD_LOCAL_ROTATE: u32 = 0x34;
const FIELD_LOCAL_TRANSLATE: u32 = 0x58;
const FIELD_LOCAL_SCALE: u32 = 0x64;
const FIELD_WORLD_ROTATE: u32 = 0x68;
const FIELD_WORLD_TRANSLATE: u32 = 0x8c;
const FIELD_WORLD_SCALE: u32 = 0x98;
const FIELD_CHILDREN_ARRAY: u32 = 0x9c;
const FIELD_CHILDREN_BASE: u32 = 0xa0;
const FIELD_CHILDREN_COUNT: u32 = 0xa6;
const FIELD_CHILDREN_GROW: u32 = 0xaa;
const FIELD_MODEL_PLANE: u32 = 0xac;
const FIELD_WORLD_PLANE: u32 = 0xbc;

const LABEL_MODEL_PLANE: u32 = 0x0109_fee4;
const LABEL_WORLD_PLANE: u32 = 0x010a_100c;

const SLOT_APPLY_TRANSFORM: u32 = 0x90;

#[inline]
fn ld<R: Real>(e: &Engine, at: u32) -> R {
    R::load(e.mem.u32(at))
}

#[inline]
fn round_f32<R: Real>(value: R) -> R {
    R::load(value.store())
}

fn update_world_plane_in<R: Real>(e: &mut Engine, base: u32) {
    let row = |e: &Engine, c0: u32, c1: u32, c2: u32| {
        let a = ld::<R>(e, base + c0) * ld::<R>(e, base + FIELD_MODEL_PLANE);
        let b = ld::<R>(e, base + c1) * ld::<R>(e, base + FIELD_MODEL_PLANE + 4);
        let sum = a + b;
        sum + ld::<R>(e, base + c2) * ld::<R>(e, base + FIELD_MODEL_PLANE + 8)
    };
    let a = ld::<R>(e, base + FIELD_WORLD_ROTATE + 4) * ld::<R>(e, base + FIELD_MODEL_PLANE + 4);
    let b = ld::<R>(e, base + FIELD_MODEL_PLANE) * ld::<R>(e, base + FIELD_WORLD_ROTATE);
    let sum = a + b;
    let w0 = (sum
        + ld::<R>(e, base + FIELD_WORLD_ROTATE + 8) * ld::<R>(e, base + FIELD_MODEL_PLANE + 8))
    .store();
    let w1 = row(
        e,
        FIELD_WORLD_ROTATE + 0x0c,
        FIELD_WORLD_ROTATE + 0x10,
        FIELD_WORLD_ROTATE + 0x14,
    )
    .store();
    let w2 = row(
        e,
        FIELD_WORLD_ROTATE + 0x18,
        FIELD_WORLD_ROTATE + 0x1c,
        FIELD_WORLD_ROTATE + 0x20,
    )
    .store();
    let p = ld::<R>(e, base + FIELD_WORLD_TRANSLATE + 4) * R::load(w1);
    let q = ld::<R>(e, base + FIELD_WORLD_TRANSLATE) * R::load(w0);
    let sum = p + q;
    e.mem.set_u32(base + FIELD_WORLD_PLANE, w0);
    let r = ld::<R>(e, base + FIELD_WORLD_TRANSLATE + 8) * R::load(w2);
    e.mem.set_u32(base + FIELD_WORLD_PLANE + 4, w1);
    e.mem.set_u32(base + FIELD_WORLD_PLANE + 8, w2);
    let distance = round_f32(sum + r);
    let constant =
        ld::<R>(e, base + FIELD_MODEL_PLANE + 0x0c) * ld::<R>(e, base + FIELD_WORLD_SCALE);
    let total = round_f32(distance + constant);
    e.mem
        .set_u32(base + FIELD_WORLD_PLANE + 0x0c, total.store());
}

fn transform_plane_in<R: Real>(
    e: &mut Engine,
    base: u32,
    inverse: u32,
    point: u32,
    first_swapped: bool,
) {
    let n = |i: u32| base + FIELD_MODEL_PLANE + 4 * i;
    let m = |i: u32, j: u32| inverse + 4 * (3 * i + j);
    let a = ld::<R>(e, m(1, 0)) * ld::<R>(e, n(1));
    let b = ld::<R>(e, n(0)) * ld::<R>(e, m(0, 0));
    let sum = a + b;
    let n0 = (sum + ld::<R>(e, m(2, 0)) * ld::<R>(e, n(2))).store();
    let first = |e: &Engine, j: u32| {
        if first_swapped {
            ld::<R>(e, n(0)) * ld::<R>(e, m(0, j))
        } else {
            ld::<R>(e, m(0, j)) * ld::<R>(e, n(0))
        }
    };
    let a = first(e, 1);
    let b = ld::<R>(e, m(1, 1)) * ld::<R>(e, n(1));
    let n1 = ((a + b) + ld::<R>(e, m(2, 1)) * ld::<R>(e, n(2))).store();
    let a = first(e, 2);
    let b = ld::<R>(e, m(1, 2)) * ld::<R>(e, n(1));
    let sum = a + b;
    let last = ld::<R>(e, m(2, 2)) * ld::<R>(e, n(2));
    e.mem.set_u32(base + FIELD_MODEL_PLANE, n0);
    e.mem.set_u32(base + FIELD_MODEL_PLANE + 4, n1);
    let n2 = (sum + last).store();
    e.mem.set_u32(base + FIELD_MODEL_PLANE + 8, n2);
    let a = ld::<R>(e, base + FIELD_MODEL_PLANE + 4) * ld::<R>(e, point + 4);
    let b = ld::<R>(e, base + FIELD_MODEL_PLANE) * ld::<R>(e, point);
    let sum = a + b;
    let distance =
        round_f32(sum + ld::<R>(e, base + FIELD_MODEL_PLANE + 8) * ld::<R>(e, point + 8));
    let constant = distance + ld::<R>(e, base + FIELD_MODEL_PLANE + 0x0c);
    e.mem
        .set_u32(base + FIELD_MODEL_PLANE + 0x0c, constant.store());
}

fn apply_to_children(e: &mut Engine, base: u32, matrix: u32, translate: u32) {
    let mut index = 0u32;
    if e.mem.u16(base + FIELD_CHILDREN_COUNT) == 0 {
        return;
    }
    loop {
        let child = e.mem.u32(e.mem.u32(base + FIELD_CHILDREN_BASE) + 4 * index);
        if child != 0 {
            e.vcall(child, SLOT_APPLY_TRANSFORM, &args![matrix, translate, 1u32]);
        }
        index += 1;
        if index >= u32::from(e.mem.u16(base + FIELD_CHILDREN_COUNT)) {
            break;
        }
    }
}

fn apply_transform_in<R: Real>(e: &mut Engine, base: u32, matrix: u32, translate: u32, flag: u32) {
    e.with_stack(0x6c, |e, frame| {
        let f = frame.addr();
        let inverse = f + 0x24;
        if flag & 0xff == 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x004b_46a0,
                crate::scene::maths::inverse_into(e, Ptr::new(matrix), Ptr::new(inverse))
            );
            transform_plane_in::<R>(e, base, inverse, translate, true);
            apply_to_children(e, base, matrix, translate);
            return;
        }
        let local = base + FIELD_LOCAL_ROTATE;
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                Ptr::new(matrix),
                Ptr::new(f + 0x24),
                Ptr::new(local)
            )
        )
        .addr();
        typed_call!(
            super::FAMILY,
            0x00a5_88a0,
            super::matrix3::transpose_times(
                e,
                Ptr::new(local),
                Ptr::new(f + 0x48),
                Ptr::new(product)
            )
        );
        let a = ld::<R>(e, matrix + 4) * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE + 4);
        let b = ld::<R>(e, matrix) * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE);
        let v0 = (a + b) + ld::<R>(e, matrix + 8) * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE + 8);
        e.mem.set_u32(f + 0x0c, v0.store());
        for (row, out) in [(1u32, f + 0x10), (2, f + 0x14)] {
            let a = ld::<R>(e, matrix + 0x0c * row) * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE);
            let b =
                ld::<R>(e, matrix + 0x0c * row + 4) * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE + 4);
            let value = (a + b)
                + ld::<R>(e, matrix + 0x0c * row + 8)
                    * ld::<R>(e, base + FIELD_LOCAL_TRANSLATE + 8);
            e.mem.set_u32(out, value.store());
        }
        for i in 0..3u32 {
            let value = ld::<R>(e, translate + 4 * i) + ld::<R>(e, f + 0x0c + 4 * i);
            e.mem.set_u32(f + 0x18 + 4 * i, value.store());
        }
        for i in 0..3u32 {
            let value =
                ld::<R>(e, f + 0x18 + 4 * i) - ld::<R>(e, base + FIELD_LOCAL_TRANSLATE + 4 * i);
            e.mem.set_u32(f + 0x0c + 4 * i, value.store());
        }
        let r = |e: &Engine, i: u32, j: u32| ld::<R>(e, local + 4 * (3 * i + j));
        let d0 = ld::<R>(e, f + 0x0c);
        let d1 = ld::<R>(e, f + 0x10);
        let d2 = ld::<R>(e, f + 0x14);
        let sum = r(e, 0, 0) * d0 + r(e, 1, 0) * d1;
        e.mem.set_u32(f + 0x18, (r(e, 2, 0) * d2 + sum).store());
        let sum = r(e, 1, 1) * d1 + r(e, 0, 1) * d0;
        e.mem.set_u32(f + 0x1c, (sum + r(e, 2, 1) * d2).store());
        let first = d1 * r(e, 1, 2);
        let second = d0 * r(e, 0, 2);
        let sum = second + first;
        let last = d2 * ld::<R>(e, local + 0x20);
        e.mem.set_u32(f + 0x20, (sum + last).store());
        let inverse_scale = round_f32(R::ONE / ld::<R>(e, base + FIELD_LOCAL_SCALE));
        e.mem
            .set_u32(f, (inverse_scale * ld::<R>(e, f + 0x18)).store());
        e.mem
            .set_u32(f + 4, (ld::<R>(e, f + 0x1c) * inverse_scale).store());
        e.mem
            .set_u32(f + 8, (inverse_scale * ld::<R>(e, f + 0x20)).store());
        typed_call!(
            crate::scene::FAMILY,
            0x004b_46a0,
            crate::scene::maths::inverse_into(e, Ptr::new(f + 0x48), Ptr::new(inverse))
        );
        transform_plane_in::<R>(e, base, inverse, f, false);
        apply_to_children(e, base, f + 0x48, f);
    });
}

// Typed from 00a9a710
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_dd40,
        node::load_binary(e, this, stream.addr())
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00a6_9ac0,
        crate::collision::primitives::sphere_load_binary(
            e,
            Ptr::new(this.addr() + FIELD_MODEL_PLANE),
            stream,
        )
    );
}

// Typed from 00a9a740
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_e880,
        node::save_binary(e, this, stream.addr())
    );
    typed_call!(
        crate::collision::FAMILY,
        0x00eb_5410,
        crate::collision::primitives::sphere_save_binary(
            e,
            Ptr::new(this.addr() + FIELD_MODEL_PLANE),
            stream,
        )
    );
}

// Typed from 00a9a760
pub fn update_world_plane(e: &mut Engine, this: Ptr) {
    if float_precision() || directed_rounding() {
        update_world_plane_in::<Main24>(e, this.addr());
    } else {
        update_world_plane_in::<f64>(e, this.addr());
    }
}

// Typed from 00a9a840
pub fn update_world_data(e: &mut Engine, this: Ptr, word: u32) {
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_8c60,
        crate::culling::update::update_world_data(e, this.cast(), word)
    );
    typed_call!(super::FAMILY, 0x00a9_a760, update_world_plane(e, this));
}

// Typed from 00a9a860
pub fn apply_transform(e: &mut Engine, this: Ptr, matrix: Ptr, translate: Ptr, flag: u32) {
    if float_precision() || directed_rounding() {
        apply_transform_in::<Main24>(e, this.addr(), matrix.addr(), translate.addr(), flag);
    } else {
        apply_transform_in::<f64>(e, this.addr(), matrix.addr(), translate.addr(), flag);
    }
}

// Typed from 00a9ac10
pub fn on_visible(e: &mut Engine, this: Ptr, culler: Ptr) {
    let camera = e.mem.u32(culler.addr() + 0x0c);
    let world_plane = this.addr() + FIELD_WORLD_PLANE;
    let mut side = typed_call!(
        engine_core::typed::leaf::FAMILY,
        0x0049_da80,
        engine_core::typed::leaf::plane_side(e, world_plane, camera + FIELD_WORLD_TRANSLATE)
    );
    if side == 0 {
        side = e.with_stack(0x0c, |e, direction| {
            for (index, offset) in [
                FIELD_WORLD_ROTATE,
                FIELD_WORLD_ROTATE + 0x0c,
                FIELD_WORLD_ROTATE + 0x18,
            ]
            .into_iter()
            .enumerate()
            {
                let value = x87_quiet_bits(e.mem.u32(camera + offset));
                let dst = direction
                    .addr()
                    .wrapping_add(u32::try_from(index).unwrap_or(0).wrapping_mul(4));
                e.mem.set_u32(dst, value);
            }
            typed_call!(
                engine_core::typed::leaf::FAMILY,
                0x0049_da80,
                engine_core::typed::leaf::plane_side(e, world_plane, direction.addr())
            )
        });
    }
    let children = e.mem.u32(this.addr() + FIELD_CHILDREN_BASE);
    let first = e.mem.u32(children);
    let second = e.mem.u32(children + 4);
    let order = if side == 2 {
        [second, first]
    } else {
        [first, second]
    };
    for child in order {
        if child != 0 {
            typed_call!(
                crate::culling::FAMILY,
                0x00a5_9e00,
                crate::culling::visible::cull(e, Ptr::new(child), culler.cast())
            );
        }
    }
}

// Typed from 00a9acb0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_e600,
        node::is_equal(e, this, other.addr())
    ) {
        return false;
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a9_26b0,
        crate::geometry::vectors::unequal(
            e,
            Ptr::new(this.addr() + FIELD_MODEL_PLANE),
            Ptr::new(other.addr() + FIELD_MODEL_PLANE)
        )
    ) == 0
}

// Typed from 00a9acf0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_ea70,
        node::get_viewer_strings(e, this, strings.addr())
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.global::<u32>(NI_BSP_NODE_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot.addr(), text);
        for (offset, label) in [
            (FIELD_MODEL_PLANE, LABEL_MODEL_PLANE),
            (FIELD_WORLD_PLANE, LABEL_WORLD_PLANE),
        ] {
            let text = typed_call!(
                super::FAMILY,
                0x00a6_9a60,
                plane::get_viewer_string(e, Ptr::new(this.addr() + offset), label)
            );
            append_slot_viewer_text(e, strings, slot.addr(), text);
        }
    });
}

// Typed from 00a9adc0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_BSP_NODE_RTTI)
}

// Typed from 00a9add0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_BSP_NODE_SIZE);
    }
    this
}

// Typed from 00a9ae00
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, NI_BSP_NODE_SIZE);
    let clone = if block == 0 {
        0
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, Ptr::new(block), 0)
        );
        e.mem.set_u32(block, NI_BSP_NODE_VTABLE);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9940,
            crate::culling::camera::plane_new(e, Ptr::new(block + FIELD_MODEL_PLANE))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_9940,
            crate::culling::camera::plane_new(e, Ptr::new(block + FIELD_WORLD_PLANE))
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_bef0,
            crate::scripts::quest::fn_0060bef0(e, Ptr::new(block + FIELD_CHILDREN_ARRAY), 2)
        );
        e.mem.set_u16(block + FIELD_CHILDREN_GROW, 0);
        block
    };
    typed_call!(
        super::FAMILY,
        0x00a5_dc80,
        node::copy_members(e, this, clone, cloning.addr())
    );
    copy_words(
        e,
        clone.wrapping_add(FIELD_MODEL_PLANE),
        this.addr() + FIELD_MODEL_PLANE,
        4,
    );
    Ptr::new(clone)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_a710, load_binary(Ptr, Ptr)),
        entry!(0x00a9_a740, save_binary(Ptr, Ptr)),
        entry!(0x00a9_a760, update_world_plane(Ptr)),
        entry!(0x00a9_a840, update_world_data(Ptr, u32)),
        entry!(0x00a9_a860, apply_transform(Ptr, Ptr, Ptr, u32)),
        entry!(0x00a9_ac10, on_visible(Ptr, Ptr)),
        entry!(0x00a9_acb0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_acf0, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_adc0, get_rtti() -> Ptr),
        entry!(0x00a9_add0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a9_ae00, create_clone(Ptr, Ptr) -> Ptr),
    ]
}
