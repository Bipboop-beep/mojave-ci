use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

const TRAIT_SELECT_MENU_CLASS: u32 = 0x434;
/// `pTiles` (+0x28), 18 of them; the selected (+0x78) and checked (+0x7c) indices.
const TILES: u32 = 0x28;
const SELECTED: u32 = 0x78;
const CHECKED: u32 = 0x7c;
const INTERFACE_MANAGER: u32 = 0x004b_7210;
const GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
/// The tile's float trait (`00a011b0`, `RET 4`, `ST0`) and setter (`00a012d0`, `RET
/// 0xc`), the integer setter (`00700320`, `RET 8`), `Tile::Poke` (`00a01290`, `RET 8`),
/// `Tile::TextToTrait` (`00a01860`, cdecl) of `"_current_value"` (`010702d8`) and
/// `"_SetInCode"` (`01070250`), `Tile::GetMaximumDepth` (`00a01530`), the depth traits
/// 6006.0 (`010704f0`) and 102.0 (`010704e8`).
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_INT: u32 = 0x0070_0320;
const TEXT_TO_TRAIT: u32 = 0x00a0_1860;
const CURRENT_VALUE_NAME: u32 = 0x0107_02d8;
/// The clock (`00457fe0`), whether a gamepad is in use (`004b71d0`, no words) and the
/// manager's `00755680` (`thiscall`), the manager's wheel delta (`0070ec70`), the left
/// stick's axes (`011d8a5e`, `011d8a62`, 16-bit) and `abs` (`00ec7d40`, cdecl).
const CLOCK: u32 = 0x0045_7fe0;
const GAMEPAD_IN_USE_004B71D0: u32 = 0x004b_71d0;
const MANAGER_00755680: u32 = 0x0075_5680;
const STICK_X_011D8A5E: u32 = 0x011d_8a5e;
const STICK_Y_011D8A62: u32 = 0x011d_8a62;
const ABS: u32 = 0x00ec_7d40;
/// Constants: 10.0 (`01020758`), 0.1 (`0101ffa0`), 0.001 (`01016978`), 1.0
/// (`01012070`), 0.0 (`01012060`) and 8.0 (`010240b0`) as `double`s; 48.0 (`0101e340`),
/// 64.0 (`0101e6ec`), 0.05 (`010181bc`) and -0.05 (`01050e24`) as `float`s.
const TEN_DOUBLE: u32 = 0x0102_0758;
const TENTH_DOUBLE: u32 = 0x0101_ffa0;
const THOUSANDTH_DOUBLE: u32 = 0x0101_6978;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const CHECKMARK_48: u32 = 0x0101_e340;
const CHECKMARK_64: u32 = 0x0101_e6ec;

/// The tile at `index` (`pTiles`).
fn tile_at(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(TILES)
            .wrapping_add(index.wrapping_mul(4)),
    )
}

/// Whether a gamepad is in use (`004b71d0`) and the manager's `00755680` answers false.
fn gamepad_active(e: &mut Engine) -> bool {
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    );
    if !typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    )
    .into_ret()
    .bool()
    {
        return false;
    }
    let manager = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    !typed_call!(
        crate::interface::FAMILY,
        0x0075_5680,
        crate::interface::companion_wheel_menu::fn_00755680(e, crate::word_as(manager))
    )
    .into_ret()
    .bool()
}

/// A tile's float trait (`00a011b0`) stored as a `float`.
fn tile_float(e: &mut Engine, tile: u32, which: u32) -> u32 {
    let value = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(which))
    )
    .into_ret()
    .f64();
    x87_store32(value)
}

// Typed from 007e7da0
/// Unnamed (`thiscall`): whether all eighteen tiles are attached.
pub fn fn_007e7da0(e: &mut Engine, this: Ptr) -> bool {
    (0..0x12).all(|i| tile_at(e, this, i) != 0)
}

// Typed from 007e7ea0
/// `TraitSelectMenu::DoIdle` (Xbox PDB): with the scroll bar tile (13, +0x5c) whose
/// `"_current_value"` is not the scroll times 10, scrolls by its value times 0.1 less
/// the scroll. With a gamepad the left stick's axes outside their dead zones (0x1ea9,
/// 0x21f1) are read (not used further). With a box checked and the checkmark tile (17,
/// +0x6c), animates the checkmark's traits 0xfc0 and 0xfbf by the time since it was
/// checked (0 then 48, then 64 and 0, then 64 and 48 at 50, 100 and 150 ms). With a
/// gamepad the last update becomes now and the scroll moves toward the desired one by
/// at most 0.001 per millisecond (`ScrollForm`).
pub fn trait_select_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let scroll_bar = |e: &Engine| e.mem.u32(base + 0x5c);
    if scroll_bar(e) != 0 {
        let current = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(CURRENT_VALUE_NAME))
        )
        .into_ret()
        .u32();
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(scroll_bar(e)),
                crate::word_as(current)
            )
        )
        .into_ret()
        .f64();
        let shown = x87_mul(
            x87_load32(e.mem.u32(base + 0x70)),
            e.global::<f64>(TEN_DOUBLE),
        );
        // FUCOMPP; TEST AH,0x44; JNP: nothing when equal.
        if shown != value {
            let value = typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(scroll_bar(e)),
                    crate::word_as(current)
                )
            )
            .into_ret()
            .f64();
            let target = x87_mul(value, e.global::<f64>(TENTH_DOUBLE));
            let delta = x87_store32(x87_sub(target, x87_m32(e.mem.u32(base + 0x70))));
            e.inline_helper().call(
                0x007e_8310,
                &args![this, f32::from_bits(x87_quiet_bits(delta))],
            );
        }
    }
    if gamepad_active(e) && gamepad_active(e) {
        let x = i32::from(e.global::<u16>(STICK_X_011D8A5E) as i16);
        // The dead zones: the exe's (immediates `0x7E7F82` and `0x7E7FAD`) unless JIP LN NVSE's
        // `SetDeadZoneLS` and `SetDeadZoneRS` rewrote them.
        let _moved_x = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(x))
        )
        .into_ret()
        .i32()
            > e.pad_dead_zone_left();
        let y = i32::from(e.global::<u16>(STICK_Y_011D8A62) as i16);
        let _moved_y = typed_call!(
            crate::dispatch::FAMILY,
            0x00ec_7d40,
            crate::dispatch::methods::object_get_2(e, crate::word_as(y))
        )
        .into_ret()
        .i32()
            > e.pad_dead_zone_right();
    }
    let checkmark = |e: &Engine| e.mem.u32(base + 0x6c);
    if e.mem.i32(base + CHECKED) != -1 && checkmark(e) != 0 {
        let now = typed_call!(
            crate::game_update::FAMILY,
            0x0045_7fe0,
            crate::game_update::readers::ticks(e)
        )
        .into_ret()
        .u32();
        let since = now.wrapping_sub(e.mem.u32(base + 0x80));
        let zero = x87_store32(0.0);
        let low = x87_quiet_bits(e.global::<u32>(CHECKMARK_48));
        let high = x87_quiet_bits(e.global::<u32>(CHECKMARK_64));
        let (first, second) = if since < 0x32 {
            (zero, zero)
        } else if since < 0x64 {
            (zero, low)
        } else if since < 0x96 {
            (high, zero)
        } else {
            (high, low)
        };
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(checkmark(e)),
                crate::word_as(0xfc0u32),
                crate::word_as(first),
                crate::word_as(1u32)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(checkmark(e)),
                crate::word_as(0xfbfu32),
                crate::word_as(second),
                crate::word_as(1u32)
            )
        );
    }
    if !gamepad_active(e) {
        return;
    }
    let now = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32();
    let since = now.wrapping_sub(e.mem.u32(base + 0x84));
    let now = typed_call!(
        crate::game_update::FAMILY,
        0x0045_7fe0,
        crate::game_update::readers::ticks(e)
    )
    .into_ret()
    .u32();
    e.mem.set_u32(base + 0x84, now);
    let desired = x87_load32(e.mem.u32(base + 0x74));
    // FUCOMPP of the scroll against the desired one; TEST AH,0x44; JNP: equal stops.
    if x87_load32(e.mem.u32(base + 0x70)) == desired {
        return;
    }
    let step = x87_store32(x87_mul(
        f64::from(since),
        e.global::<f64>(THOUSANDTH_DOUBLE),
    ));
    let mut delta = x87_store32(x87_sub(desired, x87_m32(e.mem.u32(base + 0x70))));
    // FCOMPP: the step below the delta caps it; the delta below minus the step raises it.
    if x87_load32(step) < x87_load32(delta) {
        delta = x87_quiet_bits(step);
    }
    if x87_load32(delta) < -x87_load32(step) {
        delta = x87_store32(-x87_load32(step));
    }
    e.inline_helper().call(
        0x007e_8310,
        &args![this, f32::from_bits(x87_quiet_bits(delta))],
    );
}

// Typed from 007e8470
/// `TraitSelectMenu::SetButtonAsHighlighted` (Xbox PDB, `RET 8`: the index and a `bool`
/// to force it): nothing when already highlighted unless forced. The old tile's trait
/// 0x1005 is cleared, the new index kept and (unless -1) its tile's 0x1005 set. With a
/// gamepad and the menu and list tile (+0x64): the desired scroll (+0x74) is the tile's
/// trait 0xfa2 over the list's 0xfb0, or 0 when that is 0.
pub fn trait_select_menu_set_button_as_highlighted(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    force: u8,
) {
    let base = this.addr();
    let selected = |e: &Engine| e.mem.i32(base + SELECTED);
    if force == 0 && selected(e) == index {
        return;
    }
    if selected(e) != -1 && tile_at(e, this, selected(e) as u32) != 0 {
        let tile = tile_at(e, this, selected(e) as u32);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0x1005u32),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_i32(base + SELECTED, index);
    if selected(e) == -1 {
        return;
    }
    if tile_at(e, this, selected(e) as u32) != 0 {
        let tile = tile_at(e, this, selected(e) as u32);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0x1005u32),
                crate::word_as(1u32)
            )
        );
    }
    if !gamepad_active(e) {
        return;
    }
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(TRAIT_SELECT_MENU_CLASS))
    )
    .into_ret()
    .u32();
    if menu == 0 || e.mem.u32(base + 0x64) == 0 {
        return;
    }
    let _spacing = tile_float(e, menu, 0x1008);
    let list = e.mem.u32(base + 0x64);
    let height = tile_float(e, list, 0xfb0);
    let tile = tile_at(e, this, selected(e) as u32);
    let position = tile_float(e, tile, 0xfa2);
    // FCOMP with 0.0; TEST AH,0x44; JNP: a zero height gives 0.
    if x87_load32(height) == e.global::<f64>(ZERO_DOUBLE) {
        e.mem.set_u32(base + 0x74, x87_store32(0.0));
    } else {
        let desired = x87_store32(x87_div(x87_load32(position), x87_m32(height)));
        e.mem.set_u32(base + 0x74, desired);
    }
}

// Typed from 007e85c0
/// `TraitSelectMenu::Navigate` (Xbox PDB, `RET 4`: a `bool` for up; tables `007e8680`
/// and `007e86a0`): up from a box moves to the one above (none from 0) and from the done
/// button (14) to box 12; down moves to the next box, from 12 to the done button (none
/// from 14); tile 13 and anything past 14 go to box 0 (`SetButtonAsHighlighted(.., 0)`).
pub fn trait_select_menu_navigate(e: &mut Engine, this: Ptr, up: u8) {
    let selected = e.mem.i32(this.addr() + SELECTED);
    let target = if up != 0 {
        match selected as u32 {
            0 => None,
            1..=0xc => Some(selected.wrapping_sub(1)),
            0xe => Some(0xc),
            _ => Some(0),
        }
    } else {
        match selected as u32 {
            0..=0xb => Some(selected.wrapping_add(1)),
            0xc => Some(0xe),
            0xe => None,
            _ => Some(0),
        }
    };
    if let Some(index) = target {
        typed_call!(
            crate::interface::FAMILY,
            0x007e_8470,
            crate::interface::traitselectmenu::trait_select_menu_set_button_as_highlighted(
                e,
                crate::word_as(this),
                crate::word_as(index),
                crate::word_as(0)
            )
        );
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007e_7da0, fn_007e7da0(Ptr) -> bool),
        entry!(0x007e_7ea0, trait_select_menu_do_idle(Ptr)),
        entry!(
            0x007e_8470,
            trait_select_menu_set_button_as_highlighted(Ptr, i32, u8)
        ),
        entry!(0x007e_85c0, trait_select_menu_navigate(Ptr, u8)),
    ]
}
