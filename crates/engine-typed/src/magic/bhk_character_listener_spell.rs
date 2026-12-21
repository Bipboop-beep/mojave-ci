//! `bhkCharacterListenerSpell` (the Xbox PDB unit `fallout shared/magic/bhkcharacterlistenerspell`,
//! translated in `bhkcharacterlistenerspell.rs`), native: the Havok proxy's linear velocity, two
//! constant getters, and the listener that stores velocity and unit w into character entries.
//!
//! **Native.** Calls into this family go through `typed_call!`; the Havok proxy thunk and the
//! model-loader helpers stay by address.
//!
//! **Floats.** The unit vector's four floats are arguments, not maths.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// A virtual thunk (`00c89720`, `this`): jumps through vtable slot 0x94; the engine map names
/// it `bhkCharacterProxy::UnMarkRead`.
const THUNK_SLOT_94: u32 = 0x00c8_9720;
/// `004a3f10` (thiscall, one word; unnamed).
const SET_VALUE: u32 = 0x004a_3f10;
/// The player pointer (`011dea3c`).
const PLAYER_POINTER: u32 = 0x011d_ea3c;

// Typed from 00807080
pub fn bhk_character_proxy_get_hk_linear_velocity(e: &mut Engine, this: Ptr) -> u32 {
    let proxy = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(this))
    );
    let mut velocity = typed_call!(
        crate::scene::FAMILY,
        0x0045_8b20,
        crate::scene::frame::zero_vector(e)
    )
    .addr();
    if proxy != 0 {
        e.call(THUNK_SLOT_94, &args![this]);
        velocity = typed_call!(
            crate::havok::FAMILY,
            0x00ca_c950,
            crate::havok::methods::hkp_character_proxy_get_linear_velocity(
                e,
                crate::word_as(proxy)
            )
        )
        .addr();
        e.call(THUNK_SLOT_94, &args![this]);
    }
    velocity
}

// Typed from 00806f00
pub fn fn_00806f00(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0126_8344
}

// Typed from 00806f10
/// Unnamed (`bhkcharacterlistenerspell`): answers 0xc0 without reading the receiver;
/// takes only `this` (plain `RET`).
pub fn fn_00806f10(_e: &mut Engine, _this: Ptr) -> u32 {
    0xc0
}

/// The two stores `fn_00806f20` makes into an entry: the receiver's Havok linear velocity
/// (`00807080`) through `004a3f10` on `entry + 0x10`, then the vector `005532a0` builds in
/// `block` from (0, 0, 0, 1) on `entry`.
fn store_velocity_and_unit_w(e: &mut Engine, this: Ptr, entry: u32, block: u32) {
    let velocity = typed_call!(
        FAMILY,
        0x0080_7080,
        bhk_character_proxy_get_hk_linear_velocity(e, this)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(entry.wrapping_add(0x10)),
            crate::word_as(velocity)
        )
    );
    let vector = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_32a0,
        crate::cell_refs::cell_state::create_vector(
            e,
            crate::word_as(block),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(1.0f32)
        )
    ))
    .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(entry),
            crate::word_as(vector)
        )
    );
}

// Typed from 00806f20
/// Unnamed (`bhkcharacterlistenerspell`; thiscall with two words, `RET 8`): walks the
/// `*(table + 0x4c)` entries of 0x40 bytes at `*(table + 0x48)`. For each index the object
/// `00807770(source, index)` gives is looked at through its word +0x48: when `004b59f0`
/// is 0 and the `0043b4d0` kind (of the `0043b540` word stored by `008c71b0`) is not 0x1e,
/// the entry gets this proxy's linear velocity (+0x10) and the vector (0, 0, 0, 1); when
/// `004b59f0` is set and `00807730` of that word is the player's `0089f4e0` word, the
/// entry gets the same and the walk ends.
pub fn fn_00806f20(e: &mut Engine, this: Ptr, source: u32, table: u32) {
    e.with_stack(0x60, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x60 - offset;
        let count = e.mem.i32(table + 0x4c);
        let mut index = 0i32;
        while index < count {
            let entry = ((index as u32) << 6).wrapping_add(e.mem.u32(table + 0x48));
            let object = typed_call!(
                crate::magic::FAMILY,
                0x0080_7770,
                crate::magic::telekinesis::element_at(
                    e,
                    crate::word_as(source),
                    crate::word_as(index)
                )
            );
            let word = e.mem.u32(object + 0x48);
            let test = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(word))
            );
            let word = e.mem.u32(object + 0x48);
            let value = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b540,
                crate::dispatch::scene::handle_3d(e, crate::word_as(word))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(
                    e,
                    crate::word_as(local(0x20)),
                    crate::word_as(value)
                )
            );
            let kind = typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(local(0x20)))
            );
            if test == 0 {
                if kind != 0x1e {
                    store_velocity_and_unit_w(e, this, entry, local(0x40));
                }
            } else {
                let word = e.mem.u32(object + 0x48);
                let owner = typed_call!(
                    crate::magic::FAMILY,
                    0x0080_7730,
                    crate::magic::telekinesis::reference_of_body_entry(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
                if owner != 0 {
                    let player = e.global::<u32>(PLAYER_POINTER);
                    if owner
                        == typed_call!(
                            crate::ai::FAMILY,
                            0x0089_f4e0,
                            crate::ai::actor_p3::fn_0089f4e0(e, crate::word_as(player))
                        )
                    {
                        store_velocity_and_unit_w(e, this, entry, local(0x60));
                        break;
                    }
                }
            }
            index += 1;
        }
    });
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_6f00, fn_00806f00(Ptr) -> u32),
        entry!(0x0080_6f10, fn_00806f10(Ptr) -> u32),
        entry!(0x0080_6f20, fn_00806f20(Ptr, u32, u32)),
        entry!(0x0080_7080, bhk_character_proxy_get_hk_linear_velocity(Ptr) -> u32),
    ]
}
