use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// `00453a70` `BSAudio::QInstance` (Xbox PDB name in the engine map).
const BS_AUDIO_INSTANCE: u32 = 0x0045_3a70;
/// `00ad8100` `BSAudio::Precache_ov3` (Xbox PDB name in the engine map;
/// thiscall: name, flags, sound).
const BS_AUDIO_PRECACHE: u32 = 0x00ad_8100;
/// The RTTI record `NiObjectNET::GetController` is asked for.
const CONTROLLER_RTTI: u32 = 0x011d_feac;
/// The setting whose value (+4) the new controller gets (`00403e20` on it).
const CONTROLLER_RATE_HOLDER: u32 = 0x011c_93c4;
/// The callback `0040e500` receives (`00518f80`).
const CONTROLLER_CALLBACK: u32 = 0x0051_8f80;
/// `00448a80`: the word at `01202ddc` (the BSX extra data's name).
const BSX_NAME: u32 = 0x0044_8a80;

// Typed from 00519040
/// Unnamed in the engine map: makes the object's 3D for `reference`
/// (`0050ee20`) and returns it. Precaches the object's sound first when it
/// has one and the audio system does not skip it. When there is a node:
/// for an object with flag 2 at +0x84 (`00517fa0`) and a reference without flag
/// 0x00800000, adds a new controller (0x3C bytes, `008d15d0`, the value of the
/// setting at `011c93c4`, callback `00518f80`, attached through its vtable +0x98) if
/// the node has none of the RTTI at `011dfeac`, and makes sure the node has
/// `BSXFlags` extra data with bit 1 set; otherwise removes that controller
/// if the node has one.
pub fn fn_00519040(e: &mut Engine, this: Ptr, reference: u32) -> u32 {
    let node = typed_call!(
        crate::forms::FAMILY,
        0x0050_ee20,
        crate::forms::object::clone_3d_unflagged(
            e,
            crate::word_as(this),
            crate::word_as(reference)
        )
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let audio = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        if !typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
        )
        .into_ret()
        .bool()
        {
            let sound = typed_call!(
                crate::magic::FAMILY,
                0x0040_7820,
                crate::magic::effect_setting::effect_shader(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let named = typed_call!(
                crate::magic::FAMILY,
                0x0040_7820,
                crate::magic::effect_setting::effect_shader(e, crate::word_as(this))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0051_1840,
                crate::dispatch::forward::forward_to_member_get_location_name(
                    e,
                    crate::word_as(named)
                )
            )
            .into_ret()
            .u32();
            let audio = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0045_3a70,
                crate::game_update::readers::audio(e)
            );
            e.call(BS_AUDIO_PRECACHE, &args![audio, name, 0x121u32, sound]);
        }
    }
    if node == 0 {
        return node;
    }
    let controller = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(node),
            crate::word_as(CONTROLLER_RTTI)
        )
    )
    .addr();
    let animates = typed_call!(
        crate::forms::FAMILY,
        0x0051_7fa0,
        crate::forms::operations::tesobjectdoor_get_bool(e, crate::word_as(this))
    )
    .into_ret()
    .bool()
        && (reference == 0
            || !typed_call!(
                crate::forms::FAMILY,
                0x0047_7ba0,
                crate::forms::fields::test_bit_23_at_8(e, crate::word_as(reference))
            )
            .into_ret()
            .bool());
    if animates {
        if controller == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x3cu32))
            )
            .into_ret()
            .u32();
            let created = if block != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x008d_15d0,
                    crate::ai::run_008d10e0::construct_distance_controller(
                        e,
                        crate::word_as(block)
                    )
                )
                .addr()
            } else {
                0
            };
            let rate_at = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(CONTROLLER_RATE_HOLDER)
                )
            )
            .into_ret()
            .u32();
            let rate = x87_quiet_bits(e.mem.u32(rate_at));
            typed_call!(
                crate::ai::FAMILY,
                0x0092_9240,
                crate::ai::fields::middlehighprocess_write_f32_at_34(
                    e,
                    crate::word_as(created),
                    crate::word_as(rate)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0040_e500,
                crate::magic::fields::spellitem_write_u32_at_38(
                    e,
                    crate::word_as(created),
                    crate::word_as(CONTROLLER_CALLBACK)
                )
            );
            e.vcall(created, 0x98, &args![node]);
        }
        let name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a80,
            crate::cell_refs::fields::modelloader_read_addon_node_name(e)
        );
        let mut flags = typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(name))
        )
        .addr();
        if flags == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
            )
            .into_ret()
            .u32();
            flags = if block != 0 {
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00c4_2f70,
                    crate::nimain::flags::construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            let name = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8a80,
                crate::cell_refs::fields::modelloader_read_addon_node_name(e)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_bc40,
                crate::nimain::object_net::add_extra_data(
                    e,
                    crate::word_as(node),
                    crate::word_as(name),
                    crate::word_as(flags)
                )
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0051_9230,
            crate::forms::operations::clear_2(
                e,
                crate::word_as(Ptr::<()>::new(flags)),
                crate::word_as(1u32),
                crate::word_as(1u8)
            )
        );
    } else if controller != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_c480,
            crate::nimain::object_net::remove_controller(
                e,
                crate::word_as(node),
                crate::word_as(controller)
            )
        );
    }
    node
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0051_9040, fn_00519040(Ptr, u32) -> u32)]
}
