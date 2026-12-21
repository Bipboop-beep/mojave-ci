//! Logging paths, handler lifetime, and the confirmation callback under each hook state.
use super::{nothing, ret};
use engine_core::{
    prelude::*,
    typed::diff::{Diff, Input},
};
use engine_typed::main_unit::{messages, MAIN};

const CALLBACK: u32 = 0x00ff_7030;
const INSTANCE: u32 = 0x0120_2d74;
const HOOK: u32 = 0x0120_2d70;
const HANDLER: u32 = 0x0300_0100;
const OTHER_CALLS: &[u32] = &[
    0x0065_c1f0,
    0x00ec_65a6,
    0x00ec_6bd2,
    0x00ec_61c0,
    0x00ec_858a,
    0x00c3_bb80,
    0x00af_f0b0,
];

fn globals(e: &mut Engine) {
    for page in [0x011a_f000, 0x011f_6000, 0x0120_2000, 0x0300_0000] {
        e.map(page, 4096);
    }
    e.mem.write(0x011f_6370, &[0x6b; 28]);
    e.mem.write(0x011a_f49c, &[0x1f; 4]);
    e.mem.set_u32(INSTANCE, 0x5511);
    e.mem.write(HANDLER, &[0x6b; 8]);
    e.register(0x00aa_4c60, nothing);
    e.register(0x00aa_4c80, nothing);
    e.register(0x00c3_bb80, |_, _| ret(0x0120_2c50));
    e.register(0x00af_f0b0, |e, a| {
        e.mem.set_u8(a[0], 0);
        ret(0)
    });
}
fn path_world(e: &mut Engine) -> Vec<u32> {
    globals(e);
    e.mem.write(0x0120_2fa0, b"base/\0");
    e.mem.write(HANDLER, b"log.txt\0");
    e.register(0x00ec_65a6, |e, a| {
        assert_eq!(a[2], 0x0120_2fa0);
        e.mem.write(a[0], b"base/\0");
        ret(0)
    });
    e.register(0x00ec_6bd2, |e, a| {
        assert_eq!(a[2], HANDLER);
        e.mem.write(a[0] + 5, b"log.txt\0");
        ret(0)
    });
    vec![HANDLER]
}
fn dialog(e: &mut Engine, mode: u32) {
    globals(e);
    if mode != 0 {
        e.mem.set_u32(0x0120_2d5c, CALLBACK);
    }
    if mode == 3 {
        e.mem.set_u32(HOOK, 0x49);
    }
    e.register(CALLBACK, |e, a| {
        ret(a[2] + (u32::from(e.mem.u8(0x0120_2d55)) << 16))
    });
    e.register(0x00fd_f1d0, |_, _| ret(0x612));
    e.register_double(0x00fd_f2d8, move |_, _| {
        ret(if mode == 1 { 0 } else { 0x401 })
    });
    e.register(0x00fd_f2c8, nothing);
}

#[test]
fn log_paths() {
    Diff::new(entry!(0x00c3_bb90, messages::set_log_2c50(Ptr)))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .setup(|e, _| path_world(e))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bbe0, messages::set_log_2b48(Ptr)))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .setup(|e, _| path_world(e))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bc30, messages::set_log_2a40(Ptr)))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .setup(|e, _| path_world(e))
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bc80, messages::set_log_2938(Ptr)))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .setup(|e, _| path_world(e))
        .run()
        .assert_same();
}

#[test]
fn handler_lifetime() {
    Diff::new(entry!(0x00c3_bcf0, messages::new_handler(Ptr, u8) -> Ptr))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 0xf2])])
        .setup(|e, c| {
            globals(e);
            vec![HANDLER, c.word(0)]
        })
        .goes_by_address(&[0x00aa_4c60])
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00c3_bd30,
        messages::start_logging(u8, u8, u8, u8, u32)
    ))
    .family(&MAIN)
    .goes_by_address(OTHER_CALLS)
    .inputs(&[Input::Of(&[0, HANDLER])])
    .setup(|e, c| {
        globals(e);
        let block = c.word(0);
        e.register_double(0x00aa_3e40, move |_, _| ret(block));
        vec![2, 4, 8, 16, CALLBACK]
    })
    .goes_by_address(&[0x00aa_4c60])
    .run()
    .assert_same();
    Diff::new(entry!(0x00c3_c460, messages::create_handler()))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, HANDLER])])
        .setup(|e, c| {
            globals(e);
            let block = c.word(0);
            e.register_double(0x00aa_3e40, move |_, _| ret(block));
            vec![]
        })
        .goes_by_address(&[0x00aa_4c60])
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c0c0, messages::reset_logging()))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .setup(|e, _| {
            globals(e);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_bda0, messages::destroy_handler(Ptr)))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, HANDLER])])
        .setup(|e, c| {
            globals(e);
            e.mem.set_u32(INSTANCE, c.word(1));
            e.mem.set_u8(0x0120_2c50, 0x73);
            let mode = c.word(0);
            e.register_double(0x0065_c1f0, move |e, a| {
                e.mem.set_u32(a[1], if mode == 1 { 0x47 } else { 0x46 });
                e.mem.set_u32(a[1] + 4, u32::from(mode == 2));
                ret(u32::from(mode == 3))
            });
            vec![HANDLER]
        })
        .goes_by_address(&[0x00aa_4c80])
        .run()
        .assert_same();
    Diff::new((0x00c3_c220, messages::output as AbiFn))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            globals(e);
            if c.word(0) == 0 {
                vec![]
            } else {
                vec![HANDLER, 0xf7, 0x1202, 4]
            }
        })
        .run()
        .assert_same();
}

#[test]
fn hook_installation_and_callback_flags() {
    Diff::new(entry!(0x00c3_c250, messages::install_hook()))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            dialog(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c280, messages::remove_hook()))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            dialog(e, c.word(0));
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c180, messages::confirm_yes_no(u32) -> u32))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            dialog(e, c.word(0));
            vec![HANDLER]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c1c0, messages::confirm_yes_no_all(u32) -> u32))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            dialog(e, c.word(0));
            vec![HANDLER]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c100, messages::show_dialog(u32, u32, u32) -> u32))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3]),
            Input::Of(&[0x1010, 0x1001, 0x4002]),
        ])
        .setup(|e, c| {
            dialog(e, c.word(0));
            vec![HANDLER, 0x331, c.word(1)]
        })
        .run()
        .assert_same();
}

#[test]
fn cancel_button_search_and_activation() {
    Diff::new(entry!(0x00c3_c2b0, messages::find_cancel_button(u32, Ptr) -> u32))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            globals(e);
            let mode = c.word(0);
            e.register(0x00ec_61c0, |e, a| {
                e.mem.write(a[0], &[0; 260]);
                ret(a[0])
            });
            e.register_double(0x00fd_f2d0, move |e, a| {
                e.mem.write(a[1], b"Button\0");
                ret(u32::from(mode != 1))
            });
            e.register_double(0x00fd_f2cc, move |e, a| {
                if mode != 4 {
                    e.mem.write(a[1], b"Cancel\0");
                }
                ret(u32::from(mode != 3))
            });
            e.register_double(0x00ec_858a, move |_, a| {
                ret(u32::from(if a[1] == 0x0105_f010 {
                    mode == 2
                } else {
                    mode == 5
                }))
            });
            vec![mode, HANDLER]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c3_c3a0, messages::activate_dialog(i32, u32, u32) -> u32))
        .family(&MAIN)
        .goes_by_address(OTHER_CALLS)
        .inputs(&[Input::Of(&[u32::MAX, 5, 8]), Input::Of(&[0, 0x93])])
        .setup(|e, c| {
            dialog(e, 3);
            let button = c.word(1);
            e.register_double(0x00fd_f2e4, move |e, a| {
                e.mem.set_u32(a[2], button);
                ret(1)
            });
            e.register(0x00fd_f2dc, nothing);
            e.register(0x00fd_f30c, |_, a| ret(a[0] ^ 0x7abc));
            vec![c.word(0), 0x88, 0x9977]
        })
        .run()
        .assert_same();
}
