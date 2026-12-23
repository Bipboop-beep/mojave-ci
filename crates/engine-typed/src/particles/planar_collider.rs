//! `NiPSysPlanarCollider` methods (`gamebryo-046`: 15 functions).

#![allow(clippy::neg_cmp_op_on_partial_ord)]

use super::shared::{
    copy_words, push_viewer_class_name, push_viewer_string, stream_read, stream_write,
};
use super::FAMILY;
use crate::nimain::helpers::{ni_new, ni_sized_delete, release_ref, viewer_f32_bits, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysPlanarCollider` vtable, size and RTTI record.
const VTABLE: u32 = 0x010b_eb0c;
const OBJECT_SIZE: u32 = 0x100;
const RTTI: u32 = 0x0120_26c8;

/// Globals and constants.
const HALF_DOUBLE: u32 = 0x0101_1588;
const NUDGE_BASE: u32 = 0x0101_1590;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const HALF_FLOAT: u32 = 0x0101_6248;
const EPSILON: u32 = 0x010b_eaf8;
const NUDGE_EXPONENT: u32 = 0x010b_eb00;
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const FIRST_AXIS: u32 = 0x011a_946c;
const SECOND_AXIS: u32 = 0x011a_9478;
const ORIGIN: u32 = 0x011f_426c;
const NUDGE: u32 = 0x0120_26c0;
const NUDGE_GUARD: u32 = 0x0120_26c4;

/// Viewer string labels.
const LABEL_COLLIDER_OBJECT: u32 = 0x010b_e8cc;
const LABEL_WIDTH: u32 = 0x0109_dc8c;
const LABEL_HEIGHT: u32 = 0x0109_dc84;
const LABEL_X_AXIS: u32 = 0x010b_ebac;
const LABEL_Y_AXIS: u32 = 0x010b_eba4;
const TEXT_NONE: u32 = 0x0102_909c;

/// Offsets and vtable slots.
const COLLIDER_MANAGER: u32 = 0x24;
const COLLIDER_NEXT: u32 = 0x28;
const COLLIDER_OBJECT: u32 = 0x2c;
const MANAGER_SYSTEM: u32 = 0x10;
const WORLD_TRANSFORM: u32 = 0x68;
const DATA_VERTICES: u32 = 0x20;
const DATA_PARTICLE_INFO: u32 = 0x70;
const INFO_SIZE: u32 = 0x1c;
const STREAM_SAVE_LINK_ID: u32 = 0x30;
const IS_EQUAL_SLOT: u32 = 0x5c;
const SET_RESOLVE_CONSTANTS_SLOT: u32 = 0x94;

fn load(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

fn construct_default(e: &mut Engine, block: u32) -> Ptr {
    let one = 1.0f32;
    let axes = [
        e.mem.u32(FIRST_AXIS),
        e.mem.u32(FIRST_AXIS + 4),
        e.mem.u32(FIRST_AXIS + 8),
        e.mem.u32(SECOND_AXIS),
        e.mem.u32(SECOND_AXIS + 4),
        e.mem.u32(SECOND_AXIS + 8),
    ];
    typed_call!(
        FAMILY,
        0x00c2_9900,
        construct(
            e,
            Ptr::new(block),
            one,
            0,
            0,
            0,
            0,
            one,
            one,
            axes[0],
            axes[1],
            axes[2],
            axes[3],
            axes[4],
            axes[5]
        )
    )
}

// Typed from 00c299d0
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c28d00
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00c3_2680,
        super::collider_base::register_streamables(e, this, stream)
    )
}

// Typed from 00c27ac0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00c3_2610,
        super::collider_base::link_object(e, this, stream)
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    e.mem
        .set_u32(this.addr().wrapping_add(COLLIDER_OBJECT), object);
}

// Typed from 00c29450
pub fn process_clone(e: &mut Engine, this: Ptr, process: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00c3_2580,
        super::collider_base::process_clone(e, this, process)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(slot)));
        let object = e.mem.u32(this.addr().wrapping_add(COLLIDER_OBJECT));
        let clone = e.mem.u32(slot.addr());
        if object == 0 {
            return;
        }
        let map = e.mem.u32(process.addr());
        let value = if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(object), crate::word_as(slot)); registers map, object, slot).bool() {
            e.mem.u32(slot.addr())
        } else {
            e.mem.u32(this.addr().wrapping_add(COLLIDER_OBJECT))
        };
        e.mem.set_u32(clone.wrapping_add(COLLIDER_OBJECT), value);
    });
}

// Typed from 00c29770
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00c3_2840,
        super::collider_base::load_binary(e, this, stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, stream.cast())
    );
    e.with_stack(4, |e, count| {
        for offset in [0x30u32, 0x34] {
            stream_read(
                e,
                stream.addr(),
                this.addr().wrapping_add(offset),
                4,
                4,
                count.addr(),
            );
        }
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            Ptr::new(this.addr().wrapping_add(0x38)),
            stream
        )
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            Ptr::new(this.addr().wrapping_add(0x44)),
            stream
        )
    );
}

// Typed from 00c29900
#[allow(clippy::too_many_arguments)]
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    bounce: f32,
    spawn_on_collide: u32,
    die_on_collide: u32,
    spawn_modifier: u32,
    collider_object: u32,
    width: f32,
    height: f32,
    x_axis_x: u32,
    x_axis_y: u32,
    x_axis_z: u32,
    y_axis_x: u32,
    y_axis_y: u32,
    y_axis_z: u32,
) -> Ptr {
    let a = this.addr();
    let bounce = x87_quiet_bits(bounce.to_bits());
    typed_call!(
        super::FAMILY,
        0x00c3_2780,
        super::collider_base::construct(
            e,
            this,
            f32::from_bits(bounce),
            crate::nimain::helpers::low_u8(spawn_on_collide),
            crate::nimain::helpers::low_u8(die_on_collide),
            spawn_modifier
        )
    );
    e.mem.set_u32(a + 0x30, x87_quiet_bits(width.to_bits()));
    e.mem.set_u32(a + 0x34, x87_quiet_bits(height.to_bits()));
    e.mem.set_u32(a + 0x38, x_axis_x);
    let half = x87_quiet_bits(e.global::<u32>(HALF_FLOAT));
    e.mem.set_u32(a + 0x50, half);
    e.mem.set_u32(a + 0x54, half);
    e.mem.set_u32(a + 0x2c, collider_object);
    e.mem.set_u32(a + 0x3c, x_axis_y);
    e.mem.set_u32(a + 0x44, y_axis_x);
    e.mem.set_u32(a + 0x40, x_axis_z);
    e.mem.set_u32(a + 0x48, y_axis_y);
    e.mem.set_u32(a, VTABLE);
    e.mem.set_u32(a + 0x4c, y_axis_z);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9970,
        crate::culling::camera::plane_from_normal(e, Ptr::new(a + 0x58), Ptr::new(ORIGIN), 0.0f32)
    );
    copy_words(e, a + 0x68, ORIGIN, 3);
    copy_words(e, a + 0x74, IDENTITY_ROTATION, 9);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, Ptr::new(a + 0x98))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a8_6bf0,
        crate::dispatch::math::make_identity(e, Ptr::new(a + 0xcc))
    );
    this
}

// Typed from 00c299e0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let next = e.mem.u32(this.addr().wrapping_add(COLLIDER_NEXT));
    if next != 0 {
        release_ref(e, next);
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c29a30
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        construct_default(e, block)
    };
    typed_call!(
        super::FAMILY,
        0x00c3_2510,
        super::collider_base::copy_members(e, this, clone, process)
    );
    let a = this.addr();
    let c = clone.addr();
    for offset in [0x30u32, 0x34] {
        let value = x87_quiet_bits(e.mem.u32(a + offset));
        e.mem.set_u32(c.wrapping_add(offset), value);
    }
    copy_words(e, c.wrapping_add(0x38), a + 0x38, 6);
    clone
}

// Typed from 00c29af0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    construct_default(e, block)
}

// Typed from 00c29320
pub fn update(e: &mut Engine, this: Ptr, time: f32, data: Ptr, index: u32) {
    let a = this.addr();
    let infos = e.mem.u32(data.addr().wrapping_add(DATA_PARTICLE_INFO));
    let info = infos.wrapping_add((index & 0xffff) * INFO_SIZE);
    e.with_stack(0x30, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        let slot = at(0x2c);
        let d = x87_add(
            x87_add(
                x87_mul(load(e, a + 0x5c), operand(e, info + 4)),
                x87_mul(load(e, info), operand(e, a + 0x58)),
            ),
            x87_mul(load(e, a + 0x60), operand(e, info + 8)),
        );
        e.mem.set_u32(slot, x87_store32(d));
        let d = load(e, slot);
        e.mem
            .set_u32(at(0x08), x87_store32(x87_mul(load(e, a + 0x58), d)));
        e.mem
            .set_u32(at(0x0c), x87_store32(x87_mul(load(e, a + 0x5c), d)));
        e.mem
            .set_u32(at(0x10), x87_store32(x87_mul(load(e, a + 0x60), d)));
        let collision_time = load(e, a + 0x20);
        let now = x87_load32(time.to_bits());
        let epsilon = x87_load32(e.global::<u32>(EPSILON));
        if now == collision_time && epsilon > d {
            for k in 0..3u32 {
                let v = info.wrapping_add(4 * k);
                let value = x87_sub(load(e, v), operand(e, at(0x08 + 4 * k)));
                e.mem.set_u32(v, x87_store32(value));
            }
        } else {
            for k in 0..3u32 {
                let doubled = x87_add(load(e, at(0x08 + 4 * k)), load(e, at(0x08 + 4 * k)));
                e.mem.set_u32(at(0x14 + 4 * k), x87_store32(doubled));
            }
            let mut reflected = [0.0f64; 3];
            for k in 0..3u32 {
                let v = info.wrapping_add(4 * k);
                let value = x87_sub(load(e, v), operand(e, at(0x14 + 4 * k)));
                e.mem.set_u32(slot, x87_store32(value));
                reflected[k as usize] = load(e, slot);
                e.mem.set_u32(v, x87_store32(reflected[k as usize]));
            }
            e.mem.set_u32(slot, x87_quiet_bits(e.mem.u32(a + 0x08)));
            let bounce = load(e, slot);
            e.mem
                .set_u32(info, x87_store32(x87_mul(reflected[0], bounce)));
            e.mem.set_u32(
                info.wrapping_add(4),
                x87_store32(x87_mul(reflected[1], bounce)),
            );
            e.mem.set_u32(
                info.wrapping_add(8),
                x87_store32(x87_mul(bounce, reflected[2])),
            );
        }
    });
    typed_call!(
        super::FAMILY,
        0x00c3_2490,
        super::collider_base::update(
            e,
            this,
            f32::from_bits(x87_quiet_bits(time.to_bits())),
            data.addr(),
            index
        )
    );
}

// Typed from 00c294b0
pub fn set_resolve_constants(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    e.with_stack(0x108, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        let zero_plane = typed_call!(
            crate::culling::FAMILY,
            0x00a6_9970,
            crate::culling::camera::plane_from_normal(e, Ptr::new(at(0x24)), Ptr::new(ORIGIN), 0.0)
        )
        .addr();
        let is_zero_plane =
            (0..4u32).all(|i| load(e, a + 0x58 + 4 * i) == load(e, zero_plane + 4 * i));
        let recompute = if is_zero_plane {
            true
        } else {
            let object = e.mem.u32(a + COLLIDER_OBJECT);
            if object == 0 {
                false
            } else if typed_call!(
                crate::nimain::FAMILY,
                0x00a8_6c30,
                crate::nimain::transform::not_equal(
                    e,
                    Ptr::new(a + 0x98),
                    Ptr::new(object.wrapping_add(WORLD_TRANSFORM))
                )
            ) {
                true
            } else {
                let manager = e.mem.u32(a + COLLIDER_MANAGER);
                let system = e.mem.u32(manager.wrapping_add(MANAGER_SYSTEM));
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a8_6c30,
                    crate::nimain::transform::not_equal(
                        e,
                        Ptr::new(a + 0xcc),
                        Ptr::new(system.wrapping_add(WORLD_TRANSFORM))
                    )
                )
            }
        };
        if !recompute {
            return;
        }
        copy_words(e, a + 0x68, ORIGIN, 3);
        copy_words(e, a + 0x74, IDENTITY_ROTATION, 9);
        let n0 = x87_sub(
            x87_mul(load(e, a + 0x4c), operand(e, a + 0x3c)),
            x87_mul(load(e, a + 0x48), operand(e, a + 0x40)),
        );
        e.mem.set_u32(at(0x18), x87_store32(n0));
        let n1 = x87_sub(
            x87_mul(load(e, a + 0x44), operand(e, a + 0x40)),
            x87_mul(load(e, a + 0x4c), operand(e, a + 0x38)),
        );
        e.mem.set_u32(at(0x1c), x87_store32(n1));
        let n2 = x87_sub(
            x87_mul(load(e, a + 0x38), operand(e, a + 0x48)),
            x87_mul(load(e, a + 0x3c), operand(e, a + 0x44)),
        );
        e.mem.set_u32(at(0x20), x87_store32(n2));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, Ptr::new(at(0x18)))
        );
        let width = x87_quiet_bits(e.mem.u32(a + 0x30));
        e.mem.set_u32(at(0x14), width);
        let height = x87_quiet_bits(e.mem.u32(a + 0x34));
        e.mem.set_u32(at(0x10), height);
        let object = e.mem.u32(a + COLLIDER_OBJECT);
        if object != 0 {
            copy_words(e, at(0x68), object.wrapping_add(WORLD_TRANSFORM), 13);
            let manager = e.mem.u32(a + COLLIDER_MANAGER);
            let system = e.mem.u32(manager.wrapping_add(MANAGER_SYSTEM));
            copy_words(e, at(0x9c), system.wrapping_add(WORLD_TRANSFORM), 13);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4880,
                crate::dispatch::math::invert_non_uniform(
                    e,
                    Ptr::new(at(0x9c)),
                    Ptr::new(at(0xd0))
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0062_c250,
                crate::dispatch::math::compose(
                    e,
                    Ptr::new(at(0xd0)),
                    Ptr::new(at(0x34)),
                    Ptr::new(at(0x68))
                )
            );
            copy_words(e, a + 0x68, at(0x58), 3);
            copy_words(e, a + 0x74, at(0x34), 9);
            let r = |i: u32| a + 0x74 + 4 * i;
            let (n0, n1, n2) = (load(e, at(0x18)), load(e, at(0x1c)), load(e, at(0x20)));
            let r1n1 = x87_mul(load(e, r(1)), n1);
            let n0r0 = x87_mul(n0, operand(e, r(0)));
            let s01 = x87_add(r1n1, n0r0);
            let r2n2 = x87_mul(load(e, r(2)), n2);
            let m0 = x87_store32(x87_add(r2n2, s01));
            e.mem.set_u32(at(0x24), m0);
            e.mem.set_u32(at(0x18), m0);
            let r4n1 = x87_mul(load(e, r(4)), n1);
            let r3n0 = x87_mul(load(e, r(3)), n0);
            let s = x87_add(r4n1, r3n0);
            let m1 = x87_store32(x87_add(s, x87_mul(load(e, r(5)), n2)));
            e.mem.set_u32(at(0x28), m1);
            e.mem.set_u32(at(0x1c), m1);
            let n1r7 = x87_mul(n1, load(e, r(7)));
            let n0r6 = x87_mul(n0, operand(e, r(6)));
            let s = x87_add(n1r7, n0r6);
            let n2r8 = x87_mul(n2, load(e, r(8)));
            let m2 = x87_store32(x87_add(n2r8, s));
            e.mem.set_u32(at(0x2c), m2);
            e.mem.set_u32(at(0x20), m2);
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_0c10,
                crate::dispatch::math::normalize(e, Ptr::new(at(0x18)))
            );
            let scale = load(e, at(0x64));
            let scaled_width = x87_store32(x87_mul(scale, operand(e, at(0x14))));
            copy_words(e, a + 0x98, at(0x68), 13);
            e.mem.set_u32(at(0x14), scaled_width);
            let scaled_height = x87_store32(x87_mul(scale, operand(e, at(0x10))));
            e.mem.set_u32(at(0x10), scaled_height);
            copy_words(e, a + 0xcc, at(0x9c), 13);
        }
        let half: f64 = e.global(HALF_DOUBLE);
        let half_width = x87_store32(x87_mul(load(e, at(0x14)), half));
        e.mem.set_u32(at(0x14), half_width);
        let half_height = x87_store32(x87_mul(half, operand(e, at(0x10))));
        e.mem.set_u32(at(0x10), half_height);
        let w = load(e, at(0x14));
        e.mem.set_u32(a + 0x50, x87_store32(x87_mul(w, w)));
        let h = load(e, at(0x10));
        e.mem.set_u32(a + 0x54, x87_store32(x87_mul(h, h)));
        let plane = typed_call!(
            crate::culling::FAMILY,
            0x00a6_9990,
            crate::culling::update::plane_through(
                e,
                Ptr::new(at(0x24)),
                Ptr::new(at(0x18)),
                Ptr::new(a + 0x68)
            )
        )
        .addr();
        copy_words(e, a + 0x58, plane, 4);
    });
    let next = e.mem.u32(a + COLLIDER_NEXT);
    if next != 0 {
        e.vcall(next, SET_RESOLVE_CONSTANTS_SLOT, &args![]);
    }
}

// Typed from 00c297f0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (a, s) = (this.addr(), stream.addr());
    typed_call!(
        super::FAMILY,
        0x00c3_2900,
        super::collider_base::save_binary(e, this, stream)
    );
    let object = e.mem.u32(a + COLLIDER_OBJECT);
    e.vcall(s, STREAM_SAVE_LINK_ID, &args![object]);
    e.with_stack(4, |e, argument_slot| {
        e.mem.set_u32(argument_slot.addr(), s);
        stream_write(e, s, a + 0x30, 4, argument_slot.addr());
        stream_write(e, s, a + 0x34, 4, argument_slot.addr());
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(a + 0x38), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(a + 0x44), stream)
    );
}

// Typed from 00c29870
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    if !typed_call!(
        super::FAMILY,
        0x00c3_26b0,
        super::collider_base::is_equal(e, this, other)
    ) {
        return false;
    }
    let mine = e.mem.u32(a + COLLIDER_OBJECT);
    let theirs = e.mem.u32(b + COLLIDER_OBJECT);
    if (mine != 0) != (theirs != 0) {
        return false;
    }
    if mine != 0 && !e.vcall(mine, IS_EQUAL_SLOT, &args![theirs]).bool() {
        return false;
    }
    if load(e, a + 0x30) != load(e, b + 0x30) || load(e, a + 0x34) != load(e, b + 0x34) {
        return false;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(a + 0x38),
            Ptr::new(b + 0x38)
        )
    ) {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(a + 0x44),
            Ptr::new(b + 0x44)
        )
    )
}

// Typed from 00c29b70
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let a = this.addr();
    typed_call!(
        super::FAMILY,
        0x00c3_29c0,
        super::collider_base::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let object = e.mem.u32(a + COLLIDER_OBJECT);
    let name = if object == 0 {
        TEXT_NONE
    } else {
        e.mem.u32(object.wrapping_add(8))
    };
    let text = viewer_str(e, LABEL_COLLIDER_OBJECT, Ptr::new(name));
    push_viewer_string(e, strings, text);
    let width = x87_quiet_bits(e.mem.u32(a + 0x30));
    let text = viewer_f32_bits(e, LABEL_WIDTH, width);
    push_viewer_string(e, strings, text);
    let height = x87_quiet_bits(e.mem.u32(a + 0x34));
    let text = viewer_f32_bits(e, LABEL_HEIGHT, height);
    push_viewer_string(e, strings, text);
    for (axis, label) in [(a + 0x38, LABEL_X_AXIS), (a + 0x44, LABEL_Y_AXIS)] {
        let text = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9af0,
            crate::nimain::point3::get_viewer_string(e, Ptr::new(axis), Ptr::new(label))
        )
        .addr();
        push_viewer_string(e, strings, text);
    }
}

// Typed from 00c28d10
pub fn resolve(e: &mut Engine, this: Ptr, time: f32, end_time: Ptr, data: Ptr, index: u32) -> u32 {
    let a = this.addr();
    let particle = index & 0xffff;
    let position = e
        .mem
        .u32(data.addr().wrapping_add(DATA_VERTICES))
        .wrapping_add(particle * 12);
    let info = e
        .mem
        .u32(data.addr().wrapping_add(DATA_PARTICLE_INFO))
        .wrapping_add(particle * INFO_SIZE);
    let (on_plane, collided) = e.with_stack(0x68, |e, frame| {
        let at = |x: u32| frame.addr() + x;
        let lf = |e: &Engine, x: u32| load(e, at(x));
        let mf = |e: &Engine, x: u32| operand(e, at(x));
        e.mem.set_u32(at(0x58), time.to_bits());
        e.mem.set_u32(at(0x5c), end_time.addr());
        e.mem.set_u32(at(0x60), data.addr());
        e.mem.set_u32(at(0x64), index);
        e.mem.set_u8(at(0x13), 0);
        let half_width = |e: &Engine| load(e, a + 0x50);
        let half_height = |e: &Engine| load(e, a + 0x54);
        let d = x87_add(
            x87_add(
                x87_mul(load(e, a + 0x5c), operand(e, position + 4)),
                x87_mul(load(e, position), operand(e, a + 0x58)),
            ),
            x87_mul(load(e, a + 0x60), operand(e, position + 8)),
        );
        e.mem.set_u32(at(0x60), x87_store32(d));
        let distance = x87_sub(lf(e, 0x60), operand(e, a + 0x64));
        e.mem.set_u32(at(0x60), x87_store32(distance));
        let epsilon = x87_load32(e.global::<u32>(EPSILON));
        let mut distance = lf(e, 0x60);
        if distance < epsilon && -distance < epsilon {
            for k in 0..3u32 {
                let r = x87_sub(load(e, position + 4 * k), operand(e, a + 0x68 + 4 * k));
                e.mem.set_u32(at(0x18 + 4 * k), x87_store32(r));
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(
                    e,
                    Ptr::new(a + 0x74),
                    Ptr::new(at(0x30)),
                    Ptr::new(a + 0x38)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4500,
                crate::dispatch::math::rotate(
                    e,
                    Ptr::new(a + 0x74),
                    Ptr::new(at(0x3c)),
                    Ptr::new(a + 0x44)
                )
            );
            let (rx, ry) = (lf(e, 0x18), lf(e, 0x1c));
            let (axx, axy, axz) = (lf(e, 0x30), lf(e, 0x34), lf(e, 0x38));
            let s = x87_add(x87_mul(rx, axx), x87_mul(axy, ry));
            let u = x87_add(s, x87_mul(axz, mf(e, 0x20)));
            e.mem.set_u32(at(0x60), x87_store32(u));
            let u = lf(e, 0x60);
            e.mem.set_u32(at(0x24), x87_store32(x87_mul(axx, u)));
            e.mem.set_u32(at(0x28), x87_store32(x87_mul(axy, u)));
            e.mem.set_u32(at(0x2c), x87_store32(x87_mul(u, axz)));
            let (ayx, ayy, ayz) = (lf(e, 0x3c), lf(e, 0x40), lf(e, 0x44));
            let s = x87_add(x87_mul(rx, ayx), x87_mul(ry, ayy));
            let v = x87_add(s, x87_mul(ayz, mf(e, 0x20)));
            e.mem.set_u32(at(0x60), x87_store32(v));
            let v = lf(e, 0x60);
            e.mem.set_u32(at(0x18), x87_store32(x87_mul(ayx, v)));
            e.mem.set_u32(at(0x1c), x87_store32(x87_mul(ayy, v)));
            e.mem.set_u32(at(0x20), x87_store32(x87_mul(ayz, v)));
            let (px, py, pz) = (lf(e, 0x24), lf(e, 0x28), lf(e, 0x2c));
            let squared = x87_add(x87_add(x87_mul(px, px), x87_mul(py, py)), x87_mul(pz, pz));
            e.mem.set_u32(at(0x60), x87_store32(squared));
            if !(half_width(e) > lf(e, 0x60)) {
                return (false, e.mem.u8(at(0x13)));
            }
            let (qx, qy, qz) = (lf(e, 0x18), lf(e, 0x1c), lf(e, 0x20));
            let squared = x87_add(x87_add(x87_mul(qx, qx), x87_mul(qy, qy)), x87_mul(qz, qz));
            e.mem.set_u32(at(0x60), x87_store32(squared));
            if !(half_height(e) > lf(e, 0x60)) {
                return (false, e.mem.u8(at(0x13)));
            }
            let start = x87_quiet_bits(e.mem.u32(at(0x58)));
            e.mem.set_u32(end_time.addr(), start);
            e.mem.set_u32(a + 0x20, start);
            copy_words(e, a + 0x14, position, 3);
            return (true, e.mem.u8(at(0x13)));
        }
        let step = x87_sub(load(e, end_time.addr()), mf(e, 0x58));
        e.mem.set_u32(at(0x5c), x87_store32(step));
        let step = lf(e, 0x5c);
        e.mem
            .set_u32(at(0x24), x87_store32(x87_mul(step, operand(e, info))));
        e.mem
            .set_u32(at(0x28), x87_store32(x87_mul(step, operand(e, info + 4))));
        e.mem
            .set_u32(at(0x2c), x87_store32(x87_mul(load(e, info + 8), step)));
        let normal_speed = x87_add(
            x87_add(
                x87_mul(load(e, a + 0x5c), mf(e, 0x28)),
                x87_mul(load(e, a + 0x58), mf(e, 0x24)),
            ),
            x87_mul(load(e, a + 0x60), mf(e, 0x2c)),
        );
        e.mem.set_u32(at(0x5c), x87_store32(normal_speed));
        let normal_speed = lf(e, 0x5c);
        e.mem
            .set_u32(at(0x5c), x87_store32(x87_add(normal_speed, distance)));
        e.mem.set_u32(at(0x14), x87_store32(lf(e, 0x5c).abs()));
        if lf(e, 0x14) < epsilon {
            e.mem.set_u32(at(0x5c), 0);
        }
        let zero: f64 = e.global(ZERO_DOUBLE);
        if !(x87_mul(lf(e, 0x5c), distance) < zero) {
            return (false, e.mem.u8(at(0x13)));
        }
        let crossing = x87_div(x87_mul(step, -distance), normal_speed);
        e.mem.set_u32(at(0x14), x87_store32(crossing));
        let crossing = lf(e, 0x14);
        for k in 0..3u32 {
            let moved = x87_mul(crossing, operand(e, info + 4 * k));
            e.mem.set_u32(at(0x24 + 4 * k), x87_store32(moved));
        }
        e.mem.set_u32(
            at(0x18),
            x87_store32(x87_add(load(e, position), mf(e, 0x24))),
        );
        e.mem.set_u32(
            at(0x1c),
            x87_store32(x87_add(lf(e, 0x28), operand(e, position + 4))),
        );
        e.mem.set_u32(
            at(0x20),
            x87_store32(x87_add(lf(e, 0x2c), operand(e, position + 8))),
        );
        if e.global::<u8>(NUDGE_GUARD) & 1 == 0 {
            let guard: u32 = e.global(NUDGE_GUARD);
            e.set_global(NUDGE_GUARD, guard | 1);
            let base: f64 = e.global(NUDGE_BASE);
            let exponent: f64 = e.global(NUDGE_EXPONENT);
            let power = typed_call!(
                crate::crt::FAMILY,
                0x00ec_9b00,
                crate::crt::math_a::ci_pow(e, base, exponent)
            );
            e.mem.set_u32(at(0x5c), x87_store32(power));
            let nudge = x87_quiet_bits(e.mem.u32(at(0x5c)));
            e.set_global(NUDGE, nudge);
            distance = lf(e, 0x60);
        }
        let (mut hx, mut hy, mut hz) = (lf(e, 0x18), lf(e, 0x1c), lf(e, 0x20));
        let g = x87_add(
            x87_mul(load(e, a + 0x60), hz),
            x87_add(
                x87_mul(load(e, a + 0x58), hx),
                x87_mul(load(e, a + 0x5c), hy),
            ),
        );
        e.mem.set_u32(at(0x5c), x87_store32(g));
        let side = x87_sub(lf(e, 0x5c), operand(e, a + 0x64));
        e.mem.set_u32(at(0x5c), x87_store32(side));
        if x87_mul(lf(e, 0x5c), distance) < zero {
            e.mem.set_u32(at(0x5c), x87_store32(hx.abs()));
            let ahx = lf(e, 0x5c);
            e.mem.set_u32(at(0x60), x87_store32(hy.abs()));
            let ahy = lf(e, 0x60);
            let mut largest = ahx;
            if ahx < ahy {
                e.mem.set_u32(at(0x5c), x87_store32(ahy));
                largest = lf(e, 0x5c);
            }
            e.mem.set_u32(at(0x5c), x87_store32(hz.abs()));
            let ahz = lf(e, 0x5c);
            if ahz > largest {
                e.mem.set_u32(at(0x5c), x87_store32(ahz));
                largest = lf(e, 0x5c);
            }
            let nudge = x87_load32(e.global::<u32>(NUDGE));
            e.mem
                .set_u32(at(0x5c), x87_store32(x87_mul(largest, nudge)));
            let shift = lf(e, 0x5c);
            let towards_positive = !(0.0 > distance);
            let (kx, ky, kz) = if towards_positive {
                (
                    x87_mul(load(e, a + 0x58), shift),
                    x87_mul(load(e, a + 0x5c), shift),
                    x87_mul(shift, operand(e, a + 0x60)),
                )
            } else {
                (
                    x87_mul(shift, operand(e, a + 0x58)),
                    x87_mul(load(e, a + 0x5c), shift),
                    x87_mul(shift, operand(e, a + 0x60)),
                )
            };
            e.mem.set_u32(at(0x24), x87_store32(kx));
            e.mem.set_u32(at(0x28), x87_store32(ky));
            e.mem.set_u32(at(0x2c), x87_store32(kz));
            let (nx, ny, nz) = if towards_positive {
                (
                    x87_add(hx, lf(e, 0x24)),
                    x87_add(hy, mf(e, 0x28)),
                    x87_add(hz, mf(e, 0x2c)),
                )
            } else {
                (
                    x87_sub(hx, lf(e, 0x24)),
                    x87_sub(hy, mf(e, 0x28)),
                    x87_sub(hz, mf(e, 0x2c)),
                )
            };
            e.mem.set_u32(at(0x18), x87_store32(nx));
            e.mem.set_u32(at(0x1c), x87_store32(ny));
            e.mem.set_u32(at(0x20), x87_store32(nz));
            hz = lf(e, 0x20);
            hy = lf(e, 0x1c);
            hx = lf(e, 0x18);
        }
        e.mem
            .set_u32(at(0x24), x87_store32(x87_sub(hx, load(e, a + 0x68))));
        e.mem
            .set_u32(at(0x28), x87_store32(x87_sub(hy, operand(e, a + 0x6c))));
        e.mem
            .set_u32(at(0x2c), x87_store32(x87_sub(hz, operand(e, a + 0x70))));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                Ptr::new(a + 0x74),
                Ptr::new(at(0x3c)),
                Ptr::new(a + 0x38)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                Ptr::new(a + 0x74),
                Ptr::new(at(0x48)),
                Ptr::new(a + 0x44)
            )
        );
        let (rx, ry) = (lf(e, 0x24), lf(e, 0x28));
        let (axx, axy, axz) = (lf(e, 0x3c), lf(e, 0x40), lf(e, 0x44));
        let s = x87_add(x87_mul(axy, ry), x87_mul(rx, axx));
        let u = x87_add(s, x87_mul(axz, mf(e, 0x2c)));
        e.mem.set_u32(at(0x5c), x87_store32(u));
        let u = lf(e, 0x5c);
        e.mem.set_u32(at(0x30), x87_store32(x87_mul(axx, u)));
        e.mem.set_u32(at(0x34), x87_store32(x87_mul(axy, u)));
        e.mem.set_u32(at(0x38), x87_store32(x87_mul(u, axz)));
        let (ayx, ayy, ayz) = (lf(e, 0x48), lf(e, 0x4c), lf(e, 0x50));
        let s = x87_add(x87_mul(ry, ayy), x87_mul(rx, ayx));
        let v = x87_add(s, x87_mul(ayz, mf(e, 0x2c)));
        e.mem.set_u32(at(0x5c), x87_store32(v));
        let v = lf(e, 0x5c);
        e.mem.set_u32(at(0x24), x87_store32(x87_mul(ayx, v)));
        e.mem.set_u32(at(0x28), x87_store32(x87_mul(ayy, v)));
        e.mem.set_u32(at(0x2c), x87_store32(x87_mul(v, ayz)));
        let (px, py, pz) = (lf(e, 0x30), lf(e, 0x34), lf(e, 0x38));
        let squared = x87_add(x87_add(x87_mul(py, py), x87_mul(px, px)), x87_mul(pz, pz));
        e.mem.set_u32(at(0x5c), x87_store32(squared));
        if !(half_width(e) > lf(e, 0x5c)) {
            return (false, e.mem.u8(at(0x13)));
        }
        let (qx, qy, qz) = (lf(e, 0x24), lf(e, 0x28), lf(e, 0x2c));
        let squared = x87_add(x87_add(x87_mul(qy, qy), x87_mul(qx, qx)), x87_mul(qz, qz));
        e.mem.set_u32(at(0x5c), x87_store32(squared));
        if !(half_height(e) > lf(e, 0x5c)) {
            return (false, e.mem.u8(at(0x13)));
        }
        let when = x87_add(lf(e, 0x14), mf(e, 0x58));
        e.mem.set_u8(at(0x13), 1);
        e.mem.set_u32(at(0x5c), x87_store32(when));
        let when = x87_store32(lf(e, 0x5c));
        e.mem.set_u32(end_time.addr(), when);
        copy_words(e, a + 0x14, at(0x18), 3);
        e.mem.set_u32(a + 0x20, when);
        (false, e.mem.u8(at(0x13)))
    });
    if on_plane {
        return a;
    }
    let start = x87_quiet_bits(time.to_bits());
    let answer = typed_call!(
        super::FAMILY,
        0x00c3_2450,
        super::collider_base::resolve(
            e,
            this,
            f32::from_bits(start),
            end_time.addr(),
            data.addr(),
            index
        )
    );
    if answer != 0 {
        return answer;
    }
    if collided != 0 {
        a
    } else {
        0
    }
}
