use engine_core::{
    entry,
    typed::diff::{Diff, Input},
    Ptr, Ret,
};
use engine_typed::{game_update, interface::mouse};

#[test]
fn manager_input_byte_preserves_the_full_byte() {
    Diff::new(entry!(0x0071_1d60,mouse::input_byte(Ptr)->u8))
        .inputs(&[Input::Of(&[0, 1, 0x80, 0xff])])
        .setup(|e, c| {
            let manager = e.mem.alloc(0x1b54);
            e.mem.set_u32(manager + 0x1b50, 0x1234_5600 | c.word(0));
            vec![manager]
        })
        .run()
        .assert_same();
}
const VALUES: &[u32] = &[
    0,
    0x8000_0000,
    1,
    0x3f80_0001,
    0xc0a0_0000,
    0x7f80_0000,
    0x7f80_1234,
    0xffc0_3100,
];

#[test]
fn multiplier_reads_the_foreground_setting() {
    Diff::new(entry!(0x0071_1d80,mouse::multiplier(Ptr)->f32))
        .family(&game_update::GAME_UPDATE)
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, c| {
            e.map(0x011f_3000, 4096);
            e.mem.set_u32(0x011f_35f4 + 4, c.word(0));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn base_speed_reads_the_foreground_setting() {
    Diff::new(entry!(0x0071_1da0,mouse::base_speed(Ptr)->f32))
        .family(&game_update::GAME_UPDATE)
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, c| {
            e.map(0x011f_3000, 4096);
            e.mem.set_u32(0x011f_3600 + 4, c.word(0));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn acceleration_top_reads_the_foreground_setting() {
    Diff::new(entry!(0x0071_1dc0,mouse::acceleration_top(Ptr)->f32))
        .family(&game_update::GAME_UPDATE)
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, c| {
            e.map(0x011f_3000, 4096);
            e.mem.set_u32(0x011f_360c + 4, c.word(0));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn acceleration_base_reads_the_foreground_setting() {
    Diff::new(entry!(0x0071_1de0,mouse::acceleration_base(Ptr)->f32))
        .family(&game_update::GAME_UPDATE)
        .inputs(&[Input::Of(VALUES)])
        .setup(|e, c| {
            e.map(0x011f_3000, 4096);
            e.mem.set_u32(0x011f_3618 + 4, c.word(0));
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn left_rounds_after_division() {
    Diff::new(entry!(0x0071_1e20,mouse::left()->f32))
        .inputs(&[Input::Of(VALUES), Input::Flag])
        .setup(|e, c| {
            e.map(0x0101_1000, 4096);
            e.mem
                .set_f64(0x0101_1590, if c.word(1) == 0 { 2.0 } else { 3.0 });
            let st0 = f64::from(f32::from_bits(c.word(0))) + f64::from(c.word(1)) * 1.00000006;
            e.register_double(0x0071_5d40, move |_, _| Ret {
                st0,
                ..Default::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn right_rounds_after_division() {
    Diff::new(entry!(0x0071_1e40,mouse::right()->f32))
        .inputs(&[Input::Of(VALUES), Input::Flag])
        .setup(|e, c| {
            e.map(0x0101_1000, 4096);
            e.mem
                .set_f64(0x0101_1590, if c.word(1) == 0 { 2.0 } else { 3.0 });
            let st0 = f64::from(f32::from_bits(c.word(0))) + f64::from(c.word(1)) * 1.00000006;
            e.register_double(0x0071_5d40, move |_, _| Ret {
                st0,
                ..Default::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn bottom_rounds_after_division() {
    Diff::new(entry!(0x0071_1e60,mouse::bottom()->f32))
        .inputs(&[Input::Of(VALUES), Input::Flag])
        .setup(|e, c| {
            e.map(0x0101_1000, 4096);
            e.mem
                .set_f64(0x0101_1590, if c.word(1) == 0 { 2.0 } else { 3.0 });
            let st0 = f64::from(f32::from_bits(c.word(0))) + f64::from(c.word(1)) * 1.00000006;
            e.register_double(0x0071_5da0, move |_, _| Ret {
                st0,
                ..Default::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn top_rounds_after_division() {
    Diff::new(entry!(0x0071_1e80,mouse::top()->f32))
        .inputs(&[Input::Of(VALUES), Input::Flag])
        .setup(|e, c| {
            e.map(0x0101_1000, 4096);
            e.mem
                .set_f64(0x0101_1590, if c.word(1) == 0 { 2.0 } else { 3.0 });
            let st0 = f64::from(f32::from_bits(c.word(0))) + f64::from(c.word(1)) * 1.00000006;
            e.register_double(0x0071_5da0, move |_, _| Ret {
                st0,
                ..Default::default()
            });
            vec![]
        })
        .run()
        .assert_same();
}
