use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vector = [f32; 4];

fn read(e: &Engine, p: u32) -> Vector {
    [0, 4, 8, 12].map(|i| e.mem.f32(p + i))
}

fn write(e: &mut Engine, p: u32, v: Vector) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem
            .set_f32(p + 4 * u32::try_from(i).expect("bounded index"), x);
    }
}

fn dot(a: Vector, b: Vector) -> f32 {
    a[2] * b[2] + (a[1] * b[1] + a[0] * b[0])
}

fn rotate(q: Vector, v: Vector) -> Vector {
    let d = dot(q, v);
    let w = q[3] * q[3] - 0.5;
    [0, 1, 2, 3].map(|i| {
        let j = (i + 1) % 3;
        let k = (i + 2) % 3;
        let cross = if i == 3 {
            0.
        } else {
            q[j] * v[k] - q[k] * v[j]
        };
        2. * (cross * q[3] + (w * v[i] + d * q[i]))
    })
}

fn transform(e: &Engine, p: u32, v: Vector) -> Vector {
    let scale = read(e, p + 32);
    let t = read(e, p);
    let r = rotate(read(e, p + 16), [0, 1, 2, 3].map(|i| scale[i] * v[i]));
    [0, 1, 2, 3].map(|i| r[i] + t[i])
}

fn shifted(v: Vector, by: f32, axis: Vector) -> Vector {
    [0, 1, 2, 3].map(|i| by * axis[i] + v[i])
}

fn stored(x: f64) -> f32 {
    f32::from_bits(x87_store32(x))
}

fn ground_height(e: &Engine, t: u32, p: u32, reference: f32, height: f32) -> f32 {
    let previous = e.mem.f32(t + 148);
    if e.mem.f32(t + 144) == 0.0 {
        return height;
    }
    let low = f64::from(e.mem.f32(t + 100));
    let range = x87_sub(f64::from(e.mem.f32(t + 104)), low);
    let position = x87_div(x87_sub(f64::from(reference), low), range);
    let weight = f64::from(stored(x87_sub(1., position)).clamp(0., 1.));
    let gain = stored(x87_add(
        x87_mul(x87_sub(1., weight), f64::from(e.mem.f32(p + 120))),
        x87_mul(weight, f64::from(e.mem.f32(p + 116))),
    ));
    let rate = e.mem.f32(p + if previous > height { 112 } else { 108 });
    let step = stored(x87_mul(f64::from(rate), f64::from(gain)));
    let change = x87_sub(f64::from(height), f64::from(previous));
    stored(x87_add(
        x87_mul(f64::from(step), change),
        f64::from(previous),
    ))
}

// Typed from 00cd8d90
pub fn place(e: &mut Engine, this: Ptr, input: Ptr, out: Ptr, pose: Ptr) {
    let t = this.addr();
    let p = input.addr();
    let result = out.addr();
    let model = pose.addr();
    e.with_stack(0x280, |e, block| {
        let f = block.addr() + 64;
        let mut inv = read(e, p + 64);
        inv[..3].iter_mut().for_each(|x| *x = -*x);
        let translation = rotate(inv, read(e, p + 48));
        let mut scale = read(e, p + 80).map(|s| {
            let r = engine_core::estimate::rcp(s);
            (r + r) - (r * s) * r
        });
        scale[3] = 0.;
        let local = |v: Vector| {
            let r = rotate(inv, [0, 1, 2, 3].map(|i| scale[i] * v[i]));
            [0, 1, 2, 3].map(|i| r[i] - translation[i])
        };
        let local_direction = rotate(inv, read(e, t + 64));
        e.mem.set_u8(result + 4, 1);
        let reference = dot(read(e, p), read(e, t + 80));
        let bone = |e: &Engine| i32::from(e.mem.u16(t + 24) as i16);
        let dirty = |e: &Engine, i: i32| e.mem.u8(e.mem.u32(model + 28).wrapping_add((i as u32).wrapping_mul(4))) & 2 != 0;
        let first = bone(e);
        if dirty(e, first) {
            typed_call!(FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, Ptr::new(model), first));
        }
        let index = bone(e);
        let joint = if dirty(e, index) {
            typed_call!(FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, Ptr::new(model), index))
        } else {
            e.mem.u32(model + 16).wrapping_add((index as u32).wrapping_mul(48))
        };
        let mut ankle = read(e, joint);
        let mut point = transform(e, p + 48, ankle);
        let planted = e.mem.u8(p + 96) != 0;
        let was_locked = e.mem.u8(t + 180) != 0;
        let locking = e.mem.u8(t + 132) != 0;
        let toe_at = |e: &Engine, origin: Vector| {
            let offset = read(e, t + 48);
            let size = read(e, joint + 32);
            let toe = rotate(read(e, joint + 16), [0, 1, 2, 3].map(|i| offset[i] * size[i]));
            transform(e, p + 48, [0, 1, 2, 3].map(|i| toe[i] + origin[i]))
        };
        if planted && locking {
            let lock = e.mem.f32(t + 100) > reference;
            e.mem.set_u8(t + 180, u8::from(lock));
            if lock && was_locked {
                point = read(e, t + 192);
                ankle = local(point);
            } else if lock {
                write(e, t + 192, point);
                write(e, t + 208, toe_at(e, ankle));
            }
        }
        write(e, f + 48, point);
        if planted {
            let toe = if locking && e.mem.u8(t + 180) != 0 { read(e, t + 208) } else { toe_at(e, ankle) };
            write(e, f + 32, toe);
        }
        let mut hit = planted
            && typed_call!(
                FAMILY,
                0x00cd_8a50,
                crate::havok::runtime_helpers::support_90_single_cast_places_the_position_dispatch::single_cast_places_the_position(e, Ptr::new(t), Ptr::new(p), Ptr::new(f + 48), Ptr::new(f + 32), Ptr::new(f + 64), Ptr::new(f + 96))
            );
        let direction = read(e, t + 64);
        let up = read(e, t + 80);
        let fallback = shifted(ankle, e.mem.f32(t + 176), local_direction);
        let mut position = fallback;
        let mut normal = read(e, t + 160);
        let fallback_ground = stored(x87_sub(
            x87_add(f64::from(dot(point, direction)), f64::from(e.mem.f32(t + 176))),
            f64::from(reference),
        ));
        let mut ground = fallback_ground;
        e.mem.set_f32(result, 0.);
        if hit {
            let at = read(e, f + 64);
            if e.mem.u8(t + 180) != 0 {
                // A locked foot takes the hit as its ankle, for the toe, the fallback and the height.
                ankle = local(at);
                write(e, t + 192, at);
                write(e, t + 208, toe_at(e, ankle));
            }
            normal = read(e, f + 96);
            normal[3] = 0.;
            let h = dot(at, direction);
            let base = f64::from(e.mem.f32(t + 96));
            let error = x87_sub(f64::from(h), x87_add(base, f64::from(dot(read(e, p + 48), direction))));
            e.mem.set_f32(result, stored(error));
            ground = ground_height(e, t, p, reference, h);
            let mut planar = shifted(at, -h, direction);
            if locking {
                if e.mem.u8(t + 180) != 0 {
                    write(e, t + 224, [0.; 4]);
                } else {
                    if was_locked {
                        let locked = read(e, t + 192);
                        let delta = [0, 1, 2, 3].map(|i| locked[i] - planar[i]);
                        write(e, t + 224, shifted(delta, -dot(delta, direction), direction));
                    }
                    let drift = read(e, t + 224);
                    planar = [0, 1, 2, 3].map(|i| planar[i] + drift[i]);
                    let decay = stored(x87_sub(1., f64::from(e.mem.f32(p + 124))));
                    write(e, t + 224, drift.map(|v| decay * v));
                }
            }
            let projected = local(shifted(planar, ground, direction));
            position = shifted(projected, stored(x87_sub(f64::from(reference), base)), local_direction);
            let height = dot(position, up);
            let high = e.mem.f32(t + 108);
            if high < height { position = shifted(position, high - height, up); }
            if e.mem.f32(t + 112) > height {
                hit = false;
                position = shifted(ankle, e.mem.f32(t + 176), local_direction);
                normal = read(e, t + 160);
                e.mem.set_f32(result, 0.);
                ground = fallback_ground;
            }
            let delta = [0, 1, 2, 3].map(|i| position[i] - ankle[i]);
            e.mem.set_f32(t + 176, dot(delta, up));
        } else {
            e.mem.set_u8(t + 180, 0);
        }
        e.mem.set_u8(result + 4, u8::from(hit));
        let previous = f64::from(e.mem.f32(t + 144));
        let target = if hit { 1. } else { 0. };
        let step = x87_mul(x87_sub(target, previous), f64::from(e.mem.f32(p + 104)));
        let mut blend = stored(x87_add(step, previous));
        if blend < e.mem.f32(0x0101_3ea4) { blend = 0.; }
        e.mem.set_f32(t + 144, blend);
        if blend > 0. {
            let solver = f + 320;
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_4ed0,
                crate::havok::ragdoll_controller_ops::bhkragdollcontroller_dispatch::fills_the_record_with_defaults(e, Ptr::new(solver))
            );
            for off in [0, 2, 4] {
                e.mem.set_u16(solver + off, e.mem.u16(t + 20 + off));
            }
            write(e, solver + 16, read(e, t + 32));
            e.mem.set_f32(solver + 32, e.mem.f32(t + 116));
            e.mem.set_f32(solver + 36, e.mem.f32(t + 120));
            for off in [40, 44, 48] {
                e.mem.set_f32(solver + off, blend);
            }
            write(e, solver + 64, position);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_bae0, crate::havok::spline_and_track_analysis::hkatwojointsiksolver_joint_chain::hka_two_joints_ik_solver_solve(e,crate::word_as(f + 26),crate::word_as(solver),crate::word_as(model)); registers f + 26, solver, model).u32();
            write(e, f + 304, rotate(inv, read(e, t + 64)));
            write(e, f + 144, rotate(inv, normal));
            typed_call!(
                FAMILY,
                0x00cd_9d10,
                crate::havok::runtime_helpers::support_90_quaternion_identity_and_half_turn_link::quaternion_identity_and_half_turn(e, Ptr::new(f + 288), Ptr::new(f + 304), Ptr::new(f + 144))
            );
            typed_call!(FAMILY, 0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, Ptr::new(f + 144), Ptr::new(f + 288), Ptr::new(p + 16)));
            let blend = e.mem.f32(t + 144);
            let current = read(e, p + 16);
            let desired = read(e, f + 144);
            write(e, f + 64, [0, 1, 2, 3].map(|i| current[i] * (1. - blend) + desired[i] * blend));
            typed_call!(FAMILY, 0x0056_11c0, crate::havok::maths::normalize(e, Ptr::new(f + 64)));
            let index = bone(e);
            let track = typed_call!(FAMILY, 0x00cd_ad80, crate::havok::animation_tracks::synchronize_local_pose(e, Ptr::new(model), index, 1u32));
            write(e, track + 16, read(e, f + 64));
        } else {
            e.mem.set_f32(result, 0.);
        }
        e.mem.set_f32(t + 148, ground);
        write(e, t + 160, normal);
    });
}
