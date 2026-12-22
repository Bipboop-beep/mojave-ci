use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiControllerSequence` (Xbox PDB), 0x74 bytes on PC as on the Xbox, an `NiObject`
    /// derivative (it is not an `NiSequence`): the name, the interpolator and ID-tag arrays,
    /// the timing, the owner and state, and the animation notes.
    pub struct NiControllerSequence: 0x74 {
        /// `m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_kName` (Xbox PDB): an `NiFixedString` handle.
        0x08 m_kName: u32,
        /// `m_uiArraySize` (Xbox PDB).
        0x0C m_uiArraySize: u32,
        /// `m_uiArrayGrowBy` (Xbox PDB).
        0x10 m_uiArrayGrowBy: u32,
        /// `m_pkInterpArray` (Xbox PDB): `InterpArrayItem` (0x10 bytes each).
        0x14 m_pkInterpArray: Ptr,
        /// `m_pkIDTagArray` (Xbox PDB): `IDTag` (0x14 bytes each).
        0x18 m_pkIDTagArray: Ptr,
        /// `m_fSeqWeight` (Xbox PDB).
        0x1C m_fSeqWeight: f32,
        /// `m_spTextKeys` (Xbox PDB): `NiPointer<NiTextKeyExtraData>`.
        0x20 m_spTextKeys: Ptr,
        /// `m_eCycleType` (Xbox PDB).
        0x24 m_eCycleType: u32,
        /// `m_fFrequency` (Xbox PDB).
        0x28 m_fFrequency: f32,
        /// `m_fBeginKeyTime` (Xbox PDB).
        0x2C m_fBeginKeyTime: f32,
        /// `m_fEndKeyTime` (Xbox PDB).
        0x30 m_fEndKeyTime: f32,
        /// `m_fLastTime` (Xbox PDB).
        0x34 m_fLastTime: f32,
        /// `m_fWeightedLastTime` (Xbox PDB).
        0x38 m_fWeightedLastTime: f32,
        /// `m_fLastScaledTime` (Xbox PDB).
        0x3C m_fLastScaledTime: f32,
        /// `m_pkOwner` (Xbox PDB): `NiControllerManager *`.
        0x40 m_pkOwner: Ptr,
        /// `m_eState` (Xbox PDB): `AnimState`.
        0x44 m_eState: u32,
        /// `m_fOffset` (Xbox PDB).
        0x48 m_fOffset: f32,
        /// `m_fStartTime` (Xbox PDB).
        0x4C m_fStartTime: f32,
        /// `m_fEndTime` (Xbox PDB).
        0x50 m_fEndTime: f32,
        /// `m_fDestFrame` (Xbox PDB).
        0x54 m_fDestFrame: f32,
        /// `m_pkPartnerSequence` (Xbox PDB).
        0x58 m_pkPartnerSequence: Ptr,
        /// `m_kAccumRootName` (Xbox PDB): an `NiFixedString` handle.
        0x5C m_kAccumRootName: u32,
        /// `m_pkAccumRoot` (Xbox PDB): `NiAVObject *`.
        0x60 m_pkAccumRoot: Ptr,
        /// `m_spDeprecatedStringPalette` (Xbox PDB).
        0x64 m_spDeprecatedStringPalette: Ptr,
        /// `ssCurAnimNIdx` (Xbox PDB).
        0x68 ssCurAnimNIdx: i16,
        /// `spAnimNotesA` (Xbox PDB): `NiPointer<BSAnimNote> *`.
        0x6C spAnimNotesA: Ptr,
        /// `usNumNotes` (Xbox PDB).
        0x70 usNumNotes: u16,
        /// `bRemovableObjects` (Xbox PDB).
        0x72 bRemovableObjects: bool,
    }
}

/// The float constants: `-FLT_MAX` (float `01015f5c`, double `010241b0`), `FLT_MAX` (float `01096548`,
/// double `010231b0`) and the float `0.0001` (`010141cc`) that `00a350d0` raises a non-positive time to.
const NEGATIVE_FLT_MAX_FLOAT: u32 = 0x0101_5f5c;
const NEGATIVE_FLT_MAX_DOUBLE: u32 = 0x0102_41b0;
const SEQUENCE_CLEAR_BLEND: u32 = 0x00a3_0540;
const SLOT_ADD_INTERP_INFO: u32 = 0xdc;
/// Sizes: an `InterpArrayItem` is 0x10 bytes, an `IDTag` 0x14 bytes.
const INTERP_ITEM_SIZE: u32 = 0x10;

/// The `float` the exe copies through the x87 stack from the word at `source`: its bits, a signalling NaN quieted.
fn quiet_word(e: &Engine, source: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(source))
}

/// The value the x87 stack holds after loading the float at `source`.
fn load_float(e: &Engine, source: u32) -> f64 {
    x87_load32(e.mem.u32(source))
}

// Typed from 00a30900
/// Adds each of the sequence's interpolators to its blend and keeps the index it got.
pub fn fn_00a30900(e: &mut Engine, this: Ptr<NiControllerSequence>, default_priority: u32) {
    let mut index = 0u32;
    if e.get(this, NiControllerSequence::m_uiArraySize) != 0 {
        let mut offset = 0u32;
        loop {
            let items = e.get(this, NiControllerSequence::m_pkInterpArray).addr();
            let item = items.wrapping_add(offset);
            let interpolator = e.mem.u32(item);
            let blend = if interpolator == 0 {
                0
            } else {
                e.mem.u32(item + 8)
            };
            if blend != 0 {
                let stored = e.mem.u8(item + 0xd);
                let priority = if stored == 0xff {
                    crate::crt::unsigned(i32::from(i8::from_ne_bytes([crate::crt::low_byte(
                        default_priority,
                    )])))
                } else {
                    u32::from(stored)
                };
                let weight = quiet_word(e, this.addr() + 0x1c);
                let index_byte = e
                    .vcall(
                        blend,
                        SLOT_ADD_INTERP_INFO,
                        &args![interpolator, weight, priority, 1.0f32],
                    )
                    .u8();
                e.mem.set_u8(item + 0xc, index_byte);
            }
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(INTERP_ITEM_SIZE);
            if index >= e.get(this, NiControllerSequence::m_uiArraySize) {
                break;
            }
        }
    }
}

// Typed from 00a30c80
/// Whether this sequence can keep time with `other`, and `other` with its own partner.
pub fn fn_00a30c80(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    other: Ptr<NiControllerSequence>,
) -> bool {
    if other.is_null() {
        return false;
    }
    let partner = e.get(other, NiControllerSequence::m_pkPartnerSequence);
    if !partner.is_null() {
        if partner.addr() == this.addr() {
            return false;
        }
        if !typed_call!(
            crate::dispatch::FAMILY,
            0x00a3_0580,
            crate::dispatch::object_callbacks::get_step_2(
                e,
                crate::word_as(this),
                crate::word_as(partner)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
    }
    typed_call!(
        crate::animation::FAMILY,
        0x00a3_0ab0,
        crate::animation::controller_sequence::fn_00a30ab0(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )
    .into_ret()
    .bool()
}

// Typed from 00a34f20
/// Activates the sequence at a weight, eased in and in time with another when one is given. False when it is active or
/// the two don't fit.
#[allow(clippy::too_many_arguments)]
pub fn fn_00a34f20(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    priority: u32,
    start_over: u8,
    weight: f32,
    ease_in: f32,
    time_sync: Ptr<NiControllerSequence>,
    transition: u8,
) -> bool {
    let base = this.addr();
    if e.get(this, NiControllerSequence::m_eState) != 0 {
        return false;
    }
    e.set(this, NiControllerSequence::m_pkPartnerSequence, Ptr::NULL);
    if !time_sync.is_null() {
        let partner = e.get(time_sync, NiControllerSequence::m_pkPartnerSequence);
        if !partner.is_null() {
            if partner.addr() == base {
                return false;
            }
            if !typed_call!(
                crate::dispatch::FAMILY,
                0x00a3_0580,
                crate::dispatch::object_callbacks::get_step_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(partner)
                )
            )
            .into_ret()
            .bool()
            {
                return false;
            }
        }
        if !typed_call!(
            crate::animation::FAMILY,
            0x00a3_0ab0,
            crate::animation::controller_sequence::fn_00a30ab0(
                e,
                crate::word_as(this),
                crate::word_as(time_sync)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
        e.set(
            this,
            NiControllerSequence::m_pkPartnerSequence,
            Ptr::new(time_sync.addr()),
        );
    }
    e.mem.set_u32(base + 0x1c, x87_quiet_bits(weight.to_bits()));
    e.call(0x00a3_0900, &args![this, priority]);
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    if 0.0 < x87_load32(ease_in.to_bits()) {
        let old_state = e.get(this, NiControllerSequence::m_eState);
        e.set(
            this,
            NiControllerSequence::m_eState,
            if transition != 0 { 5 } else { 2 },
        );
        if old_state == 0 {
            activation_add_to_active_set(e, this);
        }
        e.mem.set_u32(base + 0x4c, negative_max);
        e.mem
            .set_u32(base + 0x50, x87_quiet_bits(ease_in.to_bits()));
    } else {
        let old_state = e.get(this, NiControllerSequence::m_eState);
        e.set(this, NiControllerSequence::m_eState, 1);
        if old_state == 0 {
            activation_add_to_active_set(e, this);
        }
        e.mem.set_u32(base + 0x4c, 0);
    }
    if start_over != 0 {
        e.mem.set_u32(base + 0x48, negative_max);
    }
    e.mem.set_u32(base + 0x34, negative_max);
    true
}

/// The activation's two adds to the owner's active set (`0xA34FCB`, `0xA35003`).
fn activation_add_to_active_set(e: &mut Engine, this: Ptr<NiControllerSequence>) {
    add_to_active_set(e, this);
}

/// `NiTPrimitiveSet<NiControllerSequence *>::AddUnique` (`00e7ec00`) of this sequence into the active set of its
/// owner (the set at `+0x44` of the owner at `+0x40`), the element passed by address.
fn add_to_active_set(e: &mut Engine, this: Ptr<NiControllerSequence>) {
    let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), this.addr());
        typed_call!(
            crate::animation::FAMILY,
            0x00e7_ec00,
            crate::animation::sequence_update::add_unique(
                e,
                crate::word_as(owner + 0x44),
                crate::word_as(local)
            )
        );
    });
}

// Typed from 00a35030
/// `NiControllerSequence::Deactivate`: eases the sequence out, or stops it at once without a positive time.
pub fn ni_controller_sequence_deactivate(
    e: &mut Engine,
    this: Ptr<NiControllerSequence>,
    time: f32,
    transition: u8,
) -> bool {
    let base = this.addr();
    let state = e.get(this, NiControllerSequence::m_eState);
    if state == 0 {
        return false;
    }
    let value = x87_load32(time.to_bits());
    if value > 0.0 {
        let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
        e.mem.set_u32(base + 0x4c, negative_max);
        e.mem.set_u32(base + 0x50, x87_store32(value));
        e.set(
            this,
            NiControllerSequence::m_eState,
            u32::from(transition != 0) + 3,
        );
        return true;
    }
    let negative_max = e.global::<f64>(NEGATIVE_FLT_MAX_DOUBLE);
    if load_float(e, base + 0x34) != negative_max {
        let offset = x87_add(
            x87_sub(
                x87_div(load_float(e, base + 0x38), x87_m32(e.mem.u32(base + 0x28))),
                x87_m32(e.mem.u32(base + 0x34)),
            ),
            x87_m32(e.mem.u32(base + 0x48)),
        );
        e.mem.set_u32(base + 0x48, x87_store32(offset));
    }
    if state == 5 {
        let owner = e.get(this, NiControllerSequence::m_pkOwner).addr();
        if owner != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x00a2_e420,
                crate::animation::controller_manager::deactivate_sequences_in_state(
                    e,
                    crate::word_as(owner),
                    crate::word_as(0u32)
                )
            );
        }
    }
    let negative_max = quiet_word(e, NEGATIVE_FLT_MAX_FLOAT);
    e.mem.set_u32(base + 0x54, negative_max);
    e.set(this, NiControllerSequence::m_eState, 0);
    e.set(this, NiControllerSequence::m_pkPartnerSequence, Ptr::NULL);
    e.call(SEQUENCE_CLEAR_BLEND, &args![this]);
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a3_0900, fn_00a30900(Ptr<NiControllerSequence>, u32)),
        entry!(
            0x00a3_0c80,
            fn_00a30c80(Ptr<NiControllerSequence>, Ptr<NiControllerSequence>) -> bool
        ),
        entry!(
            0x00a3_4f20,
            fn_00a34f20(
                Ptr<NiControllerSequence>,
                u32,
                u8,
                f32,
                f32,
                Ptr<NiControllerSequence>,
                u8,
            ) -> bool
        ),
        entry!(
            0x00a3_5030,
            ni_controller_sequence_deactivate(Ptr<NiControllerSequence>, f32, u8) -> bool
        ),
    ]
}
