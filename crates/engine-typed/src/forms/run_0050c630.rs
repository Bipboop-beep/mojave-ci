use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 0050c6c0
/// Constructor of the form `CreateFormOfType` makes for form type 0x1e.
pub fn fn_0050c6c0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f6f0,
        crate::forms::object::bound_anim_object_construct(e, crate::word_as(this))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + 0x30))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + 0x3c))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + 0x5c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + 0x68))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(e, crate::word_as(base + 0x78))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(base + 0x84))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + 0x8c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(base + 0x94)
        )
    );
    e.mem.set_u32(base, 0x0102_8ee4);
    e.mem.set_u32(base + 0x30, 0x0102_8ecc);
    e.mem.set_u32(base + 0x3c, 0x0102_8ea8);
    e.mem.set_u32(base + 0x5c, 0x0102_8e88);
    e.mem.set_u32(base + 0x68, 0x0102_8e74);
    e.mem.set_u32(base + 0x78, 0x0102_8e60);
    e.mem.set_u32(base + 0x84, 0x0102_8e4c);
    e.mem.set_u32(base + 0x8c, 0x0102_8e2c);
    e.mem.set_u32(base + 0x94, 0x0102_8e18);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, base + 0xbc, 0.0f32, 0.0f32, 0.0f32)
    );
    e.call(0x004f_15a0, &args![this, 0x1e]);
    typed_call!(
        crate::forms::FAMILY,
        0x0050_c990,
        crate::forms::methods::fld1_construct(e, crate::word_as(this))
    );
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0050_c6c0, fn_0050c6c0(Ptr) -> Ptr)]
}
