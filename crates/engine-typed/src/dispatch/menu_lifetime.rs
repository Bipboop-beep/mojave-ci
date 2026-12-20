//! Menu construction, template ownership and the menu-state hook.
use engine_core::prelude::*;

pub use super::menu_archive::Menu;

const MENU_VTABLE: u32 = 0x0109_5484;
const MENU_OPEN_BYTES: u32 = 0x011f_308f;
const MAIN_GLOBAL: u32 = 0x011d_ea0c;

// Typed from 00a1c4a0
pub fn construct(e: &mut Engine, this: Ptr<Menu>) -> Ptr<Menu> {
    e.mem.set_u32(this.addr(), MENU_VTABLE);

    e.mem.set_u32(this.addr().wrapping_add(8), 0);
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    e.set(this, Menu::pMenu, Ptr::NULL);
    e.set(this, Menu::pLastTile, Ptr::NULL);
    e.set(this, Menu::iIsModal, 0);
    e.set(this, Menu::xFadeState, 4);
    e.set(this, Menu::bDeleteTemplates, true);
    e.set(this, Menu::iMenuThickness, 0);
    e.set(this, Menu::bRenderedMenu, false);
    this
}

// Typed from 00a1c520
pub fn destroy(e: &mut Engine, this: Ptr<Menu>) {
    e.mem.set_u32(this.addr(), MENU_VTABLE);
    let id = e.get(this, Menu::iClass);
    if (1001..=0x43c).contains(&id)
        && (e.hook_users(engine_core::extend::Hook::MenuState) == 0
            || e.site(0x00a1_c573, &[u32::from_ne_bytes(id.to_ne_bytes()), 0])
                .is_none())
    {
        e.mem.set_u8(
            MENU_OPEN_BYTES.wrapping_add(u32::from_ne_bytes(id.to_ne_bytes())),
            0,
        );
    }
    let modal = e.get(this, Menu::iIsModal);
    if modal != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6fd0,
            crate::interface::interface_cpp_p2::interface_pop_from_enter_stack(
                e,
                crate::word_as(modal),
                crate::word_as(1u32)
            );
            words modal, 1u32
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_e130,
        crate::dispatch::menu_arrays::set_menu_tile_by_id(e, crate::word_as(id), 0)
    );
    let tile = e.get(this, Menu::pMenu);
    if !tile.is_null() {
        e.mem.set_u32(tile.addr().wrapping_add(0x3c), 0);
        let tile = e.get(this, Menu::pMenu);
        if !tile.is_null() {
            e.vcall(tile.addr(), 0, &args![1u32]);
        }
    }
    e.set(this, Menu::pMenu, Ptr::NULL);
    if e.get(this, Menu::bDeleteTemplates) {
        let mut node = this.addr().wrapping_add(8);
        while node != 0 {
            let template = e.mem.u32(node);
            if template != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_c190,
                    crate::dispatch::templates::destroy_template(e, crate::word_as(template))
                );
                super::tile::deallocate(e, template);
            }
            node = e.mem.u32(node.wrapping_add(4));
        }
    }
    let list = this.addr().wrapping_add(8);
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(list))
    );
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_23c0,
        crate::interface::interface_cpp::interface_get_top_menu_id(e)
    ) == 0
    {
        let global = e.mem.u32(MAIN_GLOBAL);
        let object = typed_call!(
            crate::game_update::FAMILY,
            0x0087_7720,
            crate::game_update::readers::controls(e, crate::word_as(global))
        );
        if u32::from_ne_bytes(
            typed_call!(
                crate::game_update::FAMILY,
                0x00a2_4660,
                crate::game_update::controls::control_state(
                    e,
                    crate::word_as(object),
                    crate::word_as(0xeu32),
                    0
                )
            )
            .to_ne_bytes(),
        ) != 0
        {
            let global = e.mem.u32(MAIN_GLOBAL);
            let object = typed_call!(
                crate::game_update::FAMILY,
                0x0087_7720,
                crate::game_update::readers::controls(e, crate::word_as(global))
            );
            let flags = e.mem.u16(object.wrapping_add(0x1b92));
            e.mem.set_u16(object.wrapping_add(0x1b92), flags | 8);
        }
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_83e0,
        crate::bs_audio::bsaudiomanager::fn_00ae83e0(e, crate::word_as(list))
    );
}
