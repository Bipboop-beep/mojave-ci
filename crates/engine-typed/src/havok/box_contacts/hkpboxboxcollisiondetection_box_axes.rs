use super::hkpballsocketchaindata_chain_jacobian::load_vec;
use super::hkpballsocketchaindata_chain_jacobian::store_vec;
use crate::havok::animation_tracks::cross;
use crate::havok::bv_tree_agent3::zip_with;
use crate::havok::contacts::shufps;
use crate::havok::ragdoll::inverse_length;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn check_intersection_frame(e: &mut Engine, f: u32, t: u32, tolerance: u32) -> u32 {
    let abs = load_vec(e, ABS_MASK);
    let mut x0 = movss(e, LENGTH_LIMIT);
    let mut x4 = abs;
    let mut x1 = load_vec(e, t + 0x70);
    let mut x3 = load_vec(e, t + 0x30);
    let mut x2 = load_vec(e, t + 0x40);
    store_vec(e, f + 0xa0, x0);
    x0 = movss(e, LENGTH_FILL);
    let mut x5 = splat(x1, 1);
    let mut x6 = splat(x1, 0);
    store_vec(e, f + 0x60, x0);
    x0 = load_vec(e, t + 0x20);
    x0 = andps(x0, x4);
    x3 = andps(x3, x4);
    x6 = mul(x6, x0);
    x5 = mul(x5, x3);
    x5 = add_lanes(x5, x6);
    x6 = splat(x1, 2);
    x1 = load_vec(e, t + 0x60);
    x2 = andps(x2, x4);
    x6 = mul(x6, x2);
    x5 = add_lanes(x5, x6);
    x5 = add_lanes(x5, x1);
    x1 = load_vec(e, t + 0xc0);
    x1 = andps(x1, x4);
    x4 = load_vec(e, tolerance);
    x1 = sub(x1, x5);
    x4 = cmpltps(x4, x1);
    let mask = movmskps(x4);
    store_vec(e, f + 0x30, x0);
    store_vec(e, f + 0x40, x3);
    store_vec(e, f + 0x50, x2);
    if mask & 7 != 0 {
        return 1;
    }
    store_vec(e, t + 0xe0, x1);
    x1 = unpcklps(x0, x3);
    x0 = unpckhps(x0, x3);
    x4 = movlhps(x1, x2);
    x3 = movhlps(x4, x1);
    x1 = load_vec(e, t + 0x60);
    x3 = shufps(x3, x2, 0xd4);
    x5 = splat(x1, 1);
    x5 = mul(x5, x3);
    x3 = splat(x1, 0);
    x3 = mul(x3, x4);
    x5 = add_lanes(x5, x3);
    x3 = splat(x1, 2);
    x0 = shufps(x0, x2, 0xe4);
    x1 = load_vec(e, ABS_MASK);
    x3 = mul(x3, x0);
    x0 = load_vec(e, t + 0x70);
    x5 = add_lanes(x5, x3);
    x5 = add_lanes(x5, x0);
    x0 = load_vec(e, t + 0xd0);
    x0 = andps(x0, x1);
    x1 = load_vec(e, tolerance);
    x0 = sub(x0, x5);
    x1 = cmpltps(x1, x0);
    let mask = movmskps(x1);
    if mask & 7 != 0 {
        return 1;
    }
    store_vec(e, t + 0xf0, x0);
    typed_call!(
        FAMILY,
        0x00cd_4ba0,
        crate::havok::maths::set_transpose(e, Ptr::new(f + 0xd0), Ptr::new(t + 0x20))
    );

    let scalar_1 = load_f32(e, f + 0x38);
    let scalar_2 = x87_mul(scalar_1, mem_f32(e, t + 0x64));
    x0 = load_vec(e, f + 0xd0);
    let scalar_3 = load_f32(e, f + 0x34);
    x3 = load_vec(e, f + 0xe0);
    let scalar_4 = x87_mul(scalar_3, mem_f32(e, t + 0x68));
    x2 = load_vec(e, f + 0xf0);
    x0 = mul(x0, x0);
    store_vec(e, f + 0xc0, x0);
    let scalar_5 = x87_add(scalar_2, scalar_4);
    x0 = load_vec(e, t + 0xc0);
    let scalar_6 = load_f32(e, f + 0x50);
    x0 = splat(x0, 2);
    x0 = splat(x0, 0);
    let scalar_7 = x87_mul(scalar_6, mem_f32(e, t + 0x74));
    x0 = mul(x0, x3);
    store_vec(e, f + 0x70, x0);
    x0 = load_vec(e, t + 0xc0);
    let scalar_8 = x87_add(scalar_5, scalar_7);
    x0 = splat(x0, 1);
    let scalar_9 = load_f32(e, f + 0x40);
    x2 = mul(x2, x2);
    store_vec(e, f + 0x80, x0);
    let scalar_10 = x87_mul(scalar_9, mem_f32(e, t + 0x78));
    x1 = x3;
    x1 = mul(x1, x3);
    x0 = x2;
    let scalar_11 = x87_add(scalar_8, scalar_10);
    x0 = add_lanes(x0, x1);
    store_vec(e, f + 0x10, x0);
    store_vec(e, f + 0x100, x1);
    store_f32(e, f + 0x2c, scalar_11);
    store_vec(e, f + 0x90, x2);
    let scalar_12 = load_f32(e, f + 0x48);
    let scalar_13 = x87_mul(scalar_12, mem_f32(e, t + 0x64));
    let scalar_14 = load_f32(e, f + 0x44);
    let scalar_15 = x87_mul(scalar_14, mem_f32(e, t + 0x68));
    let scalar_16 = x87_add(scalar_13, scalar_15);
    let scalar_17 = load_f32(e, t + 0x70);
    let scalar_18 = x87_mul(scalar_6, scalar_17);
    let scalar_19 = x87_add(scalar_18, scalar_16);
    let scalar_20 = load_f32(e, f + 0x30);
    let scalar_21 = x87_mul(scalar_20, mem_f32(e, t + 0x78));
    let scalar_22 = x87_add(scalar_19, scalar_21);
    store_f32(e, f + 0x28, scalar_22);
    let scalar_23 = load_f32(e, f + 0x58);
    let scalar_24 = x87_mul(scalar_23, mem_f32(e, t + 0x64));
    let scalar_25 = load_f32(e, f + 0x54);
    let scalar_26 = x87_mul(scalar_25, mem_f32(e, t + 0x68));
    let scalar_27 = x87_add(scalar_24, scalar_26);
    let scalar_28 = load_f32(e, t + 0x70);
    let scalar_29 = x87_mul(scalar_9, scalar_28);
    let scalar_30 = x87_add(scalar_29, scalar_27);
    let scalar_31 = x87_mul(scalar_20, mem_f32(e, t + 0x74));
    let scalar_32 = x87_add(scalar_30, scalar_31);
    store_f32(e, f + 0x8, scalar_32);
    let scalar_33 = normalise_three(e, f, 0x10, 0xc);
    x0 = load_vec(e, f + 0x80);
    x3 = load_vec(e, f + 0xf0);
    let scalar_34 = x87_div(1.0f64, scalar_33);
    x2 = movss(e, f + 0x28);
    x4 = movss(e, f + 0x8);
    x5 = movss(e, ZERO_F32);
    x1 = splat(x0, 0);
    x0 = load_vec(e, f + 0x70);
    x1 = mul(x1, x3);
    x0 = sub(x0, x1);
    x1 = load_vec(e, ABS_MASK);
    x0 = andps(x0, x1);
    x1 = movss(e, f + 0x2c);
    x2 = unpcklps(x2, x5);
    x1 = unpcklps(x1, x4);
    x1 = unpcklps(x1, x2);
    x0 = sub(x0, x1);
    store_f32(e, f + 0x18, scalar_34);
    store_f32(e, f + 0x1c, 0.0f64);
    x1 = load_vec(e, f + 0x10);
    x0 = mul(x0, x1);
    x2 = x0;
    x0 = load_vec(e, t + 0x80);
    store_vec(e, f + 0xb0, x0);
    x0 = cmpltps(x0, x2);
    let mask = movmskps(x0);
    if mask & 7 != 0 {
        return 1;
    }

    let scalar_35 = load_f32(e, f + 0x30);
    x0 = load_vec(e, f + 0xa0);
    let scalar_36 = x87_mul(scalar_35, mem_f32(e, t + 0x68));
    x0 = splat(x0, 0);
    let scalar_37 = load_f32(e, f + 0x38);
    store_vec(e, f + 0x70, x0);
    let scalar_38 = x87_mul(scalar_37, mem_f32(e, t + 0x60));
    x0 = cmpltps(x0, x1);
    x1 = load_vec(e, f + 0x60);
    x4 = x0;
    let scalar_39 = x87_add(scalar_36, scalar_38);
    x0 = andnps(x0, x2);
    let scalar_40 = load_f32(e, f + 0x54);
    x1 = splat(x1, 0);
    x4 = andps(x4, x1);
    let scalar_41 = x87_mul(scalar_40, mem_f32(e, t + 0x74));
    x4 = orps(x4, x0);
    store_vec(e, t + 0x100, x4);
    x0 = load_vec(e, t + 0xc0);
    let scalar_42 = x87_add(scalar_39, scalar_41);
    x0 = splat(x0, 0);
    let scalar_43 = load_f32(e, f + 0x44);
    x0 = mul(x0, x3);
    store_vec(e, f + 0xa0, x0);
    let scalar_44 = x87_mul(scalar_43, mem_f32(e, t + 0x78));
    x0 = load_vec(e, t + 0xc0);
    x0 = splat(x0, 2);
    store_vec(e, f + 0x60, x0);
    let scalar_45 = x87_add(scalar_42, scalar_44);
    x0 = load_vec(e, f + 0x90);
    x0 = add_lanes(x0, load_vec(e, f + 0xc0));
    store_vec(e, f + 0x10, x0);
    store_f32(e, f + 0x28, scalar_45);
    store_vec(e, f + 0x80, x1);
    let scalar_46 = load_f32(e, f + 0x48);
    let scalar_47 = x87_mul(scalar_46, mem_f32(e, t + 0x60));
    let scalar_48 = load_f32(e, f + 0x40);
    let scalar_49 = x87_mul(scalar_48, mem_f32(e, t + 0x68));
    let scalar_50 = x87_add(scalar_47, scalar_49);
    let scalar_51 = load_f32(e, t + 0x70);
    let scalar_52 = x87_mul(scalar_40, scalar_51);
    let scalar_53 = x87_add(scalar_52, scalar_50);
    let scalar_54 = load_f32(e, f + 0x34);
    let scalar_55 = x87_mul(scalar_54, mem_f32(e, t + 0x78));
    let scalar_56 = x87_add(scalar_53, scalar_55);
    store_f32(e, f + 0x2c, scalar_56);
    let scalar_57 = load_f32(e, f + 0x58);
    let scalar_58 = x87_mul(scalar_57, mem_f32(e, t + 0x60));
    let scalar_59 = load_f32(e, f + 0x50);
    let scalar_60 = x87_mul(scalar_59, mem_f32(e, t + 0x68));
    let scalar_61 = x87_add(scalar_58, scalar_60);
    let scalar_62 = load_f32(e, t + 0x70);
    let scalar_63 = x87_mul(scalar_43, scalar_62);
    let scalar_64 = x87_add(scalar_63, scalar_61);
    let scalar_65 = x87_mul(scalar_54, mem_f32(e, t + 0x74));
    let scalar_66 = x87_add(scalar_64, scalar_65);
    store_f32(e, f + 0xc, scalar_66);
    let scalar_67 = normalise_three(e, f, 0x10, 0x8);
    x0 = load_vec(e, f + 0x60);
    x3 = load_vec(e, f + 0xd0);
    let scalar_68 = x87_div(1.0f64, scalar_67);
    x2 = movss(e, f + 0x2c);
    x4 = movss(e, f + 0xc);
    x5 = movss(e, ZERO_F32);
    x1 = splat(x0, 0);
    x0 = load_vec(e, f + 0xa0);
    x1 = mul(x1, x3);
    x0 = sub(x0, x1);
    x1 = load_vec(e, ABS_MASK);
    x0 = andps(x0, x1);
    x1 = movss(e, f + 0x28);
    x2 = unpcklps(x2, x5);
    x1 = unpcklps(x1, x4);
    x1 = unpcklps(x1, x2);
    x0 = sub(x0, x1);
    store_f32(e, f + 0x18, scalar_68);
    store_f32(e, f + 0x1c, 0.0f64);
    x2 = load_vec(e, f + 0x10);
    x0 = mul(x0, x2);
    x1 = x0;
    x0 = load_vec(e, f + 0xb0);
    x0 = cmpltps(x0, x1);
    let mask = movmskps(x0);
    if mask & 7 != 0 {
        return 1;
    }
    let scalar_69 = load_f32(e, f + 0x30);
    x0 = load_vec(e, f + 0x70);
    let scalar_70 = x87_mul(scalar_69, mem_f32(e, t + 0x64));
    x0 = cmpltps(x0, x2);
    let scalar_71 = load_f32(e, f + 0x34);
    x2 = x0;
    let scalar_72 = x87_mul(scalar_71, mem_f32(e, t + 0x60));
    x2 = andps(x2, load_vec(e, f + 0x80));
    x0 = andnps(x0, x1);
    x2 = orps(x2, x0);
    let scalar_73 = x87_add(scalar_70, scalar_72);
    store_vec(e, t + 0x110, x2);
    let scalar_74 = load_f32(e, f + 0x58);
    x0 = load_vec(e, t + 0xc0);
    x0 = splat(x0, 1);
    let scalar_75 = x87_mul(scalar_74, mem_f32(e, t + 0x74));
    x0 = splat(x0, 0);
    x0 = mul(x0, x3);
    store_vec(e, f + 0x60, x0);
    let scalar_76 = x87_add(scalar_73, scalar_75);
    x0 = load_vec(e, t + 0xc0);
    let scalar_77 = load_f32(e, f + 0x48);
    store_vec(e, f + 0x90, x0);
    x0 = load_vec(e, f + 0xc0);
    let scalar_78 = x87_mul(scalar_77, mem_f32(e, t + 0x78));
    x0 = add_lanes(x0, load_vec(e, f + 0x100));
    store_vec(e, f + 0x10, x0);
    let scalar_79 = x87_add(scalar_76, scalar_78);
    store_f32(e, f + 0x28, scalar_79);
    let scalar_80 = load_f32(e, f + 0x44);
    let scalar_81 = x87_mul(scalar_80, mem_f32(e, t + 0x60));
    let scalar_82 = load_f32(e, f + 0x40);
    let scalar_83 = x87_mul(scalar_82, mem_f32(e, t + 0x64));
    let scalar_84 = x87_add(scalar_81, scalar_83);
    let scalar_85 = load_f32(e, f + 0x38);
    let scalar_86 = x87_mul(scalar_85, mem_f32(e, t + 0x78));
    let scalar_87 = x87_add(scalar_84, scalar_86);
    let scalar_88 = load_f32(e, t + 0x70);
    let scalar_89 = x87_mul(scalar_74, scalar_88);
    let scalar_90 = x87_add(scalar_89, scalar_87);
    store_f32(e, f + 0x2c, scalar_90);
    let scalar_91 = load_f32(e, f + 0x54);
    let scalar_92 = x87_mul(scalar_91, mem_f32(e, t + 0x60));
    let scalar_93 = load_f32(e, f + 0x50);
    let scalar_94 = x87_mul(scalar_93, mem_f32(e, t + 0x64));
    let scalar_95 = x87_add(scalar_92, scalar_94);
    let scalar_96 = load_f32(e, t + 0x70);
    let scalar_97 = x87_mul(scalar_77, scalar_96);
    let scalar_98 = x87_add(scalar_97, scalar_95);
    let scalar_99 = x87_mul(scalar_85, mem_f32(e, t + 0x74));
    let scalar_100 = x87_add(scalar_98, scalar_99);
    store_f32(e, f + 0xc, scalar_100);
    let scalar_101 = normalise_three(e, f, 0x10, 0x8);
    x0 = load_vec(e, f + 0x90);
    x2 = movss(e, f + 0x2c);
    let scalar_102 = x87_div(1.0f64, scalar_101);
    x3 = movss(e, f + 0xc);
    x4 = movss(e, ZERO_F32);
    x1 = splat(x0, 0);
    x1 = mul(x1, load_vec(e, f + 0xe0));
    x0 = load_vec(e, f + 0x60);
    x0 = sub(x0, x1);
    x1 = load_vec(e, ABS_MASK);
    x0 = andps(x0, x1);
    x1 = movss(e, f + 0x28);
    x2 = unpcklps(x2, x4);
    x1 = unpcklps(x1, x3);
    x1 = unpcklps(x1, x2);
    x0 = sub(x0, x1);
    x1 = load_vec(e, f + 0xb0);
    store_f32(e, f + 0x18, scalar_102);
    store_f32(e, f + 0x1c, 0.0f64);
    x2 = load_vec(e, f + 0x10);
    x0 = mul(x0, x2);
    x1 = cmpltps(x1, x0);
    let mask = movmskps(x1);
    if mask & 7 != 0 {
        return 1;
    }
    x1 = load_vec(e, f + 0x70);
    x1 = cmpltps(x1, x2);
    x2 = x1;
    x1 = andps(x1, load_vec(e, f + 0x80));
    x2 = andnps(x2, x0);
    x2 = orps(x2, x1);
    store_vec(e, t + 0x120, x2);
    0
}

const ABS_MASK: u32 = 0x0101_7d10;

const LENGTH_FILL: u32 = 0x010d_5360;

const LENGTH_LIMIT: u32 = 0x010d_5364;

fn andnps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(!a[lane] & b[lane]))
}

pub(super) fn andps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(a[lane] & b[lane]))
}

pub(super) fn cmpltps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(if a[lane] < b[lane] { u32::MAX } else { 0 }))
}

pub(super) fn movmskps(v: Vec4) -> u32 {
    lane_bits(v)
        .iter()
        .enumerate()
        .fold(0, |mask, (lane, bits)| mask | (bits >> 31) << lane)
}

pub(super) fn movss(e: &Engine, addr: u32) -> Vec4 {
    [f32::from_bits(e.mem.u32(addr)), 0.0, 0.0, 0.0]
}

#[inline]
pub(super) fn load_f32(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

#[inline]
pub(super) fn mem_f32(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
}

#[inline]
pub(super) fn store_f32(e: &mut Engine, addr: u32, value: f64) {
    e.mem.set_u32(addr, x87_store32(value));
}

fn normalise_three(e: &mut Engine, f: u32, first: u32, spill: u32) -> f64 {
    for lane in 0..3 {
        let address = f + first + 4 * lane;
        let squared = x87_add(load_f32(e, address), e.global::<f64>(EPSILON));
        store_f32(e, f + spill, squared);
        let rounded = load_f32(e, f + spill);
        let length = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,rounded); registers rounded).f64();
        store_f32(e, f + spill, length);
        let divisor = load_f32(e, f + spill);
        if lane == 2 {
            return divisor;
        }
        store_f32(e, address, x87_div(1.0, divisor));
    }
    unreachable!()
}

fn orps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(a[lane] | b[lane]))
}

const EPSILON: u32 = 0x010c_9300;

fn lane_bits(v: Vec4) -> [u32; 4] {
    v.map(f32::to_bits)
}

fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

type Vec4 = [f32; 4];

fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}

fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}

const ZERO_F32: u32 = 0x0101_1d78;

fn is_valid_edge_edge_frame(e: &mut Engine, f: u32, t: u32, info: u32) -> bool {
    let word_a = e.mem.u32(info + 0x38);
    let word_b = e.mem.u32(info + 0x3c);
    let row_a = load_vec(e, SIGN_ROWS + (word_a & 0x70));
    let index_b = word_b & 0xf;
    let mut x2 = mul(load_vec(e, t + 0x60), row_a);
    let row_b = load_vec(e, SIGN_ROWS + (word_b & 0x70));
    let index_a = word_a & 0xf;
    let scalar_1 = load_f32(e, t + index_b * 4 + 0x70);
    let scalar_2 = x87_add(scalar_1, scalar_1);
    let x5 = load_vec(e, t + 0x20);
    store_f32(e, f + 0x14, scalar_2);
    store_vec(e, f + 0x50, row_a);
    let ext_b = load_vec(e, t + 0x70);
    let scalar_3 = load_f32(e, t + index_a * 4 + 0x60);
    let scalar_4 = x87_mul(scalar_3, e.global::<f64>(MINUS_TWO));
    let x1 = mul(row_b, ext_b);
    let two_b = movss(e, f + 0x14);
    store_f32(e, f + 0x14, scalar_4);
    let edge_row = load_vec(e, t + (index_b + 2) * 16);
    let x0 = mul(splat(two_b, 0), edge_row);
    let x3 = load_vec(e, t + 0x30);
    store_vec(e, f + 0x30, x0);
    let scalar_5 = load_f32(e, f + 0x30 + index_a * 4);
    let scalar_6 = load_f32(e, f + 0x14);
    let x4 = splat(x1, 1);
    let scalar_7 = x87_mul(scalar_5, scalar_6);
    let x4 = mul(x4, x3);
    let x3 = splat(x1, 0);
    store_f32(e, f + 0x10, scalar_7);
    let x3 = mul(x3, x5);
    let scalar_8 = load_f32(e, t + index_b * 4 + 0x70);
    let x4 = add_lanes(x4, x3);
    let scalar_9 = x87_mul(scalar_8, scalar_8);
    let x3 = splat(x1, 2);
    let x1_z = load_vec(e, t + 0x40);
    let scalar_10 = x87_mul(scalar_9, e.global::<f64>(FOUR));
    let x3 = mul(x3, x1_z);
    let x1_w = load_vec(e, t + 0x50);
    let x3 = add_lanes(x3, x1_w);
    store_f32(e, f + 0x18, scalar_10);
    let x4 = add_lanes(x4, x3);
    let x4 = sub(x4, x2);
    store_vec(e, f + 0x20, x2);
    let scalar_11 = load_f32(e, f + 0x10);
    let x1 = mul(x4, x0);
    let scalar_12 = x87_mul(scalar_6, scalar_6);
    store_f32(e, f + 0x10, scalar_12);
    let sum = sum3(x1);
    let scalar_13 = load_f32(e, f + 0x10);
    let scalar_14 = load_f32(e, f + 0x18);
    store_vec(e, f + 0x40, x4);
    e.mem.set_u32(f + 0x14, sum.to_bits());
    let scalar_15 = x87_mul(scalar_13, scalar_14);
    let scalar_16 = x87_mul(scalar_11, scalar_11);
    let scalar_17 = x87_sub(scalar_15, scalar_16);
    store_f32(e, f + 0x18, scalar_17);
    let scalar_18 = load_f32(e, f + 0x18);
    let scalar_19 = scalar_18.abs();
    store_f32(e, f + 0x18, scalar_19);
    let scalar_20 = load_f32(e, f + 0x18);
    store_f32(e, f + 0x1c, scalar_20);
    let scalar_21 = load_f32(e, f + index_a * 4 + 0x40);
    let scalar_22 = x87_mul(scalar_21, scalar_6);
    store_f32(e, f + 0x18, scalar_22);
    let scalar_23 = load_f32(e, f + 0x18);
    let scalar_24 = x87_mul(scalar_23, scalar_14);
    let scalar_25 = load_f32(e, f + 0x14);
    let scalar_26 = x87_mul(scalar_25, scalar_11);
    let scalar_27 = x87_sub(scalar_24, scalar_26);
    store_f32(e, f + 0x10, scalar_27);
    let scalar_28 = load_f32(e, f + 0x10);
    let scalar_29 = load_f32(e, f + 0x1c);
    let scalar_30 = e.global::<f64>(EPSILON);
    let scalar_31 = x87_mul(scalar_30, scalar_29);
    store_f32(e, f + 0x1c, scalar_31);
    let scalar_32 = load_f32(e, f + 0x1c);
    let result = compare(scalar_32, scalar_28);
    if !result.c0 {
        return false;
    }
    let scalar_33 = e.global::<f64>(NEARLY_ONE);

    let scalar_34 = x87_mul(scalar_29, scalar_33);
    let result = compare(scalar_34, scalar_28);
    if result.c0 != result.c3 {
        return false;
    }
    let scalar_35 = x87_div(scalar_28, scalar_29);
    store_f32(e, f + 0x10, scalar_35);
    let scalar_36 = load_f32(e, f + 0x10);
    let scalar_37 = x87_mul(scalar_11, scalar_36);
    let scalar_38 = load_f32(e, f + 0x14);
    let scalar_39 = x87_sub(scalar_37, scalar_38);
    store_f32(e, f + 0x1c, scalar_39);
    let scalar_40 = load_f32(e, f + 0x1c);
    let scalar_41 = x87_mul(scalar_14, e.global::<f64>(EPSILON));
    let result = compare(scalar_41, scalar_40);
    if !result.c0 {
        return false;
    }
    let scalar_42 = x87_mul(scalar_33, scalar_14);
    store_f32(e, f + 0x1c, scalar_42);
    let scalar_43 = load_f32(e, f + 0x1c);
    let result = compare(scalar_43, scalar_40);
    if result.c0 != result.c3 {
        return false;
    }
    let scalar_44 = x87_mul(scalar_36, scalar_6);
    store_vec(e, f + 0x30, [0.0; 4]);
    let scalar_45 = x87_add(scalar_44, mem_f32(e, f + 0x20 + index_a * 4));
    let x3 = shufps(x0, x0, 0xd2);
    store_f32(e, f + 0x20 + index_a * 4, scalar_45);
    let x0 = shufps(x0, x0, 0xc9);
    let scalar_46 = x87_mul(scalar_6, e.global::<f64>(HALF));
    store_f32(e, f + 0x30 + index_a * 4, scalar_46);
    let x1 = load_vec(e, f + 0x30);
    x2 = mul(shufps(x1, x1, 0xc9), x3);
    let x3 = mul(shufps(x1, x1, 0xd2), x0);
    x2 = sub(x2, x3);
    let squares = mul(x2, x2);
    let sum = sum3(squares);
    let inverse = inverse_length(e, sum);
    let mut normal = mul(splat([inverse, 0.0, 0.0, 0.0], 0), x2);
    let length = sum3(squares) * inverse;
    e.mem.set_u32(f + 0x1c, length.to_bits());
    let scalar_47 = load_f32(e, f + 0x1c);
    let scalar_48 = load_f32(e, t + 0xb4);
    let result = compare(scalar_48, scalar_47);
    if !result.c0 && !result.c3 {
        return false;
    }
    let row_a_vector = load_vec(e, f + 0x50);
    let along = sum3(mul(row_a_vector, normal));
    e.mem.set_u32(f + 0x1c, along.to_bits());
    let result = compare(0.0f64, mem_f32(e, f + 0x1c));
    if !result.c0 && !result.c3 {
        normal = xorps(normal, load_vec(e, SIGN_MASK));
    }
    let distance = sum3(mul(normal, x4));
    e.mem.set_u32(f + 0x1c, distance.to_bits());
    let scalar_49 = load_f32(e, f + 0x1c);
    let scalar_50 = load_f32(e, t + 0xb0);
    let result = compare(scalar_50, scalar_49);
    if result.c0 != result.c2 {
        return false;
    }
    let point = load_vec(e, f + 0x20);
    store_vec(e, info, point);
    store_f32(e, info + 0x34, scalar_49);
    store_vec(e, info + 0x20, xorps(normal, load_vec(e, SIGN_MASK)));
    true
}

const FOUR: u32 = 0x0101_db80;

const HALF: u32 = 0x0101_1588;

const MINUS_TWO: u32 = 0x0106_d4c8;

const NEARLY_ONE: u32 = 0x010d_5370;

const SIGN_ROWS: u32 = 0x010d_52d0;

pub(super) fn xorps(a: Vec4, b: Vec4) -> Vec4 {
    let (a, b) = (lane_bits(a), lane_bits(b));
    std::array::from_fn(|lane| f32::from_bits(a[lane] ^ b[lane]))
}

use crate::havok::maths::sum3;

const SIGN_MASK: u32 = 0x010c_44d0;

pub(super) struct Compare {
    pub(super) c0: bool,
    pub(super) c2: bool,
    pub(super) c3: bool,
}

pub(super) fn compare(a: f64, b: f64) -> Compare {
    if a.is_nan() || b.is_nan() {
        Compare {
            c0: true,
            c2: true,
            c3: true,
        }
    } else {
        Compare {
            c0: a < b,
            c2: false,
            c3: a == b,
        }
    }
}

fn add_additional_edge_helper_frame(
    e: &mut Engine,
    f: u32,
    t: u32,
    manifold: u32,
    entry: u32,
    threshold: f32,
) {
    let found = typed_call!(
        FAMILY,
        0x00db_09b0,
        crate::havok::box_contacts::hkpboxboxmanifold_dispatch::hkp_box_box_manifold_find_in_manifold(
            e,
            Ptr::new(manifold),
            Ptr::new(f + 0x17),
            Ptr::new(entry)
        )
    )
    .addr();
    if e.mem.u8(found) != 0 {
        return;
    }
    let kind = u32::from(e.mem.u8(entry));
    let code = u32::from(e.mem.u8(entry + 1));
    e.mem.set_f32(f + 0x50, 0.0);
    e.mem.set_u32(f + 0x58, kind);
    store_vec(e, f + 0x20, [0.0; 4]);
    store_vec(e, f + 0x30, [0.0; 4]);
    e.mem.set_u32(f + 0x5c, code);
    typed_call!(
        FAMILY,
        0x00db_15a0,
        crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::is_valid_edge_edge(
            e,
            Ptr::new(t),
            Ptr::<()>::new(f + 0x17),
            Ptr::<()>::new(f + 0x20)
        )
    )
    .cast::<()>();
    if e.mem.u8(f + 0x17) == 0 {
        return;
    }
    let scalar_1 = load_f32(e, f + 0x54);
    let scalar_2 = x87_load32(threshold.to_bits());
    let scalar_3 = x87_mul(scalar_2, e.global::<f64>(THRESHOLD_SCALE));
    let result = compare(scalar_3, scalar_1);
    if result.c0 == result.c3 {
        return;
    }
    let kind_byte = e.mem.u8(entry);
    let first_vector = load_vec(e, f + 0x30);
    let second_vector = load_vec(e, f + 0x20);
    if kind_byte <= 6 {
        let point = if kind_byte <= 2 {
            transform_point(e, e.mem.u32(t + 0x18), first_vector)
        } else {
            transform_point(e, e.mem.u32(t + 0x14), second_vector)
        };
        if e.mem.u8(manifold + 0x21) != 0 {
            let mut index = 0u32;
            let scalar_4 = e.global::<f64>(EPSILON);
            while index < u32::from(e.mem.u8(manifold + 0x21)) {
                if e.mem.u8(manifold + index * 4) <= 6 {
                    let records = e.mem.u32(t + 0x10);
                    let scalar_5 = load_f32(e, t + 0xb0);
                    let other = load_vec(e, records + index * 0x30 + 0x10);
                    let difference = sub(point, other);
                    let squared = sum3(mul(difference, difference));
                    e.mem.set_u32(f + 0x18, squared.to_bits());
                    let scalar_6 = load_f32(e, f + 0x18);
                    let scalar_7 = x87_mul(scalar_5, scalar_5);
                    let scalar_8 = x87_add(scalar_7, scalar_4);
                    store_f32(e, f + 0x1c, scalar_8);
                    let scalar_9 = load_f32(e, f + 0x1c);
                    let result = compare(scalar_9, scalar_6);
                    if !result.c0 {
                        return;
                    }
                }
                index += 1;
            }
        }
    }
    if e.mem.u8(manifold + 0x21) >= 8 {
        return;
    }
    let (body_a, body_b) = (e.mem.u32(t), e.mem.u32(t + 4));
    let point_id = typed_call!(
        FAMILY,
        0x00db_0960,
        crate::havok::data_containers::hkp_box_box_manifold_add_point(
            e,
            Ptr::new(manifold),
            body_a,
            body_b,
            Ptr::new(entry)
        )
    );
    e.mem.set_u32(f + 0x18, point_id);
    if (point_id as i32) < 0 {
        return;
    }
    let cursor = e.mem.u32(t + 0x10);
    let record = e.mem.u32(cursor);
    let kind_word = e.mem.u32(f + 0x58);
    let (point, normal) = if (kind_word as i32) <= 2 {
        let entry_kind = u32::from(e.mem.u8(entry));
        let scalar_10 = load_f32(e, f + 0x50);
        let scalar_11 = -scalar_10;
        let entry_word = u32::from(e.mem.u16(entry + 2));
        store_f32(e, f + 0x1c, scalar_11);
        let vector = load_vec(e, f + 0x30);
        e.mem.set_u32(record + 0x20, entry_word);
        let point = transform_point(e, e.mem.u32(t + 0x18), vector);
        let negated = movss(e, f + 0x1c);
        let axis = load_vec(e, (entry_kind << 4).wrapping_add(e.mem.u32(t + 0x14)));
        (point, mul(splat(negated, 0), axis))
    } else if (kind_word as i32) <= 6 {
        let entry_kind = u32::from(e.mem.u8(entry));
        let vector = load_vec(e, f + 0x20);
        let scalar_12 = load_f32(e, f + 0x50);
        let scalar_13 = -scalar_12;
        let entry_word = u32::from(e.mem.u16(entry + 2));
        store_f32(e, f + 0x1c, scalar_13);
        e.mem.set_u32(record + 0x20, entry_word);
        let point = transform_point(e, e.mem.u32(t + 0x14), vector);
        let negated = movss(e, f + 0x1c);
        let axis = load_vec(
            e,
            (entry_kind.wrapping_sub(4) << 4).wrapping_add(e.mem.u32(t + 0x18)),
        );
        (point, mul(splat(negated, 0), axis))
    } else {
        let entry_word = u32::from(e.mem.u16(entry + 2));
        e.mem.set_u32(record + 0x20, entry_word);
        let vector = load_vec(e, f + 0x20);
        let point = transform_point(e, e.mem.u32(t + 0x14), vector);
        let edge = load_vec(e, f + 0x40);
        (point, transform_direction(e, e.mem.u32(t + 0x14), edge))
    };
    store_vec(e, record, point);
    let scalar_14 = load_f32(e, f + 0x54);
    store_vec(e, record + 0x10, normal);
    store_f32(e, record + 0x1c, scalar_14);
    if e.mem.u8(manifold + 0x21) > 1 {
        let cursor = e.mem.u32(t + 0x10);
        let current = e.mem.u32(cursor);
        let direction = load_vec(e, record + 0x10);
        let previous = load_vec(e, current.wrapping_sub(0x20));
        let along = sum3(mul(previous, direction));
        e.mem.set_u32(f + 0x1c, along.to_bits());
        let result = compare(0.0f64, f64::from(e.mem.f32(f + 0x1c)));
        if !result.c0 {
            typed_call!(
                FAMILY,
                0x00db_0900,
                crate::havok::box_contacts::hkpboxboxmanifold_sdk::hkp_box_box_manifold_remove_point(
                    e,
                    Ptr::new(manifold),
                    point_id
                )
            );
            return;
        }
    }
    let object = e.mem.u32(t + 0xc);
    let (body_a, body_b, extra, cursor) = (
        e.mem.u32(t),
        e.mem.u32(t + 4),
        e.mem.u32(t + 8),
        e.mem.u32(t + 0x10),
    );
    let created = e
        .vcall(
            object,
            0xc,
            &args![body_a, body_b, extra, cursor, 0u32, record],
        )
        .u16();
    e.mem.set_u16(manifold + point_id * 4 + 2, created);
    if created == 0xffff {
        typed_call!(
            FAMILY,
            0x00db_0900,
            crate::havok::box_contacts::hkpboxboxmanifold_sdk::hkp_box_box_manifold_remove_point(
                e,
                Ptr::new(manifold),
                point_id
            )
        );
        return;
    }
    let cursor = e.mem.u32(t + 0x10);
    let advanced = e.mem.u32(cursor).wrapping_add(0x30);
    e.mem.set_u32(cursor, advanced);
    let stored = e.mem.u16(manifold + point_id * 4 + 2);
    e.mem.set_u16(entry + 2, stored);
    e.mem.set_u32(record + 0x20, u32::from(stored));
    if e.mem.u8(entry) <= 6 {
        let counted = e.mem.u8(manifold + 0x20).wrapping_add(1);
        e.mem.set_u8(manifold + 0x20, counted);
    }
}

const THRESHOLD_SCALE: u32 = 0x0109_8bf8;

pub(super) fn transform_direction(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let row = |index: u32| load_vec(e, matrix + 0x10 * index);
    let low = add_lanes(mul(splat(v, 1), row(1)), mul(splat(v, 0), row(0)));
    add_lanes(low, mul(splat(v, 2), row(2)))
}

pub(super) fn transform_point(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let row = |index: u32| load_vec(e, matrix + 0x10 * index);
    let low = add_lanes(mul(splat(v, 1), row(1)), mul(splat(v, 0), row(0)));
    add_lanes(low, add_lanes(mul(splat(v, 2), row(2)), row(3)))
}

const USED_UP: u32 = 0x0104_e148;

fn closest_between_edges(
    e: &mut Engine,
    t: u32,
    manifold: u32,
    codes: u32,
    out: u32,
    feature: u32,
) -> Option<u32> {
    let relative = feature.wrapping_sub(8);
    let second_axis = relative & 3;
    let first_axis = relative >> 2;
    e.mem.set_u32(out + 0x38, first_axis);
    e.mem.set_u32(out + 0x3c, second_axis);
    let edge = load_vec(e, t + (second_axis + 2) * 16);
    let mut unit = [0.0f32; 4];
    unit[first_axis as usize] = 1.0;
    let mut normal = cross(unit, edge);
    let along = sum3(mul(load_vec(e, t + 0xc0), normal));
    if along < 0.0 {
        normal = xorps(normal, load_vec(e, SIGN_MASK));
    }
    store_vec(e, out, normal);
    let mut first_unit = normal;
    first_unit[first_axis as usize] = 1.0;
    let second = rows_times_columns(e, t + 0x20, normal);
    store_vec(e, out + 0x10, second);
    let mut second_unit = second;
    second_unit[second_axis as usize] = 1.0;
    let negative_first = movmskps(cmpltps(first_unit, [0.0; 4]));
    let negative_second = movmskps(cmpltps(second_unit, [0.0; 4]));
    let first = (((negative_first.to_le_bytes()[0]) | 0xf8) << 4) | first_axis.to_le_bytes()[0];
    let second_code =
        (((!negative_second).to_le_bytes()[0] & 7) << 4).wrapping_add(second_axis.to_le_bytes()[0]);
    e.mem.set_u8(codes, first);
    e.mem.set_u8(codes + 1, second_code);
    e.mem.set_u32(out + 0x38, u32::from(first));
    e.mem.set_u32(out + 0x3c, u32::from(second_code));
    if has_entry(e, manifold, first, second_code) {
        return Some(1);
    }
    let valid = e.with_stack(4, |e, slot| {
        typed_call!(
            FAMILY,
            0x00db_15a0,
            crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::is_valid_edge_edge(
                e,
                Ptr::new(t),
                slot,
                Ptr::new(out)
            )
        )
        .cast::<()>();
        e.mem.u8(slot.addr()) != 0
    });
    if valid {
        Some(2)
    } else {
        None
    }
}

fn closest_on_first_box(
    e: &mut Engine,
    t: u32,
    manifold: u32,
    codes: u32,
    out: u32,
    feature: u32,
) -> Option<u32> {
    e.mem.set_u8(codes, feature.to_le_bytes()[0]);
    e.mem.set_u32(out + 0x38, feature);
    let offset = e.mem.f32(t + 0xc0 + feature * 4);
    let column = [
        e.mem.f32(t + 0x20 + feature * 4),
        e.mem.f32(t + 0x30 + feature * 4),
        e.mem.f32(t + 0x40 + feature * 4),
        e.mem.f32(ZERO_F32),
    ];
    let axis = load_vec(e, t + 0x70);
    let sign_mask = load_vec(e, SIGN_MASK);
    let (side, axis) = if offset < 0.0 {
        (-1.0f32, axis)
    } else {
        (1.0f32, xorps(axis, sign_mask))
    };
    e.mem.set_f32(out + 0x30, side);
    store_vec(e, out + 0x10, axis);
    let positive = cmpltps([e.mem.f32(ZERO_F32); 4], load_vec(e, t + 0xd0));
    let small = orps(
        andps(splat(movss(e, SMALL_POSITIVE), 0), positive),
        andnps(positive, splat(movss(e, SMALL_NEGATIVE), 0)),
    );
    let nudged = add_lanes(mul(small, splat(movss(e, out + 0x30), 0)), column);
    let adjusted = xorps(andps(nudged, sign_mask), load_vec(e, out + 0x10));
    store_vec(e, out + 0x10, adjusted);
    let point = transform_point(e, t + 0x20, adjusted);
    store_vec(e, out, point);
    let mask = movmskps(cmpltps(adjusted, [0.0; 4]));
    let code = feature_byte(mask, e.mem.u32(out + 0x30));
    e.mem.set_u8(codes + 1, code);
    if has_entry(e, manifold, e.mem.u8(codes), code) {
        return Some(1);
    }
    let point = load_vec(e, out);
    let inside = movmskps(cmpltps(
        andps(point, load_vec(e, ABS_MASK)),
        load_vec(e, t + 0x90),
    ));
    if inside & 7 != 7 {
        return None;
    }
    let scalar_1 = load_f32(e, out + feature * 4);
    let scalar_2 = x87_mul(scalar_1, mem_f32(e, out + 0x30));
    let scalar_3 = x87_sub(scalar_2, mem_f32(e, t + 0x60 + feature * 4));
    store_f32(e, out + 0x34, scalar_3);
    Some(2)
}

fn closest_on_second_box(
    e: &mut Engine,
    t: u32,
    manifold: u32,
    codes: u32,
    out: u32,
    feature: u32,
) -> Option<u32> {
    e.mem.set_u8(codes, feature.to_le_bytes()[0]);
    e.mem.set_u32(out + 0x38, feature);
    let offset = e.mem.f32(t + 0xc0 + feature * 4);
    let axis_row = load_vec(e, t + feature.wrapping_sub(2).wrapping_mul(16));
    let axis = load_vec(e, t + 0x60);
    let sign_mask = load_vec(e, SIGN_MASK);
    let (side, axis) = if offset < 0.0 {
        (-1.0f32, xorps(axis, sign_mask))
    } else {
        (1.0f32, axis)
    };
    e.mem.set_f32(out + 0x30, side);
    store_vec(e, out, axis);
    let positive = cmpltps([e.mem.f32(ZERO_F32); 4], load_vec(e, t + 0xc0));
    let small = orps(
        andps(splat(movss(e, SMALL_NEGATIVE), 0), positive),
        andnps(positive, splat(movss(e, SMALL_POSITIVE), 0)),
    );
    let nudged = add_lanes(mul(small, splat([-side, 0.0, 0.0, 0.0], 0)), axis_row);
    let adjusted = xorps(andps(nudged, sign_mask), load_vec(e, out));
    store_vec(e, out, adjusted);
    let relative = sub(adjusted, load_vec(e, t + 0x50));
    let second = rows_times_columns(e, t + 0x20, relative);
    store_vec(e, out + 0x10, second);
    let mask = movmskps(cmpltps(adjusted, [0.0; 4]));
    let code = feature_byte(mask, e.mem.u32(out + 0x30));
    e.mem.set_u8(codes + 1, code);
    if has_entry(e, manifold, e.mem.u8(codes), code) {
        return Some(1);
    }
    let second = load_vec(e, out + 0x10);
    let inside = movmskps(cmpltps(
        andps(second, load_vec(e, ABS_MASK)),
        load_vec(e, t + 0xa0),
    ));
    if inside & 7 != 7 {
        return None;
    }
    let lane = feature.wrapping_sub(4);
    let scalar_1 = load_f32(e, out + 0x10 + lane * 4);
    let scalar_2 = load_f32(e, out + 0x30);
    let scalar_3 = -scalar_2;
    let scalar_4 = x87_mul(scalar_1, scalar_3);
    let scalar_5 = x87_sub(scalar_4, mem_f32(e, t + 0x70 + lane * 4));
    store_f32(e, out + 0x34, scalar_5);
    Some(2)
}

fn largest_feature(e: &Engine, t: u32) -> (f32, u32) {
    let mut best = x87_quiet(e.mem.f32(t + 0xe0));
    let mut index = 0;
    for (offset, feature) in FEATURES {
        let value = x87_quiet(e.mem.f32(t + offset));
        if best < value {
            best = value;
            index = feature;
        }
    }
    (best, index)
}

const FEATURES: [(u32, u32); 14] = [
    (0xe0, 0),
    (0xe4, 1),
    (0xe8, 2),
    (0xf0, 4),
    (0xf4, 5),
    (0xf8, 6),
    (0x100, 8),
    (0x104, 9),
    (0x108, 10),
    (0x110, 12),
    (0x114, 13),
    (0x118, 14),
    (0x120, 16),
    (0x124, 17),
];

const SMALL_NEGATIVE: u32 = 0x010d_5368;

const SMALL_POSITIVE: u32 = 0x0107_18c0;

pub(super) fn feature_byte(mask: u32, flags: u32) -> u8 {
    (((mask & 7) << 4) | ((flags >> 0x1c) & 8)).to_le_bytes()[0]
}

pub(super) fn has_entry(e: &Engine, manifold: u32, first: u8, second: u8) -> bool {
    let mut index = i32::from(e.mem.u8(manifold + 0x21)) - 1;
    while index >= 0 {
        let entry = manifold + index as u32 * 4;
        if e.mem.u8(entry) == first && e.mem.u8(entry + 1) == second {
            return true;
        }
        index -= 1;
    }
    false
}

pub(super) fn rows_times_columns(e: &Engine, matrix: u32, v: Vec4) -> Vec4 {
    let (r0, r1, r2) = (
        load_vec(e, matrix),
        load_vec(e, matrix + 0x10),
        load_vec(e, matrix + 0x20),
    );
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let column_x = movlhps(low, r2);
    let column_y = shufps(movhlps(column_x, low), r2, 0xd4);
    let column_z = shufps(high, r2, 0xe4);
    let part_y = mul(splat(v, 1), column_y);
    let part_x = mul(splat(v, 0), column_x);
    let part_z = mul(column_z, splat(v, 2));
    add_lanes(add_lanes(part_y, part_x), part_z)
}

// Typed from 00db0ec0
pub fn check_intersection(e: &mut Engine, this: Ptr, tolerance: Ptr) -> u32 {
    let (t, tolerance) = (this.addr(), tolerance.addr());
    e.with_stack(0x110, |e, frame| {
        check_intersection_frame(e, frame.addr(), t, tolerance)
    })
}

// Typed from 00db15a0
pub fn is_valid_edge_edge(e: &mut Engine, this: Ptr, valid: Ptr, info: Ptr) -> Ptr {
    let (t, info) = (this.addr(), info.addr());
    let ok = e.with_stack(0x60, |e, frame| {
        is_valid_edge_edge_frame(e, frame.addr(), t, info)
    });
    e.mem.set_u8(valid.addr(), u8::from(ok));
    valid
}

// Typed from 00db1990
pub fn add_additional_edge_helper(
    e: &mut Engine,
    this: Ptr,
    manifold: Ptr,
    entry: Ptr,
    threshold: f32,
) {
    let (t, manifold, entry) = (this.addr(), manifold.addr(), entry.addr());
    e.with_stack(0x60, |e, frame| {
        add_additional_edge_helper_frame(e, frame.addr(), t, manifold, entry, threshold)
    });
}

// Typed from 00db1ed0
pub fn find_closest_point(e: &mut Engine, this: Ptr, manifold: Ptr, codes: Ptr, out: Ptr) -> u32 {
    let (t, manifold, codes, out) = (this.addr(), manifold.addr(), codes.addr(), out.addr());
    for _ in 0..8 {
        let (best, index) = largest_feature(e, t);
        let limit = x87_quiet(e.mem.f32(t + 0x128));
        let feature = if best < limit { 18 } else { index };
        let outcome = if feature <= 2 {
            closest_on_first_box(e, t, manifold, codes, out, feature)
        } else if feature <= 6 {
            closest_on_second_box(e, t, manifold, codes, out, feature)
        } else {
            closest_between_edges(e, t, manifold, codes, out, feature)
        };
        if let Some(result) = outcome {
            return result;
        }
        let used = x87_quiet_bits(e.mem.u32(USED_UP));
        e.mem.set_u32(t + 0xe0 + feature * 4, used);
    }
    0
}

// Typed from 00db2750
pub fn calculate_closest_point(e: &mut Engine, this: Ptr, result: Ptr, out: Ptr) -> Ptr {
    let (t, result, out_record) = (this.addr(), result.addr(), out.addr());
    e.with_stack(0xc0, |e, frame| {
        let f = frame.addr();
        e.mem.set_u8(result, 0);
        typed_call!(
            FAMILY,
            0x00db_0920,
            crate::havok::data_containers::hkpboxboxmanifold_clear_offset(e, Ptr::new(f + 0x80))
        );
        e.mem.set_u16(f + 0xe, 0);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_0940, crate::havok::group_index_helpers::support_93_builds_the_packed_product_contact::builds_the_packed_product(e,crate::word_as(Ptr::<()>::new(t))));
        if typed_call!(
            FAMILY,
            0x00db_0ec0,
            crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::check_intersection(
                e,
                this,
                Ptr::<()>::new(t + 0x80)
            )
        ) != 0
        {
            return;
        }
        let found = typed_call!(
            FAMILY,
            0x00db_1ed0,
            crate::havok::box_contacts::hkpboxboxcollisiondetection_box_axes::find_closest_point(
                e,
                this,
                Ptr::<()>::new(f + 0x80),
                Ptr::<()>::new(f + 0xc),
                Ptr::<()>::new(f + 0x10)
            )
        );
        if found != 2 {
            e.mem.set_u8(result, 0);
            return;
        }
        let kind = e.mem.u32(f + 0x48) as i32;
        let code = e.mem.u8(f + 0xc);
        e.mem.set_u8(result, 1);
        let (point, normal) = if kind <= 2 {
            let vector = load_vec(e, f + 0x20);
            let scalar_1 = load_f32(e, f + 0x40);
            let scalar_2 = -scalar_1;
            store_f32(e, f + 0xc, scalar_2);
            let point = transform_point(e, e.mem.u32(t + 0x18), vector);
            let negated = movss(e, f + 0xc);
            let axis = load_vec(e, (u32::from(code) << 4).wrapping_add(e.mem.u32(t + 0x14)));
            (point, mul(splat(negated, 0), axis))
        } else if kind <= 6 {
            let vector = load_vec(e, f + 0x10);
            let scalar_3 = load_f32(e, f + 0x40);
            let scalar_4 = -scalar_3;
            store_f32(e, f + 0xc, scalar_4);
            let point = transform_point(e, e.mem.u32(t + 0x14), vector);
            let negated = movss(e, f + 0xc);
            let axis = load_vec(
                e,
                (u32::from(code).wrapping_sub(4) << 4).wrapping_add(e.mem.u32(t + 0x18)),
            );
            (point, mul(splat(negated, 0), axis))
        } else {
            let matrix = e.mem.u32(t + 0x14);
            let vector = load_vec(e, f + 0x10);
            let point = transform_point(e, matrix, vector);
            let edge = load_vec(e, f + 0x30);
            (point, transform_direction(e, matrix, edge))
        };
        let scalar_5 = load_f32(e, f + 0x44);
        let mut normal = normal;
        normal[3] = f32::from_bits(x87_store32(scalar_5));
        let mut point = point;
        if code > 2 {
            let scalar_6 = -scalar_5;
            store_f32(e, f + 0xc, scalar_6);
            point = add_lanes(mul(splat(movss(e, f + 0xc), 0), normal), point);
        }
        store_vec(e, out_record + 0x10, normal);
        store_vec(e, out_record, point);
        store_f32(e, out_record + 0x1c, scalar_5);
    });
    Ptr::new(result)
}
