use super::HkpTriangleShape;
use crate::havok::box_contacts::hkpballgun_geometry::load_vec;
use crate::havok::box_contacts::hkpballgun_geometry::store_vec;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];

const VERTEX_A: u32 = 0x20;

const VERTEX_B: u32 = 0x30;

const VERTEX_C: u32 = 0x40;

const EXTRUSION: u32 = 0x50;

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

// Typed from 00d20050
pub fn hkp_triangle_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let me = this.addr();
    let radius = e.get(this, HkpTriangleShape::m_radius);
    let margin = crate::native::to_float(radius as f64 + tolerance as f64);
    let corners = e.with_stack(0x30, |e, scratch| {
        for (index, vertex) in [VERTEX_A, VERTEX_B, VERTEX_C].into_iter().enumerate() {
            let target =
                scratch.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word");
            typed_call!(
                FAMILY,
                0x00c7_f640,
                crate::havok::maths::set_transformed_pos(
                    e,
                    Ptr::new(target),
                    transform,
                    Ptr::new(me + vertex)
                )
            );
        }
        std::array::from_fn::<Vec4, 3, _>(|index| {
            load_vec(
                e,
                scratch.addr() + 0x10 * u32::try_from(index).expect("index fits in a game word"),
            )
        })
    });
    let extrusion = load_vec(e, me + EXTRUSION);
    let highest = zip_with(zip_with(corners[0], corners[1], maxps), corners[2], maxps);
    let lowest = zip_with(zip_with(corners[0], corners[1], minps), corners[2], minps);
    let lowest = zip_with(lowest, zip_with(extrusion, lowest, |p, q| p + q), minps);
    let highest = zip_with(highest, zip_with(extrusion, highest, |p, q| p + q), maxps);
    store_vec(e, out.addr(), lowest.map(|lane| lane - margin));
    store_vec(e, out.addr() + 0x10, highest.map(|lane| lane + margin));
}
