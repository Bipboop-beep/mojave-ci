//! Menu ownership and visibility changes.
use engine_core::prelude::*;

use super::widget::{
    Tile, FLAG_RELEASED, TRAIT_CLASS, TRAIT_DEPTH, TRAIT_LOCUS, TRAIT_STACKING_TYPE,
    TRAIT_SYSTEM_COLOR, TRAIT_VISIBLE, TRAIT_X, TRAIT_Y,
};

crate::image! {
    /// `TileMenu` (Xbox PDB), using PC field offsets.
    pub struct TileMenu / TileMenuImage: 0x40 {
        0x00 bytes_00: [u8; 60],
        0x3c pMenu: Ptr,
    }
}

const MENU_ID_SLOT: u32 = 0x34;
const MENU_USER_TRAIT_SLOT: u32 = 0x40;
const TILE_MENU_VTABLE: u32 = 0x0106_ed44;
const TILE_RECT_VTABLE: u32 = 0x0106_ed70;
const INITIAL_TRAIT_FC1: u32 = 0x0101_622c;
const TRAIT_FC1: i32 = 0xfc1;
const STACKING_TYPE_A: u32 = 0x0107_04e8;
const STACKING_TYPE_B: u32 = 0x0109_4bb8;
const ZERO: u32 = 0x0101_2060;
const NO_MENU_CLASS: u32 = 0x0109_569c;
const FIRST_USER_TRAIT: i32 = 0x2710;
const FIRST_MENU_ID: i32 = 0x3e9;
const LAST_MENU_ID: i32 = 0x43c;
const MENU_ID_BYTES: u32 = 0x011f_308f;

fn menu_id(e: &mut Engine, menu: Ptr) -> i32 {
    e.vcall(menu.addr(), MENU_ID_SLOT, &args![]).i32()
}

fn float_to_int(e: &mut Engine, value: f32) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(
            e,
            x87_load32(value.to_bits())
        );
        registers x87_load32(value.to_bits())
    )
    .i32()
}

// Typed from 00a1ef30
pub fn init(
    e: &mut Engine,
    this: Ptr<TileMenu>,
    parent: Ptr<Tile>,
    name: Ptr,
    set_parent_arg: u32,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f600,
        crate::dispatch::tile_graph::init(
            e,
            crate::word_as(this),
            crate::word_as(parent),
            crate::word_as(name),
            crate::word_as(set_parent_arg)
        )
    );
    let set = |e: &mut Engine, trait_id: i32, bits: u32| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(trait_id),
                crate::word_as(bits),
                crate::word_as(1u32)
            );
            words this, trait_id, bits, 1u32
        );
    };
    set(e, TRAIT_X, 0.0f32.to_bits());
    set(e, TRAIT_Y, 0.0f32.to_bits());
    set(e, TRAIT_LOCUS, 1.0f32.to_bits());
    let initial = x87_quiet_bits(e.global::<u32>(INITIAL_TRAIT_FC1));
    set(e, TRAIT_FC1, initial);
    set(e, TRAIT_SYSTEM_COLOR, 1.0f32.to_bits());
    set(e, TRAIT_VISIBLE, 0.0f32.to_bits());
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_74d0,
        crate::dispatch::tile_graph::set_needs_update(e, crate::word_as(this), 3)
    );
    e.set(this, TileMenu::pMenu, Ptr::NULL);
}

// Typed from 00a1eff0
pub fn destroy(e: &mut Engine, this: Ptr<TileMenu>) {
    e.mem.set_u32(this.addr(), TILE_MENU_VTABLE);
    if !e.get(this, TileMenu::pMenu).is_null() {
        let keep_open = e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 && {
            let menu = e.get(this, TileMenu::pMenu);
            e.site(0x00a1_f035, &[this.addr(), menu.addr()]).is_some()
        };
        if !keep_open {
            let menu = e.get(this, TileMenu::pMenu);
            let id = menu_id(e, menu);
            if (FIRST_MENU_ID..=LAST_MENU_ID).contains(&id) {
                e.mem.set_u8(
                    MENU_ID_BYTES.wrapping_add(u32::from_ne_bytes(id.to_ne_bytes())),
                    0,
                );
            }
        }
        let menu = e.get(this, TileMenu::pMenu);
        let id = menu_id(e, menu);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_e130,
            crate::dispatch::menu_arrays::set_menu_tile_by_id(e, crate::word_as(id), 0)
        );
        let menu = e.get(this, TileMenu::pMenu);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_dc70,
            crate::dispatch::menu_archive::set_tile(
                e,
                crate::word_as(menu),
                Ptr::new(0),
                crate::word_as(0u32)
            );
            words menu, 0u32, 0u32
        );
        let menu = e.get(this, TileMenu::pMenu);
        if !menu.is_null() {
            e.vcall(menu.addr(), 0, &args![1u32]);
        }
    }
    let tile = this.cast::<Tile>();
    if e.get(tile, Tile::uiFlags) & FLAG_RELEASED == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_f690,
            crate::dispatch::tile_graph::release(e, crate::word_as(this))
        );
    }
    e.mem.set_u32(this.addr(), TILE_RECT_VTABLE);
    if e.get(tile, Tile::uiFlags) & FLAG_RELEASED == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_f690,
            crate::dispatch::tile_graph::release(e, crate::word_as(this))
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f340,
        crate::dispatch::tile_graph::destructor(e, crate::word_as(this))
    );
}

// Typed from 00a1f160
pub fn post_parse(
    e: &mut Engine,
    this: Ptr<TileMenu>,
    trait_id: i32,
    value: f32,
    _unused_3: u32,
) -> Ptr<TileMenu> {
    if trait_id == TRAIT_CLASS {
        if e.get(this, TileMenu::pMenu).is_null() {
            let class = float_to_int(e, value);
            let menu = Ptr::new(typed_call!(
                crate::interface::FAMILY,
                0x0070_7990,
                crate::interface::interface_cpp_p2::interface_create_menu_by_class(
                    e,
                    crate::word_as(class)
                )
            ));
            e.set(this, TileMenu::pMenu, menu);
        }
        if e.get(this, TileMenu::pMenu).is_null() {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_3c00,
                crate::interface::interface_cpp::fn_00703c00(e, &[NO_MENU_CLASS]); words NO_MENU_CLASS
            );
        } else {
            let menu = e.get(this, TileMenu::pMenu);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_dc70,
                crate::dispatch::menu_archive::set_tile(
                    e,
                    crate::word_as(menu),
                    crate::word_as(this),
                    crate::word_as(0u32)
                );
                words menu, this, 0u32
            );
            let menu = e.get(this, TileMenu::pMenu);
            let id = menu_id(e, menu);
            e.mem.set_i32(menu.addr() + 0x20, id);
            let stacking = f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_11b0,
                crate::dispatch::tile::get_float(
                    e,
                    crate::word_as(this),
                    crate::word_as(TRAIT_STACKING_TYPE)
                )
            ));
            let gives_depth = if stacking == e.global::<f64>(STACKING_TYPE_A) {
                true
            } else {
                let stacking = f64::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_11b0,
                    crate::dispatch::tile::get_float(
                        e,
                        crate::word_as(this),
                        crate::word_as(TRAIT_STACKING_TYPE)
                    )
                ));
                stacking == e.global::<f64>(STACKING_TYPE_B)
            };
            if gives_depth {
                let menu = e.get(this, TileMenu::pMenu);
                let id = menu_id(e, menu);
                e.mem.set_i32(menu.addr() + 0x14, id);
                let depth = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a1_dfb0,
                    crate::dispatch::menu_archive::max_depth(e)
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_12d0,
                    crate::dispatch::tile::set_float(
                        e,
                        crate::word_as(this),
                        crate::word_as(TRAIT_DEPTH),
                        crate::word_as(depth),
                        crate::word_as(1u32)
                    );
                    words this, TRAIT_DEPTH, depth, 1u32
                );
            }
            let id = float_to_int(e, value);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_e130,
                crate::dispatch::menu_arrays::set_menu_tile_by_id(
                    e,
                    crate::word_as(id),
                    crate::word_as(this)
                )
            );
            return this;
        }
    } else if !e.get(this, TileMenu::pMenu).is_null() && trait_id >= FIRST_USER_TRAIT {
        let menu = e.get(this, TileMenu::pMenu);
        e.vcall(menu.addr(), MENU_USER_TRAIT_SLOT, &args![trait_id]);
    }
    if !e.get(this, TileMenu::pMenu).is_null() && trait_id == TRAIT_VISIBLE {
        let shown = if f64::from(value) == e.global::<f64>(ZERO) {
            0u8
        } else {
            1u8
        };
        let menu = e.get(this, TileMenu::pMenu);
        let id = menu_id(e, menu);
        if (FIRST_MENU_ID..=LAST_MENU_ID).contains(&id) {
            if e.hook_users(engine_core::extend::Hook::MenuState) == 0
                || e.site(
                    0x00a1_f2f9,
                    &[u32::from_ne_bytes(id.to_ne_bytes()), u32::from(shown)],
                )
                .is_none()
            {
                e.mem.set_u8(
                    MENU_ID_BYTES.wrapping_add(u32::from_ne_bytes(id.to_ne_bytes())),
                    shown,
                );
            }
        }
    }
    Ptr::NULL
}

// Typed from 00a1f310
pub fn force_texture_release(e: &mut Engine, this: Ptr<TileMenu>) {
    let menu = e.get(this, TileMenu::pMenu);
    if !menu.is_null() {
        let id = e.vcall(menu.addr(), MENU_ID_SLOT, &args![]).u32();
        if id == 0x3ec {
            return;
        }
        let menu = e.get(this, TileMenu::pMenu);
        let id = e.vcall(menu.addr(), MENU_ID_SLOT, &args![]).u32();
        if id == 0x3ef {
            return;
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_b020,
        crate::dispatch::tile_graph::force_texture_release(e, crate::word_as(this))
    );
}
