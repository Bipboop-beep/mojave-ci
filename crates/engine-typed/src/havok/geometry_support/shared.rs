use crate::havok::FAMILY;
use engine_core::prelude::*;
type Vec4 = [f32; 4];
type V = Vec4;
pub(super) fn chain_root_value(e: &Engine, node: u32) -> u32 {
    let mut root = node;
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            break;
        }
        root = parent;
    }
    e.mem.u32(root.wrapping_add(0x1c))
}
pub(super) fn heap_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router.wrapping_add(0x10))
}
pub(super) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}
pub(super) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
pub(super) fn maxps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] > source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
pub(super) fn minps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| {
        if dest[lane] < source[lane] {
            dest[lane]
        } else {
            source[lane]
        }
    })
}
pub(super) fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
pub(super) fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}
pub(super) fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
pub(super) fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}
pub(super) fn mul4_sse(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::mulps(a, b)
}
pub(super) fn sub4_sse(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::subps(a, b)
}
pub(super) fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
pub(super) fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
pub(super) fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
pub(super) fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
pub(super) fn store_array_vtables(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x010e_90e8);
    e.mem.set_u32(this.wrapping_add(8), 0x010e_90dc);
    e.mem.set_u32(this.wrapping_add(0xc), 0x010e_90c8);
    e.mem.set_u32(this.wrapping_add(0x10), 0x010e_90bc);
    e.mem.set_u32(this.wrapping_add(0x14), 0x010e_90b0);
}
pub(super) fn load_vec_at(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
pub(super) fn all_accept(
    e: &mut Engine,
    out: u32,
    list: (u32, i32),
    interface_offset: u32,
    slot: u32,
    words: &[u32],
) {
    let (array_address, count) = list;
    let last = words.last().copied().unwrap_or(0);
    let mut index = count.wrapping_sub(1);
    let mut accepted = true;
    while index >= 0 {
        let array = e.mem.u32(array_address);
        let object = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        let answer = e.with_stack(4, |e, answer_slot| {
            e.mem.set_u32(answer_slot.addr(), last);
            let mut call_words = vec![answer_slot.addr()];
            call_words.extend_from_slice(words);
            let at = e
                .vcall(object.wrapping_add(interface_offset), slot, &call_words)
                .u32();
            e.mem.u8(at)
        });
        if answer == 0 {
            accepted = false;
            break;
        }
        index -= 1;
    }
    e.mem.set_u8(out, u8::from(accepted));
}
pub(super) fn get(e: &Engine, p: u32) -> V {
    [0, 4, 8, 12].map(|i| e.mem.f32(p + i))
}
pub(super) fn put(e: &mut Engine, p: u32, v: V) {
    for (i, x) in v.into_iter().enumerate() {
        e.mem
            .set_f32(p + 4 * u32::try_from(i).expect("bounded index"), x);
    }
}
pub(super) fn store_vec_at(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.iter().enumerate() {
        e.mem.set_f32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *part,
        );
    }
}
pub(super) fn router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}
pub(super) fn rotate_by_columns(rows: [Vec4; 3], v: Vec4) -> Vec4 {
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let column_x = movlhps(low, rows[2]);
    let moved = movhlps(column_x, low);
    let column_y = shufps(moved, rows[2], 0xd4);
    let column_z = shufps(high, rows[2], 0xe4);
    let by_y = mul4(splat(v, 1), column_y);
    let by_x = mul4(splat(v, 0), column_x);
    let by_z = mul4(splat(v, 2), column_z);
    add4(add4(by_y, by_x), by_z)
}
pub(super) fn splat(v: Vec4, lane: usize) -> Vec4 {
    [v[lane]; 4]
}
pub(super) fn xor_mask(e: &Engine, v: Vec4, mask: u32) -> Vec4 {
    let mut result = v;
    for (lane, value) in result.iter_mut().enumerate() {
        *value = f32::from_bits(
            value.to_bits()
                ^ e.mem
                    .u32(mask + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
    }
    result
}
pub(super) fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
pub(super) fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
pub(super) fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
pub(super) fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
pub(super) fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
pub(super) fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
pub(super) fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
pub(super) fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
pub(super) fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
