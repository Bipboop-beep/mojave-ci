use crate::havok::actions::enter_scope;
use crate::havok::rigid_body_serialization::bhkragdolllimitsconstraint_object::push_viewer_string;
use crate::havok::rigid_body_serialization::bhkrigidbodyt_dispatch::copy_vector;
use crate::havok::rigid_body_serialization::bhkrigidbodyt_dispatch::load_vector;
use crate::havok::rigid_body_serialization::bhkrigidbodyt_dispatch::multiply;
use crate::havok::rigid_body_serialization::bhkrigidbodyt_dispatch::store_vector;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const VSLOT_GET_ROTATION: u32 = 0xd8;

pub(in crate::havok) fn add_vectors(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn rotated_offset_half(e: &Engine, this: u32, q: Vector) -> Vector {
    let offset = load_vector(e, this + 0x30);
    let bias = load_vector(e, ROTATION_BIAS);
    let product = multiply(offset, q);
    let dot = product[2] + (product[1] + product[0]);
    let backward = multiply(
        [offset[1], offset[2], offset[0], offset[3]],
        [q[2], q[0], q[1], q[3]],
    );
    let forward = multiply(
        [offset[2], offset[0], offset[1], offset[3]],
        [q[1], q[2], q[0], q[3]],
    );
    let scalar = [q[3]; 4];
    let cross = multiply(subtract(forward, backward), scalar);
    let along = multiply(add_vectors(multiply(scalar, scalar), bias), offset);
    let toward = multiply([dot; 4], q);
    add_vectors(cross, add_vectors(along, toward))
}

const ROTATION_BIAS: u32 = 0x010c_71e0;

type Vector = [f32; 4];

pub(in crate::havok) fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;

const FIXED_STRING_DEFAULT: u32 = 0x0109_b220;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const NAME_TEXT: u32 = 0x010c_3ccc;


const VSLOT_ATTACH_CHILD: u32 = 0xdc;

const CLASS_RTTI: u32 = 0x0126_83c8;

const NAME_LOCAL_POSITION: u32 = 0x010c_889c;

const NAME_LOCAL_ROTATION: u32 = 0x010c_88a8;

// Typed from 00cb3480
pub fn bhk_rigid_body_t_set_position(e: &mut Engine, this: Ptr, position: Ptr) {
    if this.is_null() || e.mem.u32(this.addr() + 8) == 0 {
        return;
    }
    e.with_stack(0x10, |e, rotation| {
        e.vcall(this.addr(), VSLOT_GET_ROTATION, &args![rotation]);
        let q = load_vector(e, rotation.addr());
        let half = rotated_offset_half(e, this.addr(), q);
        let target = add_vectors(add_vectors(half, half), load_vector(e, position.addr()));
        e.with_stack(0x10, |e, moved| {
            store_vector(e, moved.addr(), target);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_d170,
                crate::havok::components::bhk_rigid_body_set_position(
                    e,
                    crate::word_as(this),
                    crate::word_as(moved)
                )
            );
        });
    });
}

// Typed from 00cb3570
pub fn bhk_rigid_body_t_set_pos_rot(e: &mut Engine, this: Ptr, position: Ptr, rotation: Ptr) {
    let q = load_vector(e, rotation.addr());
    let half = rotated_offset_half(e, this.addr(), q);
    let target = add_vectors(add_vectors(half, half), load_vector(e, position.addr()));
    e.with_stack(0x20, |e, scratch| {
        let moved = scratch.addr();
        let product = moved + 0x10;
        store_vector(e, moved, target);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(product),
                rotation,
                Ptr::new(this.addr() + 0x20)
            )
        );
        typed_call!(
            FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, Ptr::new(product))
        );
        typed_call!(
            FAMILY,
            0x00c8_d1d0,
            crate::havok::world::set_pos_rot(e, this, Ptr::new(moved), Ptr::new(product))
        );
    });
}

// Typed from 00cb3650
pub fn bhk_rigid_body_t_create_display_geometry(e: &mut Engine, this: Ptr, parent: u32) -> u32 {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let node = if parent == 0 {
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0xacu32)); registers 0xacu32).u32();
        if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e,crate::word_as(block),crate::word_as(0u32)); registers block, 0u32).u32()
        }
    } else if e.mem.u32(parent + 8) == 0 {
        parent
    } else {
        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0xacu32)); registers 0xacu32).u32();
        let node = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e,crate::word_as(block),crate::word_as(0u32)); registers block, 0u32).u32()
        };
        e.vcall(parent, VSLOT_ATTACH_CHILD, &args![node, 1u32]);
        e.with_stack(0x10, |e, update| {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
        node
    };
    let name = e.call(FIXED_STRING_ASSIGN, &args![NAME_TEXT]).u32();
    e.with_stack(4, |e, handle| {
        e.mem.set_u32(handle.addr(), name);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(handle)); words node, handle);
        let handle = e.mem.u32(handle.addr());
        if handle != e.global::<u32>(FIXED_STRING_DEFAULT) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
    e.with_stack(0x30, |e, rotation| {
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, rotation, Ptr::new(me + 0x20))
        );
        e.with_stack(0x10, |e, vector| {
            copy_vector(e, vector.addr(), me + 0x30);
            e.with_stack(0x24, |e, matrix| {
                engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4b10, crate::havok::unplaced_a_006::hk_to_ni_rotation_copy(e, crate::word_as(matrix), crate::word_as(rotation)); registers matrix, rotation);
                e.with_stack(0xc, |e, point| {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8620,
                        crate::cell_refs::tes_p2::fn_00458620(
                            e,
                            crate::word_as(point),
                            crate::word_as(vector)
                        )
                    );
                    for word in 0..9 {
                        let value = e.mem.u32(matrix.addr() + 4 * word);
                        e.mem.set_u32(node + 0x34 + 4 * word, value);
                    }
                    for axis in 0..3 {
                        let value = e.mem.u32(point.addr() + 4 * axis);
                        e.mem.set_u32(node + 0x58 + 4 * axis, value);
                    }
                });
            });
        });
    });
    let result = typed_call!(
        FAMILY,
        0x00c8_d2f0,
        crate::havok::entity_simulation::bhk_rigid_body_create_display_geometry(
            e,
            this.cast(),
            node
        )
    );
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cb3b20
pub fn bhk_rigid_body_t_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_f870,
        crate::havok::ragdoll_motion::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let class_text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings.addr(), class_text);
    e.with_stack(0x1c, |e, scratch| {
        let point = scratch.addr();
        let quaternion = point + 0xc;
        // `NiQuaternion` order is w, x, y, z: the local rotation's x, y, z, w (`+0x20` ..
        // `+0x2c`) go to `+4`, `+8`, `+0xc` and `+0`.
        for (source, target) in [(0x20u32, 4u32), (0x24, 8), (0x28, 0xc), (0x2c, 0)] {
            let bits = x87_quiet_bits(e.mem.u32(me + source));
            e.mem.set_u32(quaternion + target, bits);
        }
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e,crate::word_as(point),crate::word_as(me + 0x30)));
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e190, crate::nimain::quaternion::get_viewer_string(e,crate::word_as(quaternion),crate::word_as(NAME_LOCAL_ROTATION)); registers quaternion, NAME_LOCAL_ROTATION)
            .u32();
        push_viewer_string(e, strings.addr(), text);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(point),crate::word_as(NAME_LOCAL_POSITION)); registers point, NAME_LOCAL_POSITION)
            .u32();
        push_viewer_string(e, strings.addr(), text);
    });
    e.mem.set_u32(word, saved);
}
