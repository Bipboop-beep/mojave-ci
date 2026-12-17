use crate::havok::records::HkpMultiSphereShape;
use engine_core::prelude::*;
const SPHERES: u32 = 0x20;

const BOUND_MAX_START: u32 = 0x0104_e148;

const BOUND_MIN_START: u32 = 0x0104_da48;

type Vec4 = [f32; 4];

// Typed from 00d2a7c0
pub fn hkp_multi_sphere_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpMultiSphereShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let count = e.get(this, HkpMultiSphereShape::m_numSpheres);
    let c0 = load_vec(e, transform.addr());
    let c1 = load_vec(e, transform.addr() + 0x10);
    let c2 = load_vec(e, transform.addr() + 0x20);
    let c3 = load_vec(e, transform.addr() + 0x30);
    let start_min = e.mem.f32(BOUND_MIN_START);
    let start_max = e.mem.f32(BOUND_MAX_START);
    let mut min = [start_min; 4];
    let mut max = [start_max; 4];
    // The exe transforms the spheres last to first into a stack array and
    // runs that pass once even for a count of 0 or less (no visible effect).
    for index in 0..u32::try_from(count).unwrap_or_default() {
        let sphere = load_vec(e, this.addr() + SPHERES + 0x10 * index);
        let radius = sphere[3];
        let centre: Vec4 = std::array::from_fn(|lane| {
            (sphere[1] * c1[lane] + sphere[0] * c0[lane]) + (sphere[2] * c2[lane] + c3[lane])
        });
        for lane in 0..4 {
            let low = centre[lane] - radius;
            let high = centre[lane] + radius;
            // `MINPS dest, src`: the source unless `dest < src`; `MAXPS`
            // likewise with `dest > src`.
            min[lane] = if min[lane] < low { min[lane] } else { low };
            max[lane] = if max[lane] > high { max[lane] } else { high };
        }
    }
    let low: Vec4 = min.map(|lane| lane - tolerance);
    let high: Vec4 = max.map(|lane| tolerance + lane);
    store_vec(e, out.addr(), low);
    store_vec(e, out.addr() + 0x10, high);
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
