use super::HkpBoxShape;
use engine_core::prelude::*;
const HALF_EXTENTS: u32 = 0x20;

const CORNER_SIGNS: u32 = 0x010c_7030;

// Typed from 00c9dcd0
pub fn hkp_box_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let mut id_address = ids.addr();
    let mut out_address = out.addr();
    // `ADD EDI,-1; JS`, then `SUB EDI,1; JNS`: `count` passes for a positive count.
    let mut remaining = count.wrapping_sub(1);
    while remaining >= 0 {
        let id = u32::from(e.mem.u16(id_address));
        let half = load_vec(e, this.addr() + HALF_EXTENTS);
        let signs = load_vec(e, CORNER_SIGNS.wrapping_add(id << 4));
        let corner = std::array::from_fn(|lane| signs[lane] * half[lane]);
        store_vec(e, out_address, corner);
        e.mem.set_u32(out_address + 0xc, id | 0x3f00_0000);
        out_address = out_address.wrapping_add(0x10);
        id_address = id_address.wrapping_add(2);
        remaining = remaining.wrapping_sub(1);
    }
}

// Typed from 00c9dd30
pub fn hkp_box_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpBoxShape>,
    out: Ptr,
) -> Ptr {
    let half = load_vec(e, this.addr() + HALF_EXTENTS);
    let radius = x87_quiet(e.get(this, HkpBoxShape::m_radius));
    // The `w` lane of the multiplier is the radius (it replaces the stored `w`).
    let scale = [half[0], half[1], half[2], radius];
    for corner in 0..8u32 {
        let signs = load_vec(e, CORNER_SIGNS + 0x10 * corner);
        let sphere = std::array::from_fn(|lane| signs[lane] * scale[lane]);
        store_vec(e, out.addr() + 0x10 * corner, sphere);
    }
    out
}

type Vec4 = [f32; 4];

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
