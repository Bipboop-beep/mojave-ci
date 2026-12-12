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

fn check_single(d: Diff, input: u32, factor: u32, dest: u32) {
    d.common()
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
        .run()
        .assert_same();
}

fn check_double(d: Diff, input: u32, dest: u32) {
    d.common()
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
        .run()
        .assert_same();
}

fn check_cosine(d: Diff, input: u32, dest: u32) {
    d.common()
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
        .run()
        .assert_same();
}

fn check_clear(d: Diff, first: u32, count: u32) {
    d.common()
        .inputs(&[])
        .setup(move |e, _| {
            let start = first - 4;
            let end = first + 4 * count;
            map_page(e, start);
            map_page(e, end);
            for at in (start..=end).step_by(4) {
                e.mem.set_u32(at, MARKER ^ at);
            }
            Vec::new()
        })
        .run()
        .assert_same();
}

fn check_copy(d: Diff, words: &'static [u32]) {
    d.common()
        .inputs(&[])
        .setup(move |e, _| {
            for &at in words {
                region(e, at);
            }
            Vec::new()
        })
        .run()
        .assert_same();
}

fn check_copy_exit(d: Diff, source: u32, target: u32) {
    d.common()
        .inputs(&[Input::Of(&[0, 4])])
        .setup(move |e, c| {
            atexit_world(e, c.word(0));
            region(e, source);
            region(e, target);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn single() {
    check_single(
        Diff::new(entry!(
            0x00fb_31b0,
            static_numbers::divide_by_root_00fb31b0()
        )),
        0x0109_3f3c,
        0x0109_3f40,
        0x011f_32e8,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_31f0,
            static_numbers::scaled_inverse_cube_00fb31f0()
        )),
        0x0109_3f3c,
        0x0109_3f40,
        0x011f_32ec,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_34d0,
            static_numbers::divide_by_root_00fb34d0()
        )),
        0x0109_4ef0,
        0x0109_4ef4,
        0x011f_33b4,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3510,
            static_numbers::scaled_inverse_cube_00fb3510()
        )),
        0x0109_4ef0,
        0x0109_4ef4,
        0x011f_33b8,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3760,
            static_numbers::divide_by_root_00fb3760()
        )),
        0x0109_50a0,
        0x0109_50a4,
        0x011f_340c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_37a0,
            static_numbers::scaled_inverse_cube_00fb37a0()
        )),
        0x0109_50a0,
        0x0109_50a4,
        0x011f_3410,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3d30,
            static_numbers::divide_by_root_00fb3d30()
        )),
        0x0109_5474,
        0x0109_5478,
        0x011f_34d8,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3d70,
            static_numbers::scaled_inverse_cube_00fb3d70()
        )),
        0x0109_5474,
        0x0109_5478,
        0x011f_34dc,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3ed0,
            static_numbers::divide_by_root_00fb3ed0()
        )),
        0x0109_5694,
        0x0109_5698,
        0x011f_3520,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3f10,
            static_numbers::scaled_inverse_cube_00fb3f10()
        )),
        0x0109_5694,
        0x0109_5698,
        0x011f_3524,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3fa0,
            static_numbers::divide_by_root_00fb3fa0()
        )),
        0x0109_56c0,
        0x0109_56c4,
        0x011f_3530,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_3fe0,
            static_numbers::scaled_inverse_cube_00fb3fe0()
        )),
        0x0109_56c0,
        0x0109_56c4,
        0x011f_3534,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4070,
            static_numbers::divide_by_root_00fb4070()
        )),
        0x0109_56cc,
        0x0109_56d0,
        0x011f_3544,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_40b0,
            static_numbers::scaled_inverse_cube_00fb40b0()
        )),
        0x0109_56cc,
        0x0109_56d0,
        0x011f_3548,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4140,
            static_numbers::divide_by_root_00fb4140()
        )),
        0x0109_5730,
        0x0109_5734,
        0x011f_3558,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4180,
            static_numbers::scaled_inverse_cube_00fb4180()
        )),
        0x0109_5730,
        0x0109_5734,
        0x011f_355c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4230,
            static_numbers::divide_by_root_00fb4230()
        )),
        0x0109_5744,
        0x0109_5748,
        0x011f_3588,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4270,
            static_numbers::scaled_inverse_cube_00fb4270()
        )),
        0x0109_5744,
        0x0109_5748,
        0x011f_358c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4300,
            static_numbers::divide_by_root_00fb4300()
        )),
        0x0109_57ac,
        0x0109_57b0,
        0x011f_3598,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_4340,
            static_numbers::scaled_inverse_cube_00fb4340()
        )),
        0x0109_57ac,
        0x0109_57b0,
        0x011f_359c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6730,
            static_numbers::divide_by_root_00fb6730()
        )),
        0x010a_2c08,
        0x010a_2c0c,
        0x011f_6c1c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6770,
            static_numbers::scaled_inverse_cube_00fb6770()
        )),
        0x010a_2c08,
        0x010a_2c0c,
        0x011f_6c18,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6800,
            static_numbers::divide_by_root_00fb6800()
        )),
        0x010a_2c54,
        0x010a_2c58,
        0x011f_6c2c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6840,
            static_numbers::scaled_inverse_cube_00fb6840()
        )),
        0x010a_2c54,
        0x010a_2c58,
        0x011f_6c28,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_68d0,
            static_numbers::divide_by_root_00fb68d0()
        )),
        0x010a_2d1c,
        0x010a_2d20,
        0x011f_6c3c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6910,
            static_numbers::scaled_inverse_cube_00fb6910()
        )),
        0x010a_2d1c,
        0x010a_2d20,
        0x011f_6c38,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_69a0,
            static_numbers::divide_by_root_00fb69a0()
        )),
        0x010a_2d34,
        0x010a_2d38,
        0x011f_6c4c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_69e0,
            static_numbers::scaled_inverse_cube_00fb69e0()
        )),
        0x010a_2d34,
        0x010a_2d38,
        0x011f_6c48,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6a70,
            static_numbers::divide_by_root_00fb6a70()
        )),
        0x010a_2d4c,
        0x010a_2d50,
        0x011f_6c5c,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6ab0,
            static_numbers::scaled_inverse_cube_00fb6ab0()
        )),
        0x010a_2d4c,
        0x010a_2d50,
        0x011f_6c58,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6b40,
            static_numbers::divide_by_root_00fb6b40()
        )),
        0x010a_2d90,
        0x010a_2d94,
        0x011f_6c70,
    );
    check_single(
        Diff::new(entry!(
            0x00fb_6b80,
            static_numbers::scaled_inverse_cube_00fb6b80()
        )),
        0x010a_2d90,
        0x010a_2d94,
        0x011f_6c6c,
    );
}

#[test]
fn copy() {
    check_copy(
        Diff::new(entry!(0x00fb_4a20, static_numbers::copy_four_00fb4a20())),
        &[
            0x011a_9ea4,
            0x011a_9ea8,
            0x011a_9eac,
            0x011f_366c,
            0x011a_9eb0,
            0x011f_3670,
            0x011f_3674,
            0x011f_3678,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_4a50, static_numbers::copy_four_00fb4a50())),
        &[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_3680,
            0x011a_9bdc,
            0x011f_3684,
            0x011f_3688,
            0x011f_368c,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_9740, static_numbers::copy_pair_00fb9740())),
        &[0x011a_9b50, 0x011a_9b54, 0x011f_95dc, 0x011f_95e0],
    );
    check_copy(
        Diff::new(entry!(0x00fb_97a0, static_numbers::copy_four_00fb97a0())),
        &[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_95f4,
            0x011a_9bdc,
            0x011f_95f8,
            0x011f_95fc,
            0x011f_9600,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_97e0, static_numbers::copy_four_00fb97e0())),
        &[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x011f_961c,
            0x011a_9bdc,
            0x011f_9620,
            0x011f_9624,
            0x011f_9628,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_9810, static_numbers::copy_pair_00fb9810())),
        &[0x011f_4980, 0x011f_4984, 0x011f_962c, 0x011f_9630],
    );
    check_copy(
        Diff::new(entry!(0x00fb_9830, static_numbers::copy_pair_00fb9830())),
        &[0x011f_4980, 0x011f_4984, 0x011f_9634, 0x011f_9638],
    );
    check_copy(
        Diff::new(entry!(0x00fb_a040, static_numbers::copy_four_00fba040())),
        &[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x0120_002c,
            0x011a_9bdc,
            0x0120_0030,
            0x0120_0034,
            0x0120_0038,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_a070, static_numbers::copy_four_00fba070())),
        &[
            0x011a_9bd0,
            0x011a_9bd4,
            0x011a_9bd8,
            0x0120_003c,
            0x011a_9bdc,
            0x0120_0040,
            0x0120_0044,
            0x0120_0048,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fb_ae50, static_numbers::copy_pair_00fbae50())),
        &[0x011f_4980, 0x011f_4984, 0x0120_23f4, 0x0120_23f8],
    );
    check_copy(
        Diff::new(entry!(0x00fb_ef60, static_numbers::copy_pair_00fbef60())),
        &[0x011b_51c8, 0x011b_51c4, 0x011b_5258, 0x011b_5270],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f1a0, static_numbers::copy_pair_00fbf1a0())),
        &[0x011b_5658, 0x011b_565c, 0x011b_56e0, 0x011b_56f8],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f300, static_numbers::set_colour_00fbf300())),
        &[0x0126_8fd8],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f320, static_numbers::set_colour_00fbf320())),
        &[0x0126_8fd4],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f350, static_numbers::set_colour_00fbf350())),
        &[0x0126_8fe4],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f380, static_numbers::set_colour_00fbf380())),
        &[0x0126_8fe8],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f3a0, static_numbers::set_colour_00fbf3a0())),
        &[0x0126_8ff4],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f3e0, static_numbers::set_colour_00fbf3e0())),
        &[0x0126_9014],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f410, static_numbers::set_colour_00fbf410())),
        &[0x0126_9018],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f4a0, static_numbers::copy_pair_00fbf4a0())),
        &[0x011b_6238, 0x011b_6248, 0x011b_62d0, 0x011b_6300],
    );
    check_copy(
        Diff::new(entry!(0x00fb_f580, static_numbers::copy_four_00fbf580())),
        &[
            0x011b_63dc,
            0x011b_63e0,
            0x011b_63d8,
            0x011b_6438,
            0x011b_63d4,
            0x011b_64b0,
            0x011b_65a0,
            0x011b_6858,
        ],
    );
    check_copy(
        Diff::new(entry!(0x00fc_1160, static_numbers::copy_pair_00fc1160())),
        &[0x011b_995c, 0x011b_9958, 0x011b_99a0, 0x011b_9a18],
    );
    check_copy(
        Diff::new(entry!(0x00fc_11b0, static_numbers::copy_pair_00fc11b0())),
        &[0x011b_995c, 0x011b_9958, 0x011b_9ac0, 0x011b_9af0],
    );
    check_copy(
        Diff::new(entry!(0x00fc_3140, static_numbers::copy_pair_00fc3140())),
        &[0x011b_7fe0, 0x011b_b528, 0x011b_b5f8, 0x011b_b610],
    );
    check_copy(
        Diff::new(entry!(0x00fc_3270, static_numbers::copy_pair_00fc3270())),
        &[0x011b_b8d0, 0x011b_b8d4, 0x011b_b928, 0x011b_b940],
    );
}

#[test]
fn copy_exit() {
    check_copy_exit(
        Diff::new(entry!(
            0x00fb_4d50,
            static_numbers::copy_with_cleanup_00fb4d50()
        )),
        0x0109_b220,
        0x011f_3ec0,
    );
    check_copy_exit(
        Diff::new(entry!(
            0x00fb_4d70,
            static_numbers::copy_with_cleanup_00fb4d70()
        )),
        0x0109_b220,
        0x011f_3ec4,
    );
    check_copy_exit(
        Diff::new(entry!(
            0x00fb_5a10,
            static_numbers::copy_with_cleanup_00fb5a10()
        )),
        0x0109_b220,
        0x011f_49e0,
    );
}

#[test]
fn clear() {
    check_clear(
        Diff::new(entry!(0x00fb_4d90, static_numbers::clear_words_00fb4d90())),
        0x011f_3ea0,
        2,
    );
    check_clear(
        Diff::new(entry!(0x00fb_5640, static_numbers::clear_words_00fb5640())),
        0x011f_42a0,
        2,
    );
    check_clear(
        Diff::new(entry!(0x00fb_57d0, static_numbers::clear_words_00fb57d0())),
        0x011f_4480,
        2,
    );
    check_clear(
        Diff::new(entry!(0x00fb_98f0, static_numbers::clear_words_00fb98f0())),
        0x011f_9ea0,
        2,
    );
    check_clear(
        Diff::new(entry!(0x00fb_9900, static_numbers::clear_words_00fb9900())),
        0x011f_9ec0,
        2,
    );
    check_clear(
        Diff::new(entry!(0x00fb_99f0, static_numbers::clear_words_00fb99f0())),
        0x011f_a0c0,
        4 * (36 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_9a60, static_numbers::clear_words_00fb9a60())),
        0x011f_d9a8,
        40,
    );
    check_clear(
        Diff::new(entry!(0x00fb_9d40, static_numbers::clear_words_00fb9d40())),
        0x011f_f4c8,
        4 * (10 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_9d70, static_numbers::clear_words_00fb9d70())),
        0x011f_f578,
        4 * (30 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_9da0, static_numbers::clear_words_00fb9da0())),
        0x011f_f768,
        32,
    );
    check_clear(
        Diff::new(entry!(0x00fb_9e70, static_numbers::clear_words_00fb9e70())),
        0x011f_f7e8,
        32,
    );
    check_clear(
        Diff::new(entry!(0x00fb_9f60, static_numbers::clear_words_00fb9f60())),
        0x011f_f8e0,
        12,
    );
    check_clear(
        Diff::new(entry!(0x00fb_9fb0, static_numbers::clear_words_00fb9fb0())),
        0x011f_f910,
        12,
    );
    check_clear(
        Diff::new(entry!(0x00fb_a1f0, static_numbers::clear_words_00fba1f0())),
        0x0120_0510,
        36,
    );
    check_clear(
        Diff::new(entry!(0x00fb_a550, static_numbers::clear_words_00fba550())),
        0x0120_0618,
        24,
    );
    check_clear(
        Diff::new(entry!(0x00fb_a8c0, static_numbers::clear_words_00fba8c0())),
        0x0120_10f0,
        4 * (163 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_a8f0, static_numbers::clear_words_00fba8f0())),
        0x0120_1b30,
        4 * (62 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_ab80, static_numbers::clear_words_00fbab80())),
        0x0120_2048,
        4 * (15 + 1),
    );
    check_clear(
        Diff::new(entry!(0x00fb_abb0, static_numbers::clear_words_00fbabb0())),
        0x0120_2148,
        8,
    );
    check_clear(
        Diff::new(entry!(0x00fb_abf0, static_numbers::clear_words_00fbabf0())),
        0x0120_2168,
        8,
    );
    check_clear(
        Diff::new(entry!(0x00fb_cc80, static_numbers::clear_words_00fbcc80())),
        0x0126_7b80,
        2,
    );
}

#[test]
fn double() {
    check_double(
        Diff::new(entry!(
            0x00fb_51c0,
            static_numbers::divide_by_double_root_00fb51c0()
        )),
        0x0109_9680,
        0x011f_3ff0,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_51e0,
            static_numbers::scaled_inverse_cube_double_00fb51e0()
        )),
        0x0109_9680,
        0x011f_3fec,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_5270,
            static_numbers::divide_by_double_root_00fb5270()
        )),
        0x0109_9680,
        0x011f_4010,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_5290,
            static_numbers::scaled_inverse_cube_double_00fb5290()
        )),
        0x0109_9680,
        0x011f_400c,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_5a50,
            static_numbers::divide_by_double_root_00fb5a50()
        )),
        0x0109_9680,
        0x011f_4a00,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_5a70,
            static_numbers::scaled_inverse_cube_double_00fb5a70()
        )),
        0x0109_9680,
        0x011f_49fc,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_fe90,
            static_numbers::divide_by_double_root_00fbfe90()
        )),
        0x0109_9680,
        0x0126_9b24,
    );
    check_double(
        Diff::new(entry!(
            0x00fb_feb0,
            static_numbers::scaled_inverse_cube_double_00fbfeb0()
        )),
        0x0109_9680,
        0x0126_9b1c,
    );
    check_double(
        Diff::new(entry!(0x00fc_7580, static_numbers::square_root_00fc7580())),
        0x0102_31b0,
        0x0126_f9c4,
    );
}

#[test]
fn cosine() {
    check_cosine(
        Diff::new(entry!(0x00fb_e640, static_numbers::cosine_00fbe640())),
        0x010c_b310,
        0x0126_86dc,
    );
}
