use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{tile_menu, DISPATCH};

use engine_typed::dispatch::widget::Tile;
use tile_menu::TileMenu;
const FTOL: u32 = 0x00ec_62c0;
const MENU_GET_MAX_DEPTH: u32 = 0x00a1_dfb0;
const ZERO: u32 = 0x0101_2060;
const FLAG_RELEASED: u32 = 0x2000;
const TILE_INIT: u32 = 0x009f_f600;
const TILE_SET_FLOAT: u32 = 0x00a0_12d0;
const TILE_SET_NEEDS_UPDATE: u32 = 0x00a0_74d0;
const TILE_GET_FLOAT: u32 = 0x00a0_11b0;
const TILE_RELEASE: u32 = 0x009f_f690;
const TILE_DESTRUCTOR: u32 = 0x009f_f340;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_SET_TILE_FOR_ID: u32 = 0x00a1_e130;
const INTERFACE_CREATE_MENU_BY_CLASS: u32 = 0x0070_7990;
const INTERFACE_PRINT_ERROR: u32 = 0x0070_3c00;
const MENU_ID_SLOT: u32 = 0x34;
const MENU_USER_TRAIT_SLOT: u32 = 0x40;
const INITIAL_TRAIT_FC1: u32 = 0x0101_622c;
const STACKING_TYPE_A: u32 = 0x0107_04e8;
const STACKING_TYPE_B: u32 = 0x0109_4bb8;
const TILE_FORCE_TEXTURE_RELEASE: u32 = 0x00a0_b020;
const MENU_VTABLE: u32 = 0x0003_0000;
const MENU_GET_ID: u32 = 0x0000_1340;
const MENU_USER_TRAIT: u32 = 0x0000_1400;
const MENU_DELETE: u32 = 0x0000_1000;

fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::interface::INTERFACE)
}

#[test]
fn init() {
    Diff::new(entry!(
        0x00a1_ef30,
        tile_menu::init(Ptr<TileMenu>, Ptr<Tile>, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        quiet(e, &[TILE_INIT, TILE_SET_FLOAT, TILE_SET_NEEDS_UPDATE]);
        e.map(INITIAL_TRAIT_FC1, 4);
        e.set_global(INITIAL_TRAIT_FC1, 0.25f32);
        let this = e.new_object::<TileMenu>();
        e.set(this, TileMenu::pMenu, Ptr::new(0x1234));

        args![this, 1u32, 2u32, 3u32].to_vec()
    })
    .run()
    .assert_same();
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00a1_eff0, tile_menu::destroy(Ptr<TileMenu>)))
        .with(check)
        .setup(|e, _| {
            quiet(
                e,
                &[
                    MENU_SET_TILE_FOR_ID,
                    MENU_SET_MENU_TILE,
                    TILE_RELEASE,
                    TILE_DESTRUCTOR,
                ],
            );
            let menu = menu(e, 0x3ea);
            e.mem.set_u8(0x011f_3479, 1);
            let this = e.new_object::<TileMenu>();
            e.set(this, TileMenu::pMenu, menu);

            args![this].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a1_eff0, tile_menu::destroy(Ptr<TileMenu>)))
        .with(check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            quiet(
                e,
                &[
                    MENU_SET_TILE_FOR_ID,
                    MENU_SET_MENU_TILE,
                    TILE_RELEASE,
                    TILE_DESTRUCTOR,
                ],
            );
            let menu = menu(e, 0x3ea);
            e.mem.set_u8(0x011f_3479, 1);
            let this = e.new_object::<TileMenu>();
            e.set(this, TileMenu::pMenu, menu);
            if c.word(0) != 0 {
                e.set_jip_patches(engine_core::extend::jip_patches::FIXES);
            }
            if c.word(1) != 0 {
                e.on_site_for_test(0x00a1_f035, |_, _| Some(0));
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a1_eff0, tile_menu::destroy(Ptr<TileMenu>)))
        .with(check)
        .setup(|e, _| {
            quiet(e, &[TILE_RELEASE, TILE_DESTRUCTOR]);
            let this = e.new_object::<TileMenu>();
            e.set(this.cast::<Tile>(), Tile::uiFlags, FLAG_RELEASED);

            args![this].to_vec()
        })
        .run()
        .assert_same();
}

#[test]
fn post_parse() {
    Diff::new(entry!(
        0x00a1_f160,
        tile_menu::post_parse(Ptr<TileMenu>, i32, f32, u32) -> Ptr<TileMenu>
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let stacking = if c.word(0) == 0 { 102. } else { 103. };
        post_parse_engine(e, stacking);
        let menu = menu(e, 0x3f0);
        e.register_double(INTERFACE_CREATE_MENU_BY_CLASS, move |_, _| Ret {
            eax: menu.addr(),
            ..Ret::default()
        });
        let this = e.new_object::<TileMenu>();
        args![this, 0xfa4u32, 1012.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f160,
        tile_menu::post_parse(Ptr<TileMenu>, i32, f32, u32) -> Ptr<TileMenu>
    ))
    .with(check)
    .setup(|e, _| {
        post_parse_engine(e, f64::NAN);
        let menu = menu(e, 0x3f0);
        let this = e.new_object::<TileMenu>();
        e.set(this, TileMenu::pMenu, menu);

        args![this, 0xfa4u32, 5.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f160,
        tile_menu::post_parse(Ptr<TileMenu>, i32, f32, u32) -> Ptr<TileMenu>
    ))
    .with(check)
    .setup(|e, _| {
        post_parse_engine(e, 0.0);
        let menu = menu(e, 0x43c);
        let this = e.new_object::<TileMenu>();
        e.set(this, TileMenu::pMenu, menu);

        args![this, 0x2710u32, 1.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f160,
        tile_menu::post_parse(Ptr<TileMenu>, i32, f32, u32) -> Ptr<TileMenu>
    ))
    .with(check)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        use engine_core::extend::{Hook, Owner, SiteSlot};
        post_parse_engine(e, 0.0);
        e.on_site(SiteSlot::new(Owner::Jip, 0x00a1_f2f9), |_, _| Some(0));
        let menu = menu(e, 0x43c);
        let this = e.new_object::<TileMenu>();
        e.set(this, TileMenu::pMenu, menu);
        if c.word(0) != 0 {
            e.add_hook_user(Hook::MenuState, true);
        }
        args![this, 0xfa3u32, 1.0f32, 0u32].to_vec()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a1_f160,
        tile_menu::post_parse(Ptr<TileMenu>, i32, f32, u32) -> Ptr<TileMenu>
    ))
    .with(check)
    .setup(|e, _| {
        post_parse_engine(e, 0.);
        e.register(INTERFACE_CREATE_MENU_BY_CLASS, |_, _| Ret::default());
        let this = e.new_object::<TileMenu>();
        vec![this.addr(), 0xfa4, 5.0f32.to_bits(), 0]
    })
    .run()
    .assert_same();
}

#[test]
fn force_texture_release() {
    Diff::new(entry!(
        0x00a1_f310,
        tile_menu::force_texture_release(Ptr<TileMenu>)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 0x3ec, 0x3ef, 0x3ed])])
    .setup(|e, c| {
        e.register(TILE_FORCE_TEXTURE_RELEASE, |_, _| Ret::default());
        let this = e.new_object::<TileMenu>();
        if c.word(0) != 0 {
            let menu = menu(e, i32::from_ne_bytes(c.word(0).to_ne_bytes()));
            e.set(this, TileMenu::pMenu, menu);
        }
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &address in addresses {
        e.register(address, |_, _| Ret::default());
    }
}
fn menu(e: &mut Engine, id: i32) -> Ptr {
    let mut slots = vec![0u32; 0x11];
    slots[0] = MENU_DELETE;
    slots[(MENU_ID_SLOT / 4) as usize] = MENU_GET_ID;
    slots[(MENU_USER_TRAIT_SLOT / 4) as usize] = MENU_USER_TRAIT;
    e.put_vtable(MENU_VTABLE, &slots);
    let menu = e.mem.alloc(0x40);
    e.mem.set_u32(menu, MENU_VTABLE);
    e.mem.set_i32(menu + 0x30, id);
    e.register(MENU_GET_ID, |e, a| Ret {
        eax: e.mem.u32(a[0] + 0x30),
        ..Ret::default()
    });
    quiet(e, &[MENU_DELETE, MENU_USER_TRAIT]);
    e.map(0x011f_3478, 0x54);
    Ptr::new(menu)
}
fn post_parse_engine(e: &mut Engine, stacking: f64) {
    quiet(
        e,
        &[
            TILE_SET_FLOAT,
            MENU_SET_MENU_TILE,
            MENU_SET_TILE_FOR_ID,
            INTERFACE_PRINT_ERROR,
        ],
    );
    e.register(FTOL, |_, a| Ret {
        eax: u32::from_ne_bytes(engine_core::x87::fistp_chop(f64::take(a, &mut 0)).to_ne_bytes()),
        ..Ret::default()
    });
    e.register_double(TILE_GET_FLOAT, move |_, _| Ret {
        st0: stacking,
        ..Ret::default()
    });
    e.register(MENU_GET_MAX_DEPTH, |_, _| Ret {
        st0: 7.5,
        ..Ret::default()
    });
    for (address, value) in [
        (STACKING_TYPE_A, 102.0f64),
        (STACKING_TYPE_B, 103.0),
        (ZERO, 0.0),
    ] {
        e.map(address, 8);
        e.set_global(address, value);
    }
}
