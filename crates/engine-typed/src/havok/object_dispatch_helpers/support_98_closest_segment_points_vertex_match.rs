use engine_core::prelude::*;
const ONES: u32 = 0x010e_c7f0;

pub(in crate::havok) fn gather_sums(rows: [Vec4; 4]) -> Vec4 {
    let [r0, r1, r2, r3] = rows;
    let high_a = shufps(r0, r1, 0xee);
    let high_b = shufps(r2, r3, 0xee);
    let high = shufps(high_a, high_b, 0x88);
    let low_a = shufps(r0, r1, 0x44);
    let low_b = shufps(r2, r3, 0x44);
    let odd = shufps(low_a, low_b, 0xdd);
    let even = shufps(low_a, low_b, 0x88);
    addps(high, addps(odd, even))
}

fn vertex_offsets(e: &Engine, record: u32) -> [u32; 4] {
    std::array::from_fn(|i| {
        u32::from(
            e.mem
                .u8(record + 4 + u32::try_from(i).expect("index fits in a game word")),
        )
    })
}

use crate::havok::geometry_support::wavelet_analysis::addps;

type Vec4 = [f32; 4];

use crate::havok::counted_block_helpers::support_97_the_loop_walk_finds_what_the_recursive_walk_finds_numeric::cmpltps;

use crate::havok::object_dispatch_helpers::support_98_a_segment_entry_that_passes_writes_its_output_record_dispatch::divss;

use crate::havok::geometry_support::shared::load_vec_at as load_vec;

use crate::havok::geometry_support::corner_weights::movmskps;

use crate::havok::geometry_support::shared::mulps;

use crate::havok::geometry_support::corner_weights::shufps;

use crate::havok::geometry_support::shared::store_vec_at as store_vec;

use crate::havok::geometry_support::corner_weights::subps;

use crate::havok::geometry_support::corner_weights::subss;

fn table_word(e: &Engine, record: u32, count: u32, at: u32) -> u16 {
    let index = u32::from(e.mem.u8(at)) >> 3;
    e.mem.u16(record + 4 + count.wrapping_mul(8) + index)
}

// Typed from 00dad340
pub fn closest_segment_points(e: &mut Engine, eax: u32, ecx: u32, out: u32) -> u32 {
    let base = eax;
    let [o0, o1, o2, o3] = vertex_offsets(e, ecx);
    let p3 = load_vec(e, o3.wrapping_add(base));
    let p1 = load_vec(e, o1.wrapping_add(base));
    let p2 = load_vec(e, o2.wrapping_add(base));
    let p0 = load_vec(e, o0.wrapping_add(base));
    let d10 = subps(p1, p0);
    let d13 = subps(p1, p3);
    let d02 = subps(p0, p2);
    let d32 = subps(p3, p2);
    let bc = shufps(d32, d32, 0xc9);
    let a = shufps(d10, d10, 0xd2);
    let f = shufps(d32, d32, 0xd2);
    let g = shufps(d10, d10, 0xc9);
    let normal = subps(mulps(g, f), mulps(a, bc));
    let n_yzx = shufps(normal, normal, 0xc9);
    let n_zxy = shufps(normal, normal, 0xd2);
    let m2 = subps(mulps(n_zxy, g), mulps(n_yzx, a));
    let m0 = subps(mulps(n_zxy, bc), mulps(n_yzx, f));
    let extra = load_vec(e, base.wrapping_add(0x100));
    store_vec(e, out + 0x20, extra);
    let rows = [
        mulps(m0, d02),
        mulps(m2, d02),
        mulps(m0, d13),
        mulps(m2, d13),
    ];
    let sums = gather_sums(rows);
    let mask = movmskps(cmpltps(sums, [0.0; 4]));
    if mask != 3 && mask != 0xc {
        return 1;
    }
    let first = load_vec(e, o0.wrapping_add(base));
    let z = shufps(sums, sums, 0xaa);
    let along = divss(sums, subss(sums, z));
    let t = shufps(along, along, 0);
    let ones = load_vec(e, ONES);
    let q0 = addps(
        mulps(subps(ones, t), first),
        mulps(load_vec(e, o1.wrapping_add(base)), t),
    );
    let y = shufps(sums, sums, 0x55);
    let w = shufps(sums, sums, 0xff);
    store_vec(e, out, q0);
    let across = divss(y, subss(y, w));
    let second = load_vec(e, o2.wrapping_add(base));
    let u = shufps(across, across, 0);
    let q1 = addps(
        mulps(subps(load_vec(e, ONES), u), second),
        mulps(load_vec(e, o3.wrapping_add(base)), u),
    );
    store_vec(e, out + 0x10, subps(q0, q1));
    0
}

// Typed from 00dad4d0
pub fn match_vertex_key(e: &mut Engine, record: u32, key: u32) -> bool {
    let count = u32::from(e.mem.u8(record + 2));
    let key_a = e.mem.u8(key + 8);
    let key_b = e.mem.u8(key + 9);
    if count != 0 {
        let mut index = 0u32;
        let mut entry = record + 4;
        loop {
            let mut matched = e.mem.u8(entry) == key_a && e.mem.u8(entry + 1) == key_b;
            if matched {
                let words = u32::from(key_a) + u32::from(key_b);
                matched = e.mem.u16(key) == table_word(e, record, count, entry + 4)
                    && e.mem.u16(key + 2) == table_word(e, record, count, entry + 5);
                if matched && words > 2 {
                    matched = e.mem.u16(key + 4) == table_word(e, record, count, entry + 6);
                }
                if matched && words > 3 {
                    matched = e.mem.u16(key + 6) == table_word(e, record, count, entry + 7);
                }
            }
            if matched {
                if index != 0 {
                    let slot = record + index * 8;
                    let first = e.mem.u32(record + 4);
                    let moved = e.mem.u32(slot + 4);
                    let moved_second = e.mem.u32(slot + 8);
                    e.mem.set_u32(slot + 4, first);
                    let second = e.mem.u32(record + 8);
                    e.mem.set_u32(slot + 8, second);
                    e.mem.set_u32(record + 4, moved);
                    e.mem.set_u32(record + 8, moved_second);
                }
                return true;
            }
            index += 1;
            entry += 8;
            if index >= u32::from(e.mem.u8(record + 2)) {
                break;
            }
        }
    }
    let count = u32::from(e.mem.u8(record + 2));
    if (key_a != 1 && key_b != 1) || count == 0 {
        return false;
    }
    let mut entry = record + 4;
    for _ in 0..count {
        let mut hit = false;
        if key_a == 1 && e.mem.u8(entry) == 1 {
            hit = table_word(e, record, count, entry + 4) == e.mem.u16(key);
        }
        if !hit && key_b == 1 && e.mem.u8(entry + 1) == 1 {
            let skip = u32::from(e.mem.u8(entry));
            let indexed = table_word(e, record, count, entry + skip + 4);
            hit = indexed == e.mem.u16(key + 2 * u32::from(key_a));
        }
        if hit {
            e.mem.set_u8(entry + 1, 0);
            e.mem.set_u8(entry, 0);
            return false;
        }
        entry += 8;
    }
    false
}
