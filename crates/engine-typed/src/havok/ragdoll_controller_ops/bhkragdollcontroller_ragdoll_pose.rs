use super::copy16;
use crate::havok::ragdoll_motion::{andps, find_object_by_name, first_child, multiply as mulps};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const ABS_MASK: u32 = 0x0101_7d10;

const HEIGHT_LIMIT: u32 = 0x0101_8a90;

const HEIGHT_SHIFT: u32 = 0x0101_1590;

type Lanes = [f32; 4];

const NEG_HALF_LANES: u32 = 0x010c_71e0;

const NO_HIT_FRACTION: u32 = 0x0101_2054;

const ONE_VECTOR: u32 = 0x010e_c7f0;

const RAY_OUTPUT_VECTOR: u32 = 0x0126_7e30;

const RAY_TOLERANCE: u32 = 0x0101_3ea4;

const VECTOR_FILL: u32 = 0x0101_1d78;

const VECTOR_THIRD: u32 = 0x0101_2068;

pub(in crate::havok) fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn advance_ray_cache(e: &mut Engine, base: u32, hit: u32, found: bool) {
    let index = e.mem.u16(base + 0x238);
    e.mem.set_u16(base + 0x238, index.wrapping_add(1));
    e.mem.set_u8(hit, u8::from(found));
}

fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}

fn ray_cache_record(e: &Engine, base: u32) -> u32 {
    let element = u32::from(e.mem.u16(base + 0x23a)).wrapping_mul(0xd0);
    let record = u32::from(e.mem.u16(base + 0x238)) << 6;
    e.mem
        .u32(base + 0x22c)
        .wrapping_add(record.wrapping_add(element))
}

fn ray_world(e: &Engine, base: u32) -> u32 {
    let list = e.mem.u32(base + 0x48);
    if list == 0 {
        return 0;
    }
    let entries = e.mem.u32(list + 8);
    let first = e.mem.u32(entries);
    if first == 0 {
        return 0;
    }
    let inner = e.mem.u32(first + 8);
    if inner == 0 {
        return 0;
    }
    e.mem.u32(inner + 0x350)
}

fn refined_normal(e: &Engine, vector: Lanes) -> Lanes {
    let sum = dot_xyz(mulps(vector, vector));
    let fill = e.mem.f32(VECTOR_FILL);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    mulps([scale; 4], vector)
}

fn root_bone_transform(e: &mut Engine, pose: u32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags) & 2 == 0 {
        e.mem.u32(pose + 0x10)
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                0u32 as i32
            )
        )
    }
}

pub(in crate::havok) fn rotate_lanes(
    vector: Lanes,
    quaternion: Lanes,
    half: Lanes,
    negated_cross: bool,
) -> Lanes {
    let dot = dot_xyz(mulps(vector, quaternion));
    let forward = mulps(
        shufps(vector, vector, 0xc9),
        shufps(quaternion, quaternion, 0xd2),
    );
    let backward = mulps(
        shufps(vector, vector, 0xd2),
        shufps(quaternion, quaternion, 0xc9),
    );
    let cross = if negated_cross {
        subps(backward, forward)
    } else {
        subps(forward, backward)
    };
    let w = shufps(quaternion, quaternion, 0xff);
    let by_w = mulps(cross, w);
    let scaled = mulps(addps(mulps(w, w), half), vector);
    let along = mulps([dot; 4], quaternion);
    let sum = addps(scaled, along);
    let total = addps(by_w, sum);
    addps(total, total)
}

pub(in crate::havok) fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

pub(in crate::havok) fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

const ROOT_HALF: u32 = 0x0101_6248;

const ROOT_THREE: u32 = 0x0101_7718;

fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}

pub(in crate::havok) fn shufps(destination: Lanes, source: Lanes, selector: u8) -> Lanes {
    let pick = |lanes: Lanes, shift: u8| lanes[usize::from((selector >> shift) & 3)];
    [
        pick(destination, 0),
        pick(destination, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}

const SETTING_FOOT_A: u32 = 0x0126_7d98;

const SETTING_FOOT_B: u32 = 0x0126_7de0;

const TYPE_THIRD: u32 = 0x0126_864c;

fn foot_shape(e: &mut Engine, address: u32) -> u32 {
    let object = e.mem.u32(address);
    let cast = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e,crate::word_as(TYPE_FIRST),crate::word_as(object)); registers TYPE_FIRST, object).u32();
    if cast != 0 {
        let holder = engine_core::typed_call!(crate::forms::FAMILY, 0x005e_4ab0, crate::forms::run_005e::slot_b4_moved(e,crate::word_as(cast)); registers cast).u32();
        return e.mem.u32(holder + 4);
    }
    let object = e.mem.u32(address);
    let cast = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e,crate::word_as(TYPE_SECOND),crate::word_as(object)); registers TYPE_SECOND, object).u32();
    if cast != 0 {
        let holder = engine_core::typed_call!(crate::forms::FAMILY, 0x005e_4ab0, crate::forms::run_005e::slot_b4_moved(e,crate::word_as(cast)); registers cast).u32();
        let inner = e.mem.u32(holder + 4);
        let shape = if inner != 0 {
            e.mem.u32(inner + 0xc)
        } else {
            0
        };
        if shape != 0 && e.vcall(shape, 0x20, &args![]).u32() == 2 {
            return shape;
        }
    }
    0
}

fn foot_shape_address(e: &mut Engine, node: u32) -> u32 {
    let object = e.mem.u32(node + 0x1c);
    if object == 0 {
        return 0;
    }
    let cast = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3290, crate::dispatch::scene::cast(e,crate::word_as(object),crate::word_as(0x0120_43f8u32)); registers object, 0x0120_43f8u32).u32();
    if cast == 0 {
        return 0;
    }
    let inner = e.mem.u32(cast + 0x10);
    if inner == 0 {
        return 0;
    }
    inner + 0x14
}

const TYPE_FIRST: u32 = 0x0126_831c;

const TYPE_SECOND: u32 = 0x0126_8310;

// Typed from 00c77460
pub fn bhk_ragdoll_controller_cast_ray(
    e: &mut Engine,
    this: Ptr,
    hit: u32,
    from: u32,
    to: u32,
    fraction: u32,
    normal: u32,
) -> u32 {
    let base = this.addr();
    let no_hit = x87_quiet(e.mem.f32(NO_HIT_FRACTION));
    let record = ray_cache_record(e, base);
    let cached = e.mem.f32(record + 0x40);
    let mut found = false;
    let mut reuse = false;
    if f64::from(no_hit) != f64::from(cached) {
        let tolerance = e.mem.f32(RAY_TOLERANCE);
        let mask = load4(e, ABS_MASK);
        let within = |a: Lanes, b: Lanes| {
            andps(subps(a, b), mask)[..3]
                .iter()
                .all(|&lane| lane <= tolerance)
        };
        let cached_from = load4(e, record + 0x10);
        let start = load4(e, from);
        if within(cached_from, start) {
            let cached_to = load4(e, record + 0x20);
            let end = load4(e, to);
            if within(cached_to, end) {
                reuse = true;
            }
        }
    }
    if reuse {
        copy16(e, record + 0x30, normal);
        let fraction_cached = e.mem.f32(record + 0x40);
        let cached_from = load4(e, record + 0x10);
        let cached_to = load4(e, record + 0x20);
        let ones = load4(e, ONE_VECTOR);
        let along = [fraction_cached; 4];
        let point = addps(
            mulps(subps(ones, along), cached_from),
            mulps(cached_to, along),
        );
        let start_height = x87_quiet(e.mem.f32(from + 8));
        let numerator = (x87_step(f64::from(start_height)) - f64::from(point[2])).value();
        let start_height = x87_quiet(e.mem.f32(from + 8));
        let denominator =
            (x87_step(f64::from(start_height)) - f64::from(e.mem.f32(to + 8))).value();
        e.mem
            .set_f32(fraction, (x87_step(numerator) / denominator).single());
        found = true;
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_2870,
            crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(
                e,
                crate::word_as(0x27u32),
                crate::word_as(0x2002_200eu32),
                crate::word_as(0u32)
            )
        );
        let filter = (e.mem.u32(base + 0x5c) << 16) | 0x27;
        let start = load4(e, from);
        let end = load4(e, to);
        let cast = e.with_stack(0x1a4, |e, frame| {
            let frame = frame.addr();
            if e.mem.u8(base + 0x224) == 0 {
                e.mem.set_f32(frame + 0xd0, 1.0);
                copy16(e, RAY_OUTPUT_VECTOR, frame + 0x120);
                e.mem.set_u8(frame + 0xb0, 0);
                e.mem.set_u32(frame + 0xd4, 0xffff_ffff);
                e.mem.set_u32(frame + 0x100, 0);
                e.mem.set_u32(frame + 0xe0, 0xffff_ffff);
                e.mem.set_u32(frame + 0x110, 0);
                for offset in [0x130, 0x134, 0x138] {
                    e.mem.set_u32(frame + offset, 0);
                }
                e.mem.set_u8(frame + 0x13c, 0);
                e.mem.set_u32(frame + 0xb4, filter);
                store4(e, frame + 0x90, start);
                store4(e, frame + 0xa0, end);
                let world = ray_world(e, base);
                let answer = e.vcall(world, 0xc8, &args![frame + 0x90]).u32();
                (answer.to_le_bytes()[0] != 0)
                    .then(|| (load4(e, frame + 0xc0), e.mem.f32(frame + 0xd0)))
            } else {
                let caster = e.mem.u32(base + 0x90);
                if caster == 0 {
                    return None;
                }
                e.mem.set_u32(frame + 0x84, filter);
                e.mem.set_f32(frame + 0x150, 1.0);
                e.mem.set_u32(frame + 0x154, 0xffff_ffff);
                e.mem.set_u32(frame + 0x160, 0xffff_ffff);
                e.mem.set_u8(frame + 0x80, 0);
                e.mem.set_u32(frame + 0x180, 0);
                e.mem.set_u32(frame + 0x190, 0);
                store4(e, frame + 0x60, start);
                store4(e, frame + 0x70, end);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cc_26c0,
                    crate::havok::caching_shape_phantom::hkp_caching_shape_phantom_ray_cast_ray(
                        e,
                        crate::word_as(caster),
                        crate::word_as(frame + 0x60),
                        crate::word_as(frame + 0x140)
                    )
                );
                (e.mem.u32(frame + 0x190) != 0)
                    .then(|| (load4(e, frame + 0x140), e.mem.f32(frame + 0x150)))
            }
        });
        if let Some((vector, hit_fraction)) = cast {
            e.mem.set_f32(fraction, x87_quiet(hit_fraction));
            let unit = refined_normal(e, vector);
            store4(e, normal, unit);
            found = true;
        }
    }
    if !found {
        let record = ray_cache_record(e, base);
        let next = record + 0x40;
        e.mem
            .set_u32(next, x87_quiet_bits(e.mem.u32(NO_HIT_FRACTION)));
        advance_ray_cache(e, base, hit, found);
        return hit;
    }
    let along = [x87_quiet(e.mem.f32(fraction)); 4];
    let ones = load4(e, ONE_VECTOR);
    let start = load4(e, from);
    let end = load4(e, to);
    let point = addps(mulps(subps(ones, along), start), mulps(end, along));
    let pose = e.mem.u32(base + 0x88);
    let root = root_bone_transform(e, pose);
    let transformed = e.with_stack(0x10, |e, result| {
        let result = result.addr();
        typed_call!(
            FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                Ptr::new(result),
                Ptr::new(base + 0x10),
                Ptr::new(root)
            )
        );
        e.mem.u32(result + 8)
    });
    let vector_bits = [
        e.mem.u32(VECTOR_FILL),
        e.mem.u32(VECTOR_FILL),
        e.mem.u32(VECTOR_THIRD),
        e.mem.u32(VECTOR_FILL),
    ];
    let vector = vector_bits.map(f32::from_bits);
    let pose = e.mem.u32(base + 0x88);
    let root = root_bone_transform(e, pose);
    let rotation = load4(e, root + 0x10);
    let half = load4(e, NEG_HALF_LANES);
    let rotated = rotate_lanes(vector, rotation, half, true);
    if e.mem.u32(base + 0x230) == 2 {
        let height = x87_quiet(rotated[2]).abs();
        let limit = e.mem.f64(HEIGHT_LIMIT);
        if f64::from(height) > limit {
            let point_height = x87_quiet(point[2]);
            let reference = x87_quiet(f32::from_bits(transformed));
            let shift = e.mem.f64(HEIGHT_SHIFT);
            let lowered = (x87_step(f64::from(reference)) - shift).value();
            if lowered < f64::from(point_height) {
                let start_height = f64::from(x87_quiet(e.mem.f32(from + 8)));
                let numerator =
                    ((x87_step(start_height) - f64::from(point_height)) + shift).value();
                let start_height = f64::from(x87_quiet(e.mem.f32(from + 8)));
                let denominator = (x87_step(start_height) - f64::from(e.mem.f32(to + 8))).value();
                e.mem
                    .set_f32(fraction, (x87_step(numerator) / denominator).single());
            }
        }
    }
    if e.mem.u8(base + 0x240) == 0 {
        for (lane, bits) in vector_bits.into_iter().enumerate() {
            e.mem.set_u32(
                normal + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
    }
    let record = ray_cache_record(e, base);
    copy16(e, from, record + 0x10);
    let record = ray_cache_record(e, base);
    copy16(e, to, record + 0x20);
    let record = ray_cache_record(e, base);
    copy16(e, normal, record + 0x30);
    let next = ray_cache_record(e, base) + 0x40;
    e.mem.set_u32(next, x87_quiet_bits(e.mem.u32(fraction)));
    advance_ray_cache(e, base, hit, found);
    hit
}

// Typed from 00c77ac0
pub fn resolve_leg_bones(e: &mut Engine, this: Ptr, record: u32, setup: u32) -> bool {
    let base = this.addr();
    let names = e.mem.u32(setup + 4);
    let name = e.mem.u32(names);
    let world = e.mem.u32(base + 0x58);
    let top = find_object_by_name(e, world, name);
    let mut second = 0;
    if top != 0 {
        second = first_child(e, top);
    }
    let mut third = 0;
    if second != 0 {
        third = first_child(e, second);
    }
    if top == 0 || second == 0 || third == 0 {
        return false;
    }
    let info_top = typed_call!(
        FAMILY,
        0x00c7_5180,
        crate::havok::ragdoll_motion::get_capsule_bone_shape_info(e, top)
    );
    let info_second = typed_call!(
        FAMILY,
        0x00c7_5180,
        crate::havok::ragdoll_motion::get_capsule_bone_shape_info(e, second)
    );
    let info_third = typed_call!(
        FAMILY,
        0x00c7_5180,
        crate::havok::ragdoll_motion::get_capsule_bone_shape_info(e, third)
    );
    let first_address = foot_shape_address(e, second);
    let second_address = foot_shape_address(e, third);
    if info_top == 0
        || info_second == 0
        || info_third == 0
        || first_address == 0
        || second_address == 0
    {
        return false;
    }
    let shape = foot_shape(e, first_address);
    if shape == 0 {
        return false;
    }
    let to_degrees = e.mem.f64(0x0102_f248);
    let ninety = e.mem.f64(0x0106_6808);
    let ten = e.mem.f64(0x0102_0758);
    let to_radians = e.mem.f64(0x0102_3128);
    let twenty = e.mem.f64(0x0102_fc70);
    let upper = x87_quiet(e.mem.f32(shape + 0xc8));
    let angle = ((x87_step(ninety) - x87_step(f64::from(upper)) * to_degrees) - ten).single();
    let angle = (x87_step(f64::from(angle)) * to_radians).single();
    let first_cosine = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e,f64::from(angle)); registers f64::from(angle)).f32();
    let lower = x87_quiet(e.mem.f32(shape + 0xc4));
    let angle = ((x87_step(f64::from(lower)) * to_degrees + ninety) - twenty).single();
    let angle = (x87_step(f64::from(angle)) * to_radians).single();
    let second_cosine = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9f70, crate::crt::trig::ci_cos(e,f64::from(angle)); registers f64::from(angle)).f32();
    let first_vector = load4(e, shape + 0x20);
    let other = foot_shape(e, second_address);
    let second_vector = if other != 0 {
        load4(e, other + 0x50)
    } else {
        let object = e.mem.u32(second_address);
        let cast = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3270, crate::dispatch::scene::cast_if(e,crate::word_as(TYPE_THIRD),crate::word_as(object)); registers TYPE_THIRD, object).u32();
        let holder = if cast != 0 {
            let answer = typed_call!(
                FAMILY,
                0x00c7_47b0,
                crate::havok::entity_simulation::bhkragdollcontroller_get_frame_bytes(
                    e,
                    Ptr::new(cast)
                )
            );
            e.mem.u32(answer + 4)
        } else {
            0
        };
        if holder == 0 {
            return false;
        }
        load4(e, holder + 0x20)
    };
    let from = load4(e, info_third + 0x10);
    let to = load4(e, info_third + 0x20);
    let difference = subps(from, to);
    let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e,crate::word_as(SETTING_FOOT_A)); registers SETTING_FOOT_A).u32();
    let setting_value = x87_quiet(e.mem.f32(setting));
    let offset =
        crate::native::to_float(f64::from(setting_value) + f64::from(x87_quiet(second_vector[0])));
    store4(e, record + 0x10, first_vector);
    let vector = load4(e, record + 0x10);
    let unit = refined_normal(e, vector);
    store4(e, record + 0x10, unit);
    let squares = mulps(difference, difference);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let limit = x87_quiet(e.mem.f32(0x0101_6248));
    let kept = if f64::from(limit) > f64::from(length) {
        [0.0f32; 4]
    } else {
        difference
    };
    store4(e, record + 0x20, kept);
    let setting = engine_core::typed_call!(crate::game_update::FAMILY, 0x0040_3e20, crate::game_update::readers::setting_float(e,crate::word_as(SETTING_FOOT_B)); registers SETTING_FOOT_B).u32();
    let value = x87_quiet(e.mem.f32(setting));
    e.mem.set_f32(record + 0x60, -value);
    let spread = (x87_step(f64::from(x87_quiet(e.mem.f32(info_second + 0x10))))
        - f64::from(x87_quiet(e.mem.f32(info_second + 0x20))))
    .value();
    let position = f64::from(x87_quiet(e.mem.f32(info_third + 0x10)));
    let doubled = e.mem.f64(0x0101_1590);
    let total = ((x87_step(position) * doubled + spread) + f64::from(offset)).value();
    let stored = crate::native::to_float(total);
    e.mem.set_f32(record + 0x5c, stored);
    let position_bits = x87_quiet_bits(e.mem.u32(info_third + 0x10));
    e.mem.set_u32(record + 0x54, position_bits);
    let product = (x87_step(doubled) * f64::from(offset)).value();
    e.mem.set_f32(
        record + 0x58,
        (x87_step(f64::from(stored)) - product).single(),
    );
    e.mem.set_f32(record + 0x64, -first_cosine);
    e.mem.set_f32(record + 0x68, second_cosine);
    true
}
