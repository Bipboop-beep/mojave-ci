//! `BSMain/bspsysmultitargetemitterctlr.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c5cc90
/// Resolve links for the multi-target emitter controller.
pub fn bs_psys_multi_target_emitter_ctlr_link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_c0e0,
        crate::particles::emitter_ctlr_ops::link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c5cea0
/// Return the emitter controller descriptor at 0x01203340.
pub fn fn_00c5cea0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_3340
}

crate::image! {
    /// `BSPSysMultiTargetEmitterCtlr` (Xbox PDB; 0x64 bytes, the size its
    /// `CreateObject` allocates): the fields its functions use. The
    /// `NiTimeController` / `NiPSysEmitterCtlr` fields sit at the Xbox PDB's
    /// offsets on PC.
    pub struct BSPSysMultiTargetEmitterCtlr / BSPSysMultiTargetEmitterCtlrImage: 0x64 {
0x0 reserved_0: [u8; 8],
0x08 m_uFlags: u16,
0xa reserved_a: [u8; 2],
0x0C m_fFrequency: u32,
0x10 m_fPhase: u32,
0x14 reserved_14: [u8; 4],
0x18 m_fHiKeyTime: u32,
0x1C m_fStartTime: u32,
0x20 m_fLastTime: u32,
0x24 m_fWeightedLastTime: u32,
0x28 m_fScaledTime: u32,
0x2C m_pkTarget: u32,
0x30 reserved_30: [u8; 12],
0x3C m_pkModifier: u32,
0x40 reserved_40: [u8; 8],
0x48 m_fLastScaledTime: u32,
0x4c reserved_4c: [u8; 4],
0x50 m_kParticleAges: u32,
0x54 reserved_54: [u8; 4],
0x58 m_kParticleAgesUsed: u32,
0x5C pMasterParticleSystem: u32,
0x60 usMaxFullEmitters: u16,
0x62 reserved_62: [u8; 2],
}
}

/// The vtable of `BSPSysMultiTargetEmitterCtlr` (RTTI
/// `.?AVBSPSysMultiTargetEmitterCtlr@@`).
const VTABLE: u32 = 0x010c_2d54;
/// `NiStream::ResolveLinkID` (`00a64620`, engine map; `thiscall`).
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
/// The `float` `FLT_MAX` (`7f7fffff`) at `010c2d4c`; its negation marks an
/// unset time.
const FLOAT_MAX: u32 = 0x010c_2d4c;
/// `0.0` (`double`).
const DOUBLE_ZERO: u32 = 0x0101_2060;
/// The 16-bit cap on particles emitted per target (`011afa9c`).
const MAX_PER_TARGET: u32 = 0x011a_fa9c;

// Typed from 00c5c400
/// Initialize the base emitter controller and multi-target fields.
pub fn fn_00c5c400(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_c390,
        crate::particles::emitter_ctlr_ops::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem, 0);
    e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, 0);
    this
}

// Typed from 00c5c440
/// Tear down the multi-target controller's owned state.
pub fn fn_00c5c440(e: &mut Engine, this: Ptr<BSPSysMultiTargetEmitterCtlr>) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.set(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem, 0);
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_c300,
        crate::particles::emitter_ctlr_ops::destruct(e, crate::word_as(this))
    );
}

/// `FLD dword` of a field.
fn load(e: &Engine, address: u32) -> f64 {
    x87_load32(e.mem.u32(address))
}

/// The negated `FLT_MAX` (`FLD`, `FCHS`).
fn unset_time(e: &Engine) -> f64 {
    -load(e, FLOAT_MAX)
}

// Typed from 00c5c470
/// Update active emitters at the supplied time.
pub fn bs_psys_multi_target_emitter_ctlr_update(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    time: Ptr,
) {
    type C = BSPSysMultiTargetEmitterCtlr;
    let base = this.addr();
    let time = time.addr();
    let master = e.get(this, C::pMasterParticleSystem);
    // BSMasterParticleSystem::usActiveEmitterObjCount (+0xB8).
    if e.mem.u16(master + 0xb8) == 0 {
        let now = x87_quiet_bits(e.mem.u32(time));
        e.set(this, C::m_fLastTime, now);
        return;
    }
    // FCOMPP of the time against m_fLastTime, TEST AH,5 / JP.
    if load(e, base + 0x20) > load(e, time) {
        let unset = x87_store32(unset_time(e));
        e.set(this, C::m_fLastScaledTime, unset);
    }
    if e.get(this, C::m_pkTarget) == 0 || e.get(this, C::m_pkModifier) == 0 {
        return;
    }
    if e.get(this, C::m_uFlags) & 8 == 0 {
        return;
    }
    // FUCOMPP, TEST AH,0x44 / JP: an equal time needs flag 0x80.
    if load(e, base + 0x20) == load(e, time) && e.get(this, C::m_uFlags) & 0x80 == 0 {
        return;
    }
    if unset_time(e) == load(e, base + 0x1c) {
        let now = x87_quiet_bits(e.mem.u32(time));
        e.set(this, C::m_fStartTime, now);
    }
    let elapsed = if unset_time(e) == load(e, base + 0x20) {
        x87_store32(0.0)
    } else {
        x87_store32(x87_sub(load(e, time), x87_m32(e.mem.u32(base + 0x20))))
    };
    let weighted = x87_mul(x87_load32(elapsed), x87_m32(e.mem.u32(base + 0xc)));
    let weighted = x87_add(weighted, x87_m32(e.mem.u32(base + 0x24)));
    e.set(this, C::m_fWeightedLastTime, x87_store32(weighted));
    let scaled = x87_add(load(e, base + 0x24), x87_m32(e.mem.u32(base + 0x10)));
    e.set(this, C::m_fScaledTime, x87_store32(scaled));
    let now = x87_quiet_bits(e.mem.u32(time));
    e.set(this, C::m_fLastTime, now);
    let span = x87_quiet_bits(e.get(this, C::m_fHiKeyTime));
    if x87_load32(span) == e.global::<f64>(DOUBLE_ZERO) {
        e.set(this, C::m_fScaledTime, x87_store32(0.0));
    } else {
        let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
        let wrapped = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_9130, crate::crt::crt_d::fmod(e,x87_load32(scaled),x87_load32(span)); registers x87_load32(scaled), x87_load32(span))
            .f64();
        let wrapped = x87_quiet_bits(x87_store32(wrapped));
        e.set(this, C::m_fScaledTime, wrapped);
        // FCOMP with 0.0, TEST AH,5 / JP: only a negative value moves up.
        if load(e, base + 0x28) < e.global::<f64>(DOUBLE_ZERO) {
            let up = x87_add(load(e, base + 0x28), x87_m32(span));
            e.set(this, C::m_fScaledTime, x87_store32(up));
        }
    }
    if unset_time(e) == load(e, base + 0x48) {
        // FCOMP with 0.0, TEST AH,0x41 / JNZ.
        if load(e, base + 0x28) > e.global::<f64>(DOUBLE_ZERO) {
            e.set(this, C::m_fLastScaledTime, x87_store32(0.0));
        } else {
            let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
            e.set(this, C::m_fLastScaledTime, scaled);
            return;
        }
    }
    let interpolator = engine_core::typed_call!(crate::particles::FAMILY, 0x0063_9b60, crate::particles::emitter_ctlr::birth_rate_interpolator(e,crate::word_as(this)); registers this).u32();
    let target = e.get(this, C::m_pkTarget);
    let age = x87_quiet_bits(e.mem.u32(target + 0xd4));
    let mut wrapped = false;
    // FCOMPP of m_fLastScaledTime against m_fScaledTime.
    let delta = if load(e, base + 0x28) > load(e, base + 0x48) {
        x87_store32(x87_sub(
            load(e, base + 0x28),
            x87_m32(e.mem.u32(base + 0x48)),
        ))
    } else {
        let back = x87_sub(load(e, base + 0x18), x87_m32(e.mem.u32(base + 0x48)));
        let sum = x87_store32(x87_add(back, x87_m32(e.mem.u32(base + 0x28))));
        wrapped = true;
        sum
    };
    if interpolator != 0 {
        e.with_stack(4, |e, rate| {
            let target = e.get(this, C::m_pkTarget);
            let found = e
                .vcall(interpolator, 0x9c, &args![x87_store32(0.0), target, rate])
                .bool();
            if found {
                let end = if wrapped {
                    x87_quiet_bits(e.get(this, C::m_fHiKeyTime))
                } else {
                    x87_quiet_bits(e.get(this, C::m_fScaledTime))
                };
                let rate = x87_quiet_bits(e.mem.u32(rate.addr()));
                let span = x87_quiet_bits(e.get(this, C::m_fHiKeyTime));
                let last = x87_quiet_bits(e.get(this, C::m_fLastScaledTime));
                let now = x87_store32(x87_add(x87_load32(age), x87_m32(delta)));
                typed_call!(
                    FAMILY,
                    0x00c5_c790,
                    bs_psys_multi_target_emitter_ctlr_emit_particles(
                        e,
                        this,
                        f32::from_bits(x87_quiet_bits(now)),
                        f32::from_bits(end),
                        f32::from_bits(last),
                        0.0,
                        f32::from_bits(span),
                        f32::from_bits(rate)
                    )
                );
            }
        });
    }
    let scaled = x87_quiet_bits(e.get(this, C::m_fScaledTime));
    e.set(this, C::m_fLastScaledTime, scaled);
}

// Typed from 00c5c790
/// Dispatch particle emission across the controller's targets.
#[allow(clippy::too_many_arguments)]
pub fn bs_psys_multi_target_emitter_ctlr_emit_particles(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    age: f32,
    end: f32,
    last: f32,
    low: f32,
    span: f32,
    rate: f32,
) {
    type C = BSPSysMultiTargetEmitterCtlr;
    let master = e.get(this, C::pMasterParticleSystem);
    if master == 0 {
        return;
    }
    let zero: f64 = e.global(DOUBLE_ZERO);
    let (end_v, last_v, low_v, span_v, rate_v) = (
        x87_load32(end.to_bits()),
        x87_load32(last.to_bits()),
        x87_load32(low.to_bits()),
        x87_load32(span.to_bits()),
        x87_load32(rate.to_bits()),
    );
    // Each FCOMP/FCOMPP with TEST AH,0x41 / JNZ (or TEST AH,5 / JP) leaves
    // only the strict ordered comparison going on.
    if !(rate_v > zero && span_v > low_v && low_v < end_v && span_v > last_v) {
        return;
    }
    // TEST AH,1 / JNZ: `span < end` (or unordered) takes the span.
    let range = if span_v >= end_v {
        x87_store32(x87_sub(end_v, x87_m32(low.to_bits())))
    } else {
        x87_store32(x87_sub(span_v, x87_m32(low.to_bits())))
    };
    let mut done = x87_store32(0.0);
    // TEST AH,0x41 / JP: `low < last` or equal.
    if low_v <= last_v {
        done = x87_store32(x87_sub(last_v, x87_m32(low.to_bits())));
    }
    // BSMasterParticleSystem::usActiveEmitterObjCount (+0xB8).
    let master = e.get(this, C::pMasterParticleSystem);
    if e.mem.u16(master + 0xb8) == 0 {
        return;
    }
    let total = low_word(engine_core::x87::fistp_chop(x87_mul(
        rate_v,
        x87_m32(range),
    )));
    let mut emitted = low_word(engine_core::x87::fistp_chop(x87_mul(rate_v, x87_m32(done))));
    let count = total.wrapping_sub(emitted);
    if count == 0 {
        return;
    }
    let master = e.get(this, C::pMasterParticleSystem);
    let mut emitters = e.mem.u16(master + 0xb8);
    let full = e.get(this, C::usMaxFullEmitters).wrapping_mul(count);
    let all = i32::from(count).wrapping_mul(i32::from(emitters));
    let limit = low_word(i32::from(full).min(all));
    let mut per_emitter = limit / emitters;
    let cap: u16 = e.global(MAX_PER_TARGET);
    if i32::from(per_emitter) > i32::from(cap) {
        per_emitter = e.global(MAX_PER_TARGET);
    }
    if per_emitter == 0 {
        emitters = limit;
        per_emitter = 1;
    }
    // FLD1; FDIVRP (DE F1): ST(1) = ST(0) / ST(1), so 1 / rate.
    let step = x87_store32(x87_div(1.0, rate_v));
    e.set(this, C::m_kParticleAgesUsed, 0);
    e.with_stack(4, |e, particle_age| {
        let mut i: u16 = 0;
        while i < per_emitter {
            emitted = emitted.wrapping_add(1);
            let back = x87_mul(f64::from(emitted), x87_m32(step));
            let value = x87_sub(x87_m32(range), back);
            e.mem.set_u32(particle_age.addr(), x87_store32(value));
            engine_core::typed_call!(
                crate::particles::FAMILY,
                0x00c1_c240,
                crate::particles::emitter_ctlr_ops::primitive_set_add(
                    e,
                    crate::word_as(this.addr() + 0x50),
                    crate::word_as(particle_age)
                )
            );
            i = i.wrapping_add(1);
        }
    });
    let emitter = e.get(this, C::m_pkModifier);
    let saved_system = e.mem.u32(emitter + 0x54);
    let saved_value = x87_quiet_bits(e.mem.u32(emitter + 0x50));
    while emitters > 0 {
        let master = e.get(this, C::pMasterParticleSystem);
        let system = typed_call!(FAMILY, 0x00c5_ce40, fn_00c5ce40(e, Ptr::new(master)));
        if system != 0 && e.mem.u32(system + 0x30) & 1 == 0 {
            e.vcall(emitter, 0xac, &args![system]);
            let value = x87_quiet_bits(e.mem.u32(system + 0x64));
            e.mem.set_u32(emitter + 0x50, value);
            let ages = e.get(this, C::m_kParticleAges);
            e.vcall(
                emitter,
                0xa4,
                &args![x87_quiet_bits(age.to_bits()), u32::from(per_emitter), ages],
            );
            emitters = emitters.wrapping_sub(1);
        }
    }
    e.vcall(emitter, 0xac, &args![saved_system]);
    e.mem.set_u32(emitter + 0x50, saved_value);
}

// Typed from 00c5cbb0
// Translation incomplete: 00c5cbb0 - the C++ exception unwinding frame (FS:[0], handler 00f2fd09) is not translated
/// Create a 100-byte multi-target controller for the factory.
/// Exception unwinding is omitted.
pub fn fn_00c5cbb0(e: &mut Engine) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x64u32)); registers 0x64u32).u32();
    if block != 0 {
        typed_call!(FAMILY, 0x00c5_c400, fn_00c5c400(e, Ptr::new(block)))
    } else {
        Ptr::new(0)
    }
}

// Typed from 00c5cc30
/// Load the master link and enforce a minimum emitter limit of one.
pub fn bs_psys_multi_target_emitter_ctlr_load_binary(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_bdf0,
        crate::particles::emitter_ctlr_ops::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_0370,
        crate::dispatch::object_callbacks::ni_stream_update(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + 0x60)
        )
    );
    if e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters) < 1 {
        e.set(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters, 1);
    }
    let link = e.call(STREAM_RESOLVE_LINK_ID, &args![stream]).u32();
    e.set(
        this,
        BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
        link,
    );
}

// Typed from 00c5ce10
/// Destroy the controller before the optional 100-byte release.
pub fn bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    flags: u32,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    typed_call!(FAMILY, 0x00c5_c440, fn_00c5c440(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(0x64u32))
        );
    }
    this
}

// Typed from 00c5ce40
/// Select the next emitter object from the master system.
pub fn fn_00c5ce40(e: &mut Engine, master: Ptr) -> u32 {
    let iterator = master.addr() + 0xc0;
    let item = e.mem.u32(iterator).wrapping_add(8);
    let node = e.mem.u32(iterator);
    let next = e.mem.u32(node);
    e.mem.set_u32(iterator, next);
    let object = e.mem.u32(item);
    if e.mem.u32(iterator) == 0 {
        let head = e.mem.u32(master.addr() + 0xac);
        e.mem.set_u32(iterator, head);
    }
    object
}

// Typed from 00c1beb0
/// Resize the float set's backing allocation.
pub fn fn_00c1beb0(e: &mut Engine, this: Ptr, count: u32) {
    let set = this.addr();
    if count == e.mem.u32(set + 4) {
        return;
    }
    let block = if count != 0 {
        let block = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e,crate::word_as(count.wrapping_mul(4))); registers count.wrapping_mul(4)).u32();
        let mut index = 0u32;
        if e.mem.u32(set + 8) > index {
            loop {
                let old = e.mem.u32(set);
                let value = x87_quiet_bits(e.mem.u32(old.wrapping_add(index.wrapping_mul(4))));
                index = index.wrapping_add(1);
                e.mem.set_u32(
                    block.wrapping_add(index.wrapping_mul(4)).wrapping_sub(4),
                    value,
                );
                if index >= e.mem.u32(set + 8) {
                    break;
                }
            }
        }
        block
    } else {
        0
    };
    let old = e.mem.u32(set);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
    e.mem.set_u32(set, block);
    e.mem.set_u32(set + 4, count);
}

/// `BSPSysMultiTargetEmitterCtlr` is 0x64 bytes.
const CONTROLLER_SIZE: u32 = 0x64;
/// The class's `ms_RTTI` (its first word is the class name), and the labels `"Master
/// Particle System"` and `"Max Full Emitters"`.
const RTTI: u32 = 0x0120_3340;
const MASTER_LABEL: u32 = 0x010c_2e5c;
const MAX_FULL_EMITTERS_LABEL: u32 = 0x010c_2e48;

// Typed from 00c5ca90
// Translation incomplete: 00c5ca90 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2fcdf, state variable) is not translated
/// Build a multi-target controller clone in fresh storage.
pub fn bs_psys_multi_target_emitter_ctlr_create_clone(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) -> Ptr<BSPSysMultiTargetEmitterCtlr> {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(CONTROLLER_SIZE)); registers CONTROLLER_SIZE).u32();
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c5_c400, fn_00c5c400(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c5_cb20, fn_00c5cb20(e, this, clone, cloning));
    clone
}

// Typed from 00c5cb20
/// Transfer emitter controller fields into the clone destination.
pub fn fn_00c5cb20(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    destination: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_bd30,
        crate::particles::emitter_ctlr_ops::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(cloning)
        )
    );
    let most = e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters);
    e.set(
        destination,
        BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters,
        most,
    );
}

// Typed from 00c5cb50
/// Remap the master system through the cloning context.
pub fn bs_psys_multi_target_emitter_ctlr_process_clone(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    cloning: u32,
) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_bdc0,
        crate::particles::emitter_ctlr_ops::process_clone(
            e,
            crate::word_as(this),
            crate::word_as(cloning)
        )
    );
    e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let map = e.mem.u32(cloning);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(this),
                crate::word_as(found)
            )
        );
        let clone = e.mem.u32(found.addr());
        let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
        let map = e.mem.u32(cloning);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(master),
                crate::word_as(found)
            )
        );
        let master_clone = e.mem.u32(found.addr());
        e.set(
            Ptr::<BSPSysMultiTargetEmitterCtlr>::new(clone),
            BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem,
            master_clone,
        );
    });
}

// Typed from 00c5ccb0
/// Propagate the base emitter controller's registration status.
pub fn bs_psys_multi_target_emitter_ctlr_register_streamables(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_be10,
        crate::particles::emitter_ctlr_ops::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8()
        != 0
}

// Typed from 00c5cce0
/// Save the emitter limit and master link after base data.
pub fn bs_psys_multi_target_emitter_ctlr_save_binary(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    stream: Ptr,
) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_be40,
        crate::particles::emitter_ctlr_ops::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a3_03a0,
        crate::scene::bsfurnituremarker::ni_stream_save_binary_unsigned_short(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr().wrapping_add(0x60))
        )
    );
    let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
    e.vcall(stream.addr(), 0x30, &args![master]);
}

// Typed from 00c5cd20
/// Compare the master system and emitter limit after base equality.
pub fn bs_psys_multi_target_emitter_ctlr_is_equal(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    other: Ptr<BSPSysMultiTargetEmitterCtlr>,
) -> bool {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_be60,
        crate::particles::emitter_ctlr_ops::is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ))
    .u8()
        == 0
    {
        return false;
    }
    e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem)
        == e.get(other, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem)
        && e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters)
            == e.get(other, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters)
}

// Typed from 00c5cd80
/// Include the master system in the controller's viewer output.
pub fn bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BSPSysMultiTargetEmitterCtlr>,
    strings: Ptr,
) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c1_ce70,
        crate::particles::emitter_ctlr_ops::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(0xc, |e, slots| {
        let name = e.global::<u32>(RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(name)); registers name).u32();
        let slot = slots.addr().wrapping_add(8);
        e.mem.set_u32(slot, text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        let master = e.get(this, BSPSysMultiTargetEmitterCtlr::pMasterParticleSystem);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5a0, crate::nimain::viewer_strings::ptr_value(e,crate::word_as(MASTER_LABEL),crate::word_as(master)); registers MASTER_LABEL, master)
            .u32();
        let slot = slots.addr().wrapping_add(4);
        e.mem.set_u32(slot, text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        let most = u32::from(e.get(this, BSPSysMultiTargetEmitterCtlr::usMaxFullEmitters));
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d490, crate::nimain::viewer_strings::u16_value(e,crate::word_as(MAX_FULL_EMITTERS_LABEL),crate::word_as(most)); registers MAX_FULL_EMITTERS_LABEL, most)
            .u32();
        e.mem.set_u32(slots.addr(), text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slots)));
    });
}

#[allow(clippy::cast_possible_truncation)]
fn low_word(v: i32) -> u16 {
    v as u16
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c5_ca90,
            bs_psys_multi_target_emitter_ctlr_create_clone(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            )
                -> Ptr<BSPSysMultiTargetEmitterCtlr>
        ),
        entry!(
            0x00c5_cb20,
            fn_00c5cb20(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr<BSPSysMultiTargetEmitterCtlr>, u32)
        ),
        entry!(
            0x00c5_cb50,
            bs_psys_multi_target_emitter_ctlr_process_clone(Ptr<BSPSysMultiTargetEmitterCtlr>, u32)
        ),
        entry!(
            0x00c5_ccb0,
            bs_psys_multi_target_emitter_ctlr_register_streamables(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr,
            ) -> bool
        ),
        entry!(
            0x00c5_cce0,
            bs_psys_multi_target_emitter_ctlr_save_binary(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_cd20,
            bs_psys_multi_target_emitter_ctlr_is_equal(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr<BSPSysMultiTargetEmitterCtlr>,
            ) -> bool
        ),
        entry!(
            0x00c5_cd80,
            bs_psys_multi_target_emitter_ctlr_get_viewer_strings(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                Ptr,
            )
        ),
        entry!(0x00c5_cea0, fn_00c5cea0(Ptr)-> u32),
        entry!(
            0x00c5_cc90,
            bs_psys_multi_target_emitter_ctlr_link_object(Ptr, Ptr)
        ),
        entry!(
            0x00c5_c400,
            fn_00c5c400(Ptr<BSPSysMultiTargetEmitterCtlr>) -> Ptr<BSPSysMultiTargetEmitterCtlr>
        ),
        entry!(0x00c5_c440, fn_00c5c440(Ptr<BSPSysMultiTargetEmitterCtlr>)),
        entry!(
            0x00c5_c470,
            bs_psys_multi_target_emitter_ctlr_update(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_c790,
            bs_psys_multi_target_emitter_ctlr_emit_particles(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            )
        ),
        entry!(0x00c5_cbb0, fn_00c5cbb0()-> Ptr<BSPSysMultiTargetEmitterCtlr>),
        entry!(
            0x00c5_cc30,
            bs_psys_multi_target_emitter_ctlr_load_binary(Ptr<BSPSysMultiTargetEmitterCtlr>, Ptr)
        ),
        entry!(
            0x00c5_ce10,
            bs_psys_multi_target_emitter_ctlr_scalar_deleting_destructor(
                Ptr<BSPSysMultiTargetEmitterCtlr>,
                u32,
            ) -> Ptr<
                BSPSysMultiTargetEmitterCtlr,
            >
        ),
        entry!(0x00c5_ce40, fn_00c5ce40(Ptr)-> u32),
        entry!(0x00c1_beb0, fn_00c1beb0(Ptr, u32)),
    ]
}
