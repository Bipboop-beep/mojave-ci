use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `abs` (`00ec7d40`, cdecl), the random index (`00944460`, cdecl: low and high),
/// the reels' spin (`007c56e0`, `thiscall`) and `SlotMachineMenu::InterpretSpin`
/// (`007c5760`, `thiscall`).
const ABS: u32 = 0x00ec_7d40;
const RANDOM_INDEX: u32 = 0x0094_4460;
const SPIN_007C56E0: u32 = 0x007c_56e0;
const INTERPRET_SPIN: u32 = 0x007c_5760;

/// The three reels' symbols at +0xe8, +0xec and +0xf0.
const REELS: u32 = 0xe8;

// Typed from 007c58f0
/// Unnamed (`thiscall`, `RET 4`: the spin's outcome; the slot machine's luck nudge). The
/// luck (+0xc8) gives a chance: `abs((luck - 5) * 10)` plus a roll of 0 to 100 must pass
/// 100, else false. Below luck 5, outcomes 4 and 5 turn every symbol 12 into 13 and 6
/// sets all reels to the first reel's symbol plus one (0 past 6), both marking +0xd8;
/// false. From luck 5 (jump table `007c5e48`): 0 respins until `007c56e0` answers at
/// least 0 and nudges the interpreted spin; 1 and 5 make two matching reels three when
/// the squared difference to the third is at most the luck; 2 redraws the two reels
/// that are not 12 (or the second and third when the first is 12, the first and third
/// when the second is) from the symbol table (+0x2c, 8 bytes a symbol, +0xd0 of them)
/// and succeeds when the spin's value beats the outcome; 4 pulls the reels around the
/// symbol 12 together (the odd one changed) when their difference is at most the luck.
/// True when a reel was changed to win.
pub fn fn_007c58f0(e: &mut Engine, this: Ptr, outcome: i32) -> bool {
    let base = this.addr();
    let luck = |e: &Engine| e.mem.i32(base + 0xc8);
    let reel_at = |index: i32| {
        base.wrapping_add(REELS)
            .wrapping_add((index as u32).wrapping_mul(4))
    };
    let reel = |e: &Engine, index: i32| e.mem.i32(reel_at(index));
    let bonus = typed_call!(
        crate::dispatch::FAMILY,
        0x00ec_7d40,
        crate::dispatch::methods::object_get_2(
            e,
            crate::word_as(luck(e).wrapping_sub(5).wrapping_mul(10))
        )
    )
    .into_ret()
    .i32();
    let roll = typed_call!(
        crate::ai::FAMILY,
        0x0094_4460,
        crate::ai::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(0x64u32)
        )
    )
    .into_ret()
    .i32();
    if roll.wrapping_add(bonus) <= 0x64 {
        return false;
    }
    if luck(e).wrapping_sub(5) < 0 {
        if outcome < 4 {
            return false;
        }
        if outcome <= 5 {
            for k in 0..3 {
                if reel(e, k) == 0xc {
                    e.mem.set_i32(reel_at(k), 0xd);
                }
            }
            e.mem.set_u8(base + 0xd8, 1);
        } else if outcome == 6 {
            let symbol = if reel(e, 0).wrapping_add(1) > 6 {
                0
            } else {
                reel(e, 0).wrapping_add(1)
            };
            for k in [2, 1, 0] {
                e.mem.set_i32(reel_at(k), symbol);
            }
            e.mem.set_u8(base + 0xd8, 1);
        }
        return false;
    }
    let squared_difference = |e: &mut Engine, a: i32, b: i32| {
        let difference = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(
                e,
                crate::word_as(reel(e, a).wrapping_sub(reel(e, b)))
            )
        )
        .into_ret()
        .i32();
        difference.wrapping_mul(difference)
    };
    let draw = |e: &mut Engine, index: i32| {
        let count = e.mem.u32(base + 0xd0);
        let pick = typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(count)
            )
        )
        .into_ret()
        .u32();
        let symbol = e.mem.i32(
            base.wrapping_add(0x2c)
                .wrapping_add(pick.wrapping_shl(1).wrapping_mul(4)),
        );
        e.mem.set_i32(reel_at(index), symbol);
    };
    match outcome {
        0 => {
            while typed_call!(
                crate::interface::FAMILY,
                0x007c_56e0,
                crate::interface::framed::slotmachinemenu_update_random(e, crate::word_as(this))
            )
            .into_ret()
            .i32()
                < outcome
            {}
            let spin = typed_call!(
                crate::interface::FAMILY,
                0x007c_5760,
                crate::interface::character_menus::slot_machine_menu_interpret_spin(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .i32();
            typed_call!(
                crate::interface::FAMILY,
                0x007c_58f0,
                crate::interface::run_007c58f0::fn_007c58f0(
                    e,
                    crate::word_as(this),
                    crate::word_as(spin)
                )
            )
            .into_ret()
            .bool()
        }
        1 | 5 => {
            if reel(e, 0) == reel(e, 1) {
                if squared_difference(e, 0, 2) <= luck(e) {
                    let symbol = reel(e, 0);
                    e.mem.set_i32(reel_at(2), symbol);
                    return true;
                }
            } else if reel(e, 0) == reel(e, 2) {
                if squared_difference(e, 0, 1) <= luck(e) {
                    let symbol = reel(e, 0);
                    e.mem.set_i32(reel_at(1), symbol);
                    return true;
                }
            } else if squared_difference(e, 1, 0) <= luck(e) {
                let symbol = reel(e, 1);
                e.mem.set_i32(reel_at(0), symbol);
                return true;
            }
            false
        }
        2 => {
            if reel(e, 0) == 0xc {
                draw(e, 1);
                draw(e, 2);
            } else if reel(e, 1) == 0xc {
                draw(e, 0);
                draw(e, 2);
            } else {
                draw(e, 0);
                draw(e, 1);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x007c_5760,
                crate::interface::character_menus::slot_machine_menu_interpret_spin(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .i32()
                > outcome
        }
        4 => {
            let mut seven = 0i32;
            let mut odd = -1i32;
            for k in 0..3 {
                if reel(e, k) == 0xc {
                    seven = k;
                }
                if reel(e, k) % 2 != 0 {
                    odd = k;
                }
            }
            let before = if seven.wrapping_sub(1) < 0 {
                2
            } else {
                seven.wrapping_sub(1)
            };
            let after = if seven.wrapping_add(1) < 2 {
                seven.wrapping_add(1)
            } else {
                0
            };
            let difference = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_7d40,
                crate::dispatch::methods::object_get_2(
                    e,
                    crate::word_as(reel(e, before).wrapping_sub(reel(e, after)))
                )
            )
            .into_ret()
            .i32();
            if difference <= luck(e) && odd < 0 {
                let symbol = reel(e, after);
                e.mem.set_i32(reel_at(before), symbol);
                return true;
            }
            if difference <= luck(e) {
                if before == odd {
                    let symbol = reel(e, after);
                    e.mem.set_i32(reel_at(before), symbol);
                } else {
                    let symbol = reel(e, before);
                    e.mem.set_i32(reel_at(after), symbol);
                }
                return true;
            }
            false
        }
        _ => false,
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007c_58f0, fn_007c58f0(Ptr, i32) -> bool)]
}
