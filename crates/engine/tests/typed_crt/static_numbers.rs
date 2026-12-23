//! Globals initialized from CRT arithmetic, other static variables and packed colours.
use super::{runtime::atexit_world, static_exit::map_page, trig::trig_world, *};
use engine_typed::crt::static_numbers;

const NUMERATOR: u32 = 0x0101_1598;
const SCALE: u32 = 0x0109_96d0;
const ARGUMENTS: &[u32] = &[
    0,
    0x8000_0000,
    0x4000_0000,
    0x401a_5211,
    0x7f80_1234,
    0x7f80_0000,
    0xbf80_0000,
];
const MARKER: u32 = 0xbd57_1942;

fn region(e: &mut Engine, at: u32) {
    map_page(e, at);
    e.mem.set_u32(at, MARKER ^ at);
}

fn root_inputs(e: &mut Engine, input: u32, destination: u32) {
    region(e, input);
    region(e, destination);
    map_page(e, NUMERATOR);
    e.mem.set_f64(NUMERATOR, 1.0);
}

trait NumberDiff {
    fn with_single(self, input: u32, factor: u32, dest: u32) -> Self;
    fn with_double(self, input: u32, dest: u32) -> Self;
    fn with_cosine(self, input: u32, dest: u32) -> Self;
    fn with_clear(self, first: u32, count: u32) -> Self;
    fn with_copy(self, words: &'static [u32]) -> Self;
    fn with_copy_exit(self, source: u32, target: u32) -> Self;
}

impl NumberDiff for Diff {
    fn with_single(self, input: u32, factor: u32, dest: u32) -> Self {
        self.common()
            .ignore_calls(&[0x00ed_27c5, 0x00ec_605d])
            .control_words(&ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(ARGUMENTS), Input::Of(&[0, 0x1f])])
            .setup(with(move |e, c| {
                root_inputs(e, input, dest);
                map_page(e, factor);
                e.mem.set_u32(input, c.word(0));
                e.mem.set_u32(factor, 0x4092_757b);
                Vec::new()
            }))
    }

    fn with_double(self, input: u32, dest: u32) -> Self {
        self.common()
            .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
            .control_words(&ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(ARGUMENTS), Input::Of(&[0, 0x1f])])
            .setup(with(move |e, c| {
                root_inputs(e, input, dest);
                map_page(e, SCALE);
                let value = f64::from(f32::from_bits(c.word(0)));
                e.mem.set_f64(input, value);
                e.mem.set_f64(SCALE, 4.918_321);
                Vec::new()
            }))
    }

    fn with_cosine(self, input: u32, dest: u32) -> Self {
        self.common()
            .sets_control_word()
            .control_words(&ROUNDING_BY_THREAD)
            .inputs(&[Input::Of(ARGUMENTS), Input::Of(&[0, 2, 4, 7])])
            .setup(move |e, c| {
                trig_world(e, c.word(1));
                region(e, dest);
                map_page(e, input);
                e.mem.set_f64(input, f64::from(f32::from_bits(c.word(0))));
                Vec::new()
            })
    }

    fn with_clear(self, first: u32, count: u32) -> Self {
        self.common().inputs(&[]).setup(move |e, _| {
            let start = first - 4;
            let end = first + 4 * count;
            map_page(e, start);
            map_page(e, end);
            for at in (start..=end).step_by(4) {
                e.mem.set_u32(at, MARKER ^ at);
            }
            Vec::new()
        })
    }

    fn with_copy(self, words: &'static [u32]) -> Self {
        self.common().inputs(&[]).setup(move |e, _| {
            for &at in words {
                region(e, at);
            }
            Vec::new()
        })
    }

    fn with_copy_exit(self, source: u32, target: u32) -> Self {
        self.common()
            .inputs(&[Input::Of(&[0, 4])])
            .setup(move |e, c| {
                atexit_world(e, c.word(0));
                region(e, source);
                region(e, target);
                Vec::new()
            })
    }
}

#[test]
fn single() {
    Diff::new(entry!(0x00fb_31b0, static_numbers::divide_by_root_1()))
        .with_single(0x0109_3f3c, 0x0109_3f40, 0x011f_32e8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_31f0, static_numbers::scaled_inverse_cube_1()))
        .with_single(0x0109_3f3c, 0x0109_3f40, 0x011f_32ec)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_34d0, static_numbers::divide_by_root_2()))
        .with_single(0x0109_4ef0, 0x0109_4ef4, 0x011f_33b4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3510, static_numbers::scaled_inverse_cube_2()))
        .with_single(0x0109_4ef0, 0x0109_4ef4, 0x011f_33b8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3760, static_numbers::divide_by_root_3()))
        .with_single(0x0109_50a0, 0x0109_50a4, 0x011f_340c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_37a0, static_numbers::scaled_inverse_cube_3()))
        .with_single(0x0109_50a0, 0x0109_50a4, 0x011f_3410)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3d30, static_numbers::divide_by_root_4()))
        .with_single(0x0109_5474, 0x0109_5478, 0x011f_34d8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3d70, static_numbers::scaled_inverse_cube_4()))
        .with_single(0x0109_5474, 0x0109_5478, 0x011f_34dc)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3ed0, static_numbers::divide_by_root_5()))
        .with_single(0x0109_5694, 0x0109_5698, 0x011f_3520)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3f10, static_numbers::scaled_inverse_cube_5()))
        .with_single(0x0109_5694, 0x0109_5698, 0x011f_3524)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3fa0, static_numbers::divide_by_root_6()))
        .with_single(0x0109_56c0, 0x0109_56c4, 0x011f_3530)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_3fe0, static_numbers::scaled_inverse_cube_6()))
        .with_single(0x0109_56c0, 0x0109_56c4, 0x011f_3534)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4070, static_numbers::divide_by_root_7()))
        .with_single(0x0109_56cc, 0x0109_56d0, 0x011f_3544)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_40b0, static_numbers::scaled_inverse_cube_7()))
        .with_single(0x0109_56cc, 0x0109_56d0, 0x011f_3548)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4140, static_numbers::divide_by_root_8()))
        .with_single(0x0109_5730, 0x0109_5734, 0x011f_3558)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4180, static_numbers::scaled_inverse_cube_8()))
        .with_single(0x0109_5730, 0x0109_5734, 0x011f_355c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4230, static_numbers::divide_by_root_9()))
        .with_single(0x0109_5744, 0x0109_5748, 0x011f_3588)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4270, static_numbers::scaled_inverse_cube_9()))
        .with_single(0x0109_5744, 0x0109_5748, 0x011f_358c)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4300, static_numbers::divide_by_root_10()))
        .with_single(0x0109_57ac, 0x0109_57b0, 0x011f_3598)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_4340,
        static_numbers::scaled_inverse_cube_10()
    ))
    .with_single(0x0109_57ac, 0x0109_57b0, 0x011f_359c)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_6730, static_numbers::divide_by_root_11()))
        .with_single(0x010a_2c08, 0x010a_2c0c, 0x011f_6c1c)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_6770,
        static_numbers::scaled_inverse_cube_11()
    ))
    .with_single(0x010a_2c08, 0x010a_2c0c, 0x011f_6c18)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_6800, static_numbers::divide_by_root_12()))
        .with_single(0x010a_2c54, 0x010a_2c58, 0x011f_6c2c)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_6840,
        static_numbers::scaled_inverse_cube_12()
    ))
    .with_single(0x010a_2c54, 0x010a_2c58, 0x011f_6c28)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_68d0, static_numbers::divide_by_root_13()))
        .with_single(0x010a_2d1c, 0x010a_2d20, 0x011f_6c3c)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_6910,
        static_numbers::scaled_inverse_cube_13()
    ))
    .with_single(0x010a_2d1c, 0x010a_2d20, 0x011f_6c38)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_69a0, static_numbers::divide_by_root_14()))
        .with_single(0x010a_2d34, 0x010a_2d38, 0x011f_6c4c)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_69e0,
        static_numbers::scaled_inverse_cube_14()
    ))
    .with_single(0x010a_2d34, 0x010a_2d38, 0x011f_6c48)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_6a70, static_numbers::divide_by_root_15()))
        .with_single(0x010a_2d4c, 0x010a_2d50, 0x011f_6c5c)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_6ab0,
        static_numbers::scaled_inverse_cube_15()
    ))
    .with_single(0x010a_2d4c, 0x010a_2d50, 0x011f_6c58)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fb_6b40, static_numbers::divide_by_root_16()))
        .with_single(0x010a_2d90, 0x010a_2d94, 0x011f_6c70)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00fb_6b80,
        static_numbers::scaled_inverse_cube_16()
    ))
    .with_single(0x010a_2d90, 0x010a_2d94, 0x011f_6c6c)
    .run()
    .assert_same();
}

#[test]
fn copy() {
    Diff::new(entry!(0x00fb_4a20, static_numbers::copy_four_1()))
        .with_copy(&[
            0x011a_9ea4,
            0x011a_9ea8,
            0x011a_9eac,
            0x011f_366c,
            0x011a_9eb0,
            0x011f_3670,
            0x011f_3674,
            0x011f_3678,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4a50, static_numbers::copy_four_2()))
        .with_copy(&[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_3680,
            0x011a_9bdc,
            0x011f_3684,
            0x011f_3688,
            0x011f_368c,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9740, static_numbers::copy_pair_1()))
        .with_copy(&[0x011a_9b50, 0x011a_9b54, 0x011f_95dc, 0x011f_95e0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_97a0, static_numbers::copy_four_3()))
        .with_copy(&[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_95f4,
            0x011a_9bdc,
            0x011f_95f8,
            0x011f_95fc,
            0x011f_9600,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_97e0, static_numbers::copy_four_4()))
        .with_copy(&[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_961c,
            0x011a_9bdc,
            0x011f_9620,
            0x011f_9624,
            0x011f_9628,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9810, static_numbers::copy_pair_2()))
        .with_copy(&[0x011f_4980, 0x011f_4984, 0x011f_962c, 0x011f_9630])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9830, static_numbers::copy_pair_3()))
        .with_copy(&[0x011f_4980, 0x011f_4984, 0x011f_9634, 0x011f_9638])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a040, static_numbers::copy_four_5()))
        .with_copy(&[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x0120_002c,
            0x011a_9bdc,
            0x0120_0030,
            0x0120_0034,
            0x0120_0038,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a070, static_numbers::copy_four_6()))
        .with_copy(&[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x0120_003c,
            0x011a_9bdc,
            0x0120_0040,
            0x0120_0044,
            0x0120_0048,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ae50, static_numbers::copy_pair_4()))
        .with_copy(&[0x011f_4980, 0x011f_4984, 0x0120_23f4, 0x0120_23f8])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ef60, static_numbers::copy_pair_5()))
        .with_copy(&[0x011b_51c8, 0x011b_51c4, 0x011b_5258, 0x011b_5270])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f1a0, static_numbers::copy_pair_6()))
        .with_copy(&[0x011b_5658, 0x011b_565c, 0x011b_56e0, 0x011b_56f8])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f300, static_numbers::set_colour_1()))
        .with_copy(&[0x0126_8fd8])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f320, static_numbers::set_colour_2()))
        .with_copy(&[0x0126_8fd4])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f350, static_numbers::set_colour_3()))
        .with_copy(&[0x0126_8fe4])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f380, static_numbers::set_colour_4()))
        .with_copy(&[0x0126_8fe8])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f3a0, static_numbers::set_colour_5()))
        .with_copy(&[0x0126_8ff4])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f3e0, static_numbers::set_colour_6()))
        .with_copy(&[0x0126_9014])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f410, static_numbers::set_colour_7()))
        .with_copy(&[0x0126_9018])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f4a0, static_numbers::copy_pair_7()))
        .with_copy(&[0x011b_6238, 0x011b_6248, 0x011b_62d0, 0x011b_6300])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_f580, static_numbers::copy_four_7()))
        .with_copy(&[
            0x011b_63dc,
            0x011b_63e0,
            0x011b_63d8,
            0x011b_6438,
            0x011b_63d4,
            0x011b_64b0,
            0x011b_65a0,
            0x011b_6858,
        ])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_1160, static_numbers::copy_pair_8()))
        .with_copy(&[0x011b_995c, 0x011b_9958, 0x011b_99a0, 0x011b_9a18])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_11b0, static_numbers::copy_pair_9()))
        .with_copy(&[0x011b_995c, 0x011b_9958, 0x011b_9ac0, 0x011b_9af0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_3140, static_numbers::copy_pair_10()))
        .with_copy(&[0x011b_7fe0, 0x011b_b528, 0x011b_b5f8, 0x011b_b610])
        .run()
        .assert_same();
    Diff::new(entry!(0x00fc_3270, static_numbers::copy_pair_11()))
        .with_copy(&[0x011b_b8d0, 0x011b_b8d4, 0x011b_b928, 0x011b_b940])
        .run()
        .assert_same();
}

#[test]
fn copy_exit() {
    Diff::new(entry!(0x00fb_4d50, static_numbers::copy_with_cleanup_1()))
        .with_copy_exit(0x0109_b220, 0x011f_3ec0)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_4d70, static_numbers::copy_with_cleanup_2()))
        .with_copy_exit(0x0109_b220, 0x011f_3ec4)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5a10, static_numbers::copy_with_cleanup_3()))
        .with_copy_exit(0x0109_b220, 0x011f_49e0)
        .run()
        .assert_same();
}

#[test]
fn clear() {
    Diff::new(entry!(0x00fb_4d90, static_numbers::clear_words_1()))
        .with_clear(0x011f_3ea0, 2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_5640, static_numbers::clear_words_2()))
        .with_clear(0x011f_42a0, 2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_57d0, static_numbers::clear_words_3()))
        .with_clear(0x011f_4480, 2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_98f0, static_numbers::clear_words_4()))
        .with_clear(0x011f_9ea0, 2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9900, static_numbers::clear_words_5()))
        .with_clear(0x011f_9ec0, 2)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_99f0, static_numbers::clear_words_6()))
        .with_clear(0x011f_a0c0, 4 * (36 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9a60, static_numbers::clear_words_7()))
        .with_clear(0x011f_d9a8, 40)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9d40, static_numbers::clear_words_8()))
        .with_clear(0x011f_f4c8, 4 * (10 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9d70, static_numbers::clear_words_9()))
        .with_clear(0x011f_f578, 4 * (30 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9da0, static_numbers::clear_words_10()))
        .with_clear(0x011f_f768, 32)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9e70, static_numbers::clear_words_11()))
        .with_clear(0x011f_f7e8, 32)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9f60, static_numbers::clear_words_12()))
        .with_clear(0x011f_f8e0, 12)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_9fb0, static_numbers::clear_words_13()))
        .with_clear(0x011f_f910, 12)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a1f0, static_numbers::clear_words_14()))
        .with_clear(0x0120_0510, 36)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a550, static_numbers::clear_words_15()))
        .with_clear(0x0120_0618, 24)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a8c0, static_numbers::clear_words_16()))
        .with_clear(0x0120_10f0, 4 * (163 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_a8f0, static_numbers::clear_words_17()))
        .with_clear(0x0120_1b30, 4 * (62 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_ab80, static_numbers::clear_words_18()))
        .with_clear(0x0120_2048, 4 * (15 + 1))
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_abb0, static_numbers::clear_words_19()))
        .with_clear(0x0120_2148, 8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_abf0, static_numbers::clear_words_20()))
        .with_clear(0x0120_2168, 8)
        .run()
        .assert_same();
    Diff::new(entry!(0x00fb_cc80, static_numbers::clear_words_21()))
        .with_clear(0x0126_7b80, 2)
        .run()
        .assert_same();
}

#[test]
fn double() {
    Diff::new(entry!(
        0x00fb_51c0,
        static_numbers::divide_by_double_root_1()
    ))
    .with_double(0x0109_9680, 0x011f_3ff0)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_51e0,
        static_numbers::scaled_inverse_cube_double_1()
    ))
    .with_double(0x0109_9680, 0x011f_3fec)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_5270,
        static_numbers::divide_by_double_root_2()
    ))
    .with_double(0x0109_9680, 0x011f_4010)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_5290,
        static_numbers::scaled_inverse_cube_double_2()
    ))
    .with_double(0x0109_9680, 0x011f_400c)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_5a50,
        static_numbers::divide_by_double_root_3()
    ))
    .with_double(0x0109_9680, 0x011f_4a00)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_5a70,
        static_numbers::scaled_inverse_cube_double_3()
    ))
    .with_double(0x0109_9680, 0x011f_49fc)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_fe90,
        static_numbers::divide_by_double_root_4()
    ))
    .with_double(0x0109_9680, 0x0126_9b24)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00fb_feb0,
        static_numbers::scaled_inverse_cube_double_4()
    ))
    .with_double(0x0109_9680, 0x0126_9b1c)
    .run()
    .assert_same();
    Diff::new(entry!(0x00fc_7580, static_numbers::square_root()))
        .with_double(0x0102_31b0, 0x0126_f9c4)
        .run()
        .assert_same();
}

#[test]
fn cosine() {
    Diff::new(entry!(0x00fb_e640, static_numbers::cosine()))
        .with_cosine(0x010c_b310, 0x0126_86dc)
        .run()
        .assert_same();
}
