//! Exercise the full eight-word command ABI, including commands that ignore their arguments.
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::scripts::{commands::ScriptArgs, script_commands_p7 as commands};

fn words(e: &mut Engine) -> Vec<u32> {
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, 42.0);
    vec![0, 0, 0, 0, 0, 0, result, 0]
}

#[test]
fn emergency_close() {
    Diff::new(entry!(0x005d_9160,commands::emergency_close(ScriptArgs)->bool))
        .goes_by_address(&[0x0070_37e0])
        .setup(|e, _| {
            e.register_double(0x0070_37e0, |_, _| Ret::default());
            words(e)
        })
        .run()
        .assert_same();
}

#[test]
fn open_character_menu() {
    Diff::new(entry!(0x005d_9350,commands::open_character_menu(ScriptArgs)->bool))
        .goes_by_address(&[0x0070_5870])
        .setup(|e, _| {
            e.register_double(0x0070_5870, |_, _| Ret::default());
            words(e)
        })
        .run()
        .assert_same();
}

fn echo(e: &mut Engine, enabled: u32) {
    let tls = e.tls();
    e.mem.set_u8(tls + 0x268, u8::from(enabled != 0));
    e.register(0x0070_3c00, |_, _| Ret::default());
}

#[test]
fn set_console_output() {
    Diff::new(entry!(0x005d_9170,commands::set_console_output(ScriptArgs)->bool))
        .goes_by_address(&[0x0071_b160, 0x0071_dd50])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            echo(e, c.word(1));
            let mode = c.word(0);
            e.register_double(0x005a_ccb0, move |e, a| {
                e.mem.set_u8(
                    a[7],
                    match mode {
                        2 => b'0',
                        3 => b'X',
                        _ => 0,
                    },
                );
                e.mem.set_u8(a[7] + 1, 0);
                Ret {
                    eax: u32::from(mode != 0),
                    ..Ret::default()
                }
            });
            let console = e.mem.alloc(0x920);
            e.mem.set_u8(console + 0x810, 0xff);
            e.register_double(0x0071_b160, move |_, _| Ret {
                eax: console,
                ..Ret::default()
            });
            words(e)
        })
        .run()
        .assert_same();
}

#[test]
fn grabbed_reference() {
    Diff::new(entry!(0x005d_9730,commands::grabbed_reference(ScriptArgs)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0089_f4e0, 0x005a_cc70])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1]), Input::Word])
        .setup(|e, c| {
            echo(e, c.word(1));
            let reference = e.mem.alloc(16);
            e.mem.set_u32(reference + 12, c.word(2));
            e.map(0x011d_e000, 0x1000);
            e.set_global(0x011d_ea3c, 0x1234u32);
            let object = if c.word(0) == 0 { 0 } else { reference };
            e.register_double(0x0089_f4e0, move |_, _| Ret {
                eax: object,
                ..Ret::default()
            });
            words(e)
        })
        .run()
        .assert_same();
}

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn parse_words(e: &mut Engine, ok: bool, values: Vec<u32>) {
    e.register_double(0x005a_ccb0, move |e, a| {
        if ok {
            for (&out, &value) in a[7..].iter().zip(&values) {
                e.mem.set_u32(out, value);
            }
        }
        ret(u32::from(ok))
    });
}

fn object(e: &mut Engine) -> u32 {
    let base = e.mem.alloc(0x100);
    let table = e.mem.alloc(0x140);
    e.mem.zero(base, 0x100);
    e.mem.set_u32(base, table);
    for slot in [0xc4, 0xe4, 0x100, 0x130, 0x138] {
        e.mem.set_u32(table + slot, 0x0090_7000 + slot);
    }
    base
}

trait ObjectiveFixture {
    fn with_objective(self, writing: bool) -> Diff;
}
impl ObjectiveFixture for Diff {
    fn with_objective(self, writing: bool) -> Diff {
        self.family(&engine_core::typed::leaf::LEAVES)
            .goes_by_address(&[
                0x0060_c8e0,
                0x005a_5dc0,
                0x005a_5e70,
                0x0059_e400,
                0x005e_c5d0,
            ])
            .inputs(&[
                Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
                Input::Of(&[0, 1]),
                Input::Of(&[0, 1]),
            ])
            .setup(move |e, c| {
                let mode = c.word(0);
                echo(e, c.word(2));
                let quest = object(e);
                let objective = e.mem.alloc(0x24);
                e.mem.set_u32(objective + 0x20, mode.saturating_sub(3));
                e.mem.set_u32(quest + 12, 0xabc);
                let arg = if mode == 1 && !writing { 0 } else { quest };
                parse_words(e, mode != 0, vec![arg, 17, c.word(1)]);
                e.register(0x0090_7138, |_, _| ret(0x8123));
                e.register(0x005b_5e40, |_, _| ret(0));
                e.register_double(0x0060_c8e0, move |_, _| {
                    ret(if mode == 2 { 0 } else { objective })
                });
                e.register_double(0x0059_e400, move |_, _| ret(u32::from(mode == 1)));
                e.register_double(0x005e_c5d0, |e, a| {
                    e.mem.set_u32(a[0] + 0x20, a[1]);
                    ret(0)
                });
                words(e)
            })
    }
}

#[test]
fn objective_completed() {
    Diff::new(entry!(0x005d_7e30,commands::objective_completed(ScriptArgs)->bool))
        .with_objective(false)
        .run()
        .assert_same();
}
#[test]
fn objective_displayed() {
    Diff::new(entry!(0x005d_7ef0,commands::objective_displayed(ScriptArgs)->bool))
        .with_objective(false)
        .run()
        .assert_same();
}
#[test]
fn set_objective_displayed() {
    Diff::new(entry!(0x005d_7d30,commands::set_objective_displayed(ScriptArgs)->bool))
        .with_objective(true)
        .run()
        .assert_same();
}

#[test]
fn broadcast_state() {
    Diff::new(entry!(0x005d_81b0,commands::broadcast_state(ScriptArgs)->bool))
        .goes_by_address(&[0x0083_5b90])
        .inputs(&[Input::Of(&[0, 1, 0x100]), Input::Of(&[0, 1])])
        .setup(|e, c| {
            echo(e, c.word(1));
            let state = c.word(0);
            e.register_double(0x0083_5b90, move |_, _| ret(state));
            let mut args = words(e);
            args[2] = 0x1234;
            args
        })
        .run()
        .assert_same();
}

#[test]
fn pipboy_radio() {
    Diff::new(entry!(0x005d_7fb0,commands::pipboy_radio(ScriptArgs)->bool))
        .goes_by_address(&[0x0083_24e0, 0x0083_2240])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
        .setup(|e, c| {
            let mode = c.word(0);
            let token = [
                0,
                0,
                0,
                0x0103_cf04,
                0x0101_22c8,
                0x0103_cefc,
                0x0103_94c8,
                0x0103_cef4,
                0,
            ][mode as usize];
            parse_words(
                e,
                mode != 0,
                vec![
                    match mode {
                        1 => 49,
                        2 => 48,
                        _ => 88,
                    },
                    0x4321,
                ],
            );
            e.register_double(0x0040_4dc0, move |_, a| ret(u32::from(a[1] != token)));
            for addr in [0x0083_24e0, 0x0083_2240] {
                e.register_double(addr, |_, _| ret(1));
            }
            words(e)
        })
        .run()
        .assert_same();
}

#[test]
fn cell_point() {
    Diff::new(entry!(0x005d_8420,commands::cell_point(ScriptArgs)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x00ec_61c0,
            0x008d_6f30,
            0x00ec_6130,
            0x005d_8550,
            0x0055_78e0,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Word])
        .setup(|e, c| {
            let mode = c.word(0);
            e.map(0x011d_e000, 0x1000);
            e.set_global(0x011d_ea3c, 0x9876u32);
            parse_words(
                e,
                mode != 0,
                vec![1, 2, 3, if mode == 3 { 88 } else { 0 }, c.word(1)],
            );
            e.register_double(0x008d_6f30, move |_, _| {
                ret(if mode < 2 { 0 } else { 0x1234 })
            });
            e.register_double(0x0055_78e0, |_, _| ret(0));
            words(e)
        })
        .run()
        .assert_same();
}

#[test]
fn text_and_byte() {
    Diff::new(entry!(0x005d_88a0,commands::text_and_byte(ScriptArgs)->bool))
        .inputs(&[Input::Of(&[0, 1]), Input::Word])
        .setup(|e, c| {
            parse_words(e, c.word(0) != 0, vec![88, c.word(1)]);
            e.register(0x004d_eed0, |_, _| ret(0));
            words(e)
        })
        .goes_by_address(&[0x004d_eed0])
        .run()
        .assert_same();
}

#[test]
fn format_command() {
    Diff::new(entry!(0x005d_8bf0,commands::format_command(ScriptArgs)->bool))
        .goes_by_address(&[0x0040_37b0, 0x0040_37d0, 0x005b_4960])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let mode = c.word(0);
            parse_words(e, mode != 0, vec![88]);
            e.register_double(0x0040_37b0, |_, a| ret(a[0]));
            e.register_double(0x0040_37d0, |_, _| ret(0));
            e.register_double(0x005b_4960, move |_, _| ret(u32::from(mode == 2)));
            let mut args = words(e);
            args[..6].copy_from_slice(&[11, 22, 33, 44, 55, 66]);
            args[7] = 77;
            args
        })
        .run()
        .assert_same();
}

#[test]
fn trigger_enter() {
    Diff::new(entry!(0x005d_8cf0,commands::trigger_enter(ScriptArgs)->bool))
        .goes_by_address(&[0x005d_43c0, 0x005a_c190, 0x0057_2e10, 0x0056_5870])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 4, 5, 6])])
        .setup(|e, c| {
            let mut args = words(e);
            if c.word(0) == 2 {
                args[2] = object(e);
            }
            parse_words(e, c.word(0) != 0, vec![0x456]);
            let depth = e.tls() + 0x290;
            e.mem.set_u32(depth, c.word(1));
            for addr in [0x005a_c190, 0x0057_2e10, 0x0056_5870] {
                e.register_double(addr, |_, _| ret(1));
            }
            e.register(0x005a_c750, |_, _| ret(1));
            args
        })
        .run()
        .assert_same();
}

#[test]
fn update_reference() {
    Diff::new(entry!(0x005d_8e20,commands::update_reference(ScriptArgs)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x0048_4e60])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let mode = c.word(0);
            let reference = object(e);
            let mut args = words(e);
            if mode != 0 {
                args[2] = reference;
            }
            e.mem
                .set_u32(reference + 8, if mode == 1 { 0x20 } else { 0 });
            e.map(0x011d_e000, 0x1000);
            e.set_global(0x011d_ea3c, if mode == 2 { reference } else { 0 });
            e.register(0x0090_70c4, |_, _| ret(0));
            e.register_double(0x0048_4e60, move |_, _| ret(u32::from(mode == 3)));
            e.register(0x005a_e3d0, |_, _| ret(0));
            args
        })
        .goes_by_address(&[0x005a_e3d0])
        .run()
        .assert_same();
}

#[test]
fn queue_actor_menu() {
    Diff::new(entry!(0x005d_9430,commands::queue_actor_menu(ScriptArgs)->bool))
        .goes_by_address(&[0x0056_6950, 0x0070_9470])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, c| {
            let mode = c.word(0);
            let mut args = words(e);
            if mode != 0 {
                args[2] = object(e);
            }
            e.register_double(0x0090_7100, move |_, _| ret(u32::from(mode != 1)));
            parse_words(e, mode != 2, vec![u32::from(mode == 4)]);
            e.register_double(0x0056_6950, move |_, _| ret(u32::from(mode == 5)));
            e.register_double(0x0070_9470, |_, _| ret(0));
            args
        })
        .run()
        .assert_same();
}

#[test]
fn place_with_health() {
    Diff::new(entry!(0x005d_90a0,commands::place_with_health(ScriptArgs)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[0x005c_4b30, 0x005a_cc70])
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Word])
        .setup(|e, c| {
            let mode = c.word(0);
            parse_words(e, mode != 0, vec![0x456, c.word(1), 3, u32::MAX, 6]);
            let placed = object(e);
            e.mem.set_u32(placed + 12, 0xffa0_0023);
            e.register_double(0x005c_4b30, move |_, _| {
                ret(if mode == 2 { placed } else { 0 })
            });
            let mut args = words(e);
            args[2] = 0x1234;
            args
        })
        .run()
        .assert_same();
}

#[test]
fn give_items() {
    Diff::new(entry!(0x005d_8e80,commands::give_items(ScriptArgs)->bool))
        .family(&engine_core::typed::leaf::LEAVES)
        .goes_by_address(&[
            0x0056_7e10,
            0x0048_1610,
            0x0040_1170,
            0x0048_7f70,
            0x0050_0940,
            0x0048_18e0,
            0x0048_21a0,
            0x0048_1680,
        ])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let mode = c.word(0);
            let item = object(e);
            e.mem.set_u8(
                item + 4,
                match mode {
                    2 => 0x34,
                    3 | 4 => 0x55,
                    _ => 1,
                },
            );
            if mode == 3 {
                let entry = object(e);
                e.mem.set_u32(item + 0x18, entry);
            }
            e.register_double(0x0090_70e4, move |_, _| ret(u32::from(mode != 5)));
            e.register(0x0090_7130, |_, _| ret(0x7890));
            parse_words(
                e,
                mode != 0,
                vec![
                    item,
                    if mode == 6 { 0 } else { 0x10002 },
                    0.75f32.to_bits(),
                    c.word(1),
                ],
            );
            e.register_double(0x0056_7e10, |_, _| ret(0x10007));
            for addr in [
                0x0048_1610,
                0x0048_7f70,
                0x0048_18e0,
                0x0048_21a0,
                0x0048_1680,
            ] {
                e.register_double(addr, |_, _| ret(0));
            }
            e.register(0x005b_5e40, |_, _| ret(0));
            e.register(0x0048_2090, |_, _| ret(0));
            let mut args = words(e);
            args[2] = if mode == 1 { 0 } else { 0x123 };
            args[4] = object(e);
            args
        })
        .run()
        .assert_same();
}
