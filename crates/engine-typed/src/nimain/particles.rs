//! `NiParticles`: its RTTI, consistency, clone and viewer strings.

use super::helpers::ni_new;
use super::{geometry, geometry_data, lines};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiParticles::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLES_RTTI: u32 = 0x011f_5f64;
/// `NiParticles`'s vtable (its RTTI names `NiParticles`).
const NI_PARTICLES_VTABLE: u32 = 0x010a_11d4;
const NI_PARTICLES_SIZE: u32 = 0xc4;
/// `NiGetViewerString` (`00a7d330`) and the viewer-string array's grow (`0096ad30`).
const STRINGS_GROW: u32 = 0x0096_ad30;

// Typed from 00a9b120
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(super::FAMILY, 0x00a8_0540, geometry::construct(e, this));
    e.mem.set_u32(this.addr(), NI_PARTICLES_VTABLE);
    this
}

// Typed from 00a9b150
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_PARTICLES_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a8_0540,
        geometry::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_PARTICLES_VTABLE);
    Ptr::new(block)
}

// Typed from 00a9b1b0
/// `NiParticles::GetRTTI` (Xbox PDB): the address of the class's `NiRTTI` record.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLES_RTTI)
}

// Typed from 00a9b230
pub fn calculate_consistency(e: &mut Engine, this: Ptr, _unused_0: u32) -> u32 {
    let data = e.mem.u32(this.addr() + 0xb8);
    typed_call!(
        super::FAMILY,
        0x00a6_7050,
        geometry_data::set_consistency(e, Ptr::new(data), 0u32)
    );
    0
}

// Typed from 00a9b250
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xc4u32)
    );
    if clone != 0 {
        typed_call!(
            super::FAMILY,
            0x00a8_0540,
            geometry::construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, NI_PARTICLES_VTABLE);
        typed_call!(
            super::FAMILY,
            0x00a8_0400,
            lines::copy_members(e, this, Ptr::new(clone), cloning_process)
        );
        return Ptr::new(clone);
    }
    typed_call!(
        super::FAMILY,
        0x00a8_0400,
        lines::copy_members(e, this, Ptr::NULL, cloning_process)
    );
    Ptr::new(0)
}

// Typed from 00a9b2e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a8_0e70,
        geometry::get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(NI_PARTICLES_RTTI);
    let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
    let size = u32::from(e.mem.u16(strings.addr() + 0xa));
    if size >= u32::from(e.mem.u16(strings.addr() + 8)) {
        let step = u32::from(e.mem.u16(strings.addr() + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_b120, construct(Ptr) -> Ptr),
        entry!(0x00a9_b150, create_object() -> Ptr),
        entry!(0x00a9_b230, calculate_consistency(Ptr, u32) -> u32),
        entry!(0x00a9_b250, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_b1b0, get_rtti() -> Ptr),
        entry!(0x00a9_b2e0, get_viewer_strings(Ptr, Ptr)),
    ]
}
