//! `NiPSysPositionModifier` lifecycle, cloning, streaming and viewer strings (`gamebryo-046`: 7
//! functions; `Update` at `00c28bc0` lives in [`super::modifiers`]).

use super::shared::push_viewer_class_name;
use super::{modifier_base, FAMILY};
use crate::nimain::helpers::{ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// `NiPSysPositionModifier` vtable, size and RTTI record.
const VTABLE: u32 = 0x010b_ea54;
const OBJECT_SIZE: u32 = 0x18;
const RTTI: u32 = 0x0120_26b8;

// Typed from 00c28b90
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c28b50
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c28b70
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, Ptr::new(this.addr()), stream)
    );
}

// Typed from 00c28b80
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    )
}

// Typed from 00c28ba0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c3_1750,
        modifier_base::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c28c60
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, VTABLE);
        Ptr::new(block)
    };
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, Ptr::new(this.addr()), Ptr::new(clone.addr()), process)
    );
    clone
}

// Typed from 00c28cb0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
}
