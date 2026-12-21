use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectREFR` (Xbox PDB), 0x68 bytes on the PC; offsets are the Xbox
    /// ones minus 0x10 (see the module notes). The `TESForm` base is the first
    /// 0x18 bytes.
    pub struct TESObjectREFR: 0x68 {
        /// Vtable pointer of the `TESChildCell` base.
        0x18 vfptrTESChildCell: u32,
        /// `pRandomSound` (Xbox PDB): `TESSound*`.
        0x1C pRandomSound: Ptr,
        /// `data` (Xbox PDB): the embedded [`OBJ_REFR`].
        0x20 data: Inline<OBJ_REFR>,
        /// `fRefScale` (Xbox PDB).
        0x3C fRefScale: f32,
        /// `pParentCell` (Xbox PDB): `TESObjectCELL*`.
        0x40 pParentCell: Ptr,
        /// `pLoadedData` (Xbox PDB): `LOADED_REF_DATA*`.
        0x64 pLoadedData: Ptr,
    }
}

layout! {
    /// `OBJ_REFR` (Xbox PDB), 0x1C bytes: the reference's base object,
    /// rotation and position (two `NiPoint3`).
    #[allow(non_camel_case_types)]
    pub struct OBJ_REFR: 0x1c {
        /// `pObjectReference` (Xbox PDB): `TESBoundObject*`.
        0x00 pObjectReference: Ptr,
        /// `Angle` (Xbox PDB), `NiPoint3`.
        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,
        /// `Location` (Xbox PDB), `NiPoint3`.
        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}
const GLOBAL_PLAYER: u32 = 0x011d_ea3c;

/// Gives the 3D object `node` a velocity record built from `value` and the
/// two flag words: `0043d410(record, value, a, b)`, then `00a59c60`.
fn set_velocity(e: &mut Engine, node: u32, value: f32, a: u32, b: u32) {
    e.with_stack(0xc, |e, record| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(record),
                crate::word_as(value),
                crate::word_as(a),
                crate::word_as(b)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
        );
    });
}
const SCRAP_HEAP_OF_THREAD: u32 = 0x00aa_42e0;
const SCRAP_HEAP_ALLOCATE: u32 = 0x00aa_54a0;
const SCRAP_HEAP_DEALLOCATE: u32 = 0x00aa_5610;
const FORMAT_TO_BUFFER: u32 = 0x0040_6d00;
const FORMAT_TWO_DECIMALS: u32 = 0x0103_0018;
const SCRAP_ALIGNMENT: u32 = 0x010a_2720;
const SCALE_MIN_DOUBLE: u32 = 0x0101_6408;
const SCALE_MIN_FLOAT: u32 = 0x0101_3ea4;
const SCALE_MAX_DOUBLE: u32 = 0x0102_0758;
const SCALE_MAX_FLOAT: u32 = 0x0101_7b78;

// Typed from 00567490
/// Not named in the Xbox PDB: sets the reference's scale (`fRefScale`) from
/// `value` rounded through its two decimals as text (`"%.2f"`, then `atof`),
/// clamped to 0.01 .. 10.0, and applies it to the 3D: the node scale is set
/// and a zero velocity record given. For an actor the character
/// controller's two floats at +0x550 / +0x554 are kept across the
/// virtual `+0x2a0` / `+0x1c4` calls, the saved acquire object is told
/// (virtual `+0x290` with a one-word handle holding 0) and the player is
/// refreshed. Returns at once when `00444ed0` holds and the base form is
/// not of type 4. The 0x20-byte scrap-heap block holds the text.
pub fn fn_00567490(e: &mut Engine, this: Ptr<TESObjectREFR>, value: f32) {
    let me = this.addr();
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4ed0,
        crate::cell_refs::methods::modelloader_query_reference_process_slot(e, crate::word_as(me))
    )
    .into_ret()
    .bool()
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0
    {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32()
            != 4
        {
            return;
        }
    }
    // JIP LN's G78 (a fix row, `WriteRelJump(0x5674D5, SetScaleHook)` and `0x567709 EB 15`): the
    // handler answers the clamped scale's bits; the text block, its rounding and the exe's clamps
    // are passed over, and so is the block's release at the end. Words: the value's bits.
    let jip_scale = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        e.site(0x0056_74d5, &[value.to_bits()])
    } else {
        None
    };
    let (text, value) = match jip_scale {
        Some(bits) => (None, f32::from_bits(bits)),
        None => {
            let (text, value) = scale_text_rounded(e, value);
            (Some(text), value)
        }
    };
    e.set(this, TESObjectREFR::fRefScale, value);
    e.vcall(me, 0x48, &args![0x10u32]);
    let scale = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7400,
        crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
    )
    .into_ret()
    .f32();
    let player = e.global::<u32>(GLOBAL_PLAYER);
    let node = if me == player {
        let first_person = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        if first_person != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0490,
                crate::animation::bone::set_scale(
                    e,
                    crate::word_as(first_person),
                    crate::word_as(scale)
                )
            );
            set_velocity(e, first_person, 0.0, 0, 0);
        }
        let player = e.global::<u32>(GLOBAL_PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(0u32))
        )
        .into_ret()
        .u32()
    } else {
        e.vcall(me, 0x1d0, &args![]).u32()
    };
    if node != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
        );
        set_velocity(e, node, 0.0, 0, 0);
        if e.vcall(me, 0x100, &args![]).bool() {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(me))
            )
            .into_ret()
            .u32();
            let mut first = 0.0f32;
            let mut second = 0.0f32;
            if controller != 0 {
                first = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7730,
                    crate::cell_refs::refr_ownership::controller_float_550(
                        e,
                        crate::word_as(controller)
                    )
                )
                .into_ret()
                .f32();
                second = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7750,
                    crate::cell_refs::refr_ownership::controller_float_554(
                        e,
                        crate::word_as(controller)
                    )
                )
                .into_ret()
                .f32();
            }
            e.vcall(me, 0x2a0, &args![]);
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me)) != 0 {
                let acquire = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, me));
                e.with_stack(4, |e, handle| {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(handle),
                            crate::word_as(0u32)
                        )
                    );
                    let word = e.mem.u32(handle.addr());
                    e.vcall(acquire, 0x290, &args![word]);
                });
            }
            e.vcall(me, 0x1c4, &args![]);
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(me))
            )
            .into_ret()
            .u32();
            if controller != 0 {
                e.mem.set_f32(controller + 0x550, first);
                e.mem.set_f32(controller + 0x554, second);
            }
            // The player is read again after the controller's rebuild.
            let player = e.global::<u32>(GLOBAL_PLAYER);
            if me == player {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0096_2450,
                    crate::ai::methods::playercharacter_invoke_get_char_controller(
                        e,
                        crate::word_as(player)
                    )
                );
            }
        }
    }
    if let Some(text) = text {
        let manager = typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        )
        .addr();
        let heap = e.call(SCRAP_HEAP_OF_THREAD, &args![manager]).u32();
        e.call(SCRAP_HEAP_DEALLOCATE, &args![heap, text]);
    }
}

/// The exe's rounding of `fn_00567490` (`0x5674D5` .. `0x567554`): a 0x20-byte scrap-heap block
/// holds `value` as text with two decimals, read back (`atof`), then clamped to the exe's 0.01 ..
/// 10.0. The block (released at the end of the caller) and the rounded scale.
fn scale_text_rounded(e: &mut Engine, value: f32) -> (u32, f32) {
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    )
    .addr();
    let heap = e.call(SCRAP_HEAP_OF_THREAD, &args![manager]).u32();
    let alignment = e.global::<u32>(SCRAP_ALIGNMENT);
    let text = e
        .call(SCRAP_HEAP_ALLOCATE, &args![heap, 0x20u32, alignment])
        .u32();
    e.call(
        FORMAT_TO_BUFFER,
        &args![text, 0x200u32, FORMAT_TWO_DECIMALS, f64::from(value)],
    );
    let mut value = typed_call!(
        crate::crt::FAMILY,
        0x00ec_a573,
        crate::crt::str2::atof(e, crate::word_as(text))
    )
    .into_ret()
    .f64() as f32;
    let low: f64 = e.global(SCALE_MIN_DOUBLE);
    if f64::from(value) < low {
        value = e.global(SCALE_MIN_FLOAT);
    }
    let high: f64 = e.global(SCALE_MAX_DOUBLE);
    if f64::from(value) > high {
        value = e.global(SCALE_MAX_FLOAT);
    }
    (text, value)
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0056_7490, fn_00567490(Ptr<TESObjectREFR>, f32))]
}
