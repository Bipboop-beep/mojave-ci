use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Lanes = [f32; 4];

const NEG_HALF_LANES: u32 = 0x010c_71e0;

fn addps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}

fn copy16(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 4, 8, 12] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
}

fn load4(e: &Engine, address: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
}

fn mulps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn rotate_lanes(vector: Lanes, quaternion: Lanes, half: Lanes, negated_cross: bool) -> Lanes {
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

fn store4(e: &mut Engine, address: u32, lanes: [f32; 4]) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

fn subps(a: Lanes, b: Lanes) -> Lanes {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}

fn shufps(destination: Lanes, source: Lanes, selector: u8) -> Lanes {
    let pick = |lanes: Lanes, shift: u8| lanes[usize::from((selector >> shift) & 3)];
    [
        pick(destination, 0),
        pick(destination, 2),
        pick(source, 4),
        pick(source, 6),
    ]
}

const AXIS_MINUS_ONE: u32 = 0x0101_2054;

const AXIS_ONE: u32 = 0x0101_2068;

const AXIS_ZERO: u32 = 0x0101_1d78;

fn compose_with_parent(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    let flags = e.mem.u32(pose + 0x1c);
    let parent_index = i32::from(parent as i16) as u32;
    let transform = if e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 2 == 0 {
        local.wrapping_add(parent_index.wrapping_mul(0x30))
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                parent_index as i32
            )
        )
    };
    let translation = load4(e, transform);
    let rotation = load4(e, transform + 0x10);
    let parent_scale = load4(e, transform + 0x20);
    let doubled = rotate_lanes(translation, rotation, constants.half, false);
    let negated = xorps(doubled, constants.sign);
    let rotation = load4(e, transform + 0x10);
    let conjugate = xorps(rotation, constants.sign_xyz);
    let output = e.mem.u32(pose + 4) + offset;
    let inverse = reciprocal_scale(parent_scale, constants.ones, constants.mask_xyz);
    let local_translation = load4(e, local + offset);
    let result = rotate_lanes(local_translation, conjugate, constants.half, true);
    store4(e, output, addps(result, negated));
    e.with_stack(0x10, |e, quaternion| {
        let quaternion = quaternion.addr();
        store4(e, quaternion, conjugate);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(output + 0x10),
                Ptr::new(quaternion),
                Ptr::new(local + offset + 0x10)
            )
        );
    });
    let local_scale = load4(e, local + offset + 0x20);
    store4(e, output + 0x20, mulps(local_scale, inverse));
}

fn load_pose_constants(e: &Engine) -> PoseConstants {
    PoseConstants {
        half: load4(e, NEG_HALF_LANES),
        ones: load4(e, ONE_LANES),
        sign: load4(e, SIGN_LANES),
        sign_xyz: load4(e, SIGN_XYZ_LANES),
        mask_xyz: load4(e, MASK_XYZ_LANES),
    }
}

fn quarter_turn_minus_arc_cosine(e: &mut Engine, dot: f32) -> u32 {
    let loaded = x87_load32(dot.to_bits());
    let angle = store_float(engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a1d0, crate::crt::math_a::ci_acos(e,loaded); registers loaded).f64());
    store_float(rounded(e.mem.f64(QUARTER_TURN) - x87_load32(angle)))
}

fn target_bone_transform(e: &mut Engine, base: u32) -> u32 {
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(transforms)
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(pose),
                bone as i32
            )
        )
    }
}

const MASK_XYZ_LANES: u32 = 0x010c_4c10;

const ONE_LANES: u32 = 0x010c_7170;

struct PoseConstants {
    half: Lanes,
    ones: Lanes,
    sign: Lanes,
    sign_xyz: Lanes,
    mask_xyz: Lanes,
}

const QUARTER_TURN: u32 = 0x0103_0f38;

const SIGN_LANES: u32 = 0x010c_44d0;

const SIGN_XYZ_LANES: u32 = 0x010c_4c00;

fn reciprocal_scale(scale: Lanes, ones: Lanes, mask: Lanes) -> Lanes {
    let unpacked = unpckhps(scale, ones);
    let divisor = shufps(scale, unpacked, 0xc4);
    let estimate = rcpps(divisor);
    let product = mulps(mulps(estimate, divisor), estimate);
    andps(subps(addps(estimate, estimate), product), mask)
}

fn xorps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane].to_bits()))
}

fn rcpps(a: Lanes) -> Lanes {
    a.map(engine_core::estimate::rcp)
}

fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}

// Typed from 00c7aa60
pub fn bhk_ragdoll_controller_do_look_at_ik(e: &mut Engine, this: Ptr, transform: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00c7_8160,
        crate::havok::ragdoll_motion::adjust_current_target(e, Ptr::new(base))
    );
    if e.mem.u8(base + 0x181) != 0 || e.mem.u8(base + 0x190) == 0 {
        e.mem.set_u32(base + 0x194, 1);
        typed_call!(
            FAMILY,
            0x00c7_8610,
            crate::havok::ragdoll_motion::solve_bone_axis(e, Ptr::new(base), 1u32, transform)
        );
    }
    let pose = e.mem.u32(base + 0x88);
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let kept = typed_call!(
        FAMILY,
        0x00cd_ad80,
        crate::havok::animation_tracks::synchronize_local_pose(
            e,
            Ptr::new(pose),
            bone as i32,
            1u32
        )
    );
    typed_call!(
        FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            Ptr::new(kept + 0x10),
            Ptr::new(kept + 0x10),
            Ptr::new(base + 0xc0)
        )
    );
    let root = i32::from(e.mem.u16(base + 0x144) as i16);
    let pose = e.mem.u32(base + 0x88);
    let skeleton = e.mem.u32(pose);
    let count = e.mem.i32(skeleton + 0x1c);
    let flag_of = |e: &Engine, bone: i32| {
        e.mem
            .u32(pose + 0x1c)
            .wrapping_add((bone as u32).wrapping_mul(4))
    };
    let root_flag = flag_of(e, root);
    e.mem.set_u32(root_flag, e.mem.u32(root_flag) | 4);
    let constants = load_pose_constants(e);
    let mut bone = root.wrapping_add(1);
    if bone < count {
        let mut offset = (bone as u32).wrapping_mul(0x30);
        loop {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e
                .mem
                .u16(parents.wrapping_add((bone as u32).wrapping_mul(2)));
            if parent != 0xffff && e.mem.u8(flag_of(e, i32::from(parent as i16))) & 4 != 0 {
                if e.mem.u8(flag_of(e, bone)) & 1 != 0 {
                    let local = e.mem.u32(pose + 0x10);
                    if parent == 0xffff {
                        // Unreachable (the test above already skipped a parent of -1), but in
                        // the exe: the local entry is copied as it is.
                        let output = e.mem.u32(pose + 4).wrapping_add(offset);
                        for part in [0, 0x10, 0x20] {
                            copy16(e, local.wrapping_add(offset) + part, output + part);
                        }
                    } else {
                        compose_with_parent(e, pose, parent, &constants, local, offset);
                    }
                    let flag = flag_of(e, bone);
                    e.mem.set_u32(flag, e.mem.u32(flag) & 0xffff_fffe);
                }
                let flag = flag_of(e, bone);
                e.mem.set_u32(flag, e.mem.u32(flag) | 4);
                e.mem.set_u8(pose + 0x28, 0);
            }
            offset = offset.wrapping_add(0x30);
            bone = bone.wrapping_add(1);
            if bone >= count {
                break;
            }
        }
    }
    let mut later = root.wrapping_add(1);
    while later < count {
        let flag = flag_of(e, later);
        let word = e.mem.u32(flag);
        if word & 4 != 0 {
            e.mem.set_u32(flag, (word & 0xffff_fffb) | 2);
        }
        later = later.wrapping_add(1);
    }
    let entry = (root as u32)
        .wrapping_mul(0x30)
        .wrapping_add(e.mem.u32(pose + 0x10));
    for part in [0, 0x10, 0x20] {
        copy16(e, kept + part, entry + part);
    }
    let flag = flag_of(e, root);
    e.mem.set_u32(flag, 1);
    e.mem.set_u8(pose + 0x29, 0);
    if e.mem.u8(base + 0x190) == 0 {
        return;
    }
    let model = target_bone_transform(e, base);
    let moved = e.with_stack(0x30, |e, composed| {
        let composed = composed.addr();
        let rotated = rotate_lanes(
            load4(e, model),
            load4(e, transform + 0x10),
            constants.half,
            true,
        );
        store4(e, composed, addps(rotated, load4(e, transform)));
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(composed + 0x10),
                Ptr::new(transform + 0x10),
                Ptr::new(model + 0x10)
            )
        );
        let scale = mulps(load4(e, transform + 0x20), load4(e, model + 0x20));
        store4(e, composed + 0x20, scale);
        typed_call!(
            FAMILY,
            0x00c7_8610,
            crate::havok::ragdoll_motion::solve_bone_axis(e, Ptr::new(base), 0u32, composed)
        ) as u8
            != 0
    });
    let looking = moved || e.mem.u32(base + 0x194) != 0;
    let (zero, one, minus_one) = (
        f32::from_bits(e.mem.u32(AXIS_ZERO)),
        f32::from_bits(e.mem.u32(AXIS_ONE)),
        f32::from_bits(e.mem.u32(AXIS_MINUS_ONE)),
    );
    e.mem.set_u8(base + 0x181, u8::from(looking));
    let forward = [one, zero, zero, zero];
    let up = [zero, one, zero, zero];
    let down = [zero, zero, minus_one, zero];
    let other_pose = e.mem.u32(base + 0x54);
    let other_flags = e.mem.u32(other_pose + 0x1c);
    let bone_one = if e.mem.u8(other_flags + 4) & 2 == 0 {
        e.mem.u32(other_pose + 0x10) + 0x30
    } else {
        typed_call!(
            FAMILY,
            0x00cd_a180,
            crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                e,
                Ptr::new(other_pose),
                1u32 as i32
            )
        )
    };
    let axis = rotate_lanes(up, load4(e, bone_one + 0x10), constants.half, true);
    let first = quarter_turn_minus_arc_cosine(e, dot_xyz(mulps(axis, down)));
    e.mem.set_u32(base + 0x19c, store_float(x87_load32(first)));
    let second = quarter_turn_minus_arc_cosine(e, dot_xyz(mulps(axis, forward)));
    e.mem.set_u32(base + 0x1a0, store_float(x87_load32(second)));
    // `FABS`, `FSTP`, `FLD` and `FCOMPP` against the limit: only an ordered "limit below the
    // angle" sets the byte.
    let second_size = store_float(x87_load32(second).abs());
    if x87_load32(e.mem.u32(base + 0x138)) < x87_load32(second_size) {
        e.mem.set_u8(base + 0x181, 1);
    }
    let first_size = store_float(x87_load32(first).abs());
    if x87_load32(e.mem.u32(base + 0x134)) < x87_load32(first_size) {
        e.mem.set_u8(base + 0x181, 1);
    }
    let other_pose = e.mem.u32(base + 0x54);
    typed_call!(
        FAMILY,
        0x00cd_a110,
        crate::havok::animation_tracks::hka_pose_set_to_reference_pose(e, Ptr::new(other_pose))
    );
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
