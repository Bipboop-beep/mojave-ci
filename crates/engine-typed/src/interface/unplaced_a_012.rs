//! Interface helpers from batch `unplaced-a-012`: `AnimatingText` reset, menu page setters,
//! screen extent and cursor-scale getters, `InterfaceManager` fade update, entry-15 setters,
//! log file appender, `NiTPointerList<BSStringT>`, and `Font::TextData` construction.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::{NiTListItem, NiTPointerList};
use engine_core::x87::{x87_div, x87_load32, x87_quiet, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ret};

use super::{framed, interface_cpp_p2, lanes, stats_menu, FAMILY};
use crate::{
    ai, archives, cell_refs, crt, dispatch, draw_f, extra_data, forms, game_update, magic, pathing,
    scene,
};

const ANIMATING_TEXT_DEFAULTS: u32 = 0x0119_f278;

const STATE_WORD_GLOBAL: u32 = 0x011d_8950;
const FLAG_BYTE_GLOBAL: u32 = 0x011d_ea2f;
const OBJECT_POINTER_GLOBAL: u32 = 0x011d_ace0;

const MOUSE_MULT_SETTING: u32 = 0x011f_35f4;
const MOUSE_BASE_SETTING: u32 = 0x011f_3600;
const MOUSE_ACCEL_TOP_SETTING: u32 = 0x011f_360c;
const MOUSE_ACCEL_BASE_SETTING: u32 = 0x011f_3618;

const SCREEN_WIDTH_FN: u32 = 0x0071_5d40;
const SCREEN_HEIGHT_FN: u32 = 0x0071_5da0;
const DOUBLE_TWO: u32 = 0x0101_1590;
const DOUBLE_ONE: u32 = 0x0101_2070;

const INTERFACE_MANAGER_SOURCE: u32 = 0x0106_ef50;
const MAIN_OBJECT_GLOBAL: u32 = 0x011d_ea0c;
const TES_GLOBAL: u32 = 0x011d_ea10;
const FADE_STATE_GLOBAL: u32 = 0x011d_8a90;

const ENTER_STACK_TOP: u32 = 0x0071_4f00;
const RECURSIVE_FADE: u32 = 0x0071_2450;

const MEMBER_OBJECT_GETTER: u32 = 0x0071_7e50;

const LOG_FILE_NAME_OFFSET: u32 = 0x810;
const LOG_FILE_NAME_SIZE: u32 = 0x104;
const BS_FILE_LOCAL_SIZE: u32 = 0x158;
const BS_FILE_OPEN: u32 = 0x00af_f300;
const SEEK_ORIGIN_GLOBAL: u32 = 0x010a_2488;
const CRLF_BYTES: u32 = 0x0101_f520;

const STRING_LIST_NODE_SIZE: u32 = 0x10;
const STRING_LIST_NODE_TEXT: u32 = 0x08;
const LIST_ADD_TAIL_FN: u32 = 0x0055_9a70;

const EMPTY_CSTR: u32 = 0x0101_1584;

#[inline]
fn sign_extend_byte(value: u8) -> i32 {
    i32::from(i8::from_le_bytes([value]))
}

#[inline]
fn low_i32(value: u64) -> i32 {
    let b = value.to_le_bytes();
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

fn open_menu_by_class(e: &mut Engine, class: i32) -> u32 {
    let tile = typed_call!(
        dispatch::FAMILY,
        0x00a0_9030,
        dispatch::tile_graph::get_menu_by_class(e, class)
    );
    if tile == 0 {
        return 0;
    }
    typed_call!(
        dispatch::FAMILY,
        0x00a0_3c90,
        dispatch::tile_graph::get_menu(e, Ptr::new(tile))
    )
    .addr()
}

fn read_setting_float(e: &mut Engine, setting: u32) -> f32 {
    let value_ptr = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    f32::from_bits(x87_quiet_bits(e.mem.u32(value_ptr)))
}

fn half_extent(e: &mut Engine, value: f64) -> f32 {
    let two = f64::from_bits(e.mem.u64(DOUBLE_TWO));
    f32::from_bits(x87_quiet_bits(x87_store32(x87_div(value, two))))
}

fn one_minus_f32_bits(bits: u32) -> u32 {
    x87_quiet_bits(x87_store32(x87_sub(1.0, x87_load32(bits))))
}

fn fade_menu_node(
    e: &mut Engine,
    this: u32,
    menu: u32,
    flag: i32,
    first: impl FnOnce() -> u32,
    second: u32,
) {
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    typed_call!(
        dispatch::FAMILY,
        0x0070_0320,
        dispatch::tile::set_int(e, Ptr::new(tile), 0xfa3, flag)
    );
    // The setter can change the rounding mode used for the unfinished fade.
    let first = first();
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    let node = typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, Ptr::new(tile))
    );
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_2450,
        crate::interface::interface_manager::interface_manager_recursive_fade(
            e,
            crate::word_as(this),
            crate::word_as(node),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// Typed from 006ffe10
/// Resets an `AnimatingText` instance to its default timings, cleared buffer fields, and flags.
pub fn animating_text_reset(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(FAMILY, 0x006f_fe80, animating_text_set_pair(e, this, 0, 0));
    for word in [0u32, 4, 8] {
        let value = e.mem.u32(ANIMATING_TEXT_DEFAULTS + word);
        e.mem.set_u32(base + 0x10 + word, value);
    }
    e.mem.set_u32(base + 0x20, 0);
    e.mem.set_u32(base + 0x1c, 0);
    e.mem.set_u32(base + 0x24, 0);
    e.mem.set_u8(base + 0x28, 1);
    e.mem.set_u8(base + 0x29, 0);
}

// Typed from 006ffe80
/// Stores `first` at `+0x08` and `second` at `+0x0c` of `AnimatingText`.
pub fn animating_text_set_pair(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.mem.set_u32(this.addr() + 8, first);
    e.mem.set_u32(this.addr() + 0xc, second);
}

// Typed from 0070b790
/// Stores byte `+0x12` and forwards it to the open `StatsMenu` (`0x3eb`) if present.
pub fn set_stats_page_byte(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x12, value);
    let menu = open_menu_by_class(e, 0x3eb);
    if menu != 0 {
        typed_call!(
            FAMILY,
            0x0070_b7f0,
            stats_menu_set_page_byte(e, Ptr::new(menu), value)
        );
    }
}

// Typed from 0070b7f0
/// Forwards sign-extended `page` byte to `StatsMenu::SetCurrentPage`.
pub fn stats_menu_set_page_byte(e: &mut Engine, this: Ptr, page: u8) {
    typed_call!(
        FAMILY,
        0x007d_ff40,
        stats_menu::stats_menu_set_current_page(e, this, sign_extend_byte(page))
    );
}

// Typed from 0070b810
/// Stores byte `+0x13` and forwards sign-extended value to `00706a40` when menu `0x3ea` is open.
pub fn set_inventory_page_byte(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x13, value);
    if open_menu_by_class(e, 0x3ea) != 0 {
        let extended = u32::from_ne_bytes(sign_extend_byte(value).to_ne_bytes());
        typed_call!(
            FAMILY,
            0x0070_6a40,
            interface_cpp_p2::fn_00706a40(e, extended)
        );
    }
}

// Typed from 0070b870
/// Stores byte `+0x15` and forwards sign-extended value to `007069f0` when menu `0x3ff` is open.
pub fn set_map_page_byte(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x15, value);
    let menu = open_menu_by_class(e, 0x3ff);
    if menu != 0 {
        let extended = u32::from_ne_bytes(sign_extend_byte(value).to_ne_bytes());
        typed_call!(
            FAMILY,
            0x0070_69f0,
            interface_cpp_p2::fn_007069f0(e, menu, extended)
        );
    }
}

// Typed from 0070b8d0
/// No-op method that only mutates its own stack parameter locally.
pub fn menu_page_noop(_e: &mut Engine, _this: Ptr, _arg: u32) {}

// Typed from 0070ec00
/// Returns 1 if the global word at `011d8950` is non-zero, otherwise 0.
pub fn is_interface_state_nonzero(e: &mut Engine) -> u32 {
    u32::from(e.mem.u32(STATE_WORD_GLOBAL) != 0)
}

// Typed from 0070ec70
/// Loads the float at `this + 0x44` onto the x87 stack and converts it via `_ftol2`.
pub fn truncated_float_at_44(e: &mut Engine, this: Ptr) -> i32 {
    let value = x87_load32(e.mem.u32(this.addr() + 0x44));
    let raw = typed_call!(crt::FAMILY, 0x00ec_62c0, crt::math::ftol2_sse(e, value));
    low_i32(raw)
}

// Typed from 0070ecb0
/// Computes cursor scale: `00706e20() / 00715da0()` rounded to `f32` via x87 division.
pub fn cursor_scale_ratio(e: &mut Engine) -> f32 {
    let dividend = f64::from(typed_call!(
        FAMILY,
        0x0070_6e20,
        interface_cpp_p2::fn_00706e20(e)
    ));
    let divisor = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    ))
    .f64();
    f32::from_bits(x87_quiet_bits(x87_store32(x87_div(dividend, divisor))))
}

// Typed from 0070ecf0
/// Tests whether bit 2 (`0x4`) of the dword at `this + 0x14c` is set.
pub fn has_flag_bit2_at_14c(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0x14c)) & 4 != 0
}

// Typed from 0070ed10
/// Reads the byte flag at `011dea2f`.
pub fn get_interface_flag_byte(e: &mut Engine) -> u8 {
    e.mem.u8(FLAG_BYTE_GLOBAL)
}

// Typed from 0070ed20
/// Writes the byte flag at `011dea2f`.
pub fn set_interface_flag_byte(e: &mut Engine, value: u8) {
    e.mem.set_u8(FLAG_BYTE_GLOBAL, value);
}

// Typed from 0070ed80
/// Returns true if the global pointer at `011dace0` is non-null and its byte `+0x2a0` is non-zero.
pub fn has_active_object_flag(e: &mut Engine) -> bool {
    e.mem.u32(OBJECT_POINTER_GLOBAL) != 0 && e.mem.u8(e.mem.u32(OBJECT_POINTER_GLOBAL) + 0x2a0) != 0
}

// Typed from 0070ede0
/// Constant getter returning `0x3f5`.
pub fn constant_menu_id_3f5(_e: &mut Engine) -> u32 {
    0x3f5
}

// Typed from 00711d60
/// Reads the byte at `this + 0x1b50`.
pub fn byte_at_1b50(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x1b50)
}

// Typed from 00711d80
/// Reads `fForegroundMouseMult:Controls` through `00403e20`.
pub fn foreground_mouse_mult(e: &mut Engine, _this: Ptr) -> f32 {
    read_setting_float(e, MOUSE_MULT_SETTING)
}

// Typed from 00711da0
/// Reads `fForegroundMouseBase:Controls` through `00403e20`.
pub fn foreground_mouse_base(e: &mut Engine, _this: Ptr) -> f32 {
    read_setting_float(e, MOUSE_BASE_SETTING)
}

// Typed from 00711dc0
/// Reads `fForegroundMouseAccelTop:Controls` through `00403e20`.
pub fn foreground_mouse_accel_top(e: &mut Engine, _this: Ptr) -> f32 {
    read_setting_float(e, MOUSE_ACCEL_TOP_SETTING)
}

// Typed from 00711de0
/// Reads `fForegroundMouseAccelBase:Controls` through `00403e20`.
pub fn foreground_mouse_accel_base(e: &mut Engine, _this: Ptr) -> f32 {
    read_setting_float(e, MOUSE_ACCEL_BASE_SETTING)
}

// Typed from 00711e00
/// Returns 1 if bit 3 (`0x8`) of the dword at `this + 0x4` is set, otherwise 0.
pub fn has_flag_bit3_at_4(e: &mut Engine, this: Ptr) -> u32 {
    u32::from(e.mem.u32(this.addr() + 4) & 8 != 0)
}

// Typed from 00711e20
/// Returns negative half of screen width (`-00715d40() / 2.0`).
pub fn neg_half_screen_width(e: &mut Engine) -> f32 {
    let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    ))
    .f64();
    half_extent(e, -width)
}

// Typed from 00711e40
/// Returns positive half of screen width (`00715d40() / 2.0`).
pub fn half_screen_width(e: &mut Engine) -> f32 {
    let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    ))
    .f64();
    half_extent(e, width)
}

// Typed from 00711e60
/// Returns negative half of screen height (`-00715da0() / 2.0`).
pub fn neg_half_screen_height(e: &mut Engine) -> f32 {
    let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    ))
    .f64();
    half_extent(e, -height)
}

// Typed from 00711e80
/// Returns positive half of screen height (`00715da0() / 2.0`).
pub fn half_screen_height(e: &mut Engine) -> f32 {
    let height = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    ))
    .f64();
    half_extent(e, height)
}

// Typed from 00711ea0
/// Updates menu fade transitions on `InterfaceManager`, updates water fade, and settles mode 4.
pub fn interface_manager_update_fades(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.with_stack(8, |e, locals| {
        let scope = locals;
        let iterator = Ptr::new(locals.addr() + 4);
        typed_call!(
            scene::FAMILY,
            0x0040_4eb0,
            scene::helpers::scope_enter(e, scope, 0xd, 1, INTERFACE_MANAGER_SOURCE, 0xca1)
        );
        let main = e.mem.u32(MAIN_OBJECT_GLOBAL);
        let controls = typed_call!(
            game_update::FAMILY,
            0x0087_7720,
            game_update::readers::controls(e, main)
        );
        e.mem.set_u8(at + 0x11, 0);
        let holder = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, this)
        );
        let head = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, holder.addr().wrapping_add(4))
        );
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let holder = typed_call!(
                cell_refs::FAMILY,
                0x0058_6150,
                cell_refs::records::get_tes_world_space_p_music_type(e, this)
            );
            let item = typed_call!(
                scene::FAMILY,
                0x0057_cbe0,
                scene::frame::list_step(e, Ptr::new(holder.addr().wrapping_add(4)), iterator)
            );
            let tile = e.mem.u32(item);
            let menu = if tile != 0 {
                typed_call!(
                    dispatch::FAMILY,
                    0x00a0_3c90,
                    dispatch::tile_graph::get_menu(e, Ptr::new(tile))
                )
                .addr()
            } else {
                0
            };
            if menu == 0 || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) == 0 {
                continue;
            }
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
            if typed_call!(
                cell_refs::FAMILY,
                0x0071_2380,
                cell_refs::fields::queued_file_load_get_file_index(e, Ptr::new(menu_tile))
            ) != 0
            {
                continue;
            }
            let raw_value = typed_call!(
                FAMILY,
                0x0071_6660,
                lanes::interfacemanager_query_get_manager(e, menu)
            );
            let value = x87_quiet_bits(x87_store32(f64::from(raw_value)));
            let curve = typed_call!(
                pathing::FAMILY,
                0x0040_8840,
                pathing::point::abs(e, f32::from_bits(value))
            );
            let finished = f64::from(curve) == f64::from_bits(e.mem.u64(DOUBLE_ONE));
            let kind = crate::forms::unplaced_a_005::read_word_24(e, menu);
            let top = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0071_4f00,
                crate::interface::interface_manager::interface_manager_get_enter_stack_top(
                    e,
                    crate::word_as(at)
                )
            );
            let first = typed_call!(
                FAMILY,
                0x0071_4f70,
                framed::interface_manager_get_enter_stack(e, this, 0)
            );
            let second = typed_call!(
                FAMILY,
                0x0071_4f70,
                framed::interface_manager_get_enter_stack(e, this, 1)
            );
            if kind == 2 {
                let water =
                    (top == 0 && first == 0) || (first != 0 && second == 0 && first == 0x3e9);
                if menu != 0 && finished {
                    typed_call!(
                        dispatch::FAMILY,
                        0x0070_37c0,
                        dispatch::refs::set_date(e, Ptr::new(menu), 4)
                    );
                    let menu_tile =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
                    if typed_call!(
                        dispatch::FAMILY,
                        0x00a0_1230,
                        dispatch::tile::is_true(e, Ptr::new(menu_tile), 0x1772)
                    ) {
                        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
                            let doomed =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
                            if doomed != 0 {
                                e.vcall(doomed, 0, &args![1u32]);
                            }
                        }
                        e.mem.set_u32(iterator.addr(), 0);
                    } else {
                        let zero = 0.0f32.to_bits();
                        fade_menu_node(e, at, menu, 0, || zero, zero);
                        if water {
                            let object = typed_call!(
                                game_update::FAMILY,
                                0x004e_3270,
                                game_update::image_space::image_space_manager(e)
                            );
                            typed_call!(
                                FAMILY,
                                0x0071_23f0,
                                entry15_set_float(e, Ptr::new(object), 0.0)
                            );
                            let object = typed_call!(
                                game_update::FAMILY,
                                0x004e_3270,
                                game_update::image_space::image_space_manager(e)
                            );
                            typed_call!(
                                FAMILY,
                                0x0071_23a0,
                                entry15_set_flag(e, Ptr::new(object), 0)
                            );
                        }
                    }
                } else {
                    e.mem.set_u8(at + 0x11, 1);
                    fade_menu_node(
                        e,
                        at,
                        menu,
                        1,
                        || one_minus_f32_bits(value),
                        0.0f32.to_bits(),
                    );
                    if water {
                        let fade = one_minus_f32_bits(value);
                        let object = typed_call!(
                            game_update::FAMILY,
                            0x004e_3270,
                            game_update::image_space::image_space_manager(e)
                        );
                        typed_call!(
                            FAMILY,
                            0x0071_23f0,
                            entry15_set_float(e, Ptr::new(object), f32::from_bits(fade))
                        );
                    }
                }
            } else if kind == 8 {
                let water = (top != 0 && first == top && top != 0x3e9)
                    || (second != 0 && second == top && first == 0x3e9);
                if finished {
                    let one = 1.0f32.to_bits();
                    fade_menu_node(e, at, menu, 1, || one, 0.0f32.to_bits());
                    typed_call!(
                        dispatch::FAMILY,
                        0x0070_37c0,
                        dispatch::refs::set_date(e, Ptr::new(menu), 1)
                    );
                    if water {
                        let object = typed_call!(
                            game_update::FAMILY,
                            0x004e_3270,
                            game_update::image_space::image_space_manager(e)
                        );
                        typed_call!(
                            FAMILY,
                            0x0071_23f0,
                            entry15_set_float(e, Ptr::new(object), 1.0)
                        );
                        let object = typed_call!(
                            game_update::FAMILY,
                            0x004e_3270,
                            game_update::image_space::image_space_manager(e)
                        );
                        typed_call!(
                            FAMILY,
                            0x0071_23a0,
                            entry15_set_flag(e, Ptr::new(object), 0)
                        );
                    }
                } else {
                    e.mem.set_u8(at + 0x11, 1);
                    fade_menu_node(e, at, menu, 1, || value, 0.0f32.to_bits());
                    if water {
                        let object = typed_call!(
                            game_update::FAMILY,
                            0x004e_3270,
                            game_update::image_space::image_space_manager(e)
                        );
                        typed_call!(
                            FAMILY,
                            0x0071_23f0,
                            entry15_set_float(e, Ptr::new(object), f32::from_bits(value))
                        );
                    }
                }
            }
        }
        if e.mem.u32(at + 0xc) == 4 {
            let settled = e.mem.u8(at + 0x11) == 0 || {
                let tes = e.mem.u32(TES_GLOBAL);
                typed_call!(
                    game_update::FAMILY,
                    0x0045_1530,
                    game_update::frame::tes_running_cell_tests(e, tes)
                )
            };
            if settled {
                typed_call!(
                    dispatch::FAMILY,
                    0x00a2_37b0,
                    dispatch::runtime_objects::controls_clear_keystrokes(e, Ptr::new(controls))
                );
                e.mem.set_u32(at + 0xc, 1);
                if !typed_call!(
                    game_update::FAMILY,
                    0x004b_71d0,
                    game_update::readers::platform_swap(e)
                ) || e.mem.u8(at + 0x7d) != 0
                {
                    let cursor = e.mem.u32(at + 0x28);
                    let node = typed_call!(
                        scene::FAMILY,
                        0x0056_c7f0,
                        scene::helpers::held_at_2c(e, Ptr::new(cursor))
                    );
                    typed_call!(
                        scene::FAMILY,
                        0x0045_0f90,
                        scene::trees::set_app_culled(e, Ptr::new(node), 1)
                    );
                    let cursor = e.mem.u32(at + 0x28);
                    typed_call!(
                        dispatch::FAMILY,
                        0x0070_0320,
                        dispatch::tile::set_int(e, Ptr::new(cursor), 0xfa3, 0)
                    );
                }
                let cursor = e.mem.u32(at + 0x28);
                typed_call!(
                    dispatch::FAMILY,
                    0x00a0_4640,
                    dispatch::tile_graph::update_tile(e, Ptr::new(cursor), true)
                );
                e.mem.set_u32(at + 0x14c, 0);
            }
        }
        e.mem.set_u32(FADE_STATE_GLOBAL, 99);
        typed_call!(
            scene::FAMILY,
            0x0040_4ee0,
            scene::helpers::scope_leave(e, scope)
        );
    });
}

// Typed from 007123a0
/// Sets the `+0x60` flag byte on entry 15 retrieved through `004ebbc0`.
pub fn entry15_set_flag(e: &mut Engine, this: Ptr, flag: u8) {
    let entry = typed_call!(
        cell_refs::FAMILY,
        0x004e_bbc0,
        cell_refs::components::teswater_get_offset(e, this.addr(), 0xf)
    );
    typed_call!(
        FAMILY,
        0x0071_23d0,
        entry_store_flag(e, Ptr::new(entry), flag)
    );
}

// Typed from 007123d0
/// Stores `flag` at `this + 0x60`.
pub fn entry_store_flag(e: &mut Engine, this: Ptr, flag: u8) {
    e.mem.set_u8(this.addr() + 0x60, flag);
}

// Typed from 007123f0
/// Sets the `+0x5c` float on entry 15 retrieved through `004ebbc0`, quieting signaling NaNs.
pub fn entry15_set_float(e: &mut Engine, this: Ptr, value: f32) {
    let entry = typed_call!(
        cell_refs::FAMILY,
        0x004e_bbc0,
        cell_refs::components::teswater_get_offset(e, this.addr(), 0xf)
    );
    typed_call!(
        FAMILY,
        0x0071_2420,
        entry_store_float(e, Ptr::new(entry), x87_quiet(value))
    );
}

// Typed from 00712420
/// Stores `value` (with sNaNs quieted) at `this + 0x5c` when byte `this + 0x60` is non-zero.
pub fn entry_store_float(e: &mut Engine, this: Ptr, value: f32) {
    if e.mem.u8(this.addr() + 0x60) != 0 {
        e.mem
            .set_u32(this.addr() + 0x5c, x87_quiet_bits(value.to_bits()));
    }
}

// Typed from 00717e30
/// Forwards `this + 0x178` through `00717e50` into `00700350` and returns its full register result.
pub fn menu_packer_dump_forward(e: &mut Engine, this: Ptr) -> Ret {
    let object = e
        .call(MEMBER_OBJECT_GETTER, &args![this.addr() + 0x178])
        .u32();
    typed_call!(FAMILY, 0x0070_0350, super::packing::dump_info(e, Ptr::new(object)); registers object)
}

// Typed from 0071dd50
/// Copies `name` into the `MAX_PATH` buffer at `this + 0x810`, or clears it when `name` is null.
pub fn log_set_file_name(e: &mut Engine, this: Ptr, name: Ptr) {
    let dest = this.addr() + LOG_FILE_NAME_OFFSET;
    if name.is_null() {
        e.mem.set_u8(dest, 0);
    } else {
        typed_call!(
            crt::FAMILY,
            0x0040_6d30,
            crt::game_wrappers::strcpy_s(e, Ptr::new(dest), LOG_FILE_NAME_SIZE, name)
        );
    }
}

// Typed from 0071dd90
/// Appends `text` and `\r\n` to the file named at `this + 0x810` using a stack `BSFile`.
pub fn log_append_line(e: &mut Engine, this: Ptr, text: Ptr) {
    let file_name = this.addr() + LOG_FILE_NAME_OFFSET;
    if i8::from_le_bytes([e.mem.u8(file_name)]) == 0 {
        return;
    }
    let length = if text.is_null() {
        0
    } else {
        typed_call!(
            crt::FAMILY,
            0x00ec_6130,
            crt::string::strlen(e, text.addr())
        )
    };
    if length == 0 {
        return;
    }
    e.with_stack(BS_FILE_LOCAL_SIZE, |e, file| {
        typed_call!(
            archives::FAMILY,
            0x00b0_0260,
            archives::files::construct(e, file, Ptr::new(file_name), 1, 0x2800, 1)
        );
        if e.call(BS_FILE_OPEN, &args![file, 0u32, 1u32]).bool() {
            let origin: u32 = e.global(SEEK_ORIGIN_GLOBAL);
            typed_call!(
                archives::FAMILY,
                0x00b0_0590,
                archives::files::seek(e, file, 0, origin)
            );
            typed_call!(
                archives::FAMILY,
                0x00af_f950,
                archives::files::write_f(e, file, text, length)
            );
            typed_call!(
                archives::FAMILY,
                0x00af_f950,
                archives::files::write_f(e, file, Ptr::new(CRLF_BYTES), 2)
            );
        }
        typed_call!(
            archives::FAMILY,
            0x00af_fd10,
            archives::files::close(e, file)
        );
        typed_call!(
            archives::FAMILY,
            0x00af_f240,
            archives::files::destruct(e, file)
        );
    });
}

// Typed from 0071dec0
/// Destroys a `NiTPointerList<BSStringT>`: clears all nodes and calls the base destructor.
pub fn string_list_dtor(e: &mut Engine, this: Ptr<NiTPointerList>) {
    typed_call!(FAMILY, 0x0071_e070, string_list_clear(e, this));
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr())
    );
}

// Typed from 0071df20
/// Allocates a string list node, assigns `text`, and inserts it via `0049fa20`.
pub fn string_list_push_front(e: &mut Engine, this: Ptr<NiTPointerList>, text: Ptr) {
    let node = typed_call!(FAMILY, 0x0071_e0d0, string_list_new_node(e, this));
    typed_call!(
        forms::FAMILY,
        0x0050_1c10,
        forms::lifecycle::query(
            e,
            Ptr::new(node.addr() + STRING_LIST_NODE_TEXT),
            text.addr()
        )
    );
    typed_call!(
        forms::FAMILY,
        0x0049_fa20,
        forms::inventory_updates::initialize_offset(e, this.cast(), node)
    );
}

// Typed from 0071df60
/// Allocates a string list node, assigns `text`, and inserts it via `00559a70`.
pub fn string_list_push_back(e: &mut Engine, this: Ptr<NiTPointerList>, text: Ptr) {
    let node = typed_call!(FAMILY, 0x0071_e0d0, string_list_new_node(e, this));
    typed_call!(
        forms::FAMILY,
        0x0050_1c10,
        forms::lifecycle::query(
            e,
            Ptr::new(node.addr() + STRING_LIST_NODE_TEXT),
            text.addr()
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_9a70,
        crate::cell_refs::cell_queries::fn_00559a70(e, crate::word_as(this), crate::word_as(node))
    );
}

// Typed from 0071dfa0
/// Unlinks the head node of `NiTPointerList<BSStringT>` and returns its string by value in `out`.
pub fn string_list_pop_head(e: &mut Engine, this: Ptr<NiTPointerList>, out: Ptr) -> Ptr {
    let head = e.get(this, NiTPointerList::m_pkHead);
    let next = e.mem.u32(e.get(this, NiTPointerList::m_pkHead));
    e.set(this, NiTPointerList::m_pkHead, next);
    if e.get(this, NiTPointerList::m_pkHead) == 0 {
        e.set(this, NiTPointerList::m_pkTail, 0);
    } else {
        let next = e.get(this, NiTPointerList::m_pkHead);
        e.set(Ptr::<NiTListItem>::new(next), NiTListItem::m_pkPrev, 0);
    }
    e.with_stack(8, |e, temp| {
        typed_call!(
            magic::FAMILY,
            0x0040_47f0,
            magic::methods::effectitem_query_in_order(
                e,
                temp,
                Ptr::new(head + STRING_LIST_NODE_TEXT)
            )
        );
        typed_call!(
            FAMILY,
            0x0071_e0f0,
            string_list_free_node(e, this, Ptr::new(head))
        );
        let count = e.get(this, NiTPointerList::m_uiCount);
        e.set(this, NiTPointerList::m_uiCount, count.wrapping_sub(1));
        typed_call!(
            magic::FAMILY,
            0x0040_47f0,
            magic::methods::effectitem_query_in_order(e, out, temp)
        );
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, temp)
        );
    });
    out
}

// Typed from 0071e070
/// Frees every node in `NiTPointerList<BSStringT>` and resets count, head, and tail to zero.
pub fn string_list_clear(e: &mut Engine, this: Ptr<NiTPointerList>) {
    let mut node = e.get(this, NiTPointerList::m_pkHead);
    while node != 0 {
        let current = node;
        node = e.mem.u32(node);
        typed_call!(
            FAMILY,
            0x0071_e0f0,
            string_list_free_node(e, this, Ptr::new(current))
        );
    }
    e.set(this, NiTPointerList::m_uiCount, 0);
    e.set(this, NiTPointerList::m_pkHead, 0);
    e.set(this, NiTPointerList::m_pkTail, 0);
}

// Typed from 0071e0d0
/// Allocates a new list node via the allocator subobject at `this + 8`.
pub fn string_list_new_node(e: &mut Engine, this: Ptr<NiTPointerList>) -> Ptr {
    typed_call!(
        FAMILY,
        0x0071_e120,
        string_list_alloc_node(e, Ptr::new(this.addr() + 8))
    )
}

// Typed from 0071e0f0
/// Clears a node's embedded `BSStringT` and deletes the node through the allocator at `this + 8`.
pub fn string_list_free_node(e: &mut Engine, this: Ptr<NiTPointerList>, node: Ptr) {
    typed_call!(
        extra_data::FAMILY,
        0x0043_8390,
        extra_data::object_templates::fn_00438390(e, node.addr() + STRING_LIST_NODE_TEXT, 0)
    );
    typed_call!(
        FAMILY,
        0x0071_e1a0,
        string_list_delete_node(e, Ptr::new(this.addr() + 8), node)
    );
}

// Typed from 0071e120
/// Allocates 16 bytes for a string list node and constructs it if allocation succeeds.
pub fn string_list_alloc_node(e: &mut Engine, _this: Ptr) -> Ptr {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, STRING_LIST_NODE_SIZE)
    );
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x0071_e1e0, string_list_node_ctor(e, block))
    }
}

// Typed from 0071e1a0
/// Deletes `node` with flag 1 when non-null.
pub fn string_list_delete_node(e: &mut Engine, _this: Ptr, node: Ptr) {
    if !node.is_null() {
        typed_call!(
            FAMILY,
            0x0071_e200,
            string_list_node_scalar_delete(e, node, 1)
        );
    }
}

// Typed from 0071e1e0
/// Constructs a string list node by delegating to `0071e230` and returning `this`.
pub fn string_list_node_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0071_e230, string_list_node_init_text(e, this));
    this
}

// Typed from 0071e200
/// Scalar deleting destructor of a string list node.
pub fn string_list_node_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0071_e250, string_list_node_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 0071e230
/// Constructs the `BSStringT` embedded at `this + 8` and returns `this`.
pub fn string_list_node_init_text(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(
            e,
            Ptr::new(this.addr() + STRING_LIST_NODE_TEXT)
        )
    );
    this
}

// Typed from 0071e250
/// Destructor wrapper for a string list node, forwarding to `0071e270`.
pub fn string_list_node_dtor(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0071_e270, string_list_node_drop_text(e, this));
}

// Typed from 0071e270
/// Destroys the `BSStringT` embedded at `this + 8`.
pub fn string_list_node_drop_text(e: &mut Engine, this: Ptr) {
    typed_call!(
        magic::FAMILY,
        0x0040_37d0,
        magic::lifecycle::destruct(e, Ptr::new(this.addr() + STRING_LIST_NODE_TEXT))
    );
}

// Typed from 00759330
/// Constructs `Font::TextData`: text string, line-widths list, empty text, and layout metrics.
pub fn font_text_data_ctor(
    e: &mut Engine,
    this: Ptr,
    width: u32,
    height: u32,
    line_start: u32,
    line_end: u32,
    line_separator: u32,
) -> Ptr {
    let at = this.addr();
    typed_call!(
        magic::FAMILY,
        0x0040_37b0,
        magic::lifecycle::calendar_get_date_string(e, this)
    );
    typed_call!(
        ai::FAMILY,
        0x0096_a2d0,
        ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(at + 0x20))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0043_8390,
        extra_data::object_templates::fn_00438390(e, at, EMPTY_CSTR)
    );
    e.mem.set_u32(at + 8, width);
    e.mem.set_u32(at + 0xc, height);
    e.mem.set_u32(at + 0x10, line_start);
    e.mem.set_u32(at + 0x14, line_end);
    e.mem.set_u32(at + 0x18, 0);
    e.mem.set_u8(at + 0x1c, line_separator.to_le_bytes()[0]);
    this
}

/// Registered native entries for this batch's interface functions.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006f_fe10, animating_text_reset(Ptr)),
        entry!(0x006f_fe80, animating_text_set_pair(Ptr, u32, u32)),
        entry!(0x0070_b790, set_stats_page_byte(Ptr, u8)),
        entry!(0x0070_b7f0, stats_menu_set_page_byte(Ptr, u8)),
        entry!(0x0070_b810, set_inventory_page_byte(Ptr, u8)),
        entry!(0x0070_b870, set_map_page_byte(Ptr, u8)),
        entry!(0x0070_b8d0, menu_page_noop(Ptr, u32)),
        entry!(0x0070_ec00, is_interface_state_nonzero() -> u32),
        entry!(0x0070_ec70, truncated_float_at_44(Ptr) -> i32),
        entry!(0x0070_ecb0, cursor_scale_ratio() -> f32),
        entry!(0x0070_ecf0, has_flag_bit2_at_14c(Ptr) -> bool),
        entry!(0x0070_ed10, get_interface_flag_byte() -> u8),
        entry!(0x0070_ed20, set_interface_flag_byte(u8)),
        entry!(0x0070_ed80, has_active_object_flag() -> bool),
        entry!(0x0070_ede0, constant_menu_id_3f5() -> u32),
        entry!(0x0071_1d60, byte_at_1b50(Ptr) -> u8),
        entry!(0x0071_1d80, foreground_mouse_mult(Ptr) -> f32),
        entry!(0x0071_1da0, foreground_mouse_base(Ptr) -> f32),
        entry!(0x0071_1dc0, foreground_mouse_accel_top(Ptr) -> f32),
        entry!(0x0071_1de0, foreground_mouse_accel_base(Ptr) -> f32),
        entry!(0x0071_1e00, has_flag_bit3_at_4(Ptr) -> u32),
        entry!(0x0071_1e20, neg_half_screen_width() -> f32),
        entry!(0x0071_1e40, half_screen_width() -> f32),
        entry!(0x0071_1e60, neg_half_screen_height() -> f32),
        entry!(0x0071_1e80, half_screen_height() -> f32),
        entry!(0x0071_1ea0, interface_manager_update_fades(Ptr)),
        entry!(0x0071_23a0, entry15_set_flag(Ptr, u8)),
        entry!(0x0071_23d0, entry_store_flag(Ptr, u8)),
        entry!(0x0071_23f0, entry15_set_float(Ptr, f32)),
        entry!(0x0071_2420, entry_store_float(Ptr, f32)),
        entry!(0x0071_7e30, menu_packer_dump_forward(Ptr) -> Ret),
        entry!(0x0071_dd50, log_set_file_name(Ptr, Ptr)),
        entry!(0x0071_dd90, log_append_line(Ptr, Ptr)),
        entry!(0x0071_dec0, string_list_dtor(Ptr<NiTPointerList>)),
        entry!(
            0x0071_df20,
            string_list_push_front(Ptr<NiTPointerList>, Ptr)
        ),
        entry!(0x0071_df60, string_list_push_back(Ptr<NiTPointerList>, Ptr)),
        entry!(
            0x0071_dfa0,
            string_list_pop_head(Ptr<NiTPointerList>, Ptr) -> Ptr
        ),
        entry!(0x0071_e070, string_list_clear(Ptr<NiTPointerList>)),
        entry!(
            0x0071_e0d0,
            string_list_new_node(Ptr<NiTPointerList>) -> Ptr
        ),
        entry!(0x0071_e0f0, string_list_free_node(Ptr<NiTPointerList>, Ptr)),
        entry!(0x0071_e120, string_list_alloc_node(Ptr) -> Ptr),
        entry!(0x0071_e1a0, string_list_delete_node(Ptr, Ptr)),
        entry!(0x0071_e1e0, string_list_node_ctor(Ptr) -> Ptr),
        entry!(0x0071_e200, string_list_node_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x0071_e230, string_list_node_init_text(Ptr) -> Ptr),
        entry!(0x0071_e250, string_list_node_dtor(Ptr)),
        entry!(0x0071_e270, string_list_node_drop_text(Ptr)),
        entry!(
            0x0075_9330,
            font_text_data_ctor(Ptr, u32, u32, u32, u32, u32) -> Ptr
        ),
    ]
}
