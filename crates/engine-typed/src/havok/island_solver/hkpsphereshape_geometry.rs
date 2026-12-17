use engine_core::prelude::*;
fn sphere_cast(e: &mut Engine, radius: f32, rays: u32, out: u32) -> bool {
    let radius_squared = crate::native::to_float(radius as f64 * radius as f64);
    let from = load_vec(e, rays);
    let to = load_vec(e, rays + 0x10);
    let direction = zip_with(to, from, |t, f| t - f);

    let along = x87_quiet(dot3(from, direction));

    if along >= 0.0 {
        return false;
    }
    let length_squared = dot3(direction, direction);
    let hundred: f64 = e.global(HUNDRED);
    let threshold =
        crate::native::to_float((length_squared as f64 * radius_squared as f64) * hundred);
    let along_squared = along as f64 * along as f64;
    let ones = load_vec(e, ONES_RAY_UTIL);

    let (start_offset, start_along, start): (f32, f32, Vec4) = if (threshold as f64) < along_squared
    {
        if length_squared < radius_squared {
            return false;
        }
        let offset = x87_quiet(-along);
        let fraction = crate::native::to_float(offset as f64 / length_squared as f64);
        let point =
            std::array::from_fn(|lane| (ones[lane] - fraction) * from[lane] + to[lane] * fraction);
        (offset, 0.0, point)
    } else {
        (0.0, along, from)
    };
    let gap =
        crate::native::to_float(sum3(start.map(|lane| lane * lane)) as f64 - radius_squared as f64);
    let discriminant = crate::native::to_float(
        start_along as f64 * start_along as f64 - length_squared as f64 * gap as f64,
    );

    if discriminant <= 0.0 {
        return false;
    }
    let root = crate::native::to_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,discriminant as f64); registers discriminant as f64).f64());
    let behind = x87_quiet(-start_along);
    let nearer = crate::native::to_float(behind as f64 - root as f64);
    let entry = crate::native::to_float(nearer as f64 + start_offset as f64);
    let old_fraction = e.mem.f32(out + OUT_HIT_FRACTION);
    let scaled = crate::native::to_float(length_squared as f64 * old_fraction as f64);

    if scaled <= entry || entry < 0.0 {
        return false;
    }
    let fraction = crate::native::to_float(entry as f64 / length_squared as f64);
    let key_index = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
    e.mem.set_f32(out + OUT_HIT_FRACTION, x87_quiet(fraction));
    let inverse_radius = crate::native::to_float(1.0 / radius as f64);
    let point: Vec4 =
        std::array::from_fn(|lane| (ones[lane] - fraction) * from[lane] + to[lane] * fraction);
    store_vec(e, out, point.map(|lane| inverse_radius * lane));
    e.mem.set_u32(
        out.wrapping_add(key_index.wrapping_mul(4))
            .wrapping_add(OUT_SHAPE_KEYS),
        0xffff_ffff,
    );
    true
}

const HUNDRED: u32 = 0x0101_7a40;

const ONES_RAY_UTIL: u32 = 0x010e_c7f0;

const OUT_HIT_FRACTION: u32 = 0x10;

const OUT_SHAPE_KEYS: u32 = 0x20;

const OUT_SHAPE_KEY_INDEX: u32 = 0x40;

type Vec4 = [f32; 4];

fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}

// Typed from 00cd85c0
pub fn hkp_sphere_util_cast_ray_util(
    e: &mut Engine,
    result: Ptr,
    radius: f32,
    rays: Ptr,
    output: Ptr,
) -> Ptr {
    let hit = sphere_cast(e, radius, rays.addr(), output.addr());
    e.mem.set_u8(result.addr(), u8::from(hit));
    result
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

fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
