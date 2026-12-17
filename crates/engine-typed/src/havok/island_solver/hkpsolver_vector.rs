use engine_core::prelude::*;
fn clear_solver_element(e: &mut Engine, element: u32) {
    store_vec(e, element + 0x40, [0.0; 4]);
    store_vec(e, element + 0x50, [0.0; 4]);
}

// Typed from 00d89ed0
pub fn solver_elements_are_cleared_by_type(e: &mut Engine, solver_info: u32, begin: u32, end: u32) {
    let velocity = load_vec(e, solver_info + 0x10);
    let end = if end == 0 { u32::MAX } else { end };
    let mut element = begin;
    while element < end {
        match e.mem.u8(element) {
            0 => loop {
                let step = splat(e.mem.f32(element + 8));
                clear_solver_element(e, element);
                let moved = add_lanes(mul(step, velocity), load_vec(e, element + 0x10));
                store_vec(e, element + 0x10, moved);
                element = element.wrapping_add(0x80);
                if e.mem.u8(element) != 0 {
                    break;
                }
                if element >= end {
                    return;
                }
            },
            1 | 2 => {
                clear_solver_element(e, element);
                element = element.wrapping_add(0x80);
            }
            3 => return,
            other => panic!("INT3 at 00d89f64: solver element type {other}"),
        }
    }
}

type Vec4 = [f32; 4];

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

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn splat(value: f32) -> Vec4 {
    [value; 4]
}
