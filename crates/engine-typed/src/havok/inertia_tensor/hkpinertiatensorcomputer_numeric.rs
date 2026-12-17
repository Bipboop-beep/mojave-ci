use engine_core::prelude::*;
const INERTIA: u32 = 0x20;

const MASS: u32 = 4;

fn store(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_f32(addr, crate::native::to_float(value));
}

type Vec4 = [f32; 4];

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}

fn load(e: &Engine, addr: u32) -> f64 {
    f64::from(e.mem.f32(addr))
}

fn scale_rows(e: &mut Engine, matrix: u32, factor: f32) {
    e.with_stack(0x10, |e, vector| {
        store_vec(e, vector.addr(), [factor, 0.0, 0.0, 0.0]);
        e.call(0x00cd_4c70, &args![Ptr::<()>::new(matrix), vector]);
    });
}

// Typed from 00cebdf0
pub fn rows_are_copied_and_scaled_by_the_mass_ratio(
    e: &mut Engine,
    source: Ptr,
    mass: f32,
    destination: Ptr,
) {
    let (s, base) = (source.addr(), destination.addr() + 0x50);
    let scale = crate::native::to_float(f64::from(mass) / load(e, s + 4));
    e.mem.set_f32(base + 0x40, x87_quiet(mass));
    for (from, to) in [(0x10, 0x30), (0x20, 0), (0x30, 0x10), (0x40, 0x20)] {
        copy_vec(e, s + from, base + to);
    }
    scale_rows(e, base, scale);
}

// Typed from 00cebfd0
pub fn scaling_a_record_scales_its_mass_and_rows(e: &mut Engine, props: Ptr, scale: f32) {
    let p = props.addr();
    let scaled = f64::from(scale) * load(e, p + MASS);
    store(e, p + MASS, scaled);
    scale_rows(e, p + INERTIA, scale);
}

// Typed from 00cecc90
pub fn a_record_is_given_a_new_mass_and_its_rows(e: &mut Engine, this: Ptr, mass: f32) {
    let t = this.addr();
    let quiet = x87_quiet(mass);
    let scale = crate::native::to_float(f64::from(quiet) / load(e, t + MASS));
    e.mem.set_f32(t + MASS, quiet);
    scale_rows(e, t + INERTIA, scale);
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
