//! Arithmetic and table initializers for process globals.

use super::{math, static_init::register_exit, trig, FAMILY};
use engine_core::x87::{
    x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RECIPROCAL_NUMERATOR: u32 = 0x0101_1598;
const ROOT_ARGUMENT: u32 = 0x0109_9680;
const ROOT_SCALE: u32 = 0x0109_96d0;
const COLOUR_FROM_BYTES: u32 = 0x00ca_bb00;
const WORD: u32 = 4;

fn single_root(e: &mut Engine, argument: u32) -> u32 {
    let source = x87_quiet_bits(e.mem.u32(argument));
    let answer = typed_call!(FAMILY, 0x00ec_6054, math::sqrt(e, x87_load32(source)));
    x87_quiet_bits(x87_store32(answer))
}

fn divide_by_root(e: &mut Engine, argument: u32, numerator: u32, destination: u32) {
    let root = single_root(e, argument);
    let quotient = x87_div(x87_load32(e.mem.u32(numerator)), x87_m32(root));
    e.mem.set_u32(destination, x87_store32(quotient));
}

fn scaled_inverse_cube(e: &mut Engine, argument: u32, scale: u32, destination: u32) {
    let root = single_root(e, argument);
    let product = x87_mul(x87_load32(e.mem.u32(argument)), x87_m32(root));
    let quotient = x87_div(e.mem.f64(RECIPROCAL_NUMERATOR), product);
    let value = x87_mul(quotient, x87_m32(e.mem.u32(scale)));
    e.mem.set_u32(destination, x87_store32(value));
}

fn double_root(e: &mut Engine, address: u32) -> f64 {
    let input = x87_load64(e.mem.u64(address));
    let answer = typed_call!(FAMILY, 0x00ec_6040, math::ci_sqrt(e, input));
    // The local is a float even when both the argument and the divisor are doubles.
    x87_load32(x87_store32(answer))
}

fn divide_by_double_root(e: &mut Engine, destination: u32) {
    let root = double_root(e, ROOT_ARGUMENT);
    let quotient = x87_div(e.mem.f64(ROOT_SCALE), root);
    e.mem.set_u32(destination, x87_store32(quotient));
}

fn scaled_inverse_cube_double(e: &mut Engine, destination: u32) {
    let root = double_root(e, ROOT_ARGUMENT);
    let product = x87_mul(root, e.mem.f64(ROOT_ARGUMENT));
    let quotient = x87_div(e.mem.f64(RECIPROCAL_NUMERATOR), product);
    let value = x87_mul(quotient, e.mem.f64(ROOT_SCALE));
    e.mem.set_u32(destination, x87_store32(value));
}

fn clear_words(e: &mut Engine, first: u32, count: u32) {
    for index in 0..count {
        e.mem.set_u32(first + index * WORD, 0);
    }
}

fn copy_pair(e: &mut Engine, source: [u32; 2], target: [u32; 2]) {
    let first = e.mem.u32(source[0]);
    let second = e.mem.u32(source[1]);
    e.mem.set_u32(target[0], first);
    e.mem.set_u32(target[1], second);
}

fn copy_four(e: &mut Engine, source: [u32; 4], target: [u32; 4]) {
    let first = e.mem.u32(source[0]);
    let second = e.mem.u32(source[1]);
    let third = e.mem.u32(source[2]);
    e.mem.set_u32(target[0], first);
    let fourth = e.mem.u32(source[3]);
    e.mem.set_u32(target[1], second);
    e.mem.set_u32(target[2], third);
    e.mem.set_u32(target[3], fourth);
}

fn copy_with_cleanup(e: &mut Engine, source: u32, target: u32, cleanup: u32) {
    e.mem.set_u32(target, e.mem.u32(source));
    register_exit(e, cleanup);
}

fn set_colour(e: &mut Engine, target: u32, bytes: [u32; 4]) {
    let colour = e
        .call(
            COLOUR_FROM_BYTES,
            &args![bytes[0], bytes[1], bytes[2], bytes[3]],
        )
        .u32();
    e.mem.set_u32(target, colour);
}

// Typed from 00fb31b0
pub fn divide_by_root_00fb31b0(e: &mut Engine) {
    divide_by_root(e, 0x0109_3f3c, 0x0109_3f40, 0x011f_32e8);
}

// Typed from 00fb31f0
pub fn scaled_inverse_cube_00fb31f0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_3f3c, 0x0109_3f40, 0x011f_32ec);
}

// Typed from 00fb34d0
pub fn divide_by_root_00fb34d0(e: &mut Engine) {
    divide_by_root(e, 0x0109_4ef0, 0x0109_4ef4, 0x011f_33b4);
}

// Typed from 00fb3510
pub fn scaled_inverse_cube_00fb3510(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_4ef0, 0x0109_4ef4, 0x011f_33b8);
}

// Typed from 00fb3760
pub fn divide_by_root_00fb3760(e: &mut Engine) {
    divide_by_root(e, 0x0109_50a0, 0x0109_50a4, 0x011f_340c);
}

// Typed from 00fb37a0
pub fn scaled_inverse_cube_00fb37a0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_50a0, 0x0109_50a4, 0x011f_3410);
}

// Typed from 00fb3d30
pub fn divide_by_root_00fb3d30(e: &mut Engine) {
    divide_by_root(e, 0x0109_5474, 0x0109_5478, 0x011f_34d8);
}

// Typed from 00fb3d70
pub fn scaled_inverse_cube_00fb3d70(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_5474, 0x0109_5478, 0x011f_34dc);
}

// Typed from 00fb3ed0
pub fn divide_by_root_00fb3ed0(e: &mut Engine) {
    divide_by_root(e, 0x0109_5694, 0x0109_5698, 0x011f_3520);
}

// Typed from 00fb3f10
pub fn scaled_inverse_cube_00fb3f10(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_5694, 0x0109_5698, 0x011f_3524);
}

// Typed from 00fb3fa0
pub fn divide_by_root_00fb3fa0(e: &mut Engine) {
    divide_by_root(e, 0x0109_56c0, 0x0109_56c4, 0x011f_3530);
}

// Typed from 00fb3fe0
pub fn scaled_inverse_cube_00fb3fe0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_56c0, 0x0109_56c4, 0x011f_3534);
}

// Typed from 00fb4070
pub fn divide_by_root_00fb4070(e: &mut Engine) {
    divide_by_root(e, 0x0109_56cc, 0x0109_56d0, 0x011f_3544);
}

// Typed from 00fb40b0
pub fn scaled_inverse_cube_00fb40b0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_56cc, 0x0109_56d0, 0x011f_3548);
}

// Typed from 00fb4140
pub fn divide_by_root_00fb4140(e: &mut Engine) {
    divide_by_root(e, 0x0109_5730, 0x0109_5734, 0x011f_3558);
}

// Typed from 00fb4180
pub fn scaled_inverse_cube_00fb4180(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_5730, 0x0109_5734, 0x011f_355c);
}

// Typed from 00fb4230
pub fn divide_by_root_00fb4230(e: &mut Engine) {
    divide_by_root(e, 0x0109_5744, 0x0109_5748, 0x011f_3588);
}

// Typed from 00fb4270
pub fn scaled_inverse_cube_00fb4270(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_5744, 0x0109_5748, 0x011f_358c);
}

// Typed from 00fb4300
pub fn divide_by_root_00fb4300(e: &mut Engine) {
    divide_by_root(e, 0x0109_57ac, 0x0109_57b0, 0x011f_3598);
}

// Typed from 00fb4340
pub fn scaled_inverse_cube_00fb4340(e: &mut Engine) {
    scaled_inverse_cube(e, 0x0109_57ac, 0x0109_57b0, 0x011f_359c);
}

// Typed from 00fb4a20
pub fn copy_four_00fb4a20(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9ea4, 0x011a_9ea8, 0x011a_9eac, 0x011a_9eb0],
        [0x011f_366c, 0x011f_3670, 0x011f_3674, 0x011f_3678],
    );
}

// Typed from 00fb4a50
pub fn copy_four_00fb4a50(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9bd0, 0x011a_9bd4, 0x011a_9bd8, 0x011a_9bdc],
        [0x011f_3680, 0x011f_3684, 0x011f_3688, 0x011f_368c],
    );
}

// Typed from 00fb4d50
pub fn copy_with_cleanup_00fb4d50(e: &mut Engine) {
    copy_with_cleanup(e, 0x0109_b220, 0x011f_3ec0, 0x00fd_add0);
}

// Typed from 00fb4d70
pub fn copy_with_cleanup_00fb4d70(e: &mut Engine) {
    copy_with_cleanup(e, 0x0109_b220, 0x011f_3ec4, 0x00fd_adf0);
}

// Typed from 00fb4d90
pub fn clear_words_00fb4d90(e: &mut Engine) {
    clear_words(e, 0x011f_3ea0, 2);
}

// Typed from 00fb51c0
pub fn divide_by_double_root_00fb51c0(e: &mut Engine) {
    divide_by_double_root(e, 0x011f_3ff0);
}

// Typed from 00fb51e0
pub fn scaled_inverse_cube_double_00fb51e0(e: &mut Engine) {
    scaled_inverse_cube_double(e, 0x011f_3fec);
}

// Typed from 00fb5270
pub fn divide_by_double_root_00fb5270(e: &mut Engine) {
    divide_by_double_root(e, 0x011f_4010);
}

// Typed from 00fb5290
pub fn scaled_inverse_cube_double_00fb5290(e: &mut Engine) {
    scaled_inverse_cube_double(e, 0x011f_400c);
}

// Typed from 00fb5640
pub fn clear_words_00fb5640(e: &mut Engine) {
    clear_words(e, 0x011f_42a0, 2);
}

// Typed from 00fb57d0
pub fn clear_words_00fb57d0(e: &mut Engine) {
    clear_words(e, 0x011f_4480, 2);
}

// Typed from 00fb5a10
pub fn copy_with_cleanup_00fb5a10(e: &mut Engine) {
    copy_with_cleanup(e, 0x0109_b220, 0x011f_49e0, 0x00fd_afe0);
}

// Typed from 00fb5a50
pub fn divide_by_double_root_00fb5a50(e: &mut Engine) {
    divide_by_double_root(e, 0x011f_4a00);
}

// Typed from 00fb5a70
pub fn scaled_inverse_cube_double_00fb5a70(e: &mut Engine) {
    scaled_inverse_cube_double(e, 0x011f_49fc);
}

// Typed from 00fb6730
pub fn divide_by_root_00fb6730(e: &mut Engine) {
    divide_by_root(e, 0x010a_2c08, 0x010a_2c0c, 0x011f_6c1c);
}

// Typed from 00fb6770
pub fn scaled_inverse_cube_00fb6770(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2c08, 0x010a_2c0c, 0x011f_6c18);
}

// Typed from 00fb6800
pub fn divide_by_root_00fb6800(e: &mut Engine) {
    divide_by_root(e, 0x010a_2c54, 0x010a_2c58, 0x011f_6c2c);
}

// Typed from 00fb6840
pub fn scaled_inverse_cube_00fb6840(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2c54, 0x010a_2c58, 0x011f_6c28);
}

// Typed from 00fb68d0
pub fn divide_by_root_00fb68d0(e: &mut Engine) {
    divide_by_root(e, 0x010a_2d1c, 0x010a_2d20, 0x011f_6c3c);
}

// Typed from 00fb6910
pub fn scaled_inverse_cube_00fb6910(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2d1c, 0x010a_2d20, 0x011f_6c38);
}

// Typed from 00fb69a0
pub fn divide_by_root_00fb69a0(e: &mut Engine) {
    divide_by_root(e, 0x010a_2d34, 0x010a_2d38, 0x011f_6c4c);
}

// Typed from 00fb69e0
pub fn scaled_inverse_cube_00fb69e0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2d34, 0x010a_2d38, 0x011f_6c48);
}

// Typed from 00fb6a70
pub fn divide_by_root_00fb6a70(e: &mut Engine) {
    divide_by_root(e, 0x010a_2d4c, 0x010a_2d50, 0x011f_6c5c);
}

// Typed from 00fb6ab0
pub fn scaled_inverse_cube_00fb6ab0(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2d4c, 0x010a_2d50, 0x011f_6c58);
}

// Typed from 00fb6b40
pub fn divide_by_root_00fb6b40(e: &mut Engine) {
    divide_by_root(e, 0x010a_2d90, 0x010a_2d94, 0x011f_6c70);
}

// Typed from 00fb6b80
pub fn scaled_inverse_cube_00fb6b80(e: &mut Engine) {
    scaled_inverse_cube(e, 0x010a_2d90, 0x010a_2d94, 0x011f_6c6c);
}

// Typed from 00fb9740
pub fn copy_pair_00fb9740(e: &mut Engine) {
    copy_pair(e, [0x011a_9b50, 0x011a_9b54], [0x011f_95dc, 0x011f_95e0]);
}

// Typed from 00fb97a0
pub fn copy_four_00fb97a0(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9bd0, 0x011a_9bd4, 0x011a_9bd8, 0x011a_9bdc],
        [0x011f_95f4, 0x011f_95f8, 0x011f_95fc, 0x011f_9600],
    );
}

// Typed from 00fb97e0
pub fn copy_four_00fb97e0(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9bd0, 0x011a_9bd4, 0x011a_9bd8, 0x011a_9bdc],
        [0x011f_961c, 0x011f_9620, 0x011f_9624, 0x011f_9628],
    );
}

// Typed from 00fb9810
pub fn copy_pair_00fb9810(e: &mut Engine) {
    copy_pair(e, [0x011f_4980, 0x011f_4984], [0x011f_962c, 0x011f_9630]);
}

// Typed from 00fb9830
pub fn copy_pair_00fb9830(e: &mut Engine) {
    copy_pair(e, [0x011f_4980, 0x011f_4984], [0x011f_9634, 0x011f_9638]);
}

// Typed from 00fb98f0
pub fn clear_words_00fb98f0(e: &mut Engine) {
    clear_words(e, 0x011f_9ea0, 2);
}

// Typed from 00fb9900
pub fn clear_words_00fb9900(e: &mut Engine) {
    clear_words(e, 0x011f_9ec0, 2);
}

// Typed from 00fb99f0
pub fn clear_words_00fb99f0(e: &mut Engine) {
    clear_words(e, 0x011f_a0c0, 4 * (36 + 1));
}

// Typed from 00fb9a60
pub fn clear_words_00fb9a60(e: &mut Engine) {
    clear_words(e, 0x011f_d9a8, 40);
}

// Typed from 00fb9d40
pub fn clear_words_00fb9d40(e: &mut Engine) {
    clear_words(e, 0x011f_f4c8, 4 * (10 + 1));
}

// Typed from 00fb9d70
pub fn clear_words_00fb9d70(e: &mut Engine) {
    clear_words(e, 0x011f_f578, 4 * (30 + 1));
}

// Typed from 00fb9da0
pub fn clear_words_00fb9da0(e: &mut Engine) {
    clear_words(e, 0x011f_f768, 32);
}

// Typed from 00fb9e70
pub fn clear_words_00fb9e70(e: &mut Engine) {
    clear_words(e, 0x011f_f7e8, 32);
}

// Typed from 00fb9f60
pub fn clear_words_00fb9f60(e: &mut Engine) {
    clear_words(e, 0x011f_f8e0, 12);
}

// Typed from 00fb9fb0
pub fn clear_words_00fb9fb0(e: &mut Engine) {
    clear_words(e, 0x011f_f910, 12);
}

// Typed from 00fba040
pub fn copy_four_00fba040(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9bd0, 0x011a_9bd4, 0x011a_9bd8, 0x011a_9bdc],
        [0x0120_002c, 0x0120_0030, 0x0120_0034, 0x0120_0038],
    );
}

// Typed from 00fba070
pub fn copy_four_00fba070(e: &mut Engine) {
    copy_four(
        e,
        [0x011a_9bd0, 0x011a_9bd4, 0x011a_9bd8, 0x011a_9bdc],
        [0x0120_003c, 0x0120_0040, 0x0120_0044, 0x0120_0048],
    );
}

// Typed from 00fba1f0
pub fn clear_words_00fba1f0(e: &mut Engine) {
    clear_words(e, 0x0120_0510, 36);
}

// Typed from 00fba550
pub fn clear_words_00fba550(e: &mut Engine) {
    clear_words(e, 0x0120_0618, 24);
}

// Typed from 00fba8c0
pub fn clear_words_00fba8c0(e: &mut Engine) {
    clear_words(e, 0x0120_10f0, 4 * (163 + 1));
}

// Typed from 00fba8f0
pub fn clear_words_00fba8f0(e: &mut Engine) {
    clear_words(e, 0x0120_1b30, 4 * (62 + 1));
}

// Typed from 00fbab80
pub fn clear_words_00fbab80(e: &mut Engine) {
    clear_words(e, 0x0120_2048, 4 * (15 + 1));
}

// Typed from 00fbabb0
pub fn clear_words_00fbabb0(e: &mut Engine) {
    clear_words(e, 0x0120_2148, 8);
}

// Typed from 00fbabf0
pub fn clear_words_00fbabf0(e: &mut Engine) {
    clear_words(e, 0x0120_2168, 8);
}

// Typed from 00fbae50
pub fn copy_pair_00fbae50(e: &mut Engine) {
    copy_pair(e, [0x011f_4980, 0x011f_4984], [0x0120_23f4, 0x0120_23f8]);
}

// Typed from 00fbcc80
pub fn clear_words_00fbcc80(e: &mut Engine) {
    clear_words(e, 0x0126_7b80, 2);
}

// Typed from 00fbe640
pub fn cosine_00fbe640(e: &mut Engine) {
    let x = x87_load64(e.mem.u64(0x010c_b310));
    let result = typed_call!(FAMILY, 0x00ec_9f70, trig::ci_cos(e, x));
    let local = x87_load32(x87_store32(result));
    e.mem.set_u32(0x0126_86dc, x87_store32(local));
}

// Typed from 00fbef60
pub fn copy_pair_00fbef60(e: &mut Engine) {
    copy_pair(e, [0x011b_51c8, 0x011b_51c4], [0x011b_5258, 0x011b_5270]);
}

// Typed from 00fbf1a0
pub fn copy_pair_00fbf1a0(e: &mut Engine) {
    copy_pair(e, [0x011b_5658, 0x011b_565c], [0x011b_56e0, 0x011b_56f8]);
}

// Typed from 00fbf300
pub fn set_colour_00fbf300(e: &mut Engine) {
    set_colour(e, 0x0126_8fd8, [0xc8, 0xc8, 0xff, 0x50]);
}

// Typed from 00fbf320
pub fn set_colour_00fbf320(e: &mut Engine) {
    set_colour(e, 0x0126_8fd4, [0xc8, 0xff, 0xc8, 0x96]);
}

// Typed from 00fbf350
pub fn set_colour_00fbf350(e: &mut Engine) {
    set_colour(e, 0x0126_8fe4, [0xf0, 0xf0, 0xf0, 0xff]);
}

// Typed from 00fbf380
pub fn set_colour_00fbf380(e: &mut Engine) {
    set_colour(e, 0x0126_8fe8, [0x78, 0x78, 0x78, 0xff]);
}

// Typed from 00fbf3a0
pub fn set_colour_00fbf3a0(e: &mut Engine) {
    set_colour(e, 0x0126_8ff4, [0xf0, 0xc8, 0x0, 0xc8]);
}

// Typed from 00fbf3e0
pub fn set_colour_00fbf3e0(e: &mut Engine) {
    set_colour(e, 0x0126_9014, [0x8c, 0xf0, 0x8c, 0x8c]);
}

// Typed from 00fbf410
pub fn set_colour_00fbf410(e: &mut Engine) {
    set_colour(e, 0x0126_9018, [0x46, 0xc8, 0x46, 0x8c]);
}

// Typed from 00fbf4a0
pub fn copy_pair_00fbf4a0(e: &mut Engine) {
    copy_pair(e, [0x011b_6238, 0x011b_6248], [0x011b_62d0, 0x011b_6300]);
}

// Typed from 00fbf580
pub fn copy_four_00fbf580(e: &mut Engine) {
    copy_four(
        e,
        [0x011b_63dc, 0x011b_63e0, 0x011b_63d8, 0x011b_63d4],
        [0x011b_6438, 0x011b_64b0, 0x011b_65a0, 0x011b_6858],
    );
}

// Typed from 00fbfe90
pub fn divide_by_double_root_00fbfe90(e: &mut Engine) {
    divide_by_double_root(e, 0x0126_9b24);
}

// Typed from 00fbfeb0
pub fn scaled_inverse_cube_double_00fbfeb0(e: &mut Engine) {
    scaled_inverse_cube_double(e, 0x0126_9b1c);
}

// Typed from 00fc1160
pub fn copy_pair_00fc1160(e: &mut Engine) {
    copy_pair(e, [0x011b_995c, 0x011b_9958], [0x011b_99a0, 0x011b_9a18]);
}

// Typed from 00fc11b0
pub fn copy_pair_00fc11b0(e: &mut Engine) {
    copy_pair(e, [0x011b_995c, 0x011b_9958], [0x011b_9ac0, 0x011b_9af0]);
}

// Typed from 00fc3140
pub fn copy_pair_00fc3140(e: &mut Engine) {
    copy_pair(e, [0x011b_7fe0, 0x011b_b528], [0x011b_b5f8, 0x011b_b610]);
}

// Typed from 00fc3270
pub fn copy_pair_00fc3270(e: &mut Engine) {
    copy_pair(e, [0x011b_b8d0, 0x011b_b8d4], [0x011b_b928, 0x011b_b940]);
}

// Typed from 00fc7580
pub fn square_root_00fc7580(e: &mut Engine) {
    let local = double_root(e, 0x0102_31b0);
    e.mem.set_u32(0x0126_f9c4, x87_store32(local));
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00fb_31b0, divide_by_root_00fb31b0()),
        entry!(0x00fb_31f0, scaled_inverse_cube_00fb31f0()),
        entry!(0x00fb_34d0, divide_by_root_00fb34d0()),
        entry!(0x00fb_3510, scaled_inverse_cube_00fb3510()),
        entry!(0x00fb_3760, divide_by_root_00fb3760()),
        entry!(0x00fb_37a0, scaled_inverse_cube_00fb37a0()),
        entry!(0x00fb_3d30, divide_by_root_00fb3d30()),
        entry!(0x00fb_3d70, scaled_inverse_cube_00fb3d70()),
        entry!(0x00fb_3ed0, divide_by_root_00fb3ed0()),
        entry!(0x00fb_3f10, scaled_inverse_cube_00fb3f10()),
        entry!(0x00fb_3fa0, divide_by_root_00fb3fa0()),
        entry!(0x00fb_3fe0, scaled_inverse_cube_00fb3fe0()),
        entry!(0x00fb_4070, divide_by_root_00fb4070()),
        entry!(0x00fb_40b0, scaled_inverse_cube_00fb40b0()),
        entry!(0x00fb_4140, divide_by_root_00fb4140()),
        entry!(0x00fb_4180, scaled_inverse_cube_00fb4180()),
        entry!(0x00fb_4230, divide_by_root_00fb4230()),
        entry!(0x00fb_4270, scaled_inverse_cube_00fb4270()),
        entry!(0x00fb_4300, divide_by_root_00fb4300()),
        entry!(0x00fb_4340, scaled_inverse_cube_00fb4340()),
        entry!(0x00fb_4a20, copy_four_00fb4a20()),
        entry!(0x00fb_4a50, copy_four_00fb4a50()),
        entry!(0x00fb_4d50, copy_with_cleanup_00fb4d50()),
        entry!(0x00fb_4d70, copy_with_cleanup_00fb4d70()),
        entry!(0x00fb_4d90, clear_words_00fb4d90()),
        entry!(0x00fb_51c0, divide_by_double_root_00fb51c0()),
        entry!(0x00fb_51e0, scaled_inverse_cube_double_00fb51e0()),
        entry!(0x00fb_5270, divide_by_double_root_00fb5270()),
        entry!(0x00fb_5290, scaled_inverse_cube_double_00fb5290()),
        entry!(0x00fb_5640, clear_words_00fb5640()),
        entry!(0x00fb_57d0, clear_words_00fb57d0()),
        entry!(0x00fb_5a10, copy_with_cleanup_00fb5a10()),
        entry!(0x00fb_5a50, divide_by_double_root_00fb5a50()),
        entry!(0x00fb_5a70, scaled_inverse_cube_double_00fb5a70()),
        entry!(0x00fb_6730, divide_by_root_00fb6730()),
        entry!(0x00fb_6770, scaled_inverse_cube_00fb6770()),
        entry!(0x00fb_6800, divide_by_root_00fb6800()),
        entry!(0x00fb_6840, scaled_inverse_cube_00fb6840()),
        entry!(0x00fb_68d0, divide_by_root_00fb68d0()),
        entry!(0x00fb_6910, scaled_inverse_cube_00fb6910()),
        entry!(0x00fb_69a0, divide_by_root_00fb69a0()),
        entry!(0x00fb_69e0, scaled_inverse_cube_00fb69e0()),
        entry!(0x00fb_6a70, divide_by_root_00fb6a70()),
        entry!(0x00fb_6ab0, scaled_inverse_cube_00fb6ab0()),
        entry!(0x00fb_6b40, divide_by_root_00fb6b40()),
        entry!(0x00fb_6b80, scaled_inverse_cube_00fb6b80()),
        entry!(0x00fb_9740, copy_pair_00fb9740()),
        entry!(0x00fb_97a0, copy_four_00fb97a0()),
        entry!(0x00fb_97e0, copy_four_00fb97e0()),
        entry!(0x00fb_9810, copy_pair_00fb9810()),
        entry!(0x00fb_9830, copy_pair_00fb9830()),
        entry!(0x00fb_98f0, clear_words_00fb98f0()),
        entry!(0x00fb_9900, clear_words_00fb9900()),
        entry!(0x00fb_99f0, clear_words_00fb99f0()),
        entry!(0x00fb_9a60, clear_words_00fb9a60()),
        entry!(0x00fb_9d40, clear_words_00fb9d40()),
        entry!(0x00fb_9d70, clear_words_00fb9d70()),
        entry!(0x00fb_9da0, clear_words_00fb9da0()),
        entry!(0x00fb_9e70, clear_words_00fb9e70()),
        entry!(0x00fb_9f60, clear_words_00fb9f60()),
        entry!(0x00fb_9fb0, clear_words_00fb9fb0()),
        entry!(0x00fb_a040, copy_four_00fba040()),
        entry!(0x00fb_a070, copy_four_00fba070()),
        entry!(0x00fb_a1f0, clear_words_00fba1f0()),
        entry!(0x00fb_a550, clear_words_00fba550()),
        entry!(0x00fb_a8c0, clear_words_00fba8c0()),
        entry!(0x00fb_a8f0, clear_words_00fba8f0()),
        entry!(0x00fb_ab80, clear_words_00fbab80()),
        entry!(0x00fb_abb0, clear_words_00fbabb0()),
        entry!(0x00fb_abf0, clear_words_00fbabf0()),
        entry!(0x00fb_ae50, copy_pair_00fbae50()),
        entry!(0x00fb_cc80, clear_words_00fbcc80()),
        entry!(0x00fb_e640, cosine_00fbe640()),
        entry!(0x00fb_ef60, copy_pair_00fbef60()),
        entry!(0x00fb_f1a0, copy_pair_00fbf1a0()),
        entry!(0x00fb_f300, set_colour_00fbf300()),
        entry!(0x00fb_f320, set_colour_00fbf320()),
        entry!(0x00fb_f350, set_colour_00fbf350()),
        entry!(0x00fb_f380, set_colour_00fbf380()),
        entry!(0x00fb_f3a0, set_colour_00fbf3a0()),
        entry!(0x00fb_f3e0, set_colour_00fbf3e0()),
        entry!(0x00fb_f410, set_colour_00fbf410()),
        entry!(0x00fb_f4a0, copy_pair_00fbf4a0()),
        entry!(0x00fb_f580, copy_four_00fbf580()),
        entry!(0x00fb_fe90, divide_by_double_root_00fbfe90()),
        entry!(0x00fb_feb0, scaled_inverse_cube_double_00fbfeb0()),
        entry!(0x00fc_1160, copy_pair_00fc1160()),
        entry!(0x00fc_11b0, copy_pair_00fc11b0()),
        entry!(0x00fc_3140, copy_pair_00fc3140()),
        entry!(0x00fc_3270, copy_pair_00fc3270()),
        entry!(0x00fc_7580, square_root_00fc7580()),
    ]
}
