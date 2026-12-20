//! `BSMain/bspsysstripupdatemodifier.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c5ff90
/// Use base particle linking for the strip update modifier.
pub fn fn_00c5ff90(e: &mut Engine, this: Ptr, stream: Ptr) {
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

// Typed from 00c5ffb0
/// Register the strip modifier through its particle base.
pub fn fn_00c5ffb0(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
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

// Typed from 00c600f0
/// Return the strip update descriptor at 0x01204388.
pub fn fn_00c600f0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_4388
}

/// `BSPSysStripUpdateModifier` (Xbox PDB, 0x1C bytes): vtable `010c32c4`;
/// `fUpdateDeltaTime` (`f32`) at +0x18.
const VTABLE: u32 = 0x010c_32c4;
const MODIFIER_SIZE: u32 = 0x1c;
const UPDATE_DELTA_TIME: u32 = 0x18;
/// The class's `ms_RTTI` (its first word is the class name) and `"fUpdateDeltaTime"`.
const RTTI: u32 = 0x0120_4388;
const UPDATE_DELTA_TIME_LABEL: u32 = 0x010c_3368;

// Typed from 00c5fd30
/// Initialize particle modifier state for strip updates.
pub fn fn_00c5fd30(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1720,
        crate::particles::modifier_base::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    this
}

// Typed from 00c5fd50
/// Restore strip dispatch before destroying the modifier base.
pub fn bs_psys_strip_update_modifier_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1750,
        crate::particles::modifier_base::destruct(e, crate::word_as(this))
    );
}

// Typed from 00c5fd70
/// Initialize the strip point selected by the 16-bit index.
pub fn bs_psys_strip_update_modifier_initialize(e: &mut Engine, _this: Ptr, data: u32, index: u16) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c2_5d40,
        crate::particles::strip_data::initialize_point(
            e,
            crate::word_as(data),
            crate::word_as(u32::from(index))
        )
    );
}

// Typed from 00c5fda0
/// Check elapsed time separately for each strip point.
pub fn bs_psys_strip_update_modifier_update(e: &mut Engine, this: Ptr, time: f32, data: u32) {
    let count = e.mem.u16(data.wrapping_add(0x50));
    let mut point = e.mem.u32(data.wrapping_add(0x70));
    let mut index = 0u16;
    while index < count {
        let point_time = engine_core::typed_call!(crate::particles::FAMILY, 0x00c2_5de0, crate::particles::strip_data::last_time(e,crate::word_as(data),crate::word_as(u32::from(index))); registers data, u32::from(index))
            .f64();
        let passed = store_float(rounded(x87_m32(time.to_bits()) - point_time));
        let passed = x87_load32(passed);
        let delta = x87_load32(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
        if delta < passed {
            engine_core::typed_call!(
                crate::particles::FAMILY,
                0x00c2_6120,
                crate::particles::strip_data::add_point(
                    e,
                    crate::word_as(data),
                    crate::word_as(u32::from(index)),
                    crate::word_as(x87_quiet_bits(time.to_bits()))
                )
            );
        }
        index = index.wrapping_add(1);
        point = point.wrapping_add(0x1c);
    }
    let _ = point;
}

// Typed from 00c5fe30
// Translation incomplete: 00c5fe30 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2ffc2, state variable) is not translated
/// Build the strip update clone in a 28-byte allocation.
pub fn bs_psys_strip_update_modifier_create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(MODIFIER_SIZE)); registers MODIFIER_SIZE).u32();
    let clone = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(FAMILY, 0x00c5_fd30, fn_00c5fd30(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c5_fec0, fn_00c5fec0(e, this, clone, cloning));
    clone
}

// Typed from 00c5fec0
/// Copy the strip interval along with common modifier fields.
pub fn fn_00c5fec0(e: &mut Engine, this: Ptr, destination: Ptr, cloning: u32) {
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
}

// Typed from 00c5fee0
// Translation incomplete: 00c5fee0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2ffec, state variable) is not translated
/// Construct a strip update modifier for stream loading.
pub fn fn_00c5fee0(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(MODIFIER_SIZE)); registers MODIFIER_SIZE).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(FAMILY, 0x00c5_fd30, fn_00c5fd30(e, Ptr::new(block)))
}

// Typed from 00c5ff60
/// Read the strip update interval after the common modifier data.
pub fn fn_00c5ff60(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_18b0,
        crate::particles::modifier_base::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::anim_keys::FAMILY,
        0x00a2_6df0,
        crate::anim_keys::key_ops::stream_read_u32(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr().wrapping_add(UPDATE_DELTA_TIME))
        )
    );
}

// Typed from 00c5ffd0
/// Append the strip interval to the saved modifier record.
pub fn fn_00c5ffd0(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_1950,
        crate::particles::modifier_base::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(crate::anim_keys::FAMILY, 0x00a3_da50, crate::anim_keys::key_ops::stream_write_u32(e, crate::word_as(stream), crate::word_as(this.addr().wrapping_add(UPDATE_DELTA_TIME))); registers stream, this.addr().wrapping_add(UPDATE_DELTA_TIME));
}

// Typed from 00c60000
/// Require equal update intervals as well as equal base modifiers.
pub fn bs_psys_strip_update_modifier_is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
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
    let theirs = x87_load32(e.mem.u32(other.wrapping_add(UPDATE_DELTA_TIME)));
    let mine = x87_load32(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
    mine == theirs
}

// Typed from 00c60050
/// Add the strip update interval to the viewer output.
pub fn bs_psys_strip_update_modifier_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::particles::FAMILY,
        0x00c3_19e0,
        crate::particles::modifier_base::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(8, |e, slots| {
        let name = e.global::<u32>(RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(name)); registers name).u32();
        let slot = slots.addr().wrapping_add(4);
        e.mem.set_u32(slot, text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        let delta = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(UPDATE_DELTA_TIME)));
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e,crate::word_as(UPDATE_DELTA_TIME_LABEL),crate::word_as(delta)); registers UPDATE_DELTA_TIME_LABEL, delta)
            .u32();
        e.mem.set_u32(slots.addr(), text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slots)));
    });
}

// Typed from 00c600c0
/// Clean up the strip modifier and optionally free its storage.
pub fn bs_psys_strip_update_modifier_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00c5_fd50,
        bs_psys_strip_update_modifier_destructor(e, this)
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(MODIFIER_SIZE))
        );
    }
    this
}

use crate::native::rounded;

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c5_fd30, fn_00c5fd30(Ptr)-> Ptr),
        entry!(0x00c5_fd50, bs_psys_strip_update_modifier_destructor(Ptr)),
        entry!(
            0x00c5_fd70,
            bs_psys_strip_update_modifier_initialize(Ptr, u32, u16)
        ),
        entry!(
            0x00c5_fda0,
            bs_psys_strip_update_modifier_update(Ptr, f32, u32)
        ),
        entry!(0x00c5_fe30, bs_psys_strip_update_modifier_create_clone(Ptr, u32)-> Ptr),
        entry!(0x00c5_fec0, fn_00c5fec0(Ptr, Ptr, u32)),
        entry!(0x00c5_fee0, fn_00c5fee0()-> Ptr),
        entry!(0x00c5_ff60, fn_00c5ff60(Ptr, Ptr)),
        entry!(0x00c5_ffd0, fn_00c5ffd0(Ptr, Ptr)),
        entry!(0x00c6_0000, bs_psys_strip_update_modifier_is_equal(Ptr, u32)-> bool),
        entry!(
            0x00c6_0050,
            bs_psys_strip_update_modifier_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_00c0, bs_psys_strip_update_modifier_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(0x00c6_00f0, fn_00c600f0(Ptr)-> u32),
        entry!(0x00c5_ff90, fn_00c5ff90(Ptr, Ptr)),
        entry!(0x00c5_ffb0, fn_00c5ffb0(Ptr, Ptr)-> u8),
    ]
}
