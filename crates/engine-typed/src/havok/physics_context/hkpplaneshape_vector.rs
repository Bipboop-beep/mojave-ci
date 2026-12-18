use engine_core::prelude::*;
type Vec4 = [f32; 4];

const PLANE: u32 = 0x10;

fn plane_distance(first: Vec4, second: Vec4, plane_offset: f32) -> f32 {
    let p = engine_core::sse::mulps(first, second);
    engine_core::sse::add(
        engine_core::sse::add(p[2], plane_offset),
        engine_core::sse::add(p[1], p[0]),
    )
}

// Typed from 00d55160
pub fn plane_shape_collide_spheres(e: &mut Engine, this: Ptr, spheres: u32, output: u32) {
    let shape = this.addr();
    let mut sphere = e.mem.u32(spheres);
    let mut remaining = e.mem.i32(spheres + 4).wrapping_sub(1);
    let mut out = output;
    if remaining >= 0 {
        loop {
            let plane = load_vec(e, shape + PLANE);
            store_vec(e, out, plane);
            let plane = load_vec(e, shape + PLANE);
            let centre = load_vec(e, sphere);
            let distance = plane_distance(centre, plane, plane[3]);
            // `FLD` of the sum, `FSUB dword [sphere + 0xc]` (00d551b8): the radius is a memory
            // operand (a signalling NaN in it stays signalling), and the x87 picks the NaN.
            let result = store_float(rounded(
                x87_load32(distance.to_bits()) - x87_m32(e.mem.u32(sphere + 0xc)),
            ));
            out = out.wrapping_add(0x10);
            sphere = sphere.wrapping_add(0x10);
            remaining = remaining.wrapping_sub(1);
            e.mem.set_u32(out.wrapping_sub(4), result);
            if remaining < 0 {
                break;
            }
        }
    }
}

fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
