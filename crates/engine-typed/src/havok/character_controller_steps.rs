//! The character controller's velocity modifier, the constraint callback, the shapes it builds and
//! `Init` (`00c6d4d0`, `00c711d0`, `00c72410`, `00c73ed0`).
//!
//! The x87 steps go through [`engine_core::x87`], in the exe's order; the SSE lanes compute in `f32`.

use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
use engine_core::{args, entry, layout, typed_call, AbiFn};

use super::actions::enter_scope;
use super::character_controller::{
    copy_words, load4, release_ni_object, set_phantom_debug_color, store4,
};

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

/// Offset of the `bhkCharacterListener` base in the controller: the listener callbacks
/// get `controller + 0x410` as `this`.
const LISTENER: u32 = 0x410;

/// `hkReferencedObject` functions of `hkreferencedobject.cpp`: `00c90510` takes a
/// reference, `00c905b0` releases one (`this` only).
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The game heap's allocator (`00aa13e0`, cdecl `(size)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;

/// `bhkCharacterProxy::UnMarkRead` (Xbox PDB, `00c89720`) and `UnMarkWrite`
/// (`00cac110`): thunks through the object's vtable slots 0x94 and 0x98.
const UN_MARK_READ: u32 = 0x00c8_9720;
/// `hkpMotion::getMass` (Xbox PDB), result in ST0.
const GET_MASS: u32 = 0x00c8_6430;

/// The 16-byte vector at `01267e30` (zero in the exe).
const ZERO_VECTOR: u32 = 0x0126_7e30;
/// `float` constants: `0.0`, `1.0`, `3.0`, `0.5`, `-0.0`.
const FLOAT_ZERO: u32 = 0x0101_1d78;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_HALF: u32 = 0x0101_6248;
/// `double` constants: `0.5`, `-1.0`, `0.05` (as a float), `25.0`, `1000.0`, `0.9` (as a
/// float), `0.25`, `32.0`, `20.0`, `-0.25`.
const HALF: u32 = 0x0101_1588;
const MINUS_ONE: u32 = 0x0101_a6b0;
const PROBE_DEPTH: u32 = 0x0104_f2f0;
/// `float` default radius when the capsule has no Havok shape (0.1).
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
/// The mass limit of the object callback (`float`, 95.0 in the exe).
const MAX_PUSH_MASS: u32 = 0x011b_0128;
/// `float` global: `1 / (float at 011b0194)`, set by the static initializer `00fbccd0`.
/// The functions here multiply game positions and sizes by it.
const INVERSE_SCALE: u32 = 0x0126_7bcc;
/// The `float` global `INVERSE_SCALE` is the reciprocal of.
const SCALE: u32 = 0x011b_0194;
/// The vector `00c6d9f0` copies three times.
const POINT_DEFAULT: u32 = 0x011f_426c;
const STATIC_NI_POINTER: u32 = 0x0126_7be0;
const VTABLE_CLOSEST_RAY_HIT_COLLECTOR: u32 = 0x0103_4ec4;
/// `kernel32` `InterlockedIncrement` import slot.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

/// `float` 1.1754944e-38 (`0x00800000`): a `SupportHeight` lane equal to it is probed.
const SUPPORT_UNSET: u32 = 0x0102_efc4;
/// The 16 bytes `00c6d6b0` measures from when the reference has no vector at `+0x20`.
const POINT_FALLBACK: u32 = 0x011f_4288;

/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// `double` constants of `00c72410`: 23.0, 17.5, 64.0, 2.0, 0.75, 0.0, 8.0 and 1.0.
const DEFAULT_WIDTH: u32 = 0x0103_5838;
const DEFAULT_DEPTH: u32 = 0x010c_4ab8;
const DEFAULT_HEIGHT: u32 = 0x0102_40c0;
const TWO: u32 = 0x0101_1590;
const THREE_QUARTERS: u32 = 0x0101_de30;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const EIGHT: u32 = 0x0102_40b0;
const DOUBLE_ONE: u32 = 0x0101_2070;

/// `double` 0.333 (the foot capsule radius factor), 0.985 (the contact-normal z above
/// which the support probe runs) and 0.2.
const FOOT_RADIUS_FACTOR: u32 = 0x010c_4ab0;
const UPRIGHT_NORMAL: u32 = 0x010c_4aa8;
const DOUBLE_FIFTH: u32 = 0x0101_8a90;
/// `float` values written to a plane's `+0x28`: for layer-2 bodies of motion type 4 or 5
/// (0.577) and on flat ground (5.77).
const PLANE_SPEED_MOVING: u32 = 0x010a_5898;
const PLANE_SPEED_FLAT: u32 = 0x010c_4a98;
/// The support probe's two offsets (function statics built on first use from the zero
/// float and the floats at `010c4aa0` (36.0) and `010c4a9c` (54.0), guard bits at
/// `01267c10`), its best height (`01267bb0`, reset from `01015f5c`) and the body that
/// gave it (`01267bb4`).
const PROBE_GUARD: u32 = 0x0126_7c10;
const PROBE_RAISE: u32 = 0x0126_7c00;
const PROBE_DROP: u32 = 0x0126_7bf0;
const PROBE_RAISE_Z: u32 = 0x010c_4aa0;
const PROBE_DROP_Z: u32 = 0x010c_4a9c;
const BEST_SUPPORT_HEIGHT: u32 = 0x0126_7bb0;
const BEST_SUPPORT_RESET: u32 = 0x0101_5f5c;
const BEST_SUPPORT_BODY: u32 = 0x0126_7bb4;

type Ctl = BhkCharacterController;

/// A `float` as `FLD dword` loads it.
fn fld(value: f32) -> f64 {
    x87_load32(value.to_bits())
}

/// An x87 value as `FSTP dword` stores it (rounded as the thread's control word says).
fn fstp(value: f64) -> f32 {
    f32::from_bits(x87_store32(value))
}

/// The product of two `float`s, stored: `FLD`, `FMUL`, `FSTP dword`.
fn fmul(a: f32, b: f32) -> f32 {
    fstp(x87_mul(fld(a), fld(b)))
}

/// `0 < v` (false for NaN), as the `FCOM`/`TEST AH,5` pairs test it.
fn is_positive(v: f32) -> bool {
    0.0 < v
}

/// `x2*x2 + (x1*x1 + x0*x0)` in single precision, the `MULPS`/`SHUFPS`/`ADDSS` sum.
fn sum_of_squares3(v: [f32; 4]) -> f32 {
    v[2] * v[2] + (v[1] * v[1] + v[0] * v[0])
}

/// The `RSQRTSS` estimate refined once, with the `CMPEQSS`/`ANDNPS` zero guard:
/// `(half * r) * (three - (sum * r) * r)`, `+0.0` when `sum == zero`.
fn inverse_length(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// The listener `this` of a callback back to its controller.
fn controller_of(listener: Ptr) -> Ptr<Ctl> {
    Ptr::new(listener.addr().wrapping_sub(LISTENER))
}

fn copy_zero(e: &mut Engine, dst: u32, words: u32) {
    for i in 0..words {
        e.mem.set_u32(dst + 4 * i, 0);
    }
}

// Typed from 00c6d4d0
/// `bhkCharacterController::SetVelocityModifier`: the scaled velocity over `time`, unless the
/// running modifier is faster. JIP LN NVSE's hook at `0xC6D4E4` can answer instead.
pub fn bhk_character_controller_set_velocity_modifier(
    e: &mut Engine,
    this: Ptr<Ctl>,
    velocity: Ptr,
    time: f32,
) {
    if e.hook_users(engine_core::extend::Hook::ApplyActorVelocity) != 0
        && e.site(0x00c6_d4e4, &[this.addr()]).is_some()
    {
        return;
    }
    let scale = e.global::<f32>(INVERSE_SCALE);
    let v = load4(e, velocity.addr());
    let scaled = [fmul(v[0], scale), fmul(v[1], scale), fmul(scale, v[2]), 0.0];
    let inverse = fstp(x87_div(1.0, fld(time)));
    let modifier = scaled.map(|lane| inverse * lane);
    let new_length = sum_of_squares3(modifier);
    let old_length = sum_of_squares3(load4(e, this.addr() + Ctl::VelocityMod.off));
    if old_length < new_length {
        e.set(this, Ctl::fVelocityTime, x87_quiet(time));
        store4(e, this.addr() + Ctl::VelocityMod.off, modifier);
    }
}

/// The phantom's Havok object (`spShapePhantom + 8`), or 0 without a phantom.
fn phantom_object(e: &Engine, this: Ptr<Ctl>) -> u32 {
    let phantom = e.get(this, Ctl::spShapePhantom);
    if phantom != 0 {
        e.mem.u32(phantom + 8)
    } else {
        0
    }
}

/// The owner of an `hkpCollidable` (`collidable + (signed byte +0x10)`) when its type byte
/// (`+0x18`) is `kind`, else 0.
fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        let offset = e.mem.u8(collidable + 0x10) as i8 as i32 as u32;
        offset.wrapping_add(collidable)
    } else {
        0
    }
}

/// Releases an `hkRefPtr` member at `slot` and clears it (`00c6cca0`'s body).
fn release_ref_slot(e: &mut Engine, slot: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_cca0,
        crate::havok::character_controller::fn_00c6cca0(e, crate::word_as(Ptr::<()>::new(slot)))
    );
}

/// `inverse_length` with the game's zero, half and three constants, applied to all four
/// lanes of `v` (the `MULPS` by the broadcast factor).
fn normalized(e: &Engine, v: [f32; 4]) -> [f32; 4] {
    let zero = f32::from_bits(e.global::<u32>(FLOAT_ZERO));
    let half: f32 = e.global(FLOAT_HALF);
    let three: f32 = e.global(FLOAT_THREE);
    let inverse = inverse_length(sum_of_squares3(v), zero, half, three);
    v.map(|lane| inverse * lane)
}

/// `(0, 0, 1, 0)` from the zero and one float constants' bits (the `UNPCKLPS` build).
fn up_vector(e: &Engine) -> [f32; 4] {
    let zero = f32::from_bits(e.global::<u32>(FLOAT_ZERO));
    let one = f32::from_bits(e.global::<u32>(FLOAT_ONE));
    [zero, zero, one, zero]
}

/// Frame slots of `00c711d0` (from its `ESP` after the prologue).
mod constraint_frame {
    /// The contact normal's z (`+0x34`; 1 for the mass and layer-10 cases), the impact
    /// item pointer (`+0x38`, also the layer), the impact vector (`+0x50`).
    pub const NORMAL_Z: u32 = 0x34;
    pub const IMPACT_ITEM: u32 = 0x38;
    /// The `hkArray` copy of the phantom's overlapping collidables.
    pub const OVERLAPS: u32 = 0x44;
    pub const IMPACT: u32 = 0x50;
    pub const RADIUS: u32 = 0x5c;
    pub const FOOT_DISTANCE: u32 = 0x60;
    pub const HIT_BOOL: u32 = 0x6f;
    pub const VELOCITY: u32 = 0x88;
    pub const MOTION: u32 = 0xb0;
    pub const ZERO: u32 = 0xb4;
    pub const SCRATCH: u32 = 0xc4;
    pub const NORMAL: u32 = 0xd4;
    pub const POSITION: u32 = 0xe4;
    pub const FROM: u32 = 0xf4;
    pub const TO: u32 = 0x104;
    pub const FOOT_0: u32 = 0x114;
    pub const FOOT_1: u32 = 0x124;
    pub const RAY_INPUT: u32 = 0x134;
    pub const RAY_OUTPUT: u32 = 0x164;
    pub const COLLECTOR: u32 = 0x1b4;
    pub const SIZE: u32 = 0x240;
}

// Typed from 00c711d0
/// The proxy listener's `processConstraintsCallback`: finds what supports the character among the
/// contacts, tilts or drops planes by layer, and notes heavy impacts. The plane count and the
/// contact's point are read again after the calls.
pub fn fn_00c711d0(e: &mut Engine, this: Ptr, _unused_1: u32, manifold: u32, input: u32) {
    let controller = controller_of(this);
    e.with_stack(constraint_frame::SIZE, |e, frame| {
        process_constraints(e, controller, manifold, input, frame.addr());
    });
}

fn process_constraints(e: &mut Engine, ctl: Ptr<Ctl>, manifold: u32, input: u32, f: u32) {
    use constraint_frame as slot;
    let me = ctl.addr();
    let (word, saved) = enter_scope(e);
    let unset = x87_quiet_bits(e.global::<u32>(SUPPORT_UNSET));
    let flags = e.get(ctl, Ctl::iFlags);
    e.set(ctl, Ctl::iFlags, flags & 0xffff_fffb);
    for lane in (0..4).rev() {
        e.mem.set_u32(me + Ctl::SupportHeight.off + 4 * lane, unset);
    }
    copy_zero(e, me + Ctl::hkSupportNorm.off, 4);
    copy_zero(e, f + slot::ZERO, 4);
    if (e.get(ctl, Ctl::iFlags) >> 16) & 1 != 0 {
        release_ref_slot(e, me + Ctl::spSupportBody.off);
    }
    e.mem.set_f32(f + slot::FOOT_DISTANCE, 0.0);
    e.set(ctl, Ctl::iSupportCount, 0);
    let mut tally = Tally::default();
    copy_words(e, me + Ctl::hkSupportNorm.off, me + Ctl::UpVec.off, 4);
    let flags = e.get(ctl, Ctl::iFlags);
    let feet = flags & 1 == 0 && (flags >> 5) & 1 == 0 && foot_capsules(e, ctl, f);
    let manifold_size = e.mem.i32(manifold + 4);
    let planes = e.mem.i32(input + 0x4c);
    let count = if planes < manifold_size {
        planes
    } else {
        manifold_size
    };
    let mut layer_two = false;
    let mut index = 0;
    while index < count {
        let plane = e
            .mem
            .u32(input + 0x48)
            .wrapping_add((index as u32).wrapping_mul(0x40));
        let offset = (index as u32).wrapping_mul(0x70);
        let point = e.mem.u32(manifold).wrapping_add(offset);
        let collidable = e.mem.u32(point + 0x48);
        let body = collidable_owner(e, collidable, 1);
        let filter = e.mem.u32(collidable + 0x1c);
        let flags = e.get(ctl, Ctl::iFlags);
        if (flags >> 16) & 1 != 0
            && flags & 0x20_0000 != 0
            && typed_call!(
                crate::havok::FAMILY,
                0x00c6_def0,
                crate::havok::character_controller::fn_00c6def0(e, crate::word_as(body))
            )
            .into_ret()
            .bool()
            && body != 0
        {
            let reference = e.mem.u32(body + 0xc);
            if reference != 0 {
                record_impact(e, ctl, f, point, reference);
            }
        }
        let layer = filter & 0x7f;
        layer_two |= layer == 2;
        let mut slide = (!(e.get(ctl, Ctl::iFlags) >> 11)) & 1 != 0;
        let normal_z = x87_quiet(e.mem.f32(point + 0x18));
        e.mem.set_f32(f + slot::NORMAL_Z, normal_z);
        e.mem.set_u32(f + slot::IMPACT_ITEM, layer);
        if body != 0 {
            let upright: f64 = e.global(UPRIGHT_NORMAL);
            if normal_z as f64 > upright
                && e.mem.u8(body + 0xe8) == 4
                && e.global::<u32>(BEST_SUPPORT_BODY) == 0
            {
                probe_support_bodies(e, ctl, f, point);
            }
        }
        copy_words(e, f + slot::NORMAL, plane, 4);
        if body == 0 {
            adjust_plane_without_body(e, ctl, f, point, plane, layer);
            index += 1;
            continue;
        }
        match layer {
            2 if matches!(e.mem.u8(body + 0xe8), 4 | 5) => {
                let speed = x87_quiet_bits(e.global::<u32>(PLANE_SPEED_MOVING));
                e.mem.set_u32(plane + 0x28, speed);
            }
            2 | 10 => {
                if (e.get(ctl, Ctl::iFlags) >> 16) & 1 == 0 {
                    e.mem.set_f32(f + slot::NORMAL_Z, 1.0);
                    e.mem.set_f32(plane + 0x2c, 0.0);
                    let motion = u32::from(e.mem.u8(body + 0xe8));
                    e.mem.set_u32(f + slot::MOTION, motion);
                    let up = up_vector(e);
                    store4(e, f + slot::NORMAL, up);
                    if typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_cce0,
                        crate::havok::methods::bhkrigidbody_get_limit(
                            e,
                            crate::word_as(f + slot::MOTION)
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        copy_words(e, plane + 0x10, f + slot::ZERO, 4);
                    }
                }
                slide = false;
            }
            4..=6 => {
                if (e.get(ctl, Ctl::iFlags) >> 16) & 1 == 0 {
                    let mass = e.call(GET_MASS, &args![body + 0xe0]).f32();
                    let limit: f32 = e.global(MAX_PUSH_MASS);
                    if limit > mass {
                        copy_words(e, plane + 0x10, f + slot::ZERO, 4);
                    }
                    e.mem.set_f32(f + slot::NORMAL_Z, 1.0);
                    let up = up_vector(e);
                    store4(e, f + slot::NORMAL, up);
                }
                slide = false;
            }
            _ => {
                if feet && (e.get(ctl, Ctl::iFlags) >> 5) & 1 == 0 {
                    let p = load4(e, point);
                    let limit = e.mem.f32(f + slot::FOOT_DISTANCE);
                    let near = |e: &Engine, foot: u32| {
                        let at = load4(e, f + foot);
                        let d: [f32; 4] = std::array::from_fn(|lane| p[lane] - at[lane]);
                        sum_of_squares3(d) < limit
                    };
                    if near(e, slot::FOOT_0) || near(e, slot::FOOT_1) {
                        let flags = e.get(ctl, Ctl::iFlags);
                        e.set(ctl, Ctl::iFlags, flags | 0x20);
                    }
                }
            }
        }
        let contact = Contact {
            point,
            plane,
            body,
            input,
            manifold,
            offset,
        };
        decide_support(e, ctl, f, &contact, slide, &mut tally);
        index += 1;
    }
    let flags = e.get(ctl, Ctl::iFlags);
    let flags = if count > 0 && layer_two {
        flags | 0x2000_0000
    } else {
        flags & 0xdfff_ffff
    };
    e.set(ctl, Ctl::iFlags, flags);
    let all = e.get(ctl, Ctl::iSupportCount) == tally.steady;
    e.set(ctl, Ctl::bAllSurfacesStopped, u8::from(all));
    let norm = load4(e, me + Ctl::hkSupportNorm.off);
    store4(e, f + slot::SCRATCH, norm);
    let sum = sum_of_squares3(norm);
    if sum != 0.0 {
        let root = fstp(
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6040,
                crate::crt::math::ci_sqrt(e, fld(sum))
            )
            .into_ret()
            .f64(),
        );
        let inverse = fstp(x87_div(1.0, fld(root)));
        store4(
            e,
            me + Ctl::hkSupportNorm.off,
            norm.map(|lane| inverse * lane),
        );
    }
    e.mem.set_u32(word, saved);
}

/// The two foot points of a three-part list shape whose second and third children are
/// capsules (shape type 5) in `spShapes[0]`, transformed by the phantom (`00c6d620`), and
/// the squared distance limit `(radius * 0.333)^2` of the third. False when any of that is
/// missing.
fn foot_capsules(e: &mut Engine, ctl: Ptr<Ctl>, f: u32) -> bool {
    use constraint_frame as slot;
    let phantom = e.get(ctl, Ctl::spShapePhantom);
    if phantom == 0 {
        return false;
    }
    let hk = e.mem.u32(phantom + 8);
    let shape = e.get(ctl, Ctl::spShapes);
    if hk == 0 || shape == 0 {
        return false;
    }
    let list = e.mem.u32(shape + 8);
    if list == 0 || e.mem.u32(list + 0xc) != 9 {
        return false;
    }
    if e.vcall(list + 0x10, 4, &args![]).u32() != 3 {
        return false;
    }
    let first = e.mem.u32(e.mem.u32(list + 0x18) + 0x10);
    if first == 0 || e.mem.u32(first + 0xc) != 5 {
        return false;
    }
    let transform = hk + 0xb0;
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_d620,
        crate::havok::character_controller::fn_00c6d620(
            e,
            crate::word_as(Ptr::<()>::new(first)),
            crate::word_as(transform),
            crate::word_as(f + slot::FOOT_0)
        )
    );
    let second = e.mem.u32(e.mem.u32(list + 0x18) + 0x20);
    if second == 0 || e.mem.u32(second + 0xc) != 5 {
        return false;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_d620,
        crate::havok::character_controller::fn_00c6d620(
            e,
            crate::word_as(Ptr::<()>::new(second)),
            crate::word_as(transform),
            crate::word_as(f + slot::FOOT_1)
        )
    );
    let radius = x87_quiet(e.mem.f32(second + 0x10));
    e.mem.set_f32(f + slot::RADIUS, radius);
    let factor: f64 = e.global(FOOT_RADIUS_FACTOR);
    let scaled = fstp(x87_mul(fld(radius), factor));
    e.mem.set_f32(f + slot::FOOT_DISTANCE, fmul(scaled, scaled));
    true
}

/// A `DamageImpactData` for a contact with the body whose `+0xC` is `reference`: the
/// body's velocity (`reference + 8`'s `+0x1B0`, copied by `00458620`) less its part along
/// the proxy's own velocity (when that part is positive); when the rest is not zero, a
/// 0x28-byte item (`00c6d9f0`) holds the reference, the contact point and normal and that
/// velocity and is appended to `DamageImpacts` (`00cbc7b0`).
fn record_impact(e: &mut Engine, ctl: Ptr<Ctl>, f: u32, point: u32, reference: u32) {
    use constraint_frame as slot;
    let me = ctl.addr();
    let source = e.mem.u32(reference + 8);
    let source = if source != 0 {
        source + 0x1b0
    } else {
        ZERO_VECTOR
    };
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(f + slot::IMPACT),
            crate::word_as(source)
        )
    );
    let squared = |e: &Engine| {
        let [x, y, z] = [0, 4, 8].map(|o| fld(e.mem.f32(f + slot::IMPACT + o)));
        fstp(x87_add(
            x87_mul(z, z),
            x87_add(x87_mul(x, x), x87_mul(y, y)),
        ))
    };
    let mut length = squared(e);
    if !is_positive(length) {
        return;
    }
    copy_zero(e, f + slot::VELOCITY, 3);
    let proxy = e.get(ctl, Ctl::phkObject);
    if proxy != 0 {
        e.call(UN_MARK_READ, &args![me]);
        let velocity = typed_call!(
            crate::havok::FAMILY,
            0x00ca_c950,
            crate::havok::methods::hkp_character_proxy_get_linear_velocity(
                e,
                crate::word_as(proxy)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(f + slot::VELOCITY),
                crate::word_as(velocity)
            )
        );
        e.call(UN_MARK_READ, &args![me]);
    }
    let [vx, vy, vz] = [0, 4, 8].map(|o| fld(e.mem.f32(f + slot::IMPACT + o)));
    let [wx, wy, wz] = [0, 4, 8].map(|o| fld(e.mem.f32(f + slot::VELOCITY + o)));
    let dot = fld(fstp(x87_add(
        x87_add(x87_mul(wx, vx), x87_mul(wy, vy)),
        x87_mul(wz, vz),
    )));
    let a = fld(fstp(x87_mul(dot, vx)));
    let b = fld(fstp(x87_mul(dot, vy)));
    let c = fld(fstp(x87_mul(dot, vz)));
    let inverse = fld(fstp(x87_div(1.0, fld(length))));
    let px = fld(fstp(x87_mul(a, inverse)));
    let py = fld(fstp(x87_mul(b, inverse)));
    let pz = fld(fstp(x87_mul(inverse, c)));
    let along = fstp(x87_add(
        x87_add(x87_mul(py, vy), x87_mul(px, vx)),
        x87_mul(pz, vz),
    ));
    if 0.0 < along {
        e.mem.set_f32(f + slot::IMPACT, fstp(x87_sub(vx, px)));
        e.mem.set_f32(f + slot::IMPACT + 4, fstp(x87_sub(vy, py)));
        e.mem.set_f32(f + slot::IMPACT + 8, fstp(x87_sub(vz, pz)));
        length = squared(e);
    }
    if !is_positive(length) {
        return;
    }
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x28u32])
        .u32();
    let item = if block != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d9f0,
            crate::havok::character_controller::fn_00c6d9f0(
                e,
                crate::word_as(Ptr::<()>::new(block))
            )
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(f + slot::IMPACT_ITEM, item);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(item), crate::word_as(reference))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(item.wrapping_add(4)),
            crate::word_as(point)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(
            e,
            crate::word_as(item.wrapping_add(0x10)),
            crate::word_as(point + 0x10)
        )
    );
    copy_words(e, item.wrapping_add(0x1c), f + slot::IMPACT, 3);
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_c7b0,
        crate::havok::shape_resources::copy_non_null_word(
            e,
            crate::word_as(me + Ctl::DamageImpacts.off),
            crate::word_as(f + slot::IMPACT_ITEM)
        )
    );
}

/// The support probe (`00c716e9`): when the position raised by `fStepHeight` is not below
/// the contact, a ray from the contact plus the first probe offset down by the second is
/// cast against every overlapping collidable of the phantom whose owner (type 1) has
/// motion type 4, in its local space; a hit (fraction below 1) sets `eSupportLayer` and,
/// when the hit's material (last shape key: `00c7ffd0`'s `+0x10`, unless the layer is
/// 0x11; no key: the shape's Havok object's `+0x10`) is 0xF, keeps the highest hit height
/// and its body in the statics. An `hkpClosestRayHitCollector` is set up on the stack and
/// never used.
fn probe_support_bodies(e: &mut Engine, ctl: Ptr<Ctl>, f: u32, point: u32) {
    use constraint_frame as slot;
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_e300,
        crate::havok::character_controller::bhk_character_controller_get_position_ov2(
            e,
            crate::word_as(ctl),
            crate::word_as(Ptr::<()>::new(f + slot::POSITION))
        )
    );
    let raised = fstp(x87_add(
        fld(e.get(ctl, Ctl::fStepHeight)),
        fld(e.mem.f32(f + slot::POSITION + 8)),
    ));
    e.mem.set_f32(f + slot::POSITION + 8, raised);
    let contact_z = e.mem.f32(point + 8);
    let above = raised >= contact_z;
    if !above {
        return;
    }
    let collector = f + slot::COLLECTOR;
    e.mem.set_f32(collector + 0x20, 1.0);
    e.mem.set_f32(collector + 4, 1.0);
    e.mem.set_u32(collector, VTABLE_CLOSEST_RAY_HIT_COLLECTOR);
    e.mem.set_u32(collector + 0x60, 0);
    e.mem.set_u32(collector + 0x24, u32::MAX);
    e.mem.set_u32(collector + 0x50, 0);
    e.mem.set_u32(collector + 0x30, u32::MAX);
    let array = f + slot::OVERLAPS;
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let phantom = e.mem.u32(e.get(ctl, Ctl::spShapePhantom) + 8);
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
    .into_ret()
    .u32();
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(phantom + 0x164);
    let size = e.mem.i32(array + 4);
    let kept = if count > size { size } else { count };
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity * 2;
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted as u32),
                crate::word_as(4u32)
            )
        );
    }
    let source = e.mem.u32(phantom + 0x160);
    let data = e.mem.u32(array);
    for i in 0..count.max(0) as u32 {
        let value = e.mem.u32(source.wrapping_add(4 * i));
        let at = data.wrapping_add(4 * i);
        if i < kept.max(0) as u32 || at != 0 {
            e.mem.set_u32(at, value);
        }
    }
    e.mem.set_u32(array + 4, count as u32);
    let guard: u32 = e.global(PROBE_GUARD);
    let zero = e.global::<u32>(FLOAT_ZERO);
    if guard & 1 == 0 {
        e.set_global(PROBE_GUARD, guard | 1);
        let z = e.global::<u32>(PROBE_RAISE_Z);
        for (lane, bits) in [zero, zero, z, zero].into_iter().enumerate() {
            e.mem.set_u32(PROBE_RAISE + 4 * lane as u32, bits);
        }
    }
    let guard: u32 = e.global(PROBE_GUARD);
    if guard & 2 == 0 {
        e.set_global(PROBE_GUARD, guard | 2);
        let z = e.global::<u32>(PROBE_DROP_Z);
        for (lane, bits) in [zero, zero, z, zero].into_iter().enumerate() {
            e.mem.set_u32(PROBE_DROP + 4 * lane as u32, bits);
        }
    }
    let raise = load4(e, PROBE_RAISE);
    let drop = load4(e, PROBE_DROP);
    let reset = x87_quiet_bits(e.global::<u32>(BEST_SUPPORT_RESET));
    e.set_global(BEST_SUPPORT_HEIGHT, reset);
    let p = load4(e, point);
    let from: [f32; 4] = std::array::from_fn(|lane| p[lane] + raise[lane]);
    store4(e, f + slot::FROM, from);
    let to: [f32; 4] = std::array::from_fn(|lane| from[lane] - drop[lane]);
    store4(e, f + slot::TO, to);
    let mut j = 0;
    while j < e.mem.i32(array + 4) {
        let collidable = e.mem.u32(e.mem.u32(array).wrapping_add(4 * j as u32));
        let owner = collidable_owner(e, collidable, 1);
        if owner != 0 && e.mem.u8(owner + 0xe8) == 4 {
            probe_one_body(e, ctl, f, collidable, owner);
        }
        j += 1;
    }
    free_array_buffer(e, array, 4);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn probe_one_body(e: &mut Engine, ctl: Ptr<Ctl>, f: u32, collidable: u32, owner: u32) {
    use constraint_frame as slot;
    let input = f + slot::RAY_INPUT;
    let output = f + slot::RAY_OUTPUT;
    e.mem.set_u32(input + 0x20, 0);
    e.mem.set_f32(output + 0x10, 1.0);
    e.mem.set_u32(input + 0x24, 0);
    e.mem.set_u32(output + 0x40, 0);
    e.mem.set_u32(output + 0x14, u32::MAX);
    e.mem.set_u32(output + 0x20, u32::MAX);
    let transform = owner + 0xf0;
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(input),
            crate::word_as(transform),
            crate::word_as(f + slot::FROM)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_f690,
        crate::havok::vector_geometry::set_transformed_inverse_pos(
            e,
            crate::word_as(input + 0x10),
            crate::word_as(transform),
            crate::word_as(f + slot::TO)
        )
    );
    let shape = e.mem.u32(collidable);
    e.vcall(shape, 0x20, &args![f + slot::HIT_BOOL, input, output]);
    let fraction = e.mem.f32(output + 0x10);
    let hit = 1.0 > fraction;
    if !hit {
        return;
    }
    let layer = e.mem.u32(owner + 0x2c) & 0x7f;
    e.set(ctl, Ctl::eSupportLayer, layer);
    let mut key = u32::MAX;
    for slot_index in 0..8 {
        let candidate = e.mem.u32(output + 0x20 + 4 * slot_index);
        if candidate == u32::MAX {
            break;
        }
        key = candidate;
    }
    let material = if key == u32::MAX {
        let shape = e.mem.u32(collidable);
        if shape == 0 {
            return;
        }
        let hk = e.mem.u32(shape + 8);
        if hk == 0 {
            return;
        }
        e.mem.u32(hk + 0x10) & 0x1f
    } else {
        if layer == 0x11 {
            return;
        }
        let source = typed_call!(
            crate::havok::FAMILY,
            0x00c7_ffd0,
            crate::havok::world_queries::kind_payload(e, crate::word_as(collidable))
        )
        .into_ret()
        .u32();
        if source == 0 {
            return;
        }
        e.mem.u32(source + 0x10) & 0x1f
    };
    if material != 0xf {
        return;
    }
    let from_z = e.mem.f32(f + slot::FROM + 8);
    let to_z = e.mem.f32(f + slot::TO + 8);
    let height = from_z + (to_z - from_z) * fraction;
    let best: f32 = e.global(BEST_SUPPORT_HEIGHT);
    if best < height {
        e.set_global(BEST_SUPPORT_HEIGHT, x87_quiet(height));
        e.set_global(BEST_SUPPORT_BODY, owner);
    }
}

/// The plane changes for a contact without a type-1 body (`00c71e3e`): layers 12, 16,
/// 22, 23, 24 and 41 stop the plane (zero velocity at `+0x10`), layer 14 too with flag
/// bit 16; layer 30 (another character, through `00c6d900` on the type-2 owner) stops it
/// entirely when that controller has flag bit 27, else makes its normal horizontal and
/// normalises it (the CRT square root `00ec6040`) unless it is zero.
fn adjust_plane_without_body(
    e: &mut Engine,
    ctl: Ptr<Ctl>,
    f: u32,
    point: u32,
    plane: u32,
    layer: u32,
) {
    use constraint_frame as slot;
    match layer {
        12 | 16 | 22 | 23 | 24 | 41 => copy_words(e, plane + 0x10, f + slot::ZERO, 4),
        14 => {
            if (e.get(ctl, Ctl::iFlags) >> 16) & 1 != 0 {
                copy_words(e, plane + 0x10, f + slot::ZERO, 4);
            }
        }
        30 => {
            let owner = collidable_owner(e, e.mem.u32(point + 0x48), 2);
            let other = typed_call!(
                crate::havok::FAMILY,
                0x00c6_d900,
                crate::havok::character_controller::fn_00c6d900(e, crate::word_as(owner))
            )
            .into_ret()
            .u32();
            if e.mem.u32(other.wrapping_add(0x414)) & 0x0800_0000 != 0 {
                copy_words(e, plane, f + slot::ZERO, 4);
                copy_words(e, plane + 0x10, f + slot::ZERO, 4);
                return;
            }
            e.mem.set_f32(plane + 8, 0.0);
            let normal = load4(e, plane);
            store4(e, f + slot::SCRATCH, normal);
            let sum = sum_of_squares3(normal);
            if sum == 0.0 {
                return;
            }
            let root = fstp(
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6040,
                    crate::crt::math::ci_sqrt(e, fld(sum))
                )
                .into_ret()
                .f64(),
            );
            let inverse = fstp(x87_div(1.0, fld(root)));
            store4(e, plane, normal.map(|lane| inverse * lane));
        }
        _ => {}
    }
}

/// A contact of `00c711d0`: its point, plane, body, the solver input, and the manifold with
/// the point's offset in it (`00c6e980` gets the point read from the manifold again).
#[derive(Clone, Copy)]
struct Contact {
    point: u32,
    plane: u32,
    body: u32,
    input: u32,
    manifold: u32,
    offset: u32,
}

/// `00c711d0`'s counters: planes added (at most four), supports that stay supports, and
/// whether `hkSupportNorm` already holds a summed normal.
#[derive(Default)]
struct Tally {
    added: i32,
    steady: u32,
    summed: bool,
}

/// The support decision for a body contact (`00c71cc0`).
fn decide_support(
    e: &mut Engine,
    ctl: Ptr<Ctl>,
    f: u32,
    contact: &Contact,
    slide: bool,
    tally: &mut Tally,
) {
    use constraint_frame as slot;
    let me = ctl.addr();
    let Contact {
        point,
        plane,
        body,
        input,
        manifold,
        offset,
    } = *contact;
    let normal_z = e.mem.f32(f + slot::NORMAL_Z);
    let level = normal_z >= 0.0;
    if !level {
        return;
    }
    let mut support = true;
    let max_slope = e.get(ctl, Ctl::fMaxSlope);
    if max_slope > normal_z {
        if typed_call!(
            crate::havok::FAMILY,
            0x00c6_eb00,
            crate::havok::character_controller::bhk_character_controller_is_step(
                e,
                crate::word_as(ctl),
                crate::word_as(Ptr::<()>::new(point))
            )
        )
        .into_ret()
        .bool()
        {
            if e.get(ctl, Ctl::iFlags) & 0x1800 == 0 {
                e.mem.set_f32(plane + 0x2c, 0.0);
            }
            e.mem.set_f32(f + slot::NORMAL + 8, 1.0);
            let flags = e.get(ctl, Ctl::iFlags);
            e.set(ctl, Ctl::iFlags, flags | 0x404);
            let normal = normalized(e, load4(e, f + slot::NORMAL));
            store4(e, f + slot::NORMAL, normal);
            store4(e, plane, normal);
        } else {
            if slide || (e.get(ctl, Ctl::iFlags) >> 11) & 1 != 0 {
                let fifth: f64 = e.global(DOUBLE_FIFTH);
                if (normal_z as f64) < fifth {
                    support = false;
                }
            }
            if tally.added < 4 && slide {
                let count = e.mem.u32(input + 0x4c);
                let extra = e
                    .mem
                    .u32(input + 0x48)
                    .wrapping_add(count.wrapping_mul(0x40));
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_d670,
                    crate::havok::character_controller::fn_00c6d670(
                        e,
                        crate::word_as(Ptr::<()>::new(extra)),
                        crate::word_as(Ptr::<()>::new(plane))
                    )
                );
                copy_words(e, extra + 0x10, f + slot::ZERO, 4);
                e.mem.set_f32(extra + 8, 0.0);
                let normal = normalized(e, load4(e, extra));
                tally.added += 1;
                store4(e, extra, normal);
                let count = e.mem.u32(input + 0x4c);
                e.mem.set_u32(input + 0x4c, count.wrapping_add(1));
                if support {
                    tally.steady += 1;
                }
            }
        }
    } else {
        let flags = e.get(ctl, Ctl::iFlags);
        if (flags >> 16) & 1 == 0 && flags & 1 != 0 {
            let listener = me + LISTENER;
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_c890,
                crate::havok::character_listener::fn_00c6c890(
                    e,
                    crate::word_as(listener),
                    crate::word_as(listener + 0x1a0),
                    crate::word_as(point)
                )
            );
        }
        let flags = e.get(ctl, Ctl::iFlags) | 0x400;
        e.set(ctl, Ctl::iFlags, flags);
        if (flags >> 3) & 1 == 0 {
            let speed = x87_quiet_bits(e.global::<u32>(PLANE_SPEED_FLAT));
            e.mem.set_u32(plane + 0x28, speed);
        }
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x00ca_9600,
        crate::dispatch::lifecycle::get_field_10(e, crate::word_as(me + 0x3e0))
    )
    .into_ret()
    .u32()
        == 0
    {
        let scaled = fmul(e.get(ctl, Ctl::fSpeedPct), e.mem.f32(plane + 0x2c));
        e.mem.set_f32(plane + 0x2c, scaled);
    }
    if !support {
        return;
    }
    let flags = e.get(ctl, Ctl::iFlags);
    e.set(ctl, Ctl::iFlags, flags | 0x200);
    let supports = e.get(ctl, Ctl::iSupportCount);
    e.set(ctl, Ctl::iSupportCount, supports.wrapping_add(1));
    let item = e.mem.u32(manifold).wrapping_add(offset);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_e980,
        crate::havok::character_controller::fn_00c6e980(
            e,
            crate::word_as(ctl),
            crate::word_as(item)
        )
    );
    let normal = load4(e, f + slot::NORMAL);
    let total = if tally.summed {
        let sum = load4(e, me + Ctl::hkSupportNorm.off);
        std::array::from_fn(|lane| normal[lane] + sum[lane])
    } else {
        tally.summed = true;
        normal
    };
    store4(e, me + Ctl::hkSupportNorm.off, total);
    if (e.get(ctl, Ctl::iFlags) >> 16) & 1 != 0 {
        e.call(ADD_REFERENCE, &args![body]);
        let old = e.get(ctl, Ctl::spSupportBody);
        if old != 0 {
            e.call(REMOVE_REFERENCE, &args![old]);
        }
        e.set(ctl, Ctl::spSupportBody, body);
    }
}

/// `NiPointer` assignment as inlined: when `value` differs from the pointer at `slot`, the
/// old object is released, `value` stored and its count raised (`InterlockedIncrement`).
fn assign_ni_pointer(e: &mut Engine, slot: u32, value: u32) {
    let old = e.mem.u32(slot);
    if old == value {
        return;
    }
    if old != 0 {
        release_ni_object(e, old);
    }
    e.mem.set_u32(slot, value);
    if value != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![value + 4]);
    }
}

/// The inlined `hkArray` destructor of a stack cinfo: size 0, and the buffer
/// (`capacity * element` bytes) freed through the Havok allocator's slot 0x10 unless the
/// flags word is negative.
fn free_array_buffer(e: &mut Engine, array: u32, element: u32) {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
    .into_ret()
    .u32();
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.i32(array + 8);
    if capacity >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity as u32 & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

/// `hkArray` push-back of a word as inlined (`00c90940` makes room when full).
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
    .into_ret()
    .u32();
    let allocator = e.mem.u32(router + 0x10);
    if e.mem.u32(array + 4) == e.mem.u32(array + 8) & 0x3fff_ffff {
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

/// A capsule from a fresh 0x14-byte block (`00cab710` with the two vertices and the
/// radius's bits), or null when the allocation failed.
fn new_capsule(e: &mut Engine, first: u32, second: u32, radius: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_b710,
        crate::havok::capsule_shape::bhk_capsule_shape_constructor_with_points(
            e,
            crate::word_as(block),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(radius)
        )
    )
    .addr()
}

/// The Havok object (`+8`) of a shape, or 0 for a null shape.
fn hk_of(e: &Engine, shape: u32) -> u32 {
    if shape != 0 {
        e.mem.u32(shape + 8)
    } else {
        0
    }
}

/// The shared shape's copy into the controller at `0xC72EA3` (`00c663d0` with the static
/// `NiPointer` `01267be0`). JIP LN NVSE's O14 (`bSneakBoundingBoxFix`, `InitControllerShapeHook`)
/// gives the player and teammates a shape of its own (made once, with the frame's capsule
/// vertices, radius and step height, `00c70de0`) whose vertices its sneak test at `0x770B0E`
/// swaps: the seam is asked with the cinfo and the frame's capsule vertices `A` and `B`, the
/// radius and the step height (their bits), and an answer is the `NiPointer` to copy from. With the
/// word's switch bit clear: one load, none (the static one).
#[inline]
fn controller_shape_seam(e: &mut Engine, me: u32, info: u32, f: u32) -> Option<u32> {
    if e.jip_patches() & engine_core::extend::jip_patches::SNEAK_BOUNDING_BOX_FIX == 0 {
        return None;
    }
    let words = [
        info,
        f + frame::A,
        f + frame::B,
        e.mem.u32(f + frame::RADIUS),
        e.mem.u32(me + 0x470),
    ];
    e.site(0x00c7_2ea3, &words)
}

/// Slots of `00c72410`'s stack frame (offsets from its `ESP` after the prologue, which
/// this translation keeps so that the slot the exe reads uninitialised stays one).
mod frame {
    /// Twice the larger horizontal size (or the height); `fHeight` is it times the scale.
    pub const LENGTH: u32 = 0x1c;
    pub const TEMP: u32 = 0x20;
    pub const RADIUS: u32 = 0x24;
    pub const LONGER: u32 = 0x28;
    /// Capsule vertices: `A` (`+0x2C`), `B` (`+0x40`), `C` (`+0x88`), `D` (`+0x94`).
    pub const A: u32 = 0x2c;
    pub const PLUS_ONE: u32 = 0x38;
    pub const B: u32 = 0x40;
    /// The `bhkListShape` cinfo: a word, then two `hkArray`s of words.
    pub const LIST_INFO: u32 = 0x4c;
    pub const WIDTH: u32 = 0x70;
    pub const DEPTH: u32 = 0x74;
    pub const HEIGHT: u32 = 0x78;
    pub const CENTER: u32 = 0x7c;
    pub const C: u32 = 0x88;
    pub const D: u32 = 0x94;
    /// The collision box's cinfo (`0056e0b0`).
    pub const BOX_INFO: u32 = 0xa4;
    pub const SIZE: u32 = 0x110;
}

// Typed from 00c72410
/// Makes the controller's capsules from the cinfo's shape or bound, upright or lying. With a given
/// shape the half height is a stack word the game never sets.
pub fn fn_00c72410(e: &mut Engine, this: Ptr<Ctl>, info: u32) {
    e.with_stack(frame::SIZE, |e, frame| {
        build_shapes(e, this, info, frame.addr());
    });
}

fn build_shapes(e: &mut Engine, this: Ptr<Ctl>, info: u32, f: u32) {
    let me = this.addr();
    e.set(this, Ctl::eSizedShapeType, 2);
    let given = e.mem.u32(info + 0xa0);
    if given != 0 {
        assign_ni_pointer(e, me + Ctl::spShapes.off, given);
        let shape = typed_call!(
            crate::havok::FAMILY,
            0x00c6_d960,
            crate::havok::character_controller::bhk_character_controller_get_shape(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .u32();
        let hk = hk_of(e, shape);
        let radius = if hk != 0 {
            x87_quiet(e.mem.f32(hk + 0x10))
        } else {
            x87_quiet(e.global::<f32>(DEFAULT_RADIUS))
        };
        let scale: f32 = e.global(SCALE);
        e.mem.set_f32(f + frame::RADIUS, fmul(radius, scale));
        e.mem.set_f32(f + frame::LENGTH, 0.0);
    } else {
        measure_and_build(e, this, info, f);
    }
    let k: f32 = e.global(INVERSE_SCALE);
    let radius = e.mem.f32(f + frame::RADIUS);
    let half_height = e.mem.f32(f + frame::HEIGHT);
    let scaled = fmul(radius, k);
    e.set(this, Ctl::fRadius, scaled);
    e.set(this, Ctl::fDestRadius, scaled);
    let length = e.mem.f32(f + frame::LENGTH);
    e.set(this, Ctl::fHeight, fmul(k, length));
    let doubled = fstp(x87_add(fld(half_height), fld(half_height)));
    e.set(this, Ctl::fActorHeight, fmul(k, doubled));
    let kind = if e.mem.u32(info + 0xa0) != 0 {
        0
    } else {
        e.mem.i32(info + 0xb0)
    };
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0830,
        crate::havok::character_controller::bhk_character_controller_set_shape_type(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    );
    if e.mem.u8(info + 0x94) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
    }
    if e.mem.u8(info + 0x95) != 0 {
        build_collision_box(e, this, info, f);
    }
}

/// Width, depth and height, and the centre's x and y words (the default point's, or the
/// bound's centre scaled, which is also written to the frame's `C`).
fn measure(
    e: &mut Engine,
    this: Ptr<Ctl>,
    info: u32,
    f: u32,
    default: [u32; 2],
) -> ([f32; 3], [u32; 2]) {
    let object = e.mem.u32(info + 0x80);
    let fixed = e.mem.u8(info + 0x96) != 0;
    if object == 0 || fixed {
        let s = if fixed {
            1.0
        } else {
            x87_quiet(e.mem.f32(info + 0xac))
        };
        let w = fstp(x87_mul(e.global::<f64>(DEFAULT_WIDTH), fld(s)));
        let d = fstp(x87_mul(e.global::<f64>(DEFAULT_DEPTH), fld(s)));
        let h = fstp(x87_mul(fld(s), e.global::<f64>(DEFAULT_HEIGHT)));
        return ([w, d, h], default);
    }
    let bound = typed_call!(
        crate::scene::FAMILY,
        0x00c5_5170,
        crate::scene::bsbound::fn_00c55170(e, crate::word_as(object))
    )
    .into_ret()
    .u32();
    if bound == 0 {
        let vector = e.mem.u32(object + 0x20);
        let vector = if vector != 0 { vector } else { POINT_FALLBACK };
        let extent = x87_quiet(e.mem.f32(vector + 0xc));
        let depth: f64 = e.global(PROBE_DEPTH);
        let t = fstp(x87_mul(fld(e.mem.f32(info + 0xac)), depth));
        let sizes = if e.get(this, Ctl::iFlags) & 1 != 0 {
            [t, extent, t]
        } else {
            [t, t, extent]
        };
        return (sizes, default);
    }
    let s = x87_quiet(e.mem.f32(info + 0xac));
    let b = |e: &Engine, o: u32| e.mem.f32(bound + o);
    let w = fmul(s, b(e, 0x18));
    let d = fmul(b(e, 0x1c), s);
    let h = fmul(s, b(e, 0x20));
    let s = x87_quiet(e.mem.f32(info + 0xac));
    let center = [fmul(b(e, 0xc), s), fmul(b(e, 0x10), s), fmul(s, b(e, 0x14))];
    for (lane, value) in center.into_iter().enumerate() {
        e.mem.set_f32(f + frame::C + 4 * lane as u32, value);
    }
    ([w, d, h], [center[0].to_bits(), center[1].to_bits()])
}

/// The sizes, then the shapes, when `info` brings no shape (`00c7250c` on).
fn measure_and_build(e: &mut Engine, this: Ptr<Ctl>, info: u32, f: u32) {
    let me = this.addr();
    let x0 = e.global::<u32>(POINT_DEFAULT);
    let y0 = e.global::<u32>(POINT_DEFAULT + 4);
    let z0 = e.global::<u32>(POINT_DEFAULT + 8);
    let ([w, d, h], [cx, cy]) = measure(e, this, info, f, [x0, y0]);
    e.mem.set_f32(f + frame::WIDTH, w);
    e.mem.set_f32(f + frame::DEPTH, d);
    e.mem.set_f32(f + frame::HEIGHT, h);
    e.mem.set_u32(f + frame::CENTER, cx);
    e.mem.set_u32(f + frame::CENTER + 4, cy);
    e.mem.set_u32(f + frame::A, x0);
    e.mem.set_u32(f + frame::A + 4, y0);
    e.mem.set_u32(f + frame::A + 8, z0);
    let (w, d, h) = (x87_quiet(w), x87_quiet(d), x87_quiet(h));
    if h < w || d > h {
        let flags = e.get(this, Ctl::iFlags);
        e.set(this, Ctl::iFlags, flags | 1);
    }
    if e.get(this, Ctl::iFlags) & 1 == 0 {
        standing_capsule(e, this, f, [w, d, h], [x0, y0]);
    } else {
        lying_capsules(e, this, info, f, [w, d, h], [cx, cy]);
    }
    let k: f32 = e.global(INVERSE_SCALE);
    for lane in [0, 4] {
        let value = fmul(e.mem.f32(f + frame::CENTER + lane), k);
        e.mem.set_f32(me + Ctl::RotCenter.off + lane, value);
    }
    if e.get(this, Ctl::spShapes) != 0 {
        return;
    }
    let radius = e.mem.f32(f + frame::RADIUS);
    let z = e.mem.f32(f + frame::A + 8);
    let raised = fstp(x87_add(fld(z), fld(radius)));
    let scaled = fmul(raised, k);
    let extra = fld(e.mem.f32(info + 0x4c));
    let center = fstp(x87_add(fld(scaled), x87_add(extra, extra)));
    set_center(e, this, center);
    if 0.0 == e.mem.f32(info + 0x50) {
        e.mem.set_f32(info + 0x50, fmul(k, radius));
    }
    let radius_bits = x87_quiet_bits(e.mem.u32(f + frame::RADIUS));
    if e.get(this, Ctl::iFlags) & 1 != 0 {
        e.mem.set_u32(info + 0xb0, 0);
        let capsule = new_capsule(e, f + frame::A, f + frame::B, radius_bits);
        let index = if e.mem.u32(info + 0xa0) != 0 {
            0
        } else {
            e.mem.u32(info + 0xb0)
        };
        let slot = (me + Ctl::spShapes.off).wrapping_add(index.wrapping_mul(4));
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(capsule))
        );
        return;
    }
    let capsule = new_capsule(e, f + frame::A, f + frame::B, radius_bits);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(me + Ctl::spShapes.off),
            crate::word_as(capsule)
        )
    );
    let step = x87_quiet(e.get(this, Ctl::fStepHeight));
    let radius = x87_quiet(e.mem.f32(f + frame::RADIUS));
    let second = me + Ctl::spShapes.off + 4;
    if e.mem.u8(info + 0x96) != 0 {
        if e.global::<u32>(STATIC_NI_POINTER) == 0 {
            let shape = typed_call!(
                crate::havok::FAMILY,
                0x00c7_0de0,
                crate::havok::character_controller::fn_00c70de0(
                    e,
                    crate::word_as(Ptr::<()>::new(f + frame::A)),
                    crate::word_as(Ptr::<()>::new(f + frame::B)),
                    crate::word_as(radius),
                    crate::word_as(step)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(STATIC_NI_POINTER),
                    crate::word_as(shape)
                )
            );
        }
        let holder = controller_shape_seam(e, me, info, f).unwrap_or(STATIC_NI_POINTER);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(e, crate::word_as(second), crate::word_as(holder))
        );
    } else {
        let shape = typed_call!(
            crate::havok::FAMILY,
            0x00c7_0de0,
            crate::havok::character_controller::fn_00c70de0(
                e,
                crate::word_as(Ptr::<()>::new(f + frame::A)),
                crate::word_as(Ptr::<()>::new(f + frame::B)),
                crate::word_as(radius),
                crate::word_as(step)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(second), crate::word_as(shape))
        );
    }
}

/// `fCenter` = `center`; `RotCenter.z += center`.
fn set_center(e: &mut Engine, this: Ptr<Ctl>, center: f32) {
    e.set(this, Ctl::fCenter, center);
    let z = this.addr() + Ctl::RotCenter.off + 8;
    let raised = fstp(x87_add(fld(center), fld(e.mem.f32(z))));
    e.mem.set_f32(z, raised);
}

/// Without flag bit 0 (`00c72ce2`): the vertices `A` and `B` sit at `(x0, y0, ±z)` with
/// `z = (height - radius) + z0`, the radius is half of width plus depth, and
/// `fStepHeight` rises to `0.75 * radius` in Havok units when that is larger.
fn standing_capsule(
    e: &mut Engine,
    this: Ptr<Ctl>,
    f: u32,
    [w, d, h]: [f32; 3],
    [x0, y0]: [u32; 2],
) {
    e.mem
        .set_f32(f + frame::LENGTH, fstp(x87_add(fld(h), fld(h))));
    e.mem.set_u32(f + frame::B, x0);
    e.mem.set_u32(f + frame::B + 4, y0);
    let half: f64 = e.global(HALF);
    let radius = fstp(x87_mul(x87_add(fld(d), fld(w)), half));
    e.mem.set_f32(f + frame::RADIUS, radius);
    let z0 = e.mem.f32(f + frame::A + 8);
    let z = fstp(x87_add(x87_sub(fld(h), fld(radius)), fld(z0)));
    e.mem.set_f32(f + frame::A + 8, z);
    let minus_one: f64 = e.global(MINUS_ONE);
    e.mem
        .set_f32(f + frame::B + 8, fstp(x87_mul(fld(z), minus_one)));
    let three_quarters: f64 = e.global(THREE_QUARTERS);
    let quarter_less = fstp(x87_mul(three_quarters, fld(radius)));
    let k: f32 = e.global(INVERSE_SCALE);
    let step = fmul(quarter_less, k);
    e.mem.set_f32(f + frame::TEMP, step);
    if step > e.get(this, Ctl::fStepHeight) {
        e.set(this, Ctl::fStepHeight, step);
    }
}

/// With flag bit 0 (`00c72722`): the vertices lie along the longer of width and depth
/// (`A` at `longer - radius` past the centre, `B` mirrored), the radius is the smaller
/// of the other size and the height; when `0.75 *` the larger of those exceeds the radius,
/// three capsules make a `bhkListShape` in `spShapes`.
fn lying_capsules(
    e: &mut Engine,
    this: Ptr<Ctl>,
    info: u32,
    f: u32,
    [w, d, h]: [f32; 3],
    [cx, cy]: [u32; 2],
) {
    e.mem.set_u32(f + frame::A, cx);
    e.mem.set_u32(f + frame::A + 4, cy);
    e.mem.set_f32(f + frame::A + 8, 0.0);
    let two: f64 = e.global(TWO);
    let minus_one: f64 = e.global(MINUS_ONE);
    let along_x = w > d;
    let (along, other) = if along_x { (w, d) } else { (d, w) };
    e.mem
        .set_f32(f + frame::LENGTH, fstp(x87_mul(fld(along), two)));
    let (radius, longer) = if other < h { (other, h) } else { (h, other) };
    e.mem.set_f32(f + frame::RADIUS, radius);
    e.mem.set_f32(f + frame::LONGER, longer);
    let lane = if along_x { 0 } else { 4 };
    let base = f32::from_bits(if along_x { cx } else { cy });
    let end = fstp(x87_add(x87_sub(fld(along), fld(radius)), fld(base)));
    e.mem.set_f32(f + frame::A + lane, end);
    e.mem.set_u32(f + frame::B, cx);
    e.mem.set_u32(f + frame::B + 4, cy);
    e.mem
        .set_f32(f + frame::B + lane, fstp(x87_mul(fld(end), minus_one)));
    e.mem.set_f32(f + frame::B + 8, 0.0);
    let three_quarters: f64 = e.global(THREE_QUARTERS);
    let wide = x87_mul(three_quarters, fld(longer)) > fld(radius);
    if !wide {
        return;
    }
    let length = fstp(x87_sub(fld(longer), fld(radius)));
    e.mem.set_f32(f + frame::LONGER, length);
    let zero: f64 = e.global(DOUBLE_ZERO);
    let z = fstp(x87_add(
        x87_add(x87_mul(fld(length), two), fld(radius)),
        zero,
    ));
    e.mem.set_f32(f + frame::A + 8, z);
    e.mem.set_f32(f + frame::B + 8, z);
    let center = fstp(x87_mul(two, fld(e.mem.f32(info + 0x4c))));
    set_center(e, this, center);
    if 0.0 == e.mem.f32(info + 0x50) {
        let k: f32 = e.global(INVERSE_SCALE);
        e.mem.set_f32(info + 0x50, fmul(radius, k));
    }
    let list = f + frame::LIST_INFO;
    for (offset, word) in [0, 0, 0, 0x8000_0000, 0, 0, 0x8000_0000]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(list + 4 * offset as u32, word);
    }
    let radius_bits = x87_quiet_bits(e.mem.u32(f + frame::RADIUS));
    let first = new_capsule(e, f + frame::A, f + frame::B, radius_bits);
    // The middle capsule: `A` 8 lower in y, from `length + 1` down to `length - 1` in z.
    let length = x87_quiet(e.mem.f32(f + frame::LONGER));
    e.mem.set_f32(f + frame::A + 8, length);
    let ax = e.mem.u32(f + frame::A);
    e.mem.set_f32(f + frame::C + 8, length);
    let eight: f64 = e.global(EIGHT);
    let one: f64 = e.global(DOUBLE_ONE);
    let ay = fstp(x87_sub(fld(e.mem.f32(f + frame::A + 4)), eight));
    e.mem.set_u32(f + frame::C, ax);
    e.mem.set_f32(f + frame::A + 4, ay);
    e.mem.set_f32(f + frame::C + 4, ay);
    let plus_one = fstp(x87_add(fld(length), 1.0));
    e.mem.set_f32(f + frame::PLUS_ONE, plus_one);
    e.mem.set_f32(f + frame::A + 8, plus_one);
    let minus = fstp(x87_sub(fld(e.mem.f32(f + frame::C + 8)), 1.0));
    e.mem.set_f32(f + frame::C + 8, minus);
    let shorter = fstp(x87_sub(fld(e.mem.f32(f + frame::LONGER)), one));
    e.mem.set_f32(f + frame::TEMP, shorter);
    let second = new_block_capsule(e, f + frame::A, f + frame::C, shorter);
    // The third: `B` 8 higher in y.
    let length = x87_quiet(e.mem.f32(f + frame::LONGER));
    let bx = e.mem.u32(f + frame::B);
    e.mem.set_f32(f + frame::B + 8, length);
    e.mem.set_f32(f + frame::D + 8, length);
    let by = fstp(x87_add(fld(e.mem.f32(f + frame::B + 4)), eight));
    e.mem.set_u32(f + frame::D, bx);
    e.mem.set_f32(f + frame::B + 4, by);
    e.mem.set_f32(f + frame::D + 4, by);
    let plus_one = x87_quiet(e.mem.f32(f + frame::PLUS_ONE));
    e.mem.set_f32(f + frame::B + 8, plus_one);
    let minus = fstp(x87_sub(fld(e.mem.f32(f + frame::D + 8)), one));
    e.mem.set_f32(f + frame::D + 8, minus);
    let shorter = fstp(x87_sub(fld(e.mem.f32(f + frame::LONGER)), one));
    e.mem.set_f32(f + frame::TEMP, shorter);
    let third = new_block_capsule(e, f + frame::B, f + frame::D, shorter);
    for capsule in [first, second, third] {
        let hk = hk_of(e, capsule);
        push_word(e, list + 4, hk);
    }
    for _ in 0..3 {
        push_word(e, list + 0x10, 0);
    }
    e.mem.set_u32(info + 0xb0, 0);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
    )
    .into_ret()
    .u32();
    let shape = if block != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d290,
            crate::havok::character_controller::fn_00c6d290(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(list)
            )
        )
        .addr()
    } else {
        0
    };
    let index = if e.mem.u32(info + 0xa0) != 0 {
        0
    } else {
        e.mem.u32(info + 0xb0)
    };
    let slot = (this.addr() + Ctl::spShapes.off).wrapping_add(index.wrapping_mul(4));
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(shape))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_1120,
        crate::havok::character_controller::fn_00c71120(e, crate::word_as(Ptr::<()>::new(list)))
    );
}

/// A capsule whose radius argument is `radius` (computed before the allocation).
fn new_block_capsule(e: &mut Engine, first: u32, second: u32, radius: f32) -> u32 {
    new_capsule(e, first, second, radius.to_bits())
}

/// The collision box `00c72410` makes when `info + 0x95` is set: a cinfo (`0056e0b0`) with
/// the filter word `(info + 0x84) & !0x7F | 0x20` and an `hkpSphereShape` (0x20 bytes from
/// the Havok allocator, its `+4` half-word 0x20) whose radius is the `w` of the bound
/// object's `+0x20` vector when above 0, else 1, times the inverse scale; the box
/// (`00c6d1e0`, a 16-byte-aligned 0x30-byte `MemoryManager` block with the offset in the
/// byte before it) becomes `spCollisionBox`. Without a bound object the proxy's position
/// is read (between two `UnMarkRead` calls) and dropped.
fn build_collision_box(e: &mut Engine, this: Ptr<Ctl>, info: u32, f: u32) {
    let me = this.addr();
    let cinfo = f + frame::BOX_INFO;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_e0b0,
        crate::cell_refs::operations::tesobjectrefr_query_offset(e, crate::word_as(cinfo))
    );
    let filter = e.mem.u32(info + 0x84);
    let object = e.mem.u32(info + 0x80);
    e.mem.set_u32(cinfo, (filter & 0xffff_ff80) | 0x20);
    e.mem.set_u32(cinfo + 4, 0);
    let mut positive = false;
    if object != 0 {
        let vector = e.mem.u32(object + 0x20);
        let vector = if vector != 0 { vector } else { POINT_FALLBACK };
        copy_words(e, f + frame::D, vector, 4);
        let extent = x87_quiet(e.mem.f32(f + frame::D + 0xc));
        e.mem.set_f32(f + frame::LENGTH, extent);
        positive = 0.0 < extent;
    } else {
        let proxy = e.get(this, Ctl::phkObject);
        if proxy != 0 {
            e.call(UN_MARK_READ, &args![this]);
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_c910,
                crate::havok::methods::hkp_character_proxy_get_position(e, crate::word_as(proxy))
            );
            e.call(UN_MARK_READ, &args![this]);
        }
    }
    if !positive {
        e.mem.set_f32(f + frame::LENGTH, 1.0);
    }
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    )
    .into_ret()
    .u32();
    let allocator = e.mem.u32(router + 0x10);
    let sphere = e.vcall(allocator, 4, &args![0x20u32]).u32();
    e.mem.set_u16(sphere.wrapping_add(4), 0x20);
    let k: f32 = e.global(INVERSE_SCALE);
    let radius = fmul(e.mem.f32(f + frame::LENGTH), k);
    e.mem.set_f32(f + frame::TEMP, radius);
    let shape = typed_call!(
        crate::havok::FAMILY,
        0x00cd_8160,
        crate::havok::methods::hkp_sphere_shape_construct(
            e,
            crate::word_as(sphere),
            crate::word_as(radius.to_bits())
        )
    )
    .addr();
    e.mem.set_u32(cinfo + 4, shape);
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
        .u32();
    let offset = 0x10u8.wrapping_sub(block as u8 & 0xf);
    let block = block.wrapping_add(u32::from(offset));
    e.mem.set_u8(block.wrapping_sub(1), offset);
    let collision_box = typed_call!(
        crate::havok::FAMILY,
        0x00c6_d1e0,
        crate::havok::character_controller::fn_00c6d1e0(
            e,
            crate::word_as(Ptr::<()>::new(block)),
            crate::word_as(cinfo),
            crate::word_as(me)
        )
    )
    .addr();
    assign_ni_pointer(e, me + Ctl::spCollisionBox.off, collision_box);
    free_array_buffer(e, cinfo + 0xc, 8);
}

// Typed from 00c73ed0
/// `bhkCharacterController::Init`: the shapes, the phantom and the proxy from a cinfo, joined to
/// its world.
pub fn bhk_character_controller_init(e: &mut Engine, this: Ptr<Ctl>, info: u32) {
    let me = this.addr();
    let (word, saved) = enter_scope(e);
    let step = fmul(e.mem.f32(info + 0xac), e.mem.f32(info + 0xa8));
    e.set(this, Ctl::fStepHeight, step);
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_2410,
        crate::havok::character_controller_steps::fn_00c72410(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    if e.get(this, Ctl::spShapePhantom) == 0 {
        e.with_stack(0x70, |e, cinfo| {
            let cinfo = cinfo.addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e0b0,
                crate::cell_refs::operations::tesobjectrefr_query_offset(e, crate::word_as(cinfo))
            );
            let filter = e.mem.u32(info + 0x84);
            e.mem.set_u32(cinfo, filter);
            let shape = typed_call!(
                crate::havok::FAMILY,
                0x00c6_d960,
                crate::havok::character_controller::bhk_character_controller_get_shape(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            let hk = hk_of(e, shape);
            e.mem.set_u32(cinfo + 4, hk);
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x18u32))
            )
            .into_ret()
            .u32();
            let phantom = if block != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_d040,
                    crate::havok::character_controller::bhk_caching_shape_phantom_construct(
                        e,
                        crate::word_as(Ptr::<()>::new(block)),
                        crate::word_as(cinfo)
                    )
                )
                .addr()
            } else {
                0
            };
            assign_ni_pointer(e, me + Ctl::spShapePhantom.off, phantom);
            free_array_buffer(e, cinfo + 0xc, 8);
        });
    }
    let world = e.mem.u32(info + 0x88);
    if world != 0 {
        let phantom = e.get(this, Ctl::spShapePhantom);
        if phantom != 0 {
            e.vcall(phantom, 0x9c, &args![world]);
            let world = e.mem.u32(info + 0x88);
            let phantom = e.get(this, Ctl::spShapePhantom);
            set_phantom_debug_color(e, world, phantom);
            let world = e.mem.u32(info + 0x88);
            if e.mem.u8(world + 0x16) != 0 {
                e.vcall(me, 0xd0, &args![0u32]);
            }
        }
        let collision_box = e.get(this, Ctl::spCollisionBox);
        if collision_box != 0 {
            let world = e.mem.u32(info + 0x88);
            e.vcall(collision_box, 0x9c, &args![world]);
        }
    }
    let wanted = e.mem.u32(info + 0x9c);
    e.set(this, Ctl::eWantState, wanted);
    e.set(this, Ctl::fAcrobatics, x87_quiet(e.mem.f32(info + 0x8c)));
    e.set(this, Ctl::fGravity, x87_quiet(e.mem.f32(info + 0x90)));
    let priority = e.mem.u32(info + 0xb4);
    e.set(this, Ctl::iPriority, priority);
    let hk = phantom_object(e, this);
    e.mem.set_u32(info + 0x48, hk);
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_c300,
        crate::havok::character_proxy::bhk_character_proxy_init(
            e,
            crate::word_as(this),
            crate::word_as(info)
        )
    );
    let proxy = e.get(this, Ctl::phkObject);
    e.mem.set_u8(proxy.wrapping_add(0xb0), 1);
    let flags = e.get(this, Ctl::iFlags);
    let flags = if e.mem.u8(info + 0x97) != 0 {
        flags | 0x0200_0000
    } else {
        flags & 0xfdff_ffff
    };
    e.set(this, Ctl::iFlags, flags);
    let flags = if e.mem.u8(info + 0x98) != 0 {
        flags | 0x0400_0000
    } else {
        flags & 0xfbff_ffff
    };
    e.set(this, Ctl::iFlags, flags);
    let proxy = e.get(this, Ctl::phkObject);
    if proxy != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c110,
            crate::havok::bodies::un_mark_write(e, crate::word_as(this))
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_da30,
            crate::havok::components::hkp_character_proxy_add_character_proxy_listener(
                e,
                crate::word_as(proxy),
                crate::word_as(me + LISTENER)
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c110,
            crate::havok::bodies::un_mark_write(e, crate::word_as(this))
        );
    }
    e.mem.set_u32(word, saved);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_d4d0,
            bhk_character_controller_set_velocity_modifier(Ptr<Ctl>, Ptr, f32)
        ),
        entry!(0x00c7_11d0, fn_00c711d0(Ptr, u32, u32, u32)),
        entry!(0x00c7_2410, fn_00c72410(Ptr<Ctl>, u32)),
        entry!(0x00c7_3ed0, bhk_character_controller_init(Ptr<Ctl>, u32)),
    ]
}
