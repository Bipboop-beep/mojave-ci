use super::shared::fcom_status;
use super::shared::load_vec_at as load_vec;
use super::shared::rounded;
use super::shared::store_float;
use engine_core::prelude::*;
use engine_core::x87::fistp_chop;
use engine_core::x87::x87_step;
const NIBBLE_SCALE: u32 = 0x010a_5798;

fn nibble(product: f64) -> u8 {
    7u8.wrapping_sub(fistp_chop(product).to_le_bytes()[0])
}

const ABSOLUTE_MASK: u32 = 0x0101_7d10;

const ROOT_ARGUMENT: u32 = 0x0101_1590;

const ROOT_FACTOR: u32 = 0x010e_c930;

const STATIC_FLAG: u32 = 0x0126_ef8c;

const STATIC_SCALE: u32 = 0x0126_ef88;

pub(in crate::havok) fn andps(dest: Vec4, source: Vec4) -> Vec4 {
    let (d, s) = (lane_bits(dest), lane_bits(source));
    from_lane_bits(std::array::from_fn(|lane| d[lane] & s[lane]))
}

type Vec4 = [f32; 4];

pub(in crate::havok) fn from_lane_bits(bits: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(bits[lane]))
}

fn lane_bits(v: Vec4) -> [u32; 4] {
    std::array::from_fn(|lane| v[lane].to_bits())
}

// Typed from 00e520b0
pub fn pack_nibbles(e: &mut Engine, values: u32, out: u32) {
    let scale = e.mem.f64(NIBBLE_SCALE);
    let mut nibbles = [0u8; 4];
    for (index, slot) in nibbles.iter_mut().enumerate() {
        let bits = e
            .mem
            .u32(values.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")));
        let product = if index < 3 {
            rounded((x87_step(x87_load32(bits)) * scale).value())
        } else {
            rounded((x87_step(scale) * x87_m32(bits)).value())
        };
        *slot = nibble(product);
    }
    e.mem.set_u8(out, nibbles[1].wrapping_shl(4) | nibbles[0]);
    e.mem
        .set_u8(out.wrapping_add(1), nibbles[3].wrapping_shl(4) | nibbles[2]);
}

// Typed from 00e52190
pub fn pack_quaternion(e: &mut Engine, quaternion: u32, out: u32) {
    if e.mem.u32(STATIC_FLAG) & 1 == 0 {
        let argument = e.mem.f64(ROOT_ARGUMENT);
        let flag = e.mem.u32(STATIC_FLAG);
        e.mem.set_u32(STATIC_FLAG, flag | 1);
        let root = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6040, crate::crt::math::ci_sqrt(e,argument); registers argument).f64();
        let stored = x87_load32(store_float(root));
        let scale = rounded((x87_step(stored) * e.mem.f64(ROOT_FACTOR)).value());
        e.mem.set_u32(STATIC_SCALE, store_float(scale));
    }
    let absolute = andps(load_vec(e, quaternion), load_vec(e, ABSOLUTE_MASK));
    let lane = |index: usize| x87_load32(absolute[index].to_bits());
    // FCOMPP and `TEST AH, 5` / `JP`: the later lane replaces the best only when it is larger.
    let larger = |best: f64, candidate: f64| (fcom_status(best, candidate) & 0x05) == 0x01;
    let mut best = 0usize;
    if larger(lane(0), lane(1)) {
        best = 1;
    }
    if larger(lane(best), lane(2)) {
        best = 2;
    }
    if larger(lane(best), lane(3)) {
        best = 3;
    }
    let scale = x87_load32(e.mem.u32(STATIC_SCALE));
    let component = |e: &Engine, index: usize| {
        e.mem.u32(
            quaternion.wrapping_add(4 * u32::try_from(index).expect("index fits in a game word")),
        )
    };
    let mut other = usize::from(best == 0);
    let first = rounded((x87_step(x87_load32(component(e, other))) * scale).value());
    let first_byte = (fistp_chop(first).to_le_bytes()[0]).wrapping_add(0x3f);
    other += 1;
    other += usize::from(other == best);
    let second = rounded((x87_step(x87_load32(component(e, other))) * scale).value());
    let second_byte = (fistp_chop(second).to_le_bytes()[0]).wrapping_add(0x3f);
    other += 1;
    other += usize::from(other == best);
    let third = rounded((x87_step(scale) * x87_m32(component(e, other))).value());
    let third_byte = (fistp_chop(third).to_le_bytes()[0]).wrapping_add(0x3f);
    let index_byte = best.to_le_bytes()[0];
    e.mem.set_u8(out, index_byte.wrapping_shl(7) | first_byte);
    e.mem.set_u8(
        out.wrapping_add(1),
        (index_byte & 0xfe).wrapping_shl(6) | second_byte,
    );
    e.mem.set_u8(out.wrapping_add(2), third_byte);
    // FLDZ and FCOMP with the largest lane: set bit 7 only for a strictly negative lane.
    let negative = (fcom_status(0.0, x87_m32(component(e, best))) & 0x41) == 0;
    let sign = if negative { 0x80 } else { 0 };
    e.mem.set_u8(out.wrapping_add(2), sign | third_byte);
}
