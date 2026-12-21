//! Differential tests for main-family functions converted in batch `unplaced-a-012`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::main_unit::unplaced_a_012::{self, PackedPair, Steam, SteamCallback};
use engine_typed::{crt, draw_f, main_unit};

const STEAM_API_INIT: u32 = 0x00fd_f478;
const STEAM_API_UNREGISTER_CALLBACK: u32 = 0x00fd_f47c;
const STEAM_API_SHUTDOWN: u32 = 0x00fd_f480;
const STEAM_USER: u32 = 0x00fd_f484;
const STEAM_API_RUN_CALLBACKS: u32 = 0x00fd_f488;
const STEAM_API_REGISTER_CALLBACK: u32 = 0x00fd_f48c;
const STEAM_USER_STATS: u32 = 0x00fd_f490;
const STEAM_UTILS: u32 = 0x00fd_f49c;
const STEAM_SINGLETON: u32 = 0x011d_8794;
const OPERATOR_NEW: u32 = 0x0040_1000;
const OPERATOR_DELETE: u32 = 0x0040_1030;

const UTILS_VTABLE: u32 = 0x0350_0000;
const UTILS_APP_ID_FN: u32 = 0x0350_1000;
const USER_VTABLE: u32 = 0x0351_0000;
const USER_LOGGED_ON_FN: u32 = 0x0351_1000;
const STATS_VTABLE: u32 = 0x0352_0000;
const STATS_REQUEST_FN: u32 = 0x0352_1000;
const CALLBACK_HANDLER_FN: u32 = 0x0353_1000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

fn setup_steam_imports(e: &mut Engine) {
    for slot in [
        STEAM_API_INIT,
        STEAM_API_UNREGISTER_CALLBACK,
        STEAM_API_SHUTDOWN,
        STEAM_USER,
        STEAM_API_RUN_CALLBACKS,
        STEAM_API_REGISTER_CALLBACK,
        STEAM_USER_STATS,
        STEAM_UTILS,
        OPERATOR_NEW,
        OPERATOR_DELETE,
    ] {
        e.register(slot, nothing);
    }
    e.map(STEAM_SINGLETON & !0xfff, 0x1000);
    e.mem.set_u32(STEAM_SINGLETON, 0);
}

#[test]
fn steam_get_singleton_covers_alloc_fail_create_and_reuse() {
    Diff::new(entry!(
        0x006f_f580,
        unplaced_a_012::steam_get_singleton() -> Ptr<Steam>
    ))
    .family(&main_unit::MAIN)
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_steam_imports(e);
        match case.word(0) {
            0 => {
                // Allocation fails -> stores null.
                e.register(OPERATOR_NEW, |_, _| ret(0));
            }
            1 => {
                // Allocation succeeds -> constructs Steam wrapper.
                let block = e.mem.alloc(0x44);
                e.mem.write(block, &[0x6b; 0x44]);
                e.register_double(OPERATOR_NEW, move |_, _| ret(block));
            }
            _ => {
                // Singleton already present -> returns existing pointer without allocating.
                let existing = e.mem.alloc(0x44);
                e.mem.write(existing, &[0x6b; 0x44]);
                e.set_global(STEAM_SINGLETON, existing);
            }
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_is_initialized_reads_singleton_flag() {
    Diff::new(entry!(
        0x006f_f610,
        unplaced_a_012::steam_is_initialized() -> u8
    ))
    .family(&main_unit::MAIN)
    .family_with_doubles(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        e.mem.set_u8(steam + 0x3c, case.word(0) as u8);
        e.set_global(STEAM_SINGLETON, steam);
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_destroy_singleton_covers_null_and_live() {
    Diff::new(entry!(
        0x006f_f620,
        unplaced_a_012::steam_destroy_singleton()
    ))
    .family(&main_unit::MAIN)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_steam_imports(e);
        if case.word(0) == 1 {
            let steam = e.mem.alloc(0x44);
            e.mem.write(steam, &[0x6b; 0x44]);
            e.mem.set_u8(steam + 0x04, 1);
            e.mem.set_u8(steam + 0x18, 0);
            e.mem.set_u8(steam + 0x2c, 1);
            e.set_global(STEAM_SINGLETON, steam);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_scalar_delete_covers_both_delete_flags() {
    Diff::new(entry!(
        0x006f_f660,
        unplaced_a_012::steam_scalar_delete(Ptr<Steam>, u32) -> Ptr<Steam>
    ))
    .family(&main_unit::MAIN)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        e.mem.set_u8(steam + 0x04, 1);
        vec![steam, case.word(0)]
    })
    .run()
    .assert_same();
}

// Only the second getter result has a valid vtable. Reusing the non-null
// presence check as the interface pointer must fail.
fn install_interface_getter(e: &mut Engine, address: u32, object: u32) {
    let calls = e.mem.alloc(4);
    e.mem.set_u32(calls, 0);
    e.register_double(address, move |e, _| {
        let n = e.mem.u32(calls);
        e.mem.set_u32(calls, n + 1);
        ret(if n == 0 { 1 } else { object })
    });
}

#[test]
fn steam_ctor_covers_uninit_logged_out_and_logged_in_paths() {
    Diff::new(entry!(
        0x006f_f690,
        unplaced_a_012::steam_ctor(Ptr<Steam>) -> Ptr<Steam>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let mode = case.word(0);
        let utils = e.mem.alloc(4);
        let user = e.mem.alloc(4);
        let stats = e.mem.alloc(4);
        let mut util_slots = vec![0u32; 10];
        util_slots[9] = UTILS_APP_ID_FN;
        e.put_vtable(UTILS_VTABLE, &util_slots);
        e.put_vtable(USER_VTABLE, &[0, USER_LOGGED_ON_FN]);
        e.put_vtable(STATS_VTABLE, &[STATS_REQUEST_FN]);
        e.mem.set_u32(utils, UTILS_VTABLE);
        e.mem.set_u32(user, USER_VTABLE);
        e.mem.set_u32(stats, STATS_VTABLE);
        e.register(UTILS_APP_ID_FN, |_, _| ret(22380));
        e.register(STATS_REQUEST_FN, nothing);

        match mode {
            0 => {
                // SteamAPI_Init fails.
                e.register(STEAM_API_INIT, |_, _| ret(0));
            }
            1 => {
                // Init succeeds, utils/user null.
                e.register(STEAM_API_INIT, |_, _| ret(1));
            }
            2 => {
                // Init succeeds, utils present, user present but not logged on.
                e.register(STEAM_API_INIT, |_, _| ret(1));
                install_interface_getter(e, STEAM_UTILS, utils);
                install_interface_getter(e, STEAM_USER, user);
                e.register(USER_LOGGED_ON_FN, |_, _| ret(0));
            }
            _ => {
                // Logged on, with and without a stats interface.
                e.register(STEAM_API_INIT, |_, _| ret(1));
                install_interface_getter(e, STEAM_UTILS, utils);
                install_interface_getter(e, STEAM_USER, user);
                if mode == 3 {
                    install_interface_getter(e, STEAM_USER_STATS, stats);
                }
                e.register(USER_LOGGED_ON_FN, |_, _| ret(1));
            }
        }
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        vec![steam]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_dtor_shuts_down_and_unregisters_callbacks() {
    Diff::new(entry!(0x006f_f7b0, unplaced_a_012::steam_dtor(Ptr<Steam>)))
        .family(&main_unit::MAIN)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            setup_steam_imports(e);
            let steam = e.mem.alloc(0x44);
            e.mem.write(steam, &[0x6b; 0x44]);
            let f = case.word(0) as u8;
            e.mem.set_u8(steam + 0x04, f);
            e.mem.set_u8(steam + 0x18, f ^ 1);
            e.mem.set_u8(steam + 0x2c, f);
            vec![steam]
        })
        .run()
        .assert_same();
}

#[test]
fn steam_is_logged_on_checks_init_user_and_vcall() {
    Diff::new(entry!(
        0x006f_f820,
        unplaced_a_012::steam_is_logged_on(Ptr<Steam>) -> u8
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        let mode = case.word(0);
        e.mem.set_u8(steam + 0x3c, u8::from(mode != 0));
        if mode >= 2 {
            let user = e.mem.alloc(4);
            e.put_vtable(USER_VTABLE, &[0, USER_LOGGED_ON_FN]);
            e.mem.set_u32(user, USER_VTABLE);
            e.register_double(STEAM_USER, move |_, _| ret(user));
            let answer = u32::from(mode == 3);
            e.register_double(USER_LOGGED_ON_FN, move |_, _| ret(answer));
        }
        vec![steam]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_run_callbacks_invokes_import() {
    Diff::new(entry!(
        0x006f_f860,
        unplaced_a_012::steam_run_callbacks(Ptr<Steam>)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_steam_imports(e);
        let steam = e.mem.alloc(0x44);
        vec![steam]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_set_flag_3e_stores_byte() {
    Diff::new(entry!(
        0x006f_f880,
        unplaced_a_012::steam_set_flag_3e(Ptr<Steam>, u8)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 0xa5])])
    .setup(|e, case| {
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        vec![steam, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_on_stats_received_matches_app_id_and_result() {
    Diff::new(entry!(
        0x006f_f8a0,
        unplaced_a_012::steam_on_stats_received(Ptr<Steam>, Ptr)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let steam = e.mem.alloc(0x44);
        e.mem.write(steam, &[0x6b; 0x44]);
        e.mem.set_u32(steam + 0x40, 22380);
        let data = e.mem.alloc(16);
        e.mem.write(data, &[0x6b; 16]);
        match case.word(0) {
            0 => {
                // Exact match, result == 1 -> sets stats_received = 1.
                e.mem.set_u32(data, 22380);
                e.mem.set_u32(data + 4, 0);
                e.mem.set_u32(data + 8, 1);
            }
            1 => {
                // Exact match, result != 1 -> sets stats_received = 0.
                e.mem.set_u32(data, 22380);
                e.mem.set_u32(data + 4, 0);
                e.mem.set_u32(data + 8, 2);
            }
            2 => {
                // App id mismatch -> untouched.
                e.mem.set_u32(data, 999);
                e.mem.set_u32(data + 4, 0);
                e.mem.set_u32(data + 8, 1);
            }
            _ => {
                // Non-zero high dword -> untouched.
                e.mem.set_u32(data, 22380);
                e.mem.set_u32(data + 4, 1);
                e.mem.set_u32(data + 8, 1);
            }
        }
        vec![steam, data]
    })
    .run()
    .assert_same();
}

#[test]
fn steam_on_stored_noop_leaves_state_unchanged() {
    Diff::new(entry!(
        0x006f_f8f0,
        unplaced_a_012::steam_on_stored_noop(Ptr<Steam>, Ptr)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let steam = e.mem.alloc(0x44);
        let data = e.mem.alloc(16);
        e.mem.write(steam, &[0x6b; 0x44]);
        vec![steam, data]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_stats_received_ctor_covers_null_and_registered() {
    Diff::new(entry!(
        0x006f_f920,
        unplaced_a_012::cb_stats_received_ctor(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        let (owner, handler) = match case.word(0) {
            0 => (0, 0x2222),
            1 => (0x1111, 0),
            _ => (0x1111, 0x2222),
        };
        vec![cb, owner, handler]
    })
    .run()
    .assert_same();
}

#[test]
fn callback_base_ctor_initializes_vtable_and_clears_fields() {
    Diff::new(entry!(
        0x006f_f970,
        unplaced_a_012::callback_base_ctor(Ptr<SteamCallback>) -> Ptr<SteamCallback>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_stats_received_dtor_covers_registered_and_unregistered() {
    Diff::new(entry!(
        0x006f_f9a0,
        unplaced_a_012::cb_stats_received_dtor(Ptr<SteamCallback>)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        e.mem.set_u8(cb + 4, case.word(0) as u8);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn callback_run_invokes_handler_on_owner() {
    Diff::new(entry!(
        0x006f_f9d0,
        unplaced_a_012::callback_run(Ptr<SteamCallback>, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0x5678])])
    .setup(|e, case| {
        e.register(CALLBACK_HANDLER_FN, nothing);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        e.mem.set_u32(cb + 0xc, 0x1234);
        e.mem.set_u32(cb + 0x10, CALLBACK_HANDLER_FN);
        vec![cb, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_stats_stored_ctor_covers_null_and_registered() {
    Diff::new(entry!(
        0x006f_f9f0,
        unplaced_a_012::cb_stats_stored_ctor(Ptr<SteamCallback>, u32, u32) -> Ptr<SteamCallback>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        let (owner, handler) = match case.word(0) {
            0 => (0, 0x2222),
            1 => (0x1111, 0),
            _ => (0x1111, 0x2222),
        };
        vec![cb, owner, handler]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_stats_stored_dtor_covers_registered_and_unregistered() {
    Diff::new(entry!(
        0x006f_fa40,
        unplaced_a_012::cb_stats_stored_dtor(Ptr<SteamCallback>)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        e.mem.set_u8(cb + 4, case.word(0) as u8);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_achievement_stored_ctor_covers_null_and_registered() {
    Diff::new(entry!(
        0x006f_fa70,
        unplaced_a_012::cb_achievement_stored_ctor(
            Ptr<SteamCallback>,
            u32,
            u32,
        ) -> Ptr<SteamCallback>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        let (owner, handler) = match case.word(0) {
            0 => (0, 0x2222),
            1 => (0x1111, 0),
            _ => (0x1111, 0x2222),
        };
        vec![cb, owner, handler]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_achievement_stored_dtor_covers_registered_and_unregistered() {
    Diff::new(entry!(
        0x006f_fac0,
        unplaced_a_012::cb_achievement_stored_dtor(Ptr<SteamCallback>)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        e.mem.set_u8(cb + 4, case.word(0) as u8);
        vec![cb]
    })
    .run()
    .assert_same();
}

#[test]
fn callback_run_call_result_invokes_handler_directly() {
    Diff::new(entry!(
        0x006f_faf0,
        unplaced_a_012::callback_run_call_result(Ptr<SteamCallback>, u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0x9abc])])
    .setup(|e, case| {
        e.register(CALLBACK_HANDLER_FN, nothing);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        e.mem.set_u32(cb + 0xc, 0x1234);
        e.mem.set_u32(cb + 0x10, CALLBACK_HANDLER_FN);
        vec![cb, case.word(0), 1, 2, 3]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_achievement_stored_size_returns_0x98() {
    Diff::new(entry!(
        0x006f_fb10,
        unplaced_a_012::cb_achievement_stored_size(Ptr<SteamCallback>) -> u32
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| vec![e.mem.alloc(0x14)])
    .run()
    .assert_same();
}

#[test]
fn cb_stats_received_register_covers_null_fresh_and_replace() {
    Diff::new(entry!(
        0x006f_fb20,
        unplaced_a_012::cb_stats_received_register(Ptr<SteamCallback>, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        match case.word(0) {
            0 => vec![cb, 0, 0x2222],
            1 => vec![cb, 0x1111, 0],
            2 => {
                e.mem.set_u8(cb + 4, 0);
                vec![cb, 0x1111, 0x2222]
            }
            _ => {
                e.mem.set_u8(cb + 4, 1);
                vec![cb, 0x1111, 0x2222]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn cb_stats_stored_register_covers_null_fresh_and_replace() {
    Diff::new(entry!(
        0x006f_fb90,
        unplaced_a_012::cb_stats_stored_register(Ptr<SteamCallback>, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        match case.word(0) {
            0 => vec![cb, 0, 0x2222],
            1 => vec![cb, 0x1111, 0],
            2 => {
                e.mem.set_u8(cb + 4, 0);
                vec![cb, 0x1111, 0x2222]
            }
            _ => {
                e.mem.set_u8(cb + 4, 1);
                vec![cb, 0x1111, 0x2222]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn callback_unregister_calls_import() {
    Diff::new(entry!(
        0x006f_fc00,
        unplaced_a_012::callback_unregister(Ptr<SteamCallback>)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        setup_steam_imports(e);
        vec![e.mem.alloc(0x14)]
    })
    .run()
    .assert_same();
}

#[test]
fn cb_achievement_stored_register_covers_null_fresh_and_replace() {
    Diff::new(entry!(
        0x006f_fc20,
        unplaced_a_012::cb_achievement_stored_register(Ptr<SteamCallback>, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_steam_imports(e);
        let cb = e.mem.alloc(0x14);
        e.mem.write(cb, &[0x6b; 0x14]);
        match case.word(0) {
            0 => vec![cb, 0, 0x2222],
            1 => vec![cb, 0x1111, 0],
            2 => {
                e.mem.set_u8(cb + 4, 0);
                vec![cb, 0x1111, 0x2222]
            }
            _ => {
                e.mem.set_u8(cb + 4, 1);
                vec![cb, 0x1111, 0x2222]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn packed_pair_default_ctor_clears_both_words() {
    Diff::new(entry!(
        0x006f_fc90,
        unplaced_a_012::packed_pair_default_ctor(Ptr<PackedPair>) -> Ptr<PackedPair>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let pair = e.mem.alloc(8);
        e.mem.write(pair, &[0x6b; 8]);
        vec![pair]
    })
    .run()
    .assert_same();
}

#[test]
fn packed_pair_ctor_forwards_all_fields() {
    Diff::new(entry!(
        0x006f_fcf0,
        unplaced_a_012::packed_pair_ctor(Ptr<PackedPair>, u32, u32, u32, u32) -> Ptr<PackedPair>
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let pair = e.mem.alloc(8);
        e.mem.write(pair, &[0x6b; 8]);
        if case.word(0) == 0 {
            vec![pair, 0x1234_5678, 0xf_4321, 0x1ab, 0x3d]
        } else {
            vec![pair, 0, 0xffff_ffff, 0xff00, 0xf0]
        }
    })
    .run()
    .assert_same();
}

#[test]
fn packed_pair_set_masks_and_packs_each_bitfield() {
    Diff::new(entry!(
        0x006f_fd20,
        unplaced_a_012::packed_pair_set(Ptr<PackedPair>, u32, u32, u32, u32)
    ))
    .family(&main_unit::MAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        let pair = e.mem.alloc(8);
        e.mem.write(pair, &[0x6b; 8]);
        if case.word(0) == 0 {
            vec![pair, 0x89ab_cdef, 0x001a_2b3c, 0x55cd, 0x9e]
        } else {
            vec![pair, 7, 0, 0x100, 0x10]
        }
    })
    .run()
    .assert_same();
}
