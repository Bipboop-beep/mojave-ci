//! `BSMain/bspsyssimplecolormodifier.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c60910
/// Delegate color modifier linking to the particle modifier base.
pub fn fn_00c60910(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1650,
        crate::particles::modifier_base::link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c60930
/// Return the base particle modifier's registration result.
pub fn fn_00c60930(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1670,
        crate::particles::modifier_base::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8()
}

// Typed from 00c60d40
/// Return the simple color descriptor at 0x01204390.
pub fn fn_00c60d40(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4390
}

/// The vtable of `BSPSysSimpleColorModifier` (the constructor stores it).
const BS_PSYS_SIMPLE_COLOR_MODIFIER_VTABLE: u32 = 0x010c_3384;
/// `BSPSysSimpleColorModifier` size (Xbox PDB and the allocations).
const BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE: u32 = 0x60;
/// `BSPSysSimpleColorModifier` fields (Xbox PDB names; PC offsets as the
/// code uses them): `kColor1` +0x18, `kColor2` +0x28, `kColor3` +0x38
/// (`NiColorA`, alpha at +0x0c of each), `fFadeInPct` +0x48,
/// `fFadeOutPct` +0x4c, `fColor1EndPct` +0x50, `fColor2StartPct` +0x54,
/// `fColor2EndPct` +0x58 and `fColor3StartPct` +0x5c.
const COLOR1: u32 = 0x18;
const COLOR2: u32 = 0x28;
const COLOR3: u32 = 0x38;
const FADE_IN: u32 = 0x48;
const FADE_OUT: u32 = 0x4c;
const COLOR1_END: u32 = 0x50;
const COLOR2_START: u32 = 0x54;
const COLOR2_END: u32 = 0x58;
const COLOR3_START: u32 = 0x5c;

// Typed from 00c60240
/// Initialize common particle state and color modifier defaults.
pub fn fn_00c60240(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1720,
        crate::particles::modifier_base::construct(e, crate::word_as(this))
    );
    let object = this.addr();
    e.mem.set_u32(object, BS_PSYS_SIMPLE_COLOR_MODIFIER_VTABLE);
    for color in [COLOR1, COLOR2, COLOR3] {
        for k in 0..4 {
            e.mem.set_f32(object.wrapping_add(color + 4 * k), 0.0);
        }
    }
    this
}

// Typed from 00c60670
// Translation incomplete: 00c60670 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f30042, state variable) is not translated
/// Create a copy of the color modifier in a 96-byte allocation.
pub fn bs_psys_simple_color_modifier_create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE)); registers BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE)
        .u32();
    let object = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c6_0240, fn_00c60240(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c6_0700, fn_00c60700(e, this, object, cloning));
    object
}

// Typed from 00c60700
/// Copy the simple color parameters into the destination modifier.
pub fn fn_00c60700(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1780,
        crate::particles::modifier_base::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(cloning)
        )
    );
    let source = this.addr();
    let destination = destination.addr();
    for offset in (COLOR1..FADE_IN).step_by(4) {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(destination.wrapping_add(offset), word);
    }
    for offset in (FADE_IN..BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE).step_by(4) {
        let value = x87_quiet_bits(e.mem.u32(source.wrapping_add(offset)));
        e.mem.set_u32(destination.wrapping_add(offset), value);
    }
}

// Typed from 00c607d0
// Translation incomplete: 00c607d0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f3006c, state variable) is not translated
/// Construct a default simple color modifier for the factory.
pub fn fn_00c607d0(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE)); registers BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE)
        .u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c6_0240, fn_00c60240(e, Ptr::new(block)))
}

// Typed from 00c60850
/// Load the six transition percentages after the base modifier.
pub fn bs_psys_simple_color_modifier_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_18b0,
        crate::particles::modifier_base::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let object = this.addr();
    for offset in (FADE_IN..BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE).step_by(4) {
        engine_core::typed_call!(
            crate::anim_keys::FAMILY,
            0x00a2_6df0,
            crate::anim_keys::key_ops::stream_read_u32(
                e,
                crate::word_as(stream),
                crate::word_as(object.wrapping_add(offset))
            )
        );
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_9800,
            crate::nimain::color::color_a_load_binary(
                e,
                crate::word_as(object.wrapping_add(color)),
                crate::word_as(stream)
            )
        );
    }
}

// Typed from 00c60d10
/// Run modifier teardown and conditionally release the 96-byte object.
pub fn bs_psys_simple_color_modifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1750,
        crate::particles::modifier_base::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(
                e,
                crate::word_as(this),
                crate::word_as(BS_PSYS_SIMPLE_COLOR_MODIFIER_SIZE)
            )
        );
    }
    this
}

/// The class's `ms_RTTI` (its first word is the class name) and the double the
/// percentages are shown multiplied by (`01017a40`, 100.0 in the exe).
const RTTI: u32 = 0x0120_4390;
const PERCENT_SCALE: u32 = 0x0101_7a40;
/// The viewer labels of the percentages (`fColor1EndPct`, `fColor2StartPct`,
/// `fColor2EndPct`, `fColor3StartPct`, `fFadeInPct`, `fFadeOutPct`, in the code's order)
/// and of the three colours.
const COLOR1_END_LABEL: u32 = 0x010c_3494;
const COLOR2_START_LABEL: u32 = 0x010c_3480;
const COLOR2_END_LABEL: u32 = 0x010c_3470;
const COLOR3_START_LABEL: u32 = 0x010c_345c;
const FADE_IN_LABEL: u32 = 0x010c_3450;
const FADE_OUT_LABEL: u32 = 0x010c_3440;
const COLOR1_LABEL: u32 = 0x010c_3438;
const COLOR2_LABEL: u32 = 0x010c_3430;
const COLOR3_LABEL: u32 = 0x010c_3428;

// Typed from 00c60950
/// Write all six color transition settings after the modifier base.
pub fn bs_psys_simple_color_modifier_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1950,
        crate::particles::modifier_base::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let object = this.addr();
    for field in [
        FADE_IN,
        FADE_OUT,
        COLOR1_END,
        COLOR2_START,
        COLOR2_END,
        COLOR3_START,
    ] {
        engine_core::typed_call!(crate::anim_keys::FAMILY, 0x00a3_da50, crate::anim_keys::key_ops::stream_write_u32(e, crate::word_as(stream), crate::word_as(object.wrapping_add(field))); registers stream, object.wrapping_add(field));
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_98a0,
            crate::nimain::color::color_a_save_binary(
                e,
                crate::word_as(object.wrapping_add(color)),
                crate::word_as(stream)
            )
        );
    }
}

// Typed from 00c60a10
/// Compare the transition floats in field order using x87 semantics.
pub fn bs_psys_simple_color_modifier_is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1830,
        crate::particles::modifier_base::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .u8()
        == 0
    {
        return false;
    }
    let object = this.addr();
    for field in [
        FADE_IN,
        FADE_OUT,
        COLOR1_END,
        COLOR2_START,
        COLOR2_END,
        COLOR3_START,
    ] {
        let theirs = x87_load32(e.mem.u32(other.wrapping_add(field)));
        let mine = x87_load32(e.mem.u32(object.wrapping_add(field)));
        if mine != theirs {
            return false;
        }
    }
    for color in [COLOR1, COLOR2, COLOR3] {
        let equal = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_4cc0,
            crate::cell_refs::scene_effects::equal_float_lanes(
                e,
                crate::word_as(other.wrapping_add(color)),
                crate::word_as(object.wrapping_add(color))
            )
        ))
        .u8();
        if equal == 0 {
            return false;
        }
    }
    true
}

// Typed from 00c60b20
/// Format the color transitions as percentages for the viewer.
pub fn bs_psys_simple_color_modifier_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_19e0,
        crate::particles::modifier_base::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let object = this.addr();
    // The ten string locals, from EBP-0x28 (the last) to EBP-4 (the first).
    e.with_stack(0x28, |e, slots| {
        let mut slot = slots.addr().wrapping_add(0x24);
        let name = e.global::<u32>(RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(name)); registers name).u32();
        e.mem.set_u32(slot, text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        let scale = e.mem.f64(PERCENT_SCALE);
        for (field, label) in [
            (COLOR1_END, COLOR1_END_LABEL),
            (COLOR2_START, COLOR2_START_LABEL),
            (COLOR2_END, COLOR2_END_LABEL),
            (COLOR3_START, COLOR3_START_LABEL),
            (FADE_IN, FADE_IN_LABEL),
            (FADE_OUT, FADE_OUT_LABEL),
        ] {
            let value = rounded(x87_load32(e.mem.u32(object.wrapping_add(field))) * scale);
            let shown = x87_quiet_bits(store_float(value));
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e,crate::word_as(label),crate::word_as(shown)); registers label, shown)
                .u32();
            slot = slot.wrapping_sub(4);
            e.mem.set_u32(slot, text);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        }
        for (color, label) in [
            (COLOR1, COLOR1_LABEL),
            (COLOR2, COLOR2_LABEL),
            (COLOR3, COLOR3_LABEL),
        ] {
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_9720, crate::nimain::color::color_a_get_viewer_string(e,crate::word_as(object.wrapping_add(color)),crate::word_as(label)); registers object.wrapping_add(color), label)
                .u32();
            slot = slot.wrapping_sub(4);
            e.mem.set_u32(slot, text);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        }
    });
}

use crate::native::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_0950,
            bs_psys_simple_color_modifier_save_binary(Ptr, Ptr)
        ),
        entry!(0x00c6_0a10, bs_psys_simple_color_modifier_is_equal(Ptr, u32)-> bool),
        entry!(
            0x00c6_0b20,
            bs_psys_simple_color_modifier_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_0d40, fn_00c60d40(Ptr)-> u32),
        entry!(0x00c6_0910, fn_00c60910(Ptr, Ptr)),
        entry!(0x00c6_0930, fn_00c60930(Ptr, Ptr)-> u8),
        entry!(0x00c6_0240, fn_00c60240(Ptr)-> Ptr),
        entry!(0x00c6_0670, bs_psys_simple_color_modifier_create_clone(Ptr, u32)-> Ptr),
        entry!(0x00c6_0700, fn_00c60700(Ptr, Ptr, u32)),
        entry!(0x00c6_07d0, fn_00c607d0()-> Ptr),
        entry!(
            0x00c6_0850,
            bs_psys_simple_color_modifier_load_binary(Ptr, Ptr)
        ),
        entry!(0x00c6_0d10, bs_psys_simple_color_modifier_scalar_deleting_destructor(Ptr, u32)-> Ptr),
    ]
}
