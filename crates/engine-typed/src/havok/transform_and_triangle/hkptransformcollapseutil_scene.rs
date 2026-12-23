use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::capsule_triangle_agent::copy_vec;
use crate::havok::constraint_tools::hkpcontactpointviewer_link::x87_constant as quiet_bits;
use crate::havok::convex_vertices_shape::init_empty_array as set_empty_array;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::add_reference_and_answer;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::array_push_word;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::comparison_holds;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::make_convex_transform_shape;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::make_convex_translate;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::make_transform_shape;
use crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::release_array;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EPSILON: u32 = 0x0101_7d00;

const IDENTITY_TRANSFORM: u32 = 0x0126_8370;

const KIND_CONVEX_TRANSFORM: u32 = 0xc;

const KIND_CONVEX_TRANSLATE: u32 = 0xb;

const KIND_TRANSFORM: u32 = 0xf;

const MATRIX3_IS_APPROX_EQUAL: u32 = 0x00cd_4e00;

const TRANSFORM_IS_APPROX_EQUAL: u32 = 0x00cb_2160;

// Typed from 00d73590
pub fn transform_transform_shape(e: &mut Engine, shape: Ptr, transform: Ptr) -> u32 {
    let (shape, transform) = (shape.addr(), transform.addr());
    e.with_stack(0x90, |e, frame| {
        let frame = frame.addr();
        let epsilon = quiet_bits(e, EPSILON);
        let identity = comparison_holds(
            e,
            TRANSFORM_IS_APPROX_EQUAL,
            &args![transform, frame + 0xc, IDENTITY_TRANSFORM, epsilon],
        );
        if identity {
            return add_reference_and_answer(e, shape);
        }
        match e.mem.u32(shape + 0xc) {
            KIND_CONVEX_TRANSLATE => {
                let plain_rotation = comparison_holds(
                    e,
                    MATRIX3_IS_APPROX_EQUAL,
                    &args![transform, frame + 0xd, IDENTITY_TRANSFORM, epsilon],
                );
                if !plain_rotation {
                    return make_transform_shape(e, shape, transform);
                }
                let translate = frame + 0x10;
                store_vec(e, translate, [1.0, 0.0, 0.0, 0.0]);
                store_vec(e, translate + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store_vec(e, translate + 0x20, [0.0, 0.0, 1.0, 0.0]);
                copy_vec(e, shape + 0x20, translate + 0x30);
                let product = frame + 0x50;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(translate)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xe, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x18);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_convex_translate(e, child, shape + 0x20)
            }
            KIND_CONVEX_TRANSFORM => {
                let product = frame + 0x10;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(shape + 0x20)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xf, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x18);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_convex_transform_shape(e, child, product)
            }
            KIND_TRANSFORM => {
                let product = frame + 0x10;
                typed_call!(
                    FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        Ptr::new(product),
                        Ptr::new(transform),
                        Ptr::new(shape + 0x30)
                    )
                );
                let identity = comparison_holds(
                    e,
                    TRANSFORM_IS_APPROX_EQUAL,
                    &args![product, frame + 0xc, IDENTITY_TRANSFORM, epsilon],
                );
                let child = e.mem.u32(shape + 0x14);
                if identity {
                    return add_reference_and_answer(e, child);
                }
                make_transform_shape(e, child, product)
            }
            _ => make_transform_shape(e, shape, transform),
        }
    })
}

// Typed from 00d748d0
pub fn collapse_holder(e: &mut Engine, holder: Ptr, policy: Ptr, counters: Ptr) -> u32 {
    let holder = holder.addr();
    let (policy, counters) = (policy.addr(), counters.addr());
    e.with_stack(0xc, |e, holders| {
        let holders = holders.addr();
        set_empty_array(e, holders);
        array_push_word(e, holders, holder);
        let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00d7_4850, crate::havok::transform_and_triangle::hkptransformcollapseutil_agent::collapse_holders(e,crate::word_as(holders),crate::word_as(policy),crate::word_as(counters)); registers holders, policy, counters)
            .u32();
        release_array(e, holders, 4);
        answer
    })
}
