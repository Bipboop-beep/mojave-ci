use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `bhkCharacterController` (Xbox PDB), 0x650 bytes; PC offsets as this unit uses
    /// them (they agree with the PDB).
    pub struct BhkCharacterController: 0x650 {
        /// `phkObject` (Xbox PDB): the `hkpCharacterProxy`.
        0x008 phkObject: u32,
        /// `pInfo` (Xbox PDB).
        0x00c pInfo: u32,
        /// `hkpCharacterContext::m_stateManager` and `m_currentState` (Xbox PDB).
        0x3ec m_stateManager: u32,
        0x3f0 m_currentState: u32,
        /// `iFlags` (Xbox PDB) of the `bhkCharacterListener` base.
        0x414 iFlags: u32,
        /// `eSupportMaterial` (Xbox PDB).
        0x434 eSupportMaterial: u32,
        /// `eSupportLayer` (Xbox PDB).
        0x438 eSupportLayer: u32,
        /// `hkSupportVelocity` (Xbox PDB).
        0x440 hkSupportVelocity: [f32; 4],
        /// `hkSupportNorm` (Xbox PDB).
        0x450 hkSupportNorm: [f32; 4],
        /// `SupportHeight` (Xbox PDB), four floats.
        0x460 SupportHeight: [f32; 4],
        /// `fMaxSlope` (Xbox PDB).
        0x430 fMaxSlope: f32,
        /// `fStepHeight` (Xbox PDB).
        0x470 fStepHeight: f32,
        /// `fCastDepth` (Xbox PDB).
        0x474 fCastDepth: f32,
        /// `bAllSurfacesStopped` (Xbox PDB).
        0x478 bAllSurfacesStopped: u8,
        /// `hkpSurfaceInfo::m_supportedState` and `m_surfaceVelocity` (Xbox PDB).
        0x480 m_supportedState: u32,
        0x4a0 m_surfaceVelocity: [f32; 4],
        /// `UpVec` (Xbox PDB).
        0x4c0 UpVec: [f32; 4],
        /// `ForwardVec` (Xbox PDB).
        0x4d0 ForwardVec: [f32; 4],
        /// `StepInfo` (Xbox PDB `hkStepInfo` at +0x4E0): `m_deltaTime` and
        /// `m_invDeltaTime` (Havok's `hkStepInfo` layout).
        0x4e0 StepInfo: [f32; 4],
        0x4e8 StepDeltaTime: f32,
        0x4ec StepInvDeltaTime: f32,
        /// `OutVelocity` (Xbox PDB).
        0x4f0 OutVelocity: [f32; 4],
        /// `VelocityMod` (Xbox PDB).
        0x500 VelocityMod: [f32; 4],
        /// `Direction` (Xbox PDB).
        0x510 Direction: [f32; 4],
        /// `eWantState` (Xbox PDB).
        0x520 eWantState: u32,
        /// `fVelocityTime` (Xbox PDB).
        0x524 fVelocityTime: f32,
        /// `fRotMod` (Xbox PDB).
        0x528 fRotMod: f32,
        /// `fRotModTime` (Xbox PDB).
        0x52c fRotModTime: f32,
        /// `fCalculatePitchTimer` (Xbox PDB).
        0x530 fCalculatePitchTimer: f32,
        /// `fAcrobatics` (Xbox PDB).
        0x534 fAcrobatics: f32,
        /// `fCenter` (Xbox PDB).
        0x538 fCenter: f32,
        /// `fJumpHeight` (Xbox PDB).
        0x540 fJumpHeight: f32,
        /// `fFallStartHeight` (Xbox PDB).
        0x544 fFallStartHeight: f32,
        /// `fFallTime` (Xbox PDB).
        0x548 fFallTime: f32,
        /// `fGravity` (Xbox PDB).
        0x54c fGravity: f32,
        /// `fPitchAngle` (Xbox PDB).
        0x550 fPitchAngle: f32,
        /// `fRollAngle` (Xbox PDB).
        0x554 fRollAngle: f32,
        /// `fPitchMult` (Xbox PDB).
        0x558 fPitchMult: f32,
        /// `fActorHeight` (Xbox PDB).
        0x564 fActorHeight: f32,
        /// `fSpeedPct` (Xbox PDB).
        0x568 fSpeedPct: f32,
        /// `RotCenter` (Xbox PDB).
        0x570 RotCenter: [f32; 4],
        /// `PushDelta` (Xbox PDB).
        0x580 PushDelta: [f32; 4],
        /// `iPushCount` (Xbox PDB).
        0x590 iPushCount: u32,
        /// `spShapePhantom` (Xbox PDB): `bhkShapePhantom*`.
        0x594 spShapePhantom: u32,
        /// `spCollisionBox` (Xbox PDB): `bhkCollisionBox*`.
        0x598 spCollisionBox: u32,
        /// `eShapeType` (Xbox PDB).
        0x59c eShapeType: i32,
        /// `eSizedShapeType` (Xbox PDB).
        0x5a0 eSizedShapeType: i32,
        /// `spShapes` (Xbox PDB): `bhkShape*` per shape type.
        0x5a4 spShapes: u32,
        /// `FrontBack` (Xbox PDB): four `hkVector4`.
        0x5b0 FrontBack: [f32; 4],
        /// `fRadius` (Xbox PDB).
        0x5f0 fRadius: f32,
        /// `fHeight` (Xbox PDB).
        0x5f4 fHeight: f32,
        /// `fDestRadius` (Xbox PDB).
        0x5f8 fDestRadius: f32,
        /// `fLODDistance` (Xbox PDB).
        0x5fc fLODDistance: f32,
        /// `eSize` (Xbox PDB).
        0x600 eSize: u32,
        /// `iPriority` (Xbox PDB).
        0x604 iPriority: u32,
        /// `iSupportCount` (Xbox PDB).
        0x608 iSupportCount: u32,
        /// `spSupportBody` (Xbox PDB): `hkRefPtr<hkpRigidBody>`.
        0x60c spSupportBody: u32,
        /// `spBumpedBody` (Xbox PDB): `hkRefPtr<hkpRigidBody>`.
        0x630 spBumpedBody: u32,
        /// `fBumpedForce` (Xbox PDB).
        0x634 fBumpedForce: f32,
        /// `spBumpedCharProxy` (Xbox PDB): `hkRefPtr<hkpCharacterProxy>`.
        0x638 spBumpedCharProxy: u32,
        /// `LastManifold` (Xbox PDB): `hkArray<hkpRootCdPoint>` data, size and
        /// capacity-and-flags words (0x70-byte entries).
        0x63c LastManifold: u32,
        0x640 LastManifoldSize: u32,
        0x644 LastManifoldCapacity: u32,
        /// `DamageImpacts` (Xbox PDB): `BSSimpleList<DamageImpactData*>`, item then next.
        0x648 DamageImpacts: u32,
        0x64c DamageImpactsNext: u32,
    }
}

/// The 16-byte vector at `01267e30` (zero in the exe).
const ZERO_VECTOR: u32 = 0x0126_7e30;
/// `float` constants: `0.0`, `1.0`, `3.0`, `0.5`, `-0.0`.
const FLOAT_ZERO: u32 = 0x0101_1d78;
const ROT_MOD_DECAY: u32 = 0x0103_c7c8;
/// `float` global: `1 / (float at 011b0194)`, set by the static initializer `00fbccd0`.
/// The functions here multiply game positions and sizes by it.
const INVERSE_SCALE: u32 = 0x0126_7bcc;
/// The vector `00c6d9f0` copies three times.
const POINT_DEFAULT: u32 = 0x011f_426c;
/// `float` 0.05, 10.0 and pi/2: `hkpCharacterProxyCinfo` defaults.
const FLOAT_TWENTIETH: u32 = 0x0101_81bc;

/// `TlsGetValue` import slot and the TLS index of the profiling record stream.
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const PROFILE_SLOT: u32 = 0x0126_835c;
/// Profiling labels: `"Ttupdate character state"`, `"TtCharacter movement"`, `"Et"`.
const PROFILE_UPDATE_STATE: u32 = 0x010c_4ad8;
const PROFILE_MOVEMENT: u32 = 0x010c_4ac0;
const PROFILE_END: u32 = 0x010c_41f8;
/// `float` global dividing the speed into `fSpeedPct` (0 in the exe image).
const SPEED_DIVISOR: u32 = 0x0126_7bc4;
/// `double` 0.0001, the smallest time step `Move` works with.
const MIN_STEP: u32 = 0x0103_2980;
/// `float` 0.001 (the per-lane tolerance), the absolute-value mask, `float` -1.0, the
/// four `-0.5` of the quaternion rotation, the sign mask, and the pitch timer reset (5.0).
const LANE_TOLERANCE: u32 = 0x0101_7d00;
const ABS_MASK: u32 = 0x0101_7d10;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const ROTATION_BIAS: u32 = 0x010c_71e0;
const SIGN_MASK: u32 = 0x010c_44d0;
const PITCH_TIMER_RESET: u32 = 0x011b_014c;
const BEST_SUPPORT_HEIGHT: u32 = 0x0126_7bb0;
const BEST_SUPPORT_BODY: u32 = 0x0126_7bb4;

type Ctl = BhkCharacterController;

/// Four floats at `a`, bit for bit.
fn load4(e: &Engine, a: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(a.wrapping_add(o)))
}

fn store4(e: &mut Engine, a: u32, v: [f32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(a.wrapping_add(4 * crate::crt::small(lane)), value);
    }
}

/// `n` words from `src` to `dst`.
fn copy_words(e: &mut Engine, dst: u32, src: u32, n: u32) {
    for i in 0..n {
        let w = e.mem.u32(src.wrapping_add(4 * i));
        e.mem.set_u32(dst.wrapping_add(4 * i), w);
    }
}

/// `0 < v` (false for NaN).
fn is_positive(v: f32) -> bool {
    0.0 < v
}

/// `x2*x2 + (x1*x1 + x0*x0)` in single precision, the `MULPS`/`SHUFPS`/`ADDSS` sum.
fn sum_of_squares3(v: [f32; 4]) -> f32 {
    v[2] * v[2] + (v[1] * v[1] + v[0] * v[0])
}

fn copy_zero(e: &mut Engine, dst: u32, words: u32) {
    for i in 0..words {
        e.mem.set_u32(dst + 4 * i, 0);
    }
}

/// `hkReferencedObject::removeReference`.
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

/// Drops the reference in the `hkRefPtr` at `slot` and clears it, as `00c73170` does in place.
fn clear_ref_slot(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(slot, 0);
}

/// Appends a profiling record (`label`, time stamp) to the thread's record stream
/// (`TlsGetValue` of the index at `0126835c`) while its cursor (`+4`) is below its limit
/// (`+0xC`); a record is 12 bytes.
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem
            .set_u32(cursor + 4, engine_core::time_stamp::time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}

/// `v` rotated by the quaternion `q` as the inlined SSE code does, lane by lane:
/// `2 * ((b - a) * qw + ((qw * qw + bias) * v + dot * q))` with `a = (vy*qz, vz*qx,
/// vx*qy, vw*qw)`, `b = (vz*qy, vx*qz, vy*qx, vw*qw)`, `dot = vz*qz + (vy*qy + vx*qx)`
/// and `bias` the four floats at `010c71e0`.
fn rotate_by(e: &Engine, v: [f32; 4], q: [f32; 4]) -> [f32; 4] {
    let bias = load4(e, ROTATION_BIAS);
    let products: [f32; 4] = std::array::from_fn(|lane| v[lane] * q[lane]);
    let dot = products[2] + (products[1] + products[0]);
    let a = [v[1] * q[2], v[2] * q[0], v[0] * q[1], v[3] * q[3]];
    let b = [v[2] * q[1], v[0] * q[2], v[1] * q[0], v[3] * q[3]];
    let w = q[3];
    std::array::from_fn(|lane| {
        let cross = (b[lane] - a[lane]) * w;
        let rest = (w * w + bias[lane]) * v[lane] + dot * q[lane];
        let sum = cross + rest;
        sum + sum
    })
}

/// The `MOVMSKPS` bits of `|a - b| <= tolerance` per lane (`ANDPS` with the mask at
/// `01017d10`, `CMPLEPS`; NaN lanes fail).
fn near_lanes(e: &Engine, a: [f32; 4], b: [f32; 4], tolerance: [f32; 4]) -> u32 {
    let mask = [0, 4, 8, 12].map(|o| e.mem.u32(ABS_MASK + o));
    (0..4).fold(0, |bits, lane| {
        let difference = f32::from_bits((a[lane] - b[lane]).to_bits() & mask[lane]);
        if difference <= tolerance[lane] {
            bits | 1 << lane
        } else {
            bits
        }
    })
}

/// The state object of the context's current state (`00cbc510`), whose slot 0x20 then
/// updates the controller.
fn update_character_state(e: &mut Engine, this: Ptr<Ctl>) {
    let state = e.get(this, Ctl::m_currentState);
    let manager = e.get(this, Ctl::m_stateManager);
    let object = typed_call!(
        crate::ai::FAMILY,
        0x00cb_c510,
        crate::ai::mobile_object_dialogue::controller_current_state(
            e,
            crate::word_as(manager),
            crate::word_as(state)
        )
    )
    .into_ret()
    .u32();
    e.vcall(object, 0x20, &args![this]);
}

// Typed from 00c73170
/// `bhkCharacterController::Move`: moves the controller by one step's velocity and updates its support, heading and
/// timers. Gives 2 when the move set flag 0x40 or 0x80, else 0.
pub fn bhk_character_controller_move(e: &mut Engine, this: Ptr<Ctl>, params: Ptr) -> u32 {
    e.with_stack(0xa0, |e, frame| {
        move_controller(e, this, params.addr(), frame.addr())
    })
}

fn move_controller(e: &mut Engine, this: Ptr<Ctl>, p: u32, f: u32) -> u32 {
    let me = this.addr();
    let state = typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
    )
    .into_ret()
    .u32();
    if state == 4 {
        move_in_state_four(e, this, p, f);
        return 0;
    }
    let flags = e.get(this, Ctl::iFlags);
    e.set(this, Ctl::iFlags, flags & 0xffff_ff3f);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0bd0,
        crate::havok::character_controller::fn_00c70bd0(e, crate::word_as(this))
    );
    clear_ref_slot(e, me + Ctl::spBumpedBody.off);
    e.set(this, Ctl::fBumpedForce, 0.0);
    clear_ref_slot(e, me + Ctl::spBumpedCharProxy.off);
    let divisor: f32 = e.global(SPEED_DIVISOR);
    let speed = crate::native::to_float(x87_div(
        x87_load32(e.mem.u32(p + 0x20)),
        x87_m32(divisor.to_bits()),
    ));
    e.set(this, Ctl::fSpeedPct, speed);
    let step = x87_quiet(e.mem.f32(p));
    e.mem.set_f32(f + 0x38, step);
    let world = e.vcall(me, 0x94, &args![]).u32();
    let minimum: f64 = e.global(MIN_STEP);
    let time = e.mem.f32(p);
    let long_enough = time as f64 > minimum || time.is_nan();
    if !long_enough || world == 0 {
        return 0;
    }
    if (e.get(this, Ctl::iFlags) >> 0x16) & 1 != 0 {
        let blocker = typed_call!(
            crate::havok::FAMILY,
            0x0062_1ad0,
            crate::havok::camera_caster::controller_world(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        if e.mem.u32(blocker + 0x30) != 0 {
            return 0;
        }
        let flags = e.get(this, Ctl::iFlags);
        e.set(this, Ctl::iFlags, flags & 0xffbf_ffff);
    }
    let tolerance = x87_quiet_bits(e.global::<u32>(FLOAT_TWENTIETH));
    let mut still = typed_call!(
        crate::dispatch::FAMILY,
        0x0049_e2f0,
        crate::dispatch::math::points_close(
            e,
            crate::word_as(p + 0x10),
            crate::word_as(POINT_DEFAULT),
            crate::word_as(tolerance)
        )
    )
    .into_ret()
    .u8();
    let flags = e.get(this, Ctl::iFlags);
    let large = (flags >> 0x14) & 1 != 0;
    let projectile = (flags >> 0x13) & 1 != 0;
    if still == 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d150,
            crate::havok::character_controller::fn_00c6d150(e, crate::word_as(this))
        );
        e.set(this, Ctl::fRotMod, 0.0);
        e.set(this, Ctl::fRotModTime, 0.0);
    }
    let lane_tolerance = [f32::from_bits(e.global::<u32>(LANE_TOLERANCE)); 4];
    let modifier = load4(e, me + Ctl::VelocityMod.off);
    let zero_vector = load4(e, ZERO_VECTOR);
    still &= u8::from(near_lanes(e, modifier, zero_vector, lane_tolerance) & 7 == 7);
    store4(e, f + 0x70, lane_tolerance);
    let flags = e.get(this, Ctl::iFlags);
    e.set(
        this,
        Ctl::iFlags,
        if still != 0 {
            flags & 0xffff_fff7
        } else {
            flags | 8
        },
    );
    profile_record(e, PROFILE_MOVEMENT);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0940,
        crate::havok::character_controller::bhk_character_controller_change_size(
            e,
            crate::word_as(this),
            crate::word_as(step)
        )
    );
    e.set(this, Ctl::eSupportMaterial, 0x24);
    e.set(this, Ctl::eSupportLayer, 0);
    let turn = x87_quiet(e.mem.f32(p + 0xc));
    let time = x87_quiet(e.mem.f32(p));
    let turned = typed_call!(
        crate::havok::FAMILY,
        0x00c6_cc10,
        crate::havok::character_controller::bhk_character_controller_apply_rotation_modifier(
            e,
            crate::word_as(this),
            crate::word_as(turn),
            crate::word_as(time)
        )
    )
    .into_ret()
    .f32();
    e.mem.set_f32(f + 0x20, turned);
    e.mem.set_f32(p + 0xc, turned);
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_2450,
        crate::havok::world::set_axis_angle(
            e,
            crate::word_as(f + 0x60),
            crate::word_as(me + Ctl::UpVec.off),
            crate::word_as((-turned).to_bits())
        )
    );
    e.set(this, Ctl::StepDeltaTime, x87_quiet(e.mem.f32(p)));
    let inverse = crate::native::to_float(x87_div(1.0, x87_load32(e.mem.u32(p))));
    e.set(this, Ctl::StepInvDeltaTime, inverse);
    e.mem.set_u32(f + 0x48, p + 0x10);
    copy_words(e, f + 0x50, p + 0x10, 3);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_06b0,
        crate::ai::mobile_object::state_is_5(e, crate::word_as(me))
    )
    .into_ret()
    .u8()
        == 0
        && (e.get(this, Ctl::iFlags) >> 0xb) & 1 == 0
    {
        e.mem.set_f32(f + 0x58, 0.0);
    }
    let inverse = x87_quiet(e.get(this, Ctl::StepInvDeltaTime));
    e.mem.set_f32(f + 0x20, inverse);
    let inverse = f64::from(inverse);
    let vx = x87_load32(e.mem.u32(f + 0x50));
    e.mem
        .set_f32(f + 0x50, crate::native::to_float(x87_mul(vx, inverse)));
    let vy = x87_m32(e.mem.u32(f + 0x54));
    e.mem
        .set_f32(f + 0x54, crate::native::to_float(x87_mul(inverse, vy)));
    let vz = x87_m32(e.mem.u32(f + 0x58));
    e.mem
        .set_f32(f + 0x58, crate::native::to_float(x87_mul(inverse, vz)));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(
            e,
            crate::word_as(me + Ctl::Direction.off),
            crate::word_as(f + 0x50)
        )
    );
    if typed_call!(
        crate::havok::FAMILY,
        0x00c6_d120,
        crate::havok::character_controller::fn_00c6d120(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && e.mem.f32(p + 4) != 0.0
    {
        let zero = e.global::<u32>(FLOAT_ZERO);
        let minus_one = e.global::<u32>(FLOAT_MINUS_ONE);
        for (lane, bits) in [minus_one, zero, zero, zero].into_iter().enumerate() {
            e.mem.set_u32(f + 0x50 + 4 * crate::crt::small(lane), bits);
        }
        let angle = x87_quiet_bits(e.mem.u32(p + 4));
        typed_call!(
            crate::havok::FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                crate::word_as(f + 0x90),
                crate::word_as(f + 0x50),
                crate::word_as(angle)
            )
        );
        let direction = load4(e, me + Ctl::Direction.off);
        let rotation = load4(e, f + 0x90);
        let turned = rotate_by(e, direction, rotation);
        store4(e, me + Ctl::Direction.off, turned);
    }
    let center = x87_quiet(e.get(this, Ctl::fCenter));
    e.mem.set_f32(me + Ctl::RotCenter.off + 8, center);
    let zero = e.global::<u32>(FLOAT_ZERO);
    let minus_one = e.global::<u32>(FLOAT_MINUS_ONE);
    for (lane, bits) in [zero, minus_one, zero, zero].into_iter().enumerate() {
        e.mem.set_u32(f + 0x90 + 4 * crate::crt::small(lane), bits);
    }
    for lane in 0..4 {
        let up = e.mem.u32(me + Ctl::UpVec.off + 4 * lane);
        let sign = e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(f + 0x80 + 4 * lane, up ^ sign);
    }
    let flags = e.get(this, Ctl::iFlags);
    if (flags >> 0x19) & 1 != 0 || (flags >> 0x1a) & 1 != 0 || flags & 1 != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_e420,
            crate::havok::character_controller::bhk_character_controller_apply_pitch_and_roll(
                e,
                crate::word_as(this),
                crate::word_as(Ptr::<()>::new(f + 0x60))
            )
        );
    }
    let forward = rotate_by(e, load4(e, f + 0x90), load4(e, f + 0x60));
    let current = load4(e, me + Ctl::ForwardVec.off);
    if still == 0 || near_lanes(e, forward, current, lane_tolerance) & 7 != 7 {
        let reset = x87_quiet(e.global::<f32>(PITCH_TIMER_RESET));
        e.set(this, Ctl::fCalculatePitchTimer, reset);
    }
    let proxy = e.get(this, Ctl::phkObject);
    e.mem.set_u32(f + 0x3c, proxy);
    store4(e, me + Ctl::ForwardVec.off, forward);
    if projectile {
        let velocity = typed_call!(
            crate::magic::FAMILY,
            0x0080_7080,
            crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
                e,
                crate::word_as(me)
            )
        )
        .into_ret()
        .u32();
        copy_words(e, me + Ctl::OutVelocity.off, velocity, 4);
        copy_words(e, me + Ctl::m_surfaceVelocity.off, ZERO_VECTOR, 4);
        profile_record(e, PROFILE_UPDATE_STATE);
        let state_object = typed_call!(
            crate::ai::FAMILY,
            0x0093_3810,
            crate::ai::mobile_object::controller_state(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        e.vcall(state_object, 0x20, &args![me]);
        profile_record(e, PROFILE_END);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fb00,
            crate::magic::magic_ball_projectile::fn_0080fb00(
                e,
                crate::word_as(me),
                crate::word_as(me + Ctl::OutVelocity.off)
            )
        );
        let delta = x87_quiet(e.get(this, Ctl::StepDeltaTime));
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_2250,
            crate::havok::character_controller::bhk_character_controller_move_as_projectile(
                e,
                crate::word_as(this),
                crate::word_as(delta)
            )
        );
    } else {
        move_on_ground(e, this, p, f, still != 0, large, proxy);
    }
    let flags = e.get(this, Ctl::iFlags);
    if (flags >> 0x19) & 1 != 0 || (flags >> 0x1a) & 1 != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c7_0060,
            crate::havok::character_controller::fn_00c70060(e, crate::word_as(this))
        );
    }
    let result = if e.get(this, Ctl::iFlags) & 0xc0 != 0 {
        2
    } else {
        0
    };
    profile_record(e, PROFILE_END);
    let step = e.mem.f32(f + 0x38);
    let time = e.get(this, Ctl::fVelocityTime);
    if is_positive(time) {
        let left =
            crate::native::to_float(x87_sub(x87_load32(time.to_bits()), x87_m32(step.to_bits())));
        e.set(this, Ctl::fVelocityTime, left);
        let over = left <= 0.0;
        if over {
            e.set(this, Ctl::fVelocityTime, 0.0);
            copy_zero(e, me + Ctl::VelocityMod.off, 4);
        }
    }
    let timer = e.get(this, Ctl::fCalculatePitchTimer);
    if is_positive(timer) {
        let left = crate::native::to_float(x87_sub(
            x87_load32(timer.to_bits()),
            x87_m32(step.to_bits()),
        ));
        e.set(this, Ctl::fCalculatePitchTimer, left);
    }
    let flags = e.get(this, Ctl::iFlags);
    e.set(this, Ctl::iFlags, flags & 0xffff_efff);
    result
}

/// `Move` in context state 4 (`00c731ac`).
fn move_in_state_four(e: &mut Engine, this: Ptr<Ctl>, p: u32, f: u32) {
    let me = this.addr();
    profile_record(e, PROFILE_UPDATE_STATE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_e300,
        crate::havok::character_controller::bhk_character_controller_get_position_ov2(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(f + 0x70))
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(f + 0x50),
            crate::word_as(f + 0x70)
        )
    );
    for o in [0, 4, 8] {
        let moved = crate::native::to_float(x87_add(
            x87_load32(e.mem.u32(p + 0x10 + o)),
            x87_m32(e.mem.u32(f + 0x50 + o)),
        ));
        e.mem.set_f32(f + 0x50 + o, moved);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_20e0,
        crate::cell_refs::object_refr::bhk_character_controller_set_position(
            e,
            crate::word_as(me),
            crate::word_as(f + 0x50)
        )
    );
    update_character_state(e, this);
    let time = e.mem.f32(p);
    let source = if is_positive(time) {
        let inverse = crate::native::to_float(x87_div(1.0, x87_load32(time.to_bits())));
        e.mem.set_f32(f + 0x44, inverse);
        let inverse = f64::from(inverse);
        let vx = x87_m32(e.mem.u32(p + 0x10));
        e.mem
            .set_f32(f + 0x50, crate::native::to_float(x87_mul(inverse, vx)));
        let vy = x87_load32(e.mem.u32(p + 0x14));
        e.mem
            .set_f32(f + 0x54, crate::native::to_float(x87_mul(vy, inverse)));
        let vz = x87_m32(e.mem.u32(p + 0x18));
        e.mem
            .set_f32(f + 0x58, crate::native::to_float(x87_mul(inverse, vz)));
        f + 0x50
    } else {
        POINT_DEFAULT
    };
    let k = x87_load32(e.global::<u32>(INVERSE_SCALE));
    let x = x87_load32(e.mem.u32(source));
    let y = x87_load32(e.mem.u32(source + 4));
    let z = x87_m32(e.mem.u32(source + 8));
    store4(
        e,
        me + Ctl::OutVelocity.off,
        [
            crate::native::to_float(x87_mul(x, k)),
            crate::native::to_float(x87_mul(y, k)),
            crate::native::to_float(x87_mul(k, z)),
            0.0,
        ],
    );
    profile_record(e, PROFILE_END);
}

/// `Move` without flag bit 19 (`00c7383c`).
fn move_on_ground(
    e: &mut Engine,
    this: Ptr<Ctl>,
    p: u32,
    f: u32,
    still: bool,
    large: bool,
    proxy: u32,
) {
    let me = this.addr();
    e.set_global(BEST_SUPPORT_BODY, 0u32);
    let velocity = typed_call!(
        crate::magic::FAMILY,
        0x0080_7080,
        crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
            e,
            crate::word_as(me)
        )
    )
    .into_ret()
    .u32();
    copy_words(e, me + Ctl::OutVelocity.off, velocity, 4);
    if still
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_9600,
            crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
        )
        .into_ret()
        .u32()
            != 2
    {
        e.mem.set_f32(me + Ctl::OutVelocity.off + 8, 0.0);
    }
    let tolerance = load4(e, f + 0x70);
    let check = e.mem.u8(p + 0x24) != 0
        || typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_9600,
            crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
        )
        .into_ret()
        .u32()
            != 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_90c0,
            crate::cell_refs::multiboundmarkerdata::multi_bound_marker_data_extents_equal(
                e,
                crate::word_as(e.mem.u32(f + 0x48)),
                crate::word_as(POINT_DEFAULT)
            )
        )
        .into_ret()
        .u8()
            == 0
        || near_lanes(
            e,
            load4(e, me + Ctl::hkSupportNorm.off),
            load4(e, ZERO_VECTOR),
            tolerance,
        ) & 0xf
            == 0xf;
    if check {
        check_support(e, this, f);
    }
    profile_record(e, PROFILE_UPDATE_STATE);
    update_character_state(e, this);
    profile_record(e, PROFILE_END);
    let current = e.get(this, Ctl::phkObject);
    if current != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c960,
            crate::havok::world::proxy_set_velocity(
                e,
                crate::word_as(current),
                crate::word_as(me + Ctl::OutVelocity.off)
            )
        );
    }
    if manifold_unchanged(e, this, still, proxy, tolerance) {
        copy_words(e, me + Ctl::OutVelocity.off, ZERO_VECTOR, 4);
        let current = e.get(this, Ctl::phkObject);
        if current != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c960,
                crate::havok::world::proxy_set_velocity(
                    e,
                    crate::word_as(current),
                    crate::word_as(me + Ctl::OutVelocity.off)
                )
            );
        }
    } else {
        e.mem
            .set_u32(proxy.wrapping_add(0xac), if large { 1 } else { 4 });
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_cf30,
            crate::havok::character_controller::bhk_character_proxy_integrate(
                e,
                crate::word_as(this.cast::<()>()),
                crate::word_as(me + Ctl::StepInfo.off)
            )
        );
        e.mem.set_u32(proxy.wrapping_add(0xac), 4);
    }
    let body: u32 = e.global(BEST_SUPPORT_BODY);
    if body != 0 && e.get(this, Ctl::iFlags) & 0x2000 == 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c110,
            crate::havok::bodies::un_mark_write(e, crate::word_as(me))
        );
        let hk_proxy = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        let position = typed_call!(
            crate::havok::FAMILY,
            0x00ca_c910,
            crate::havok::methods::hkp_character_proxy_get_position(e, crate::word_as(hk_proxy))
        )
        .addr();
        copy_words(e, f + 0x70, position, 4);
        let body: u32 = e.global(BEST_SUPPORT_BODY);
        let lift = crate::native::to_float(x87_mul(
            x87_load32(e.mem.u32(body + 0x1b8)),
            x87_m32(e.get(this, Ctl::StepDeltaTime).to_bits()),
        ));
        e.mem.set_f32(f + 0x1c, lift);
        let best: f32 = e.global(BEST_SUPPORT_HEIGHT);
        let center_z = e.mem.f32(me + Ctl::RotCenter.off + 8);
        let z = crate::native::to_float(x87_add(
            x87_add(x87_load32(center_z.to_bits()), x87_m32(best.to_bits())),
            x87_m32(lift.to_bits()),
        ));
        e.mem.set_f32(f + 0x78, z);
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c920,
            crate::havok::world_shapes::hkp_character_proxy_set_position(
                e,
                crate::word_as(hk_proxy),
                crate::word_as(f + 0x70)
            )
        );
        let best: f32 = e.global(BEST_SUPPORT_HEIGHT);
        e.mem.set_f32(
            f + 0x78,
            crate::native::to_float(x87_add(x87_load32(lift.to_bits()), x87_m32(best.to_bits()))),
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c110,
            crate::havok::bodies::un_mark_write(e, crate::word_as(me))
        );
    }
    e.set(this, Ctl::eWantState, 0xb);
    keep_manifold(e, this, proxy);
}

/// Whether a still controller's contact manifold (the Havok proxy's part `+0x74`) equals
/// `LastManifold` (positions and normals within the tolerance, words `+0x20` and `+0x48`
/// equal), in which case `Move` does not integrate. False unless still, the state is not
/// 2, in state 5 the vertical velocity is 0, and the manifold is not longer than
/// `LastManifold`.
fn manifold_unchanged(
    e: &mut Engine,
    this: Ptr<Ctl>,
    still: bool,
    proxy: u32,
    tolerance: [f32; 4],
) -> bool {
    let me = this.addr();
    if !still
        || typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_9600,
            crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
        )
        .into_ret()
        .u32()
            == 2
    {
        return false;
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
    )
    .into_ret()
    .u32()
        == 5
    {
        let vertical = e.mem.f32(me + Ctl::OutVelocity.off + 8);
        if 0.0 != vertical {
            return false;
        }
    }
    let part = typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_c900,
        crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
    )
    .addr();
    if e.mem.i32(part + 4) > e.get(this, Ctl::LastManifoldSize) as i32 {
        return false;
    }
    let mut index = 0;
    let mut offset = 0u32;
    loop {
        let part = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_c900,
            crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
        )
        .addr();
        if index >= e.mem.i32(part + 4) {
            return true;
        }
        let part = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_c900,
            crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
        )
        .addr();
        let current = e.mem.u32(part).wrapping_add(offset);
        let last = e.get(this, Ctl::LastManifold).wrapping_add(offset);
        let mut same = near_lanes(e, load4(e, last), load4(e, current), tolerance) & 0xf == 0xf;
        if same {
            let part = typed_call!(
                crate::dispatch::FAMILY,
                0x00ca_c900,
                crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
            )
            .addr();
            let current = e.mem.u32(part).wrapping_add(offset);
            let last = e.get(this, Ctl::LastManifold).wrapping_add(offset);
            same = near_lanes(
                e,
                load4(e, last + 0x10),
                load4(e, current + 0x10),
                tolerance,
            ) & 0xf
                == 0xf;
            if same {
                let part = typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ca_c900,
                    crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
                )
                .addr();
                let current = e.mem.u32(part).wrapping_add(offset);
                same = e.mem.u32(last + 0x20) == e.mem.u32(current + 0x20);
                if same {
                    let last = e.get(this, Ctl::LastManifold).wrapping_add(offset);
                    let part = typed_call!(
                        crate::dispatch::FAMILY,
                        0x00ca_c900,
                        crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
                    )
                    .addr();
                    let current = e.mem.u32(part).wrapping_add(offset);
                    same = e.mem.u32(last + 0x48) == e.mem.u32(current + 0x48);
                }
            }
        }
        index += 1;
        offset = offset.wrapping_add(0x70);
        if !same {
            return false;
        }
    }
}

/// Copies up to five points of the Havok proxy's manifold into `LastManifold`
/// (`hkpRootCdPoint::operator=` over the kept ones, a 0x70-byte copy appended for the
/// rest, room made by `00c90940`).
fn keep_manifold(e: &mut Engine, this: Ptr<Ctl>, proxy: u32) {
    let me = this.addr();
    let part = typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_c900,
        crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
    )
    .addr();
    let count = e.mem.i32(part + 4).min(5);
    let array = me + Ctl::LastManifold.off;
    let mut index = 0;
    while index < count {
        let offset = (index as u32).wrapping_mul(0x70);
        let part = typed_call!(
            crate::dispatch::FAMILY,
            0x00ca_c900,
            crate::dispatch::lifecycle::get_field_74(e, crate::word_as(proxy))
        )
        .addr();
        let source = e.mem.u32(part).wrapping_add(offset);
        if index < e.get(this, Ctl::LastManifoldSize) as i32 {
            let target = e.get(this, Ctl::LastManifold).wrapping_add(offset);
            typed_call!(
                crate::havok::FAMILY,
                0x0062_12c0,
                crate::havok::camera_caster::root_cd_point_assign(
                    e,
                    crate::word_as(target),
                    crate::word_as(source)
                )
            );
        } else {
            let router = typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            )
            .into_ret()
            .u32();
            if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
                let allocator = e.mem.u32(router + 0x10);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        crate::word_as(allocator),
                        crate::word_as(array),
                        crate::word_as(0x70u32)
                    )
                );
            }
            let size = e.mem.u32(array + 4);
            let target = size.wrapping_mul(0x70).wrapping_add(e.mem.u32(array));
            if target != 0 {
                copy_words(e, target, source, 0x1c);
            }
            let size = e.mem.u32(array + 4);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
        }
        index += 1;
    }
}

/// The support check of `Move` (`00c738ca`): flags 0x200/0x400 cleared and 0x10000 set
/// around `InitFrontBack` and `CheckSupport` (direction `-UpVec`, the surface info at
/// `+0x480`). Supported means state 2 and not all surfaces stopped, or flag bit 9; with
/// flag 0x2000 (a jump) support is refused, and the flag is cleared unless the upward
/// motion goes on: with no support, no rising velocity, or (supported, bit 9, ground not
/// steeper than `fMaxSlope`) a direction along the support normal of at most 0.05. Flag
/// 0x100 records the result.
fn check_support(e: &mut Engine, this: Ptr<Ctl>, f: u32) {
    let me = this.addr();
    let flags = e.get(this, Ctl::iFlags) & 0xffff_f9ff;
    e.set(this, Ctl::iFlags, flags | 0x1_0000);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_e820,
        crate::havok::character_controller::bhk_character_controller_init_front_back(
            e,
            crate::word_as(this)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_cef0,
        crate::havok::character_controller::bhk_character_proxy_check_support(
            e,
            crate::word_as(this.cast::<()>()),
            crate::word_as(f + 0x80),
            crate::word_as(me + Ctl::m_supportedState.off)
        )
    );
    let flags = e.get(this, Ctl::iFlags);
    e.set(this, Ctl::iFlags, flags & 0xfffe_ffff);
    let mut supported =
        e.get(this, Ctl::m_supportedState) == 2 && e.get(this, Ctl::bAllSurfacesStopped) == 0;
    let flags = e.get(this, Ctl::iFlags);
    if flags & 0x2000 == 0 {
        supported |= (flags >> 9) & 1 != 0;
    } else {
        let clear = |e: &mut Engine| {
            let flags = e.get(this, Ctl::iFlags);
            e.set(this, Ctl::iFlags, flags & 0xffff_dfff);
        };
        let vertical = e.mem.f32(me + Ctl::OutVelocity.off + 8);
        // Two exe branches reach the same clear: unsupported without bit 9,
        // or a vertical speed that is not above 0 (false for NaN).
        if (!supported && (flags >> 9) & 1 == 0) || vertical <= 0.0 {
            clear(e);
        } else {
            let velocity = load4(e, me + Ctl::OutVelocity.off);
            let length = sum_of_squares3(velocity).sqrt();
            if is_positive(length) {
                let inverse = crate::native::to_float(x87_div(1.0, x87_load32(length.to_bits())));
                let normal_z = e.mem.f32(me + Ctl::hkSupportNorm.off + 8);
                let max_slope = e.get(this, Ctl::fMaxSlope);
                if supported && (flags >> 9) & 1 != 0 && max_slope <= normal_z {
                    let normal = load4(e, me + Ctl::hkSupportNorm.off);
                    let products: [f32; 4] =
                        std::array::from_fn(|lane| inverse * velocity[lane] * normal[lane]);
                    let along = products[2] + (products[1] + products[0]);
                    let limit: f64 = e.global(ROT_MOD_DECAY);
                    if along as f64 <= limit {
                        clear(e);
                    }
                }
            }
        }
        supported = false;
    }
    let flags = e.get(this, Ctl::iFlags);
    e.set(
        this,
        Ctl::iFlags,
        if supported {
            flags | 0x100
        } else {
            flags & 0xffff_feff
        },
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00c7_3170,
        bhk_character_controller_move(Ptr<Ctl>, Ptr) -> u32
    )]
}
