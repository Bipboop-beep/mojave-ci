//! `NiPSysGrowFadeModifier` lifecycle, streaming, equality and viewer strings (`gamebryo-045`:
//! 7 functions; `Update` at `00c2a390` lives in `modifiers`).

use super::shared::{
    modifier_scalar_deleting_destructor, push_viewer_class_name, push_viewer_string, stream_read,
    stream_write,
};
use super::{modifier_base, NiPSysGrowFadeModifier, FAMILY};
use crate::nimain::helpers::{ni_new, viewer_f32_bits, viewer_u16};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits};
use engine_core::{typed_call, Engine};

/// `NiPSysGrowFadeModifier` vtable, RTTI and object size.
const VTABLE: u32 = 0x010b_f0bc;
const RTTI: u32 = 0x0120_26f8;
const OBJECT_SIZE: u32 = 0x2c;

/// `NiStream::m_BSStreamHeader.uiVersion` (+4) and threshold above which `m_fBaseScale` is read.
const STREAM_BS_VERSION: u32 = 0x04;
const BS_VERSION_BASE_SCALE: u32 = 0x10;

/// Viewer string labels.
const LABEL_GROW_TIME: u32 = 0x010b_f198;
const LABEL_GROW_GENERATION: u32 = 0x010b_f188;
const LABEL_FADE_TIME: u32 = 0x010b_f17c;
const LABEL_FADE_GENERATION: u32 = 0x010b_f16c;
const LABEL_BASE_SCALE: u32 = 0x010b_f160;

// Typed from 00c2a360
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2a370
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    modifier_scalar_deleting_destructor(e, this, flags, OBJECT_SIZE)
}

// Typed from 00c2a2f0
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiPSysGrowFadeModifier>,
    other: Ptr<NiPSysGrowFadeModifier>,
) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let same_float = |off: u32| {
        x87_load32(e.mem.u32(this.addr().wrapping_add(off)))
            == x87_load32(e.mem.u32(other.addr().wrapping_add(off)))
    };
    same_float(NiPSysGrowFadeModifier::m_fGrowTime.off)
        && e.get(this, NiPSysGrowFadeModifier::m_usGrowGeneration)
            == e.get(other, NiPSysGrowFadeModifier::m_usGrowGeneration)
        && same_float(NiPSysGrowFadeModifier::m_fFadeTime.off)
        && same_float(NiPSysGrowFadeModifier::m_fBaseScale.off)
        && e.get(this, NiPSysGrowFadeModifier::m_usFadeGeneration)
            == e.get(other, NiPSysGrowFadeModifier::m_usFadeGeneration)
}

// Typed from 00c2a4b0
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiPSysGrowFadeModifier>,
    process: Ptr,
) -> Ptr<NiPSysGrowFadeModifier> {
    let clone = Ptr::<NiPSysGrowFadeModifier>::new(ni_new(e, OBJECT_SIZE));
    if !clone.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, clone.cast())
        );
        let zero = 0.0f32.to_bits();
        e.set(clone, NiPSysGrowFadeModifier::m_fGrowTime, zero);
        e.set(clone, NiPSysGrowFadeModifier::m_fFadeTime, zero);
        e.set(clone, NiPSysGrowFadeModifier::m_fBaseScale, zero);
        e.mem.set_u32(clone.addr(), VTABLE);
        e.set(clone, NiPSysGrowFadeModifier::m_usGrowGeneration, 0);
        e.set(clone, NiPSysGrowFadeModifier::m_usFadeGeneration, 0);
    }
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let copy_f32 = |e: &mut Engine, off: u32| {
        let bits = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(off)));
        e.mem.set_u32(clone.addr().wrapping_add(off), bits);
    };
    copy_f32(e, NiPSysGrowFadeModifier::m_fGrowTime.off);
    let grow_gen = e.get(this, NiPSysGrowFadeModifier::m_usGrowGeneration);
    e.set(clone, NiPSysGrowFadeModifier::m_usGrowGeneration, grow_gen);
    copy_f32(e, NiPSysGrowFadeModifier::m_fFadeTime.off);
    let fade_gen = e.get(this, NiPSysGrowFadeModifier::m_usFadeGeneration);
    e.set(clone, NiPSysGrowFadeModifier::m_usFadeGeneration, fade_gen);
    copy_f32(e, NiPSysGrowFadeModifier::m_fBaseScale.off);
    clone
}

// Typed from 00c2a530
pub fn load_binary(e: &mut Engine, this: Ptr<NiPSysGrowFadeModifier>, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    e.with_stack(4, |e, slot| {
        for (off, size) in [
            (NiPSysGrowFadeModifier::m_fGrowTime.off, 4),
            (NiPSysGrowFadeModifier::m_usGrowGeneration.off, 2),
            (NiPSysGrowFadeModifier::m_fFadeTime.off, 4),
            (NiPSysGrowFadeModifier::m_usFadeGeneration.off, 2),
        ] {
            stream_read(e, s, base.wrapping_add(off), size, size, slot.addr());
        }
        if e.mem.u32(s.wrapping_add(STREAM_BS_VERSION)) > BS_VERSION_BASE_SCALE {
            stream_read(
                e,
                s,
                base.wrapping_add(NiPSysGrowFadeModifier::m_fBaseScale.off),
                4,
                4,
                slot.addr(),
            );
        }
    });
}

// Typed from 00c2a610
pub fn save_binary(e: &mut Engine, this: Ptr<NiPSysGrowFadeModifier>, stream: Ptr) {
    let (base, s) = (this.addr(), stream.addr());
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), s);
        for (off, size) in [
            (NiPSysGrowFadeModifier::m_fGrowTime.off, 4),
            (NiPSysGrowFadeModifier::m_usGrowGeneration.off, 2),
            (NiPSysGrowFadeModifier::m_fFadeTime.off, 4),
            (NiPSysGrowFadeModifier::m_usFadeGeneration.off, 2),
            (NiPSysGrowFadeModifier::m_fBaseScale.off, 4),
        ] {
            stream_write(e, s, base.wrapping_add(off), size, slot.addr());
        }
    });
}

// Typed from 00c2a6e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPSysGrowFadeModifier>, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let grow_time = x87_quiet_bits(e.get(this, NiPSysGrowFadeModifier::m_fGrowTime));
    let text = viewer_f32_bits(e, LABEL_GROW_TIME, grow_time);
    push_viewer_string(e, strings, text);
    let grow_gen = e.get(this, NiPSysGrowFadeModifier::m_usGrowGeneration);
    let text = viewer_u16(e, LABEL_GROW_GENERATION, grow_gen);
    push_viewer_string(e, strings, text);
    let fade_time = x87_quiet_bits(e.get(this, NiPSysGrowFadeModifier::m_fFadeTime));
    let text = viewer_f32_bits(e, LABEL_FADE_TIME, fade_time);
    push_viewer_string(e, strings, text);
    let fade_gen = e.get(this, NiPSysGrowFadeModifier::m_usFadeGeneration);
    let text = viewer_u16(e, LABEL_FADE_GENERATION, fade_gen);
    push_viewer_string(e, strings, text);
    let base_scale = x87_quiet_bits(e.get(this, NiPSysGrowFadeModifier::m_fBaseScale));
    let text = viewer_f32_bits(e, LABEL_BASE_SCALE, base_scale);
    push_viewer_string(e, strings, text);
}
