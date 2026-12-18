use super::HkpTriangleShape;
use engine_core::prelude::*;
const EXTRUSION: u32 = 0x50;

const VERTEX_A: u32 = 0x20;

const VERTEX_B: u32 = 0x30;

const VERTEX_C: u32 = 0x40;

type Vec4 = [f32; 4];

// Typed from 00d20110
pub fn hkp_triangle_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpTriangleShape>,
    out: Ptr,
) -> Ptr {
    let me = this.addr();
    let radius = x87_quiet(e.get(this, HkpTriangleShape::m_radius));
    let a = load_vec(e, me + VERTEX_A);
    let b = load_vec(e, me + VERTEX_B);
    let c = load_vec(e, me + VERTEX_C);
    let sphere = |e: &mut Engine, index: u32, centre: Vec4| {
        store_vec(e, out.addr() + 0x10 * index, centre);
        e.mem.set_f32(out.addr() + 0x10 * index + 0xc, radius);
    };
    sphere(e, 0, a);
    sphere(e, 1, b);
    sphere(e, 2, c);
    if e.get(this, HkpTriangleShape::m_isExtruded) != 0 {
        let extrusion = load_vec(e, me + EXTRUSION);
        // `ADDPS` with the SSE NaN rules, the destination operand first.
        use engine_core::sse::addps;
        sphere(e, 3, addps(extrusion, a));
        sphere(e, 4, addps(extrusion, b));
        sphere(e, 5, addps(c, extrusion));
    }
    out
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
