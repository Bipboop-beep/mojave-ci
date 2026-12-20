//! `NiPSysBombModifier` lifecycle, cloning, streaming, equality and viewer strings (`gamebryo-042`:
//! 9 functions; `Update` is already native in `modifiers.rs`).

use super::shared::{
    copy_global_point3, copy_words, modifier_scalar_deleting_destructor, push_viewer_class_name,
    push_viewer_string, same_optional_object, stream_read, stream_write,
};
use super::{modifier_base, NiPSysBombModifier, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits, viewer_str};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiPSysBombModifier` vtable, size, RTTI record and globals.
const VTABLE: u32 = 0x010c_01ec;
const OBJECT_SIZE: u32 = 0x38;
const RTTI: u32 = 0x0120_2790;
const DEFAULT_AXIS: u32 = 0x011a_946c;
const OBJECT_NAME: u32 = 0x08;

const STREAM_SAVE_LINK_ID_SLOT: u32 = 0x30;

/// Viewer-string labels and enum text pointers.
const LABEL_BOMB_OBJECT: u32 = 0x010c_02f4;
const LABEL_BOMB_AXIS: u32 = 0x010c_02e8;
const LABEL_DECAY: u32 = 0x010b_e0f0;
const LABEL_DELTA_V: u32 = 0x010c_02e0;
const LABEL_DECAY_TYPE: u32 = 0x010c_02c0;
const LABEL_SYMMETRY_TYPE: u32 = 0x010c_0290;
const TEXT_NO_OBJECT: u32 = 0x0102_909c;
const TEXT_DECAY_NONE: u32 = 0x0101_a6c0;
const TEXT_LINEAR: u32 = 0x010c_02cc;
const TEXT_EXPONENTIAL: u32 = 0x010c_02d4;
const TEXT_SPHERICAL: u32 = 0x010c_02a0;
const TEXT_CYLINDRICAL: u32 = 0x010c_02ac;
const TEXT_PLANAR: u32 = 0x010c_02b8;
const TEXT_UNKNOWN: u32 = 0x0106_f148;

// Typed from 00c2e540
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2e550
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2e520
pub fn link_object(e: &mut Engine, this: Ptr<NiPSysBombModifier>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
    let object = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
    e.set(this, NiPSysBombModifier::m_pkBombObj, object);
}

// Typed from 00c2e570
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiPSysBombModifier>,
    process: Ptr,
) -> Ptr<NiPSysBombModifier> {
    let clone = Ptr::<NiPSysBombModifier>::new(ni_new(e, OBJECT_SIZE));
    if !clone.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, clone.cast())
        );
        e.mem.set_u32(clone.addr(), VTABLE);
        e.set(clone, NiPSysBombModifier::m_pkBombObj, 0);
        copy_global_point3(
            e,
            clone
                .addr()
                .wrapping_add(NiPSysBombModifier::m_kBombAxis.off),
            DEFAULT_AXIS,
        );
        let zero = 0.0f32.to_bits();
        e.set(clone, NiPSysBombModifier::m_fDecay, zero);
        e.set(clone, NiPSysBombModifier::m_fDeltaV, zero);
        e.set(clone, NiPSysBombModifier::m_eDecayType, 0);
        e.set(clone, NiPSysBombModifier::m_eSymmType, 0);
    }
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    copy_words(
        e,
        clone
            .addr()
            .wrapping_add(NiPSysBombModifier::m_kBombAxis.off),
        this.addr()
            .wrapping_add(NiPSysBombModifier::m_kBombAxis.off),
        3,
    );
    for field in [NiPSysBombModifier::m_fDecay, NiPSysBombModifier::m_fDeltaV] {
        let value = x87_quiet_bits(e.get(this, field));
        e.set(clone, field, value);
    }
    for field in [
        NiPSysBombModifier::m_eDecayType,
        NiPSysBombModifier::m_eSymmType,
    ] {
        let value = e.get(this, field);
        e.set(clone, field, value);
    }
    clone
}

// Typed from 00c2e610
pub fn process_clone(e: &mut Engine, this: Ptr<NiPSysBombModifier>, process: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_17e0,
        modifier_base::process_clone(e, this.cast(), process)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(this), crate::word_as(slot)));
        let clone = Ptr::<NiPSysBombModifier>::new(e.mem.u32(slot.addr()));
        let object = e.get(this, NiPSysBombModifier::m_pkBombObj);
        let map = e.mem.u32(process.addr());
        if engine_core::typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(object), crate::word_as(slot)); registers map, object, slot).bool() {
            let object_clone = e.mem.u32(slot.addr());
            e.set(clone, NiPSysBombModifier::m_pkBombObj, object_clone);
            return;
        }
        let object = e.get(this, NiPSysBombModifier::m_pkBombObj);
        e.set(clone, NiPSysBombModifier::m_pkBombObj, object);
    });
}

// Typed from 00c2eaf0
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiPSysBombModifier>,
    other: Ptr<NiPSysBombModifier>,
) -> bool {
    type M = NiPSysBombModifier;
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    if !same_optional_object(e, e.get(this, M::m_pkBombObj), e.get(other, M::m_pkBombObj)) {
        return false;
    }
    let axis = M::m_kBombAxis.off;
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9090,
        crate::cell_refs::operations::multi_bound_marker_data_differs(
            e,
            Ptr::new(this.addr().wrapping_add(axis)),
            Ptr::new(other.addr().wrapping_add(axis))
        )
    ) {
        return false;
    }
    for field in [M::m_fDecay, M::m_fDeltaV] {
        if x87_m32(e.get(other, field)) != x87_m32(e.get(this, field)) {
            return false;
        }
    }
    e.get(this, M::m_eDecayType) == e.get(other, M::m_eDecayType)
        && e.get(this, M::m_eSymmType) == e.get(other, M::m_eSymmType)
}

// Typed from 00c2eb80
pub fn load_binary(e: &mut Engine, this: Ptr<NiPSysBombModifier>, stream: Ptr) {
    let s = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(s))
    );
    let axis = this
        .addr()
        .wrapping_add(NiPSysBombModifier::m_kBombAxis.off);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, Ptr::new(axis), stream)
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = frame.addr() + 4;
        e.mem.set_u32(local, this.addr());
        e.mem.set_u32(argument_slot, s);
        for field in [NiPSysBombModifier::m_fDecay, NiPSysBombModifier::m_fDeltaV] {
            stream_read(
                e,
                s,
                this.addr().wrapping_add(field.off),
                4,
                4,
                argument_slot,
            );
        }
        for field in [
            NiPSysBombModifier::m_eDecayType,
            NiPSysBombModifier::m_eSymmType,
        ] {
            stream_read(e, s, local, 4, 4, argument_slot);
            let value = e.mem.u32(local);
            e.set(this, field, value);
        }
    });
}

// Typed from 00c2ec40
pub fn save_binary(e: &mut Engine, this: Ptr<NiPSysBombModifier>, stream: Ptr) {
    type M = NiPSysBombModifier;
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    let bomb = e.get(this, M::m_pkBombObj);
    e.vcall(stream.addr(), STREAM_SAVE_LINK_ID_SLOT, &args![bomb]);
    let axis = this.addr().wrapping_add(M::m_kBombAxis.off);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(e, Ptr::new(axis), stream)
    );
    e.with_stack(4, |e, slot| {
        for field in [M::m_fDecay, M::m_fDeltaV, M::m_eDecayType, M::m_eSymmType] {
            let value = this.addr().wrapping_add(field.off);
            stream_write(e, stream.addr(), value, 4, slot.addr());
        }
    });
}

// Typed from 00c2ed00
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPSysBombModifier>, strings: Ptr) {
    type M = NiPSysBombModifier;
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let bomb = e.get(this, M::m_pkBombObj);
    let text = if bomb != 0 {
        e.mem.u32(bomb.wrapping_add(OBJECT_NAME))
    } else {
        TEXT_NO_OBJECT
    };
    let s = viewer_str(e, LABEL_BOMB_OBJECT, Ptr::new(text));
    push_viewer_string(e, strings, s);
    let axis = this.addr().wrapping_add(M::m_kBombAxis.off);
    let s = typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9af0,
        crate::nimain::point3::get_viewer_string(e, Ptr::new(axis), Ptr::new(LABEL_BOMB_AXIS))
    )
    .addr();
    push_viewer_string(e, strings, s);
    for (label, field) in [(LABEL_DECAY, M::m_fDecay), (LABEL_DELTA_V, M::m_fDeltaV)] {
        let value = x87_quiet_bits(e.get(this, field));
        let s = viewer_f32_bits(e, label, value);
        push_viewer_string(e, strings, s);
    }
    let text = match e.get(this, M::m_eDecayType) {
        0 => TEXT_DECAY_NONE,
        1 => TEXT_LINEAR,
        2 => TEXT_EXPONENTIAL,
        _ => TEXT_UNKNOWN,
    };
    let s = viewer_str(e, LABEL_DECAY_TYPE, Ptr::new(text));
    push_viewer_string(e, strings, s);
    let text = match e.get(this, M::m_eSymmType) {
        0 => TEXT_SPHERICAL,
        1 => TEXT_CYLINDRICAL,
        2 => TEXT_PLANAR,
        _ => TEXT_UNKNOWN,
    };
    let s = viewer_str(e, LABEL_SYMMETRY_TYPE, Ptr::new(text));
    push_viewer_string(e, strings, s);
}
