use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `00401000` (`cdecl`, one word): allocates a block.
const ALLOCATE: u32 = 0x0040_1000;
/// `0044a670` (`cdecl`): the length of a C string.
const STRING_LENGTH: u32 = 0x0044_a670;

// Typed from 004fa500
/// Adds an entry (no Xbox PDB name; `thiscall`, `RET 0xc`): nothing (null)
/// for a null or empty `name` or a zero `priority`; otherwise a new
/// 0x10-byte entry ([`fn_004fa5e0`]; null when the allocation fails, and
/// then the stores below write at low addresses as in the exe) gets the
/// priority, a copy of the name ([`fn_004fa670`]) and the flag, and goes
/// into the list ([`fn_004fa610`]). Returns the entry.
pub fn fn_004fa500(e: &mut Engine, this: Ptr, priority: i8, name: u32, flag: u8) -> u32 {
    if name == 0 || priority == 0 {
        return 0;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    )
    .into_ret()
    .u32()
        == 0
    {
        return 0;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    let entry = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x004f_a5e0,
            crate::forms::lifecycle::construct_5(e, crate::word_as(Ptr::<()>::new(block)))
        )
        .addr()
    };
    e.mem.set_i8(entry, priority);
    typed_call!(
        crate::forms::FAMILY,
        0x004f_a670,
        crate::forms::methods::update_free(
            e,
            crate::word_as(Ptr::<()>::new(entry)),
            crate::word_as(name)
        )
    );
    e.mem.set_u8(entry.wrapping_add(1), flag);
    typed_call!(
        crate::forms::FAMILY,
        0x004f_a610,
        crate::forms::methods::test_string_length(
            e,
            crate::word_as(this),
            crate::word_as(Ptr::<()>::new(entry))
        )
    );
    entry
}

/// `00409140` (`thiscall`): the first node of the entry list.
const FIRST_NODE: u32 = 0x0040_9140;

/// The entry a list node holds (`006815c0`, then its word +0).
fn node_entry(e: &mut Engine, node: u32) -> u32 {
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item)
}

// Typed from 004fa6f0
/// Spawns the debris (`RET 0x10`: `target`, the position `point`, `count`, `scale`;
/// nothing for a null target): for each entry with a model name (+0x4) and a non-zero
/// percentage (+0x0, signed), `percentage * count / 100` pieces (at least one while fewer
/// than `count` were made), each with a direction of three `RandomFloat`s between the float
/// at `01012054` and 1.0, normalised (`004a0c10`): entries with flag bit 0 (`004fa950`) get
/// a 0x24-byte object (`00aa13e0`, constructor `00682b00` with the target, the float at
/// `010249d8`, the name, 0, `point`, the direction, the world point `011f426c` twice,
/// `scale`, 0, 0), the others a model (`006890b0`, cdecl: the target, the float at
/// `01017b78`, the name, the direction and the point by value, `scale` times the double at
/// `01020758`, 7, 0).
pub fn fn_004fa6f0(e: &mut Engine, this: Ptr, target: u32, point: u32, count: u32, scale: f32) {
    if target == 0 {
        return;
    }
    let scale_bits = scale.to_bits();
    let mut made = 0u32;
    // The frame below EBP: the direction at EBP-0x2C, the world point copy at EBP-0x3C.
    e.with_stack(0x20, |e, frame| {
        let direction = frame.addr() + 0x10;
        let world_point = frame.addr();
        let mut node = typed_call!(
            crate::magic::FAMILY,
            0x0040_9140,
            crate::magic::enchantment_item::plus_1c(e, crate::word_as(this))
        )
        .into_ret()
        .u32();
        while node != 0 {
            let entry = node_entry(e, node);
            if entry != 0 && e.mem.u32(entry + 0x4) != 0 && e.mem.u8(entry) as i8 != 0 {
                let percentage = i32::from(e.mem.u8(entry) as i8) as u32;
                let mut pieces = percentage.wrapping_mul(count) / 100;
                if pieces == 0 && made < count {
                    pieces = 1;
                }
                let mut piece = 0u32;
                while piece < pieces {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
                    for axis in 0..3 {
                        let low = x87_quiet_bits(e.global::<u32>(0x0101_2054));
                        let value = typed_call!(
                            crate::forms::FAMILY,
                            0x0047_6b70,
                            crate::forms::operations::random_float(
                                e,
                                crate::word_as(low),
                                crate::word_as(0x3f80_0000u32)
                            )
                        )
                        .into_ret()
                        .f64();
                        e.mem.set_u32(direction + 4 * axis, x87_store32(value));
                    }
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x004a_0c10,
                        crate::dispatch::math::normalize(e, crate::word_as(direction))
                    );
                    if typed_call!(
                        crate::forms::FAMILY,
                        0x004f_a950,
                        crate::forms::methods::get_offset_6(
                            e,
                            crate::word_as(Ptr::<()>::new(entry))
                        )
                    )
                    .into_ret()
                    .bool()
                    {
                        for word in 0..3 {
                            let value = e.global::<u32>(0x011f_426c + 4 * word);
                            e.mem.set_u32(world_point + 4 * word, value);
                        }
                        let block = typed_call!(
                            crate::crt::FAMILY,
                            0x00aa_13e0,
                            crate::crt::ni_file::allocate(e, crate::word_as(0x24u32))
                        )
                        .into_ret()
                        .u32();
                        if block != 0 {
                            let angle = x87_quiet_bits(e.global::<u32>(0x0102_49d8));
                            let name = e.mem.u32(entry + 0x4);
                            e.call(
                                0x0068_2b00,
                                &args![
                                    block,
                                    target,
                                    angle,
                                    name,
                                    0u32,
                                    point,
                                    direction,
                                    world_point,
                                    world_point,
                                    x87_quiet_bits(scale_bits),
                                    0u32,
                                    0u32
                                ],
                            );
                        }
                    } else {
                        let scaled = x87_store32(x87_mul(
                            x87_load32(scale_bits),
                            e.global::<f64>(0x0102_0758),
                        ));
                        let position =
                            [e.mem.u32(point), e.mem.u32(point + 4), e.mem.u32(point + 8)];
                        let turned = [
                            e.mem.u32(direction),
                            e.mem.u32(direction + 4),
                            e.mem.u32(direction + 8),
                        ];
                        let name = e.mem.u32(entry + 0x4);
                        let size = x87_quiet_bits(e.global::<u32>(0x0101_7b78));
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0068_90b0,
                            crate::magic::effect_updates::create_particle(
                                e,
                                crate::word_as(target),
                                crate::word_as(size),
                                crate::word_as(name),
                                crate::word_as(turned[0]),
                                crate::word_as(turned[1]),
                                crate::word_as(turned[2]),
                                crate::word_as(position[0]),
                                crate::word_as(position[1]),
                                crate::word_as(position[2]),
                                crate::word_as(x87_quiet_bits(scaled)),
                                crate::word_as(7u32),
                                crate::word_as(0u32)
                            )
                        );
                    }
                    made = made.wrapping_add(1);
                    piece += 1;
                }
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004f_a500, fn_004fa500(Ptr, i8, u32, u8) -> u32),
        entry!(0x004f_a6f0, fn_004fa6f0(Ptr, u32, u32, u32, f32)),
    ]
}
