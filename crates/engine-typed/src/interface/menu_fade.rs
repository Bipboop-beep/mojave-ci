//! Advance fading menus and restore input once the transitions settle.
use engine_core::prelude::*;
const INTERFACE_MANAGER_SOURCE: u32 = 0x0106_ef50;
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const MENU_FADE_KIND: u32 = 0x0059_bb30;
const ENTER_STACK_TOP: u32 = 0x0071_4f00;
const RECURSIVE_FADE: u32 = 0x0071_2450;
const ONE: u32 = 0x0101_2070;
const TES: u32 = 0x011d_ea10;
const FADE_STATE: u32 = 0x011d_8a90;

fn image_space(e: &mut Engine) -> Ptr {
    Ptr::new(typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    ))
}

fn set_fade(e: &mut Engine, bits: u32) {
    let manager = image_space(e);
    typed_call!(
        super::FAMILY,
        0x0071_23f0,
        super::menu_effect::update(e, manager, f32::from_bits(bits))
    );
}

fn disable_fade(e: &mut Engine) {
    let manager = image_space(e);
    typed_call!(
        super::FAMILY,
        0x0071_23a0,
        super::menu_effect::enable(e, manager, 0u8)
    );
}
fn one_minus(value: u32) -> u32 {
    x87_quiet_bits(x87_store32(x87_sub(1.0, x87_load32(value))))
}

/// `RecursiveFade` on the node of `menu`'s tile with `first` and `second`
/// (float bits), after setting the tile's trait 0xFA3 to `flag`.
fn fade_menu(e: &mut Engine, this: u32, menu: u32, flag: u32, first: u32, second: u32) {
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa3u32),
            crate::word_as(flag)
        )
    );
    let tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
    let node = typed_call!(crate::scene::FAMILY,0x0056_c7f0,crate::scene::helpers::held_at_2c(e, crate::word_as(tile)); registers tile).u32();
    e.call(RECURSIVE_FADE, &args![this, node, first, second]);
}

// Translation incomplete: 00711ea0 - the FS:[0] exception frame (destroying the scope marker when a call throws) is not translated
// Typed from 00711ea0
pub fn advance_fades(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.with_stack(8, |e, locals| {
        let scope = locals.addr();
        let iterator = locals.addr() + 4;
        typed_call!(crate::scene::FAMILY,0x0040_4eb0,crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(0xdu32), crate::word_as(1u32), crate::word_as(INTERFACE_MANAGER_SOURCE), crate::word_as(0xca1u32)));
        let main = e.mem.u32(MAIN_OBJECT);
        let controls = typed_call!(crate::game_update::FAMILY,0x0087_7720,crate::game_update::readers::controls(e, crate::word_as(main)); registers main).u32();
        e.mem.set_u8(at + 0x11, 0);
        let holder = typed_call!(crate::cell_refs::FAMILY,0x0058_6150,crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(at)); registers at).u32();
        let head = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, holder.wrapping_add(4))
        );
        e.mem.set_u32(iterator, head);
        while e.mem.u32(iterator) != 0 {
            let holder = typed_call!(crate::cell_refs::FAMILY,0x0058_6150,crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(at)); registers at).u32();
            let item = typed_call!(crate::scene::FAMILY,0x0057_cbe0,crate::scene::frame::list_step(e, crate::word_as(holder.wrapping_add(4)), crate::word_as(iterator)); registers holder.wrapping_add(4), iterator)
                .u32();
            let tile = e.mem.u32(item);
            let mut menu = 0u32;
            if tile != 0 {
                menu = typed_call!(crate::dispatch::FAMILY,0x00a0_3c90,crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile)); registers tile).u32();
            }
            if menu == 0 || typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) == 0 {
                continue;
            }
            let menu_tile = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
            if typed_call!(crate::cell_refs::FAMILY,0x0071_2380,crate::cell_refs::fields::queued_file_load_get_file_index(e, crate::word_as(menu_tile)); registers menu_tile).bool() {
                continue;
            }
            let value = typed_call!(crate::interface::FAMILY,0x0071_6660,crate::interface::lanes::interfacemanager_query_get_manager(e, crate::word_as(menu)); registers menu).f64();
            let value = x87_quiet_bits(x87_store32(value));
            let curve = typed_call!(crate::pathing::FAMILY,0x0040_8840,crate::pathing::point::abs(e, crate::word_as(value)); registers value).f64();
            let finished = curve == f64::from_bits(e.mem.u64(ONE));
            let kind = e.call(MENU_FADE_KIND, &args![menu]).u32();
            let top = e.call(ENTER_STACK_TOP, &args![at]).u32();
            let first = typed_call!(crate::interface::FAMILY,0x0071_4f70,crate::interface::framed::interface_manager_get_enter_stack(e, crate::word_as(at), crate::word_as(0u32)); registers at, 0u32).u32();
            let second = typed_call!(crate::interface::FAMILY,0x0071_4f70,crate::interface::framed::interface_manager_get_enter_stack(e, crate::word_as(at), crate::word_as(1u32)); registers at, 1u32).u32();
            if kind == 2 {
                let water =
                    (top == 0 && first == 0) || (first != 0 && second == 0 && first == 0x3e9);
                if finished {
                    typed_call!(crate::dispatch::FAMILY,0x0070_37c0,crate::dispatch::refs::set_date(e, crate::word_as(menu), crate::word_as(4u32)));
                    let menu_tile =
                        typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
                    if typed_call!(crate::dispatch::FAMILY,0x00a0_1230,crate::dispatch::tile::is_true(e, crate::word_as(menu_tile), crate::word_as(0x1772u32)); registers menu_tile, 0x1772u32).bool() {
                        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
                            let doomed =
                                typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu));
                            if doomed != 0 {
                                e.vcall(doomed, 0, &args![1u32]);
                            }
                        }
                        e.mem.set_u32(iterator, 0);
                    } else {
                        let zero = 0.0f32.to_bits();
                        fade_menu(e, at, menu, 0, zero, zero);
                        if water {
                            set_fade(e,zero);
                            disable_fade(e);
                        }
                    }
                } else {
                    e.mem.set_u8(at + 0x11, 1);
                    let fade = one_minus(value);
                    fade_menu(e, at, menu, 1, fade, 0.0f32.to_bits());
                    if water {
                        let fade = one_minus(value);
                        set_fade(e,fade);
                    }
                }
            } else if kind == 8 {
                let water = (top != 0 && first == top && top != 0x3e9)
                    || (second != 0 && second == top && first == 0x3e9);
                if finished {
                    let one = 1.0f32.to_bits();
                    fade_menu(e, at, menu, 1, one, 0.0f32.to_bits());
                    typed_call!(crate::dispatch::FAMILY,0x0070_37c0,crate::dispatch::refs::set_date(e, crate::word_as(menu), crate::word_as(1u32)));
                    if water {
                        set_fade(e,one);
                        disable_fade(e);
                    }
                } else {
                    e.mem.set_u8(at + 0x11, 1);
                    fade_menu(e, at, menu, 1, value, 0.0f32.to_bits());
                    if water {
                        set_fade(e,value);
                    }
                }
            }
        }
        if e.mem.u32(at + 0xc) == 4 {
            let settled = e.mem.u8(at + 0x11) == 0 || {
                let tes = e.mem.u32(TES);
                typed_call!(crate::game_update::FAMILY,0x0045_1530,crate::game_update::frame::tes_running_cell_tests(e, crate::word_as(tes)); registers tes).bool()
            };
            if settled {
                typed_call!(crate::dispatch::FAMILY,0x00a2_37b0,crate::dispatch::runtime_objects::controls_clear_keystrokes(e, crate::word_as(controls)));
                e.mem.set_u32(at + 0xc, 1);
                if !typed_call!(crate::game_update::FAMILY,0x004b_71d0,crate::game_update::readers::platform_swap(e); registers ).bool() || e.mem.u8(at + 0x7d) != 0 {
                    let cursor = e.mem.u32(at + 0x28);
                    let node = typed_call!(crate::scene::FAMILY,0x0056_c7f0,crate::scene::helpers::held_at_2c(e, crate::word_as(cursor)); registers cursor).u32();
                    typed_call!(crate::scene::FAMILY,0x0045_0f90,crate::scene::trees::set_app_culled(e, crate::word_as(node), crate::word_as(1u32)));
                    let cursor = e.mem.u32(at + 0x28);
                    typed_call!(crate::dispatch::FAMILY,0x0070_0320,crate::dispatch::tile::set_int(e, crate::word_as(cursor), crate::word_as(0xfa3u32), crate::word_as(0u32)));
                }
                let cursor = e.mem.u32(at + 0x28);
                typed_call!(crate::dispatch::FAMILY,0x00a0_4640,crate::dispatch::tile_graph::update_tile(e, crate::word_as(cursor), crate::word_as(1u32)));
                e.mem.set_u32(at + 0x14c, 0);
            }
        }
        e.mem.set_u32(FADE_STATE, 99);
        typed_call!(crate::scene::FAMILY,0x0040_4ee0,crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

/// This unit's translated functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0071_1ea0, advance_fades(Ptr))]
}
