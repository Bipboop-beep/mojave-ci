use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn length_of(delta: Vec4) -> f32 {
    sum3(mul(delta, delta)).sqrt()
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];

// Typed from 00d4d390
pub fn world_space_pivots_go_into_each_entitys_space(
    e: &mut Engine,
    this: Ptr,
    pivot_a: Ptr,
    pivot_b: Ptr,
) {
    let base = this.addr();
    let entity_a = e.mem.u32(base + 0x18);
    let entity_b = e.mem.u32(base + 0x1c);
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            Ptr::new(base + 0x30),
            Ptr::new(entity_a + 0xf0),
            pivot_a
        )
    );
    typed_call!(
        FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            Ptr::new(base + 0x40),
            Ptr::new(entity_b + 0xf0),
            pivot_b
        )
    );
    let delta = sub(load_vec(e, pivot_a.addr()), load_vec(e, pivot_b.addr()));
    e.mem.set_f32(base + 0x50, x87_quiet(length_of(delta)));
}

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
