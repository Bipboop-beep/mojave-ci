use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{menu_lifetime, DISPATCH};

use menu_lifetime::Menu;
const MENU_OPEN_BYTES: u32 = 0x011f_308f;
const INTERFACE_POP_FROM_ENTER_STACK: u32 = 0x0070_6fd0;
const MENU_ID_CLOSED_00A1E130: u32 = 0x00a1_e130;
const TILE_TEMPLATE_DESTRUCTOR: u32 = 0x00a0_c190;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const TEMPLATE_LIST_CLEAR_00AE83E0: u32 = 0x00ae_83e0;
const INTERFACE_GET_TOP_MENU_ID: u32 = 0x0070_23c0;
const MAIN_GLOBAL_011DEA0C: u32 = 0x011d_ea0c;
const MAIN_GETTER_00877720: u32 = 0x0087_7720;
const QUERY_00A24660: u32 = 0x00a2_4660;

fn rig(e: &mut Engine) {
    e.map(0x011f_3000, 0x1000);
    e.map(0x011d_e000, 0x1000);
    for addr in [
        INTERFACE_POP_FROM_ENTER_STACK,
        MENU_ID_CLOSED_00A1E130,
        TILE_TEMPLATE_DESTRUCTOR,
        MEMORY_DEALLOCATE,
        TEMPLATE_LIST_CLEAR_00AE83E0,
        0x0f00_0000,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(QUERY_00A24660, |e, _| e.mem.u32(0x011d_e100).into_ret());
    e.register(INTERFACE_GET_TOP_MENU_ID, |e, _| {
        e.mem.u32(0x011d_e104).into_ret()
    });
    e.register(MAIN_GETTER_00877720, |e, _| {
        e.mem.u32(0x011d_e108).into_ret()
    });
    e.put_vtable(0x0f00_1000, &[0x0f00_0000]);
}

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
}

#[test]
fn construct() {
    Diff::new(entry!(
        0x00a1_c4a0,
        menu_lifetime::construct(Ptr<Menu>) -> Ptr<Menu>
    ))
    .with(check)
    .setup(|e, _| {
        let this = e.mem.alloc(0x28);
        for off in (0..0x28).step_by(4) {
            e.mem.set_u32(this + off, 0xdead_beef);
        }
        args![this].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00a1_c520, menu_lifetime::destroy(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            let object = e.mem.alloc(0x2000);
            e.mem.set_u16(object + 0x1b92, 0x0101);
            e.mem.set_u32(0x011d_e108, object);
            e.mem.set_u32(MAIN_GLOBAL_011DEA0C, 0x5555);
            e.mem.set_u32(0x011d_e100, 1);
            let this = e.mem.alloc(0x28);
            let tile = e.mem.alloc(0x40);
            e.mem.set_u32(tile, 0x0f00_1000);
            e.mem.set_u32(tile + 0x3c, 9);
            let second = e.mem.alloc(8);
            e.mem.set_u32(second, 0x7002);
            e.mem.set_u32(this + 4, tile);
            e.mem.set_u32(this + 8, 0x7001);
            e.mem.set_u32(this + 0xc, second);
            e.mem.set_u32(this + 0x14, 3);
            e.mem.set_u8(this + 0x1d, 1);
            e.mem.set_u32(this + 0x20, 1001);
            e.mem.set_u8(MENU_OPEN_BYTES + 1001, 1);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c520, menu_lifetime::destroy(Ptr<Menu>)))
        .with(check)
        .setup(|e, _| {
            rig(e);

            e.mem.set_u32(0x011d_e104, 7);
            let this = e.mem.alloc(0x28);
            e.mem.set_u32(this + 8, 0x7001);
            e.mem.set_u32(this + 0x20, 1000);
            e.mem.set_u8(MENU_OPEN_BYTES + 1000, 1);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00a1_c520, menu_lifetime::destroy(Ptr<Menu>)))
        .with(check)
        .inputs(&[Input::Flag, Input::Of(&[1001, 0x43c, 0x43d])])
        .setup(|e, c| {
            use engine_core::extend::{Hook, Owner, SiteSlot};
            rig(e);
            e.on_site(SiteSlot::new(Owner::Jip, 0x00a1_c573), |_, _| Some(0));
            e.mem.set_u32(0x011d_e104, 7);
            let users = c.word(0);
            if users == 1 {
                e.add_hook_user(Hook::MenuState, true);
            }
            let this = e.mem.alloc(0x28);
            for i in (0..0x28).step_by(4) {
                e.mem.set_u32(this + i, 0);
            }
            let id = c.word(1);
            e.mem.set_u32(this + 0x20, id);
            e.mem.set_u8(MENU_OPEN_BYTES + id, 1);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00ae_83e0])
        .run()
        .assert_same();
}
