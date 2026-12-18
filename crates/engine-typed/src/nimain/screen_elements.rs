//! `NiScreenElements`: draw, RTTI, constructor, deleting destructor, clone and viewer strings
//! (`00a87790`, `00a87800`, `00a87810`, `00a87830`, `00a87860`, `00a878b0`).

use super::helpers::{append_viewer_class_name, ni_new, ni_sized_delete};
use super::tri_shape;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const SCREEN_ELEMENTS_RTTI: u32 = 0x011f_5b48;
const SCREEN_ELEMENTS_VTABLE: u32 = 0x0109_e984;
const SCREEN_ELEMENTS_SIZE: u32 = 0xc4;
const SLOT_DRAW_INNER: u32 = 0xdc;

// Typed from 00a87790
pub fn draw(e: &mut Engine, this: Ptr, renderer: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_DRAW_INNER, &args![renderer])
        .u32()
}

// Typed from 00a87800
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SCREEN_ELEMENTS_RTTI)
}

// Typed from 00a87810
pub fn construct(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a7_4480,
        tri_shape::construct_with_data(e, this, data)
    );
    e.mem.set_u32(this.addr(), SCREEN_ELEMENTS_VTABLE);
    this
}

// Typed from 00a87830
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), SCREEN_ELEMENTS_VTABLE);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a8_9760,
        crate::geometry::nimain_objects::tri_based_geom_destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SCREEN_ELEMENTS_SIZE);
    }
    this
}

// Typed from 00a87860
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let clone = ni_new(e, SCREEN_ELEMENTS_SIZE);
    if clone != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_44a0,
            crate::geometry::nimain_objects::tri_shape_construct(e, Ptr::new(clone))
        );
        e.mem.set_u32(clone, SCREEN_ELEMENTS_VTABLE);
        typed_call!(
            crate::geometry::FAMILY,
            0x00a7_44c0,
            crate::geometry::nimain_objects::tri_shape_copy_members(
                e,
                this,
                Ptr::new(clone),
                cloning_process
            )
        );
        return Ptr::new(clone);
    }
    typed_call!(
        crate::geometry::FAMILY,
        0x00a7_44c0,
        crate::geometry::nimain_objects::tri_shape_copy_members(
            e,
            this,
            Ptr::NULL,
            cloning_process
        )
    );
    Ptr::NULL
}

// Typed from 00a878b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a7_4690,
        tri_shape::get_viewer_strings(e, this, strings)
    );
    append_viewer_class_name(e, SCREEN_ELEMENTS_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_7790, draw(Ptr, Ptr) -> u32),
        entry!(0x00a8_7800, get_rtti() -> Ptr),
        entry!(0x00a8_7810, construct(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_7830, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_7860, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_78b0, get_viewer_strings(Ptr, Ptr)),
    ]
}
