//! The commands that toggle inverse kinematics, change factions and reputations, and open menus.
//! The callees of other families are stand-ins; the scripts family's own run on real memory.
use super::*;
use engine_core::types::NiTArray;
use engine_typed::scripts::script_args::ScriptArgs;
use engine_typed::scripts::{faction_commands, ik_commands, menu_commands, reputation_commands};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ECHO: u32 = 0x268;
const PLAYER: u32 = 0x011d_ea3c;
const MAIN: u32 = 0x011d_ea0c;
/// An `f32` with low bits set, an ordinary negative one, a signalling NaN and infinity.
const FLOATS: Input = Input::Of(&[0x4010_9043, 0xc2f6_e979, 0x7f80_0001, 0x7f80_0000]);
/// Whether the parameters parse, then the first word's kind.
const PARSES: Input = Input::Of(&[1, 0]);

/// A stand-in at each address that answers `eax`.
fn stand_ins(e: &mut Engine, addresses: &[u32], eax: u32) {
    for &address in addresses {
        e.register_double(address, move |_, _| ret(eax));
    }
}

/// Words with a result double that holds a value no command writes.
fn command_words(e: &mut Engine, this_obj: u32) -> Vec<u32> {
    let result = e.mem.alloc(8);
    e.mem.set_f64(result, -123.25);
    script_words(this_obj, result)
}

#[test]
fn quit_says_bye_and_ends_the_loop() {
    Diff::new(entry!(0x005b_6c90, ik_commands::quit_game() -> bool))
        .family(&scripts::SCRIPTS)
        .family(&leaf::LEAVES)
        .setup(|e, _| {
            world(e);
            let main = e.mem.alloc(8);
            e.mem.set_u32(main, 0x6b6b_6b6b);
            e.mem.set_u32(MAIN, main);
            vec![]
        })
        .run()
        .assert_same();
}

/// What commands of one kind set up alike.
trait CommandDiff {
    /// A toggle: no reference, a reference that is no actor, an actor without the flag object, and one
    /// with it; the flag set or clear, and the echo on or off.
    fn toggle(self) -> Diff;

    /// Two factions (either may be missing) and a flag for each.
    fn relations(self) -> Diff;

    fn faction_flag(self, setter: u32) -> Diff;

    /// A gambling table: with and without a player, parsed or not, with and without a casino.
    fn table(self, create: u32) -> Diff;

    fn queued_menu(self) -> Diff;

    fn interface_count(self) -> Diff;

    /// A getter or setter of one of an object's two values; an index past 1 (or below 0) fails.
    fn reputation(self, callee: u32) -> Diff;
}

impl CommandDiff for Diff {
    fn toggle(self) -> Diff {
        self.family(&scripts::SCRIPTS)
            .family(&leaf::LEAVES)
            .goes_by_address(&[DYNAMIC_CAST, 0x0049_5580, 0x0040_8d60])
            .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2]), Input::Flag])
            .setup(|e, c| {
                world(e);
                let flag = c.word(1);
                stand_ins(e, &[0x0049_5580], 0xface_0100 | flag);
                // The three settings of all actors: the value is each setting's second word.
                e.map(0x0126_7000, 0x1000);
                for setting in [0x0126_7c30_u32, 0x0126_7c3c, 0x0126_7c48] {
                    e.mem.set_u32(setting + 4, 0x6b6b_6b00 | flag);
                }
                let tls = e.tls();
                e.mem.set_u8(tls + ECHO, c.word(2) as u8);
                let name = handler(e, 1, |_, a| ret(a[0].wrapping_add(0x51)));
                let reference = object(e, &[(0x130, name)]);
                let data = e.mem.alloc(0x300);
                for at in (0..0x300).step_by(4) {
                    e.mem.set_u32(data + at, 0x6b6b_6b6b);
                }
                for at in [0xb1, 0x21d, 0x220] {
                    e.mem.set_u8(data + at, flag as u8);
                }
                let scenario = c.word(0);
                e.mem
                    .set_u32(reference + 0xac, if scenario == 3 { data } else { 0 });
                stand_ins(
                    e,
                    &[DYNAMIC_CAST],
                    if scenario == 1 { 0 } else { reference },
                );
                command_words(e, if scenario == 0 { 0 } else { reference })
            })
    }

    fn relations(self) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(&[0x005f_d430])
            .inputs(&[
                PARSES,
                Input::Of(&[0x0301_1000, 0]),
                Input::Of(&[0x0301_2000, 0]),
                Input::Of(&[0, 1, 0x100]),
                Input::Of(&[0, 1, 0x100]),
            ])
            .setup(|e, c| {
                world(e);
                stand_ins(e, &[0x005f_d430], 0);
                let values = [c.word(1), c.word(2), c.word(3), c.word(4)];
                parse(e, c.word(0) != 0, &values);
                command_words(e, 0)
            })
    }

    fn faction_flag(self, setter: u32) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(&[setter])
            .inputs(&[
                PARSES,
                Input::Of(&[0x0301_1000, 0]),
                Input::Of(&[0, 1, 0x100]),
            ])
            .setup(move |e, c| {
                world(e);
                stand_ins(e, &[setter], 0);
                parse(e, c.word(0) != 0, &[c.word(1), c.word(2)]);
                command_words(e, 0)
            })
    }

    fn table(self, create: u32) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(&[create])
            .inputs(&[Input::Flag, PARSES, Input::Of(&[0x0301_1000, 0])])
            .setup(move |e, c| {
                world(e);
                stand_ins(e, &[create, 0x005b_5e40], 0);
                e.mem.set_u32(PLAYER, c.word(0) * 0x0321_c000);
                let values = [c.word(1 + 1), 0x0301_2000, 0xffff_fff3, 0x7f3];
                parse(e, c.word(1) != 0, &values);
                command_words(e, 0)
            })
    }

    fn queued_menu(self) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(&[0x0040_1170])
            .inputs(&[Input::Flag, Input::Of(&[0x17, 0x18])])
            .setup(|e, c| {
                world(e);
                stand_ins(e, &[0x0070_9470], 0);
                stand_ins(e, &[0x0040_1170], c.word(1));
                let reference = e.mem.alloc(0x40);
                e.mem.set_u32(reference + 0x20, 0x0301_7000);
                command_words(e, c.word(0) * reference)
            })
            .goes_by_address(&[0x0070_9470])
    }

    fn interface_count(self) -> Diff {
        self.family(&leaf::LEAVES)
            .inputs(&[PARSES, Input::Word])
            .setup(|e, c| {
                world(e);
                stand_ins(e, &[0x0070_5830], 0);
                parse(e, c.word(0) != 0, &[c.word(1)]);
                command_words(e, 0)
            })
            .goes_by_address(&[0x0070_5830])
    }

    fn reputation(self, callee: u32) -> Diff {
        self.family(&leaf::LEAVES)
            .goes_by_address(&[callee])
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[PARSES, Input::Of(&[0, 1, 2, u32::MAX]), FLOATS])
            .setup(move |e, c| {
                world(e);
                let value = f32::from_bits(c.word(2));
                e.register_double(callee, move |_, _| ret_f(f64::from(value)));
                parse(e, c.word(0) != 0, &[0x0301_1000, c.word(1), c.word(2)]);
                command_words(e, 0)
            })
    }
}

#[test]
fn foot_grab_and_look_toggles() {
    Diff::new(entry!(0x005b_9fe0, ik_commands::toggle_foot_ik(ScriptArgs) -> bool))
        .toggle()
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a1a0, ik_commands::toggle_grab_ik(ScriptArgs) -> bool))
        .toggle()
        .run()
        .assert_same();
    Diff::new(entry!(0x005b_a380, ik_commands::toggle_look_ik(ScriptArgs) -> bool))
        .toggle()
        .run()
        .assert_same();
}

#[test]
fn factions_become_allies_friends_enemies_or_neutral() {
    Diff::new(entry!(0x005c_8120, faction_commands::set_ally_or_friend(ScriptArgs) -> bool))
        .relations()
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_81f0, faction_commands::set_enemy_or_neutral(ScriptArgs) -> bool))
        .relations()
        .run()
        .assert_same();
}

#[test]
fn faction_flags() {
    Diff::new(entry!(0x005c_e0c0, faction_commands::set_faction_flag_40(ScriptArgs) -> bool))
        .faction_flag(0x0047_ebb0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_e190, faction_commands::set_faction_flag_10(ScriptArgs) -> bool))
        .faction_flag(0x0047_eb90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_e260, faction_commands::set_faction_flag_20(ScriptArgs) -> bool))
        .faction_flag(0x0047_ebd0)
        .run()
        .assert_same();
}

#[test]
fn gambling_tables() {
    Diff::new(entry!(0x005c_f040, menu_commands::show_slot_machine_menu(ScriptArgs) -> bool))
        .table(0x007c_0a40)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_f0f0, menu_commands::show_black_jack_menu(ScriptArgs) -> bool))
        .table(0x0073_3630)
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_f1a0, menu_commands::show_roulette_menu(ScriptArgs) -> bool))
        .table(0x007b_be20)
        .run()
        .assert_same();
}

#[test]
fn queued_menus_take_a_reference_of_one_type() {
    Diff::new(entry!(0x005c_fcd0, menu_commands::queue_menu_2(ScriptArgs) -> bool))
        .queued_menu()
        .run()
        .assert_same();
    Diff::new(entry!(0x005c_fd20, menu_commands::queue_menu_3(ScriptArgs) -> bool))
        .queued_menu()
        .run()
        .assert_same();
}

#[test]
fn interface_counts() {
    Diff::new(entry!(0x005d_7430, menu_commands::interface_count_flag_0(ScriptArgs) -> bool))
        .interface_count()
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_7480, menu_commands::interface_count_flag_1(ScriptArgs) -> bool))
        .interface_count()
        .run()
        .assert_same();
}

#[test]
fn reputation_values() {
    Diff::new(entry!(0x005d_dbb0, reputation_commands::get_value(ScriptArgs) -> bool))
        .reputation(0x0061_55c0)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_dc20, reputation_commands::get_scaled_value(ScriptArgs) -> bool))
        .reputation(0x0061_6a60)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_dd10, reputation_commands::change_integer(ScriptArgs) -> bool))
        .reputation(0x0061_5c90)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_dd90, reputation_commands::change_float(ScriptArgs) -> bool))
        .reputation(0x0061_5730)
        .run()
        .assert_same();
    Diff::new(
        entry!(0x005d_de10, reputation_commands::change_integer_other_way(ScriptArgs) -> bool),
    )
    .reputation(0x0061_5fa0)
    .run()
    .assert_same();
    Diff::new(entry!(0x005d_de90, reputation_commands::change_float_other_way(ScriptArgs) -> bool))
        .reputation(0x0061_5a00)
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_df10, reputation_commands::set_value(ScriptArgs) -> bool))
        .reputation(0x0061_5580)
        .run()
        .assert_same();
}

#[test]
fn clearing_a_pointer_array_keeps_its_storage() {
    Diff::new(entry!(
        0x005e_03d0,
        reputation_commands::clear_pointer_array(Ptr<NiTArray>)
    ))
    .family(&scripts::SCRIPTS)
    .family(&leaf::LEAVES)
    .inputs(&[Input::Of(&[3, 0, 1, 5])])
    .setup(|e, c| {
        world(e);
        let base = e.mem.alloc(0x20);
        for k in 0..8 {
            e.mem.set_u32(base + 4 * k, 0x0301_0000 + k);
        }
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, 0x6b6b_6b6b);
        e.mem.set_u32(array + 4, base);
        e.mem.set_u16(array + 8, 8);
        e.mem.set_u16(array + 0xa, c.word(0) as u16);
        e.mem.set_u16(array + 0xc, 0x6b6b);
        e.mem.set_u16(array + 0xe, 0x6b6b);
        vec![array]
    })
    .run()
    .assert_same();
}
