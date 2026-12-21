use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The table of 8-byte state entries (`0x011a55b0`); the byte at `+4` of entry `kind`
/// (`0x011a55b4`) says the state's value is a set of bits.
const STATE_IS_BITS: u32 = 0x011a_55b4;
/// `005bd5c0` (unnamed): `thiscall` on the world-state array, one word (`RET 4`): the value
/// of state `kind`.
const STATE_VALUE: u32 = 0x005b_d5c0;
/// `009aa140` (unnamed, `run_009aa120`): `cdecl`, the name of state `kind`.
const STATE_NAME: u32 = 0x009a_a140;
/// `009aa1b0` (unnamed, `run_009aa120`): `cdecl`, the name of a value of state `kind`.
const VALUE_NAME: u32 = 0x009a_a1b0;
/// `00406d00` (unnamed): `cdecl` formatter (buffer, size, format, ...).
const FORMAT_INTO: u32 = 0x0040_6d00;
/// `0044a670` (unnamed, `tesobject.cpp` per the engine map): `cdecl`, one word; the
/// string's length.
const STRING_LENGTH: u32 = 0x0044_a670;
/// `00406d50` (unnamed): `cdecl` (buffer, room, text); appends the text.
const APPEND_STRING: u32 = 0x0040_6d50;
/// `"%s: %s"` (`0x01012600`), `", %s"` (`0x0108ea18`) and `"%s: None"` (`0x0108ea0c`).
const NAME_VALUE_FORMAT: u32 = 0x0101_2600;
const NEXT_VALUE_FORMAT: u32 = 0x0108_ea18;
const NO_VALUE_FORMAT: u32 = 0x0108_ea0c;

/// `00979260` (unnamed): `thiscall`, a float in `ST0`.
const BEAM_LENGTH: u32 = 0x0097_9260;
/// `1.0` (`double`, `0x01012070`).
const ONE: u32 = 0x0101_2070;
/// `009abd00` (unnamed, `run_009ab9c0`): `thiscall`, three words (`RET 0xc`).
const UPDATE_BEAM: u32 = 0x009a_bd00;
/// `00874480` (unnamed, `main.cpp` per the engine map): `thiscall`, a word.
const SOURCE_OBJECT: u32 = 0x0087_4480;
/// `0043d410` (unnamed, `modelloader.cpp`): `thiscall`, three words (`RET 0xc`); constructs
/// a point.
const POINT_CONSTRUCT: u32 = 0x0043_d410;
/// `00461130` (unnamed): `thiscall`, returns `this + 0x68` (the node's world rotation).
const WORLD_ROTATE: u32 = 0x0046_1130;
/// `NiMatrix3::Inverse` (`004b45b0`, Xbox PDB): `thiscall`, one word (`RET 4`): the out
/// matrix; returns it.
const MATRIX_INVERSE: u32 = 0x004b_45b0;
/// `NiMatrix3::operator*` (`0043f8d0`, engine map `NiMatrix3::operatorP`): `thiscall`, two
/// words (`RET 8`): the out matrix and the other; returns the out matrix.
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;

// Typed from 009aae70
/// Unnamed in the engine map (`thiscall`, `RET 0xc`): writes state `kind` and its value
/// (`005bd5c0`) into `buffer` (`size` bytes). A plain state is `"%s: %s"` (`009aa140`'s and
/// `009aa1b0`'s names); a set of bits lists the name of each set bit (the first with
/// `"%s: %s"`, then each as `", %s"` formatted into a 0x104-byte stack buffer and appended,
/// `00406d50` with the room left after `0044a670`), or `"%s: None"` when none is set.
pub fn fn_009aae70(e: &mut Engine, this: Ptr, buffer: u32, size: u32, kind: u32) {
    let current = typed_call!(
        crate::scripts::FAMILY,
        0x005b_d5c0,
        crate::scripts::components::tesscriptfunctions_get_stride(
            e,
            crate::word_as(this),
            crate::word_as(kind)
        )
    )
    .into_ret()
    .u32();
    if e.mem.u8(kind.wrapping_mul(8).wrapping_add(STATE_IS_BITS)) != 0 {
        let mut written = false;
        let mut bit = 0u32;
        while bit < 0x20 {
            if 1u32.wrapping_shl(bit) & current != 0 {
                if !written {
                    let value_name = typed_call!(
                        crate::ai::FAMILY,
                        0x009a_a1b0,
                        crate::ai::run_009aa120::fn_009aa1b0(
                            e,
                            crate::word_as(kind),
                            crate::word_as(bit)
                        )
                    )
                    .into_ret()
                    .u32();
                    let state_name = typed_call!(
                        crate::ai::FAMILY,
                        0x009a_a140,
                        crate::ai::actor_state::get_stride_4(e, crate::word_as(kind))
                    )
                    .into_ret()
                    .u32();
                    e.call(
                        FORMAT_INTO,
                        &args![buffer, size, NAME_VALUE_FORMAT, state_name, value_name],
                    );
                } else {
                    let value_name = typed_call!(
                        crate::ai::FAMILY,
                        0x009a_a1b0,
                        crate::ai::run_009aa120::fn_009aa1b0(
                            e,
                            crate::word_as(kind),
                            crate::word_as(bit)
                        )
                    )
                    .into_ret()
                    .u32();
                    e.with_stack(0x104, |e, text| {
                        e.call(
                            FORMAT_INTO,
                            &args![text, 0x104u32, NEXT_VALUE_FORMAT, value_name],
                        );
                        let length = typed_call!(
                            crate::forms::FAMILY,
                            0x0044_a670,
                            crate::forms::debug_string::text_length(e, crate::word_as(buffer))
                        )
                        .into_ret()
                        .u32();
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d50,
                            crate::crt::game_wrappers::strcat_s(
                                e,
                                crate::word_as(buffer),
                                crate::word_as(size.wrapping_sub(length)),
                                crate::word_as(text)
                            )
                        );
                    });
                }
                written = true;
            }
            bit = bit.wrapping_add(1);
        }
        if !written {
            let state_name = typed_call!(
                crate::ai::FAMILY,
                0x009a_a140,
                crate::ai::actor_state::get_stride_4(e, crate::word_as(kind))
            )
            .into_ret()
            .u32();
            e.call(
                FORMAT_INTO,
                &args![buffer, size, NO_VALUE_FORMAT, state_name],
            );
        }
    } else {
        let value_name = typed_call!(
            crate::ai::FAMILY,
            0x009a_a1b0,
            crate::ai::run_009aa120::fn_009aa1b0(e, crate::word_as(kind), crate::word_as(current))
        )
        .into_ret()
        .u32();
        let state_name = typed_call!(
            crate::ai::FAMILY,
            0x009a_a140,
            crate::ai::actor_state::get_stride_4(e, crate::word_as(kind))
        )
        .into_ret()
        .u32();
        e.call(
            FORMAT_INTO,
            &args![buffer, size, NAME_VALUE_FORMAT, state_name, value_name],
        );
    }
}

// Typed from 009ab160
/// Unnamed in the engine map (`ECX` only; a `ContinuousBeamProjectile` function): with a
/// node (slot `+0x1d0`), updates the beam (`009abd00` with the node, the length `00979260`
/// raised to 1.0 when below it, and 0.0); then with a source object (`00874480`, its slot
/// `+0x20c`) passes a zero point (`0043d410`) to the node's slot `+0xb8` and stores at
/// `+0x94` the node's world rotation (`00461130` of slot `+0x1d0` again) times the inverse
/// of the source's (`004b45b0`, `0043f8d0`; nine words copied).
pub fn fn_009ab160(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    let node = e.vcall(p, 0x1d0, &[]).u32();
    if node == 0 {
        return;
    }
    let length = typed_call!(
        crate::ai::FAMILY,
        0x0097_9260,
        crate::ai::fields::read_f32_at_d4(e, crate::word_as(this))
    )
    .into_ret()
    .f64();
    let mut length = x87_store32(length);
    let one = f64::from_bits(e.mem.u64(ONE));
    if x87_load32(length) < one {
        length = 1.0f32.to_bits();
    }
    typed_call!(
        crate::ai::FAMILY,
        0x009a_bd00,
        crate::ai::run_009ab9c0::fit_tree(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(x87_quiet_bits(length)),
            crate::word_as(0.0f32.to_bits())
        )
    );
    let source = if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        != 0
    {
        let object = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        e.vcall(object, 0x20c, &[]).u32()
    } else {
        0
    };
    if source == 0 {
        return;
    }
    e.with_stack(0x60, |e, frame| {
        let point = frame.addr();
        let inverse_out = frame.addr() + 0xc;
        let product_out = frame.addr() + 0x30;
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(point),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        e.vcall(node, 0xb8, &args![point]);
        let source_rotate = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(source))
        )
        .into_ret()
        .u32();
        let inverse = typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(source_rotate),
                crate::word_as(inverse_out)
            )
        )
        .addr();
        let own = e.vcall(p, 0x1d0, &[]).u32();
        let own_rotate = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(own))
        )
        .into_ret()
        .u32();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(own_rotate),
                crate::word_as(product_out),
                crate::word_as(inverse)
            )
        )
        .addr();
        let words = e.mem.bytes(product, 0x24);
        e.mem.write(p + 0x94, &words);
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009a_ae70, fn_009aae70(Ptr, u32, u32, u32)),
        entry!(0x009a_b160, fn_009ab160(Ptr)),
    ]
}
