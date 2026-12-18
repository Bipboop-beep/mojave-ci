//! `NiPSysModifierActiveCtlr` methods (`gamebryo-046`: 5 functions).

use super::shared::push_viewer_class_name;
use super::{modifier_bool_ctlr, modifier_ctlr, modifier_float_ctlr, particle_system, FAMILY};
use crate::nimain::helpers::ni_new;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// `NiPSysModifierActiveCtlr` vtable, size, RTTI record and offsets.
const VTABLE: u32 = 0x010b_ebbc;
const OBJECT_SIZE: u32 = 0x40;
const RTTI: u32 = 0x0120_26d0;
const MODIFIER_NAME: u32 = 0x38;
const MODIFIER: u32 = 0x3c;
const MODIFIER_ACTIVE: u32 = 0x14;

// Typed from 00c29d30
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_2bf0,
        modifier_bool_ctlr::link_object(e, this, stream)
    );
}

// Typed from 00c29d50
pub fn get_target_bool_value(e: &mut Engine, this: Ptr, value: Ptr) {
    let modifier = e.mem.u32(this.addr().wrapping_add(MODIFIER));
    let active = e.mem.u8(modifier.wrapping_add(MODIFIER_ACTIVE));
    e.mem.set_u8(value.addr(), active);
}

// Typed from 00c29d80
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c3_2b60,
            modifier_bool_ctlr::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, VTABLE);
        Ptr::new(block)
    };
    typed_call!(
        FAMILY,
        0x00c3_2de0,
        modifier_float_ctlr::copy_members(e, this, clone, process)
    );
    clone
}

// Typed from 00c29dd0
pub fn interp_target_is_correct_type(e: &mut Engine, this: Ptr, target: Ptr) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1530,
        modifier_ctlr::interp_target_is_correct_type(e, this, target)
    ) {
        return false;
    }
    let name = this.addr().wrapping_add(MODIFIER_NAME);
    typed_call!(
        FAMILY,
        0x00c1_b0f0,
        particle_system::find_modifier_by_name(e, Ptr::new(target.addr()), Ptr::new(name))
    ) != 0
}

// Typed from 00c29e00
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_2d30,
        modifier_bool_ctlr::get_viewer_strings(e, this, strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}
