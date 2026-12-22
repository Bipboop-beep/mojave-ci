use crate::crt::low_word;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::types::NiTMap;
use engine_core::x87::x87_step;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `NiTMapItem<unsigned int, VertexDist>` (Xbox PDB), 0x14 bytes. The
    /// `VertexDist` value (12 bytes) is kept as its three words, the
    /// fields of the struct being unknown.
    pub struct VertexDistMapItem: 0x14 {
        /// `m_pkNext` (Xbox PDB).
        0x00 m_pkNext: u32,
        /// `m_key` (Xbox PDB).
        0x04 m_key: u32,
        /// First word of `m_val` (Xbox PDB).
        0x08 m_val_word_0: u32,
        /// Second word of `m_val`.
        0x0C m_val_word_1: u32,
        /// Third word of `m_val`.
        0x10 m_val_word_2: u32,
    }
}

// ---------------------------------------------------------------------
// Constants of the exe's data read by the code (value in the exe).
// ---------------------------------------------------------------------

/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `FLT_MAX` (`float`), `0x7f7fffff`.
const FLOAT_MAX: u32 = 0x0101_6970;

// ---------------------------------------------------------------------
// Segment against rectangle.
// ---------------------------------------------------------------------

fn copy_words(e: &mut Engine, dst: u32, src: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(src + 4 * i);
        e.mem.set_u32(dst + 4 * i, word);
    }
}

/// Builds `NiPoint3(x, y, z)` through the game's constructor in `scratch`
/// (12 bytes) and copies the three words it returns to `dst`.
fn store_point(e: &mut Engine, scratch: u32, dst: u32, x: f32, y: f32, z: f32) {
    let built = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, scratch, x, y, z)
    );
    copy_words(e, dst, built, 3);
}

/// Records an intersection point (`z` is 0) in the first free one of the
/// two result points.
fn record_hit(e: &mut Engine, scratch: u32, slots: [u32; 2], hits: &mut usize, x: f32, y: f32) {
    store_point(e, scratch, slots[*hits], x, y, 0.0);
    *hits += 1;
}

// Typed from 004b1e80
/// Clips the segment `from` to `to` against the integer rectangle `rect` and stores one
/// intersection point in `out`.
pub fn fn_004b1e80(e: &mut Engine, rect: Ptr, from: Ptr, to: Ptr, out: Ptr) -> bool {
    // The game's locals: two points, a scratch point and three vectors.
    let scratch = e.mem.alloc(0x60);
    let found = segment_against_rect(e, scratch, rect, from, to, out);
    e.mem.free(scratch);
    found
}

fn segment_against_rect(
    e: &mut Engine,
    scratch: u32,
    rect: Ptr,
    from: Ptr,
    to: Ptr,
    out: Ptr,
) -> bool {
    let x_min = e.mem.i32(rect.addr());
    let y_max = e.mem.i32(rect.addr() + 4);
    let x_max = e.mem.i32(rect.addr() + 8);
    let y_min = e.mem.i32(rect.addr() + 0xc);
    if x_min >= x_max || y_max <= y_min {
        return false;
    }
    let (x_min_f, y_max_f, x_max_f, y_min_f) =
        (x_min as f64, y_max as f64, x_max as f64, y_min as f64);
    let x1 = e.mem.f32(from.addr()) as f64;
    let y1 = e.mem.f32(from.addr() + 4) as f64;
    let x2 = e.mem.f32(to.addr()) as f64;
    let y2 = e.mem.f32(to.addr() + 4) as f64;

    // Both ends beside the same edge: no intersection.
    if (x1 < x_min_f && x2 < x_min_f)
        || (y1 < y_min_f && y2 < y_min_f)
        || (x1 > x_max_f && x2 > x_max_f)
        || (y1 > y_max_f && y2 > y_max_f)
    {
        return false;
    }
    // Both ends strictly inside: nothing to clip.
    let strictly_inside = |x: f64, y: f64| x > x_min_f && x < x_max_f && y > y_min_f && y < y_max_f;
    if strictly_inside(x1, y1) && strictly_inside(x2, y2) {
        return false;
    }

    let (x_equal, y_equal) = (x1 == x2, y1 == y2);
    if x_equal && y_equal {
        // A single point.
        if x1 <= x_max_f && x1 >= x_min_f && y1 <= y_max_f && y1 >= y_min_f {
            copy_words(e, out.addr(), from.addr(), 3);
            return true;
        }
        return false;
    }
    if x_equal {
        // Vertical.
        if x1 <= x_max_f && x1 >= x_min_f {
            let y = if y2 < y1 { y_max } else { y_min };
            store_point(e, scratch, out.addr(), to_float(x1), y as f32, 0.0);
            return true;
        }
        return false;
    }
    if y_equal {
        // Horizontal.
        if y1 <= y_max_f && y1 >= y_min_f {
            let x = if x2 < x1 { x_max } else { x_min };
            store_point(e, scratch, out.addr(), x as f32, to_float(y1), 0.0);
            return true;
        }
        return false;
    }

    // The general case: the line through the segment against the edges.
    let (first_hit, second_hit, rest) = (scratch, scratch + 0xc, scratch + 0x18);
    let slots = [first_hit, second_hit];
    let float_max: f32 = e.global(FLOAT_MAX);
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, first_hit, float_max, float_max, float_max)
    );
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, second_hit, float_max, float_max, float_max)
    );
    let slope = ((x87_step(y2) - y1) / (x87_step(x2) - x1)).single();
    let intercept = (x87_step(y2) - x87_step(x2) * slope as f64).single();
    let (m, b) = (slope as f64, intercept as f64);
    let mut hits = 0;
    // Left edge.
    let y_left = f64::from((x87_step(x_min_f) * m + b).single());
    if hits < 2 && y_left <= y_max_f && y_left >= y_min_f {
        record_hit(e, rest, slots, &mut hits, x_min as f32, to_float(y_left));
    }
    // Top edge.
    let x_top = f64::from(((x87_step(y_max_f) - b) / m).single());
    if hits < 2 && x_top <= x_max_f && x_top >= x_min_f {
        record_hit(e, rest, slots, &mut hits, to_float(x_top), y_max as f32);
    }
    // Right edge.
    let y_right = f64::from((x87_step(x_max_f) * m + b).single());
    if hits < 2 && y_right <= y_max_f && y_right >= y_min_f {
        record_hit(e, rest, slots, &mut hits, x_max as f32, to_float(y_right));
    }
    // Bottom edge.
    let x_bottom = f64::from(((x87_step(y_min_f) - b) / m).single());
    if hits < 2 && x_bottom <= x_max_f && x_bottom >= x_min_f {
        record_hit(e, rest, slots, &mut hits, to_float(x_bottom), y_min as f32);
    }
    if hits == 0 {
        return false;
    }
    if hits != 2 {
        copy_words(e, out.addr(), first_hit, 3);
        return true;
    }
    let from_not_strictly_inside = x1 <= x_min_f || x1 >= x_max_f || y1 <= y_min_f || y1 >= y_max_f;
    let chosen = if from_not_strictly_inside {
        let to_first = e.mem.alloc(12);
        let to_second = e.mem.alloc(12);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(first_hit),
                crate::word_as(to_first),
                crate::word_as(from)
            )
        );
        let distance_first = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(to_first))
        )
        .into_ret()
        .f64();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(second_hit),
                crate::word_as(to_second),
                crate::word_as(from)
            )
        );
        let distance_second = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(to_second))
        )
        .into_ret()
        .f64();
        e.mem.free(to_first);
        e.mem.free(to_second);
        if distance_second <= distance_first {
            second_hit
        } else {
            first_hit
        }
    } else {
        let vectors = e.mem.alloc(0x24);
        let (along_segment, to_first, sum) = (vectors, vectors + 0xc, vectors + 0x18);
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(to),
                crate::word_as(along_segment),
                crate::word_as(from)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(first_hit),
                crate::word_as(to_first),
                crate::word_as(from)
            )
        );
        e.mem.set_f32(along_segment + 8, 0.0);
        e.mem.set_f32(to_first + 8, 0.0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(along_segment))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(to_first))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(along_segment),
                crate::word_as(sum),
                crate::word_as(to_first)
            )
        );
        let length = typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(sum))
        )
        .into_ret()
        .f64();
        e.mem.free(vectors);
        let one: f64 = e.global(ONE);
        if length <= one {
            second_hit
        } else {
            first_hit
        }
    };
    copy_words(e, out.addr(), chosen, 3);
    true
}

// Typed from 004b9a20
/// `SetAt` of the map: looks in the bucket of `key` for the item with that key.
pub fn fn_004b9a20(
    e: &mut Engine,
    this: Ptr<NiTMap>,
    key: u32,
    word_0: u32,
    word_1: u32,
    word_2: u32,
) {
    let bucket = e.vcall(this.addr(), 4, &args![key]).u32();
    let table = e.get(this, NiTMap::m_ppkHashTable);
    let mut item = e.mem.u32(table.wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let it = Ptr::<VertexDistMapItem>::new(item);
        let item_key = e.get(it, VertexDistMapItem::m_key);
        if e.vcall(this.addr(), 8, &args![key, item_key]).bool() {
            e.set(it, VertexDistMapItem::m_val_word_0, word_0);
            e.set(it, VertexDistMapItem::m_val_word_1, word_1);
            e.set(it, VertexDistMapItem::m_val_word_2, word_2);
            return;
        }
        item = e.get(it, VertexDistMapItem::m_pkNext);
    }
    let new_item = e.vcall(this.addr(), 0x14, &[]).u32();
    e.vcall(
        this.addr(),
        0xc,
        &args![new_item, key, word_0, word_1, word_2],
    );
    let table = e.get(this, NiTMap::m_ppkHashTable);
    let slot = table.wrapping_add(bucket.wrapping_mul(4));
    let first = e.mem.u32(slot);
    let new_ptr = Ptr::<VertexDistMapItem>::new(new_item);
    e.set(new_ptr, VertexDistMapItem::m_pkNext, first);
    e.mem.set_u32(slot, new_item);
    let count = e.get(this, NiTMap::m_uiCount);
    e.set(this, NiTMap::m_uiCount, count.wrapping_add(1));
}

// Typed from 004b9bf0
/// The iteration step of the map.
pub fn fn_004b9bf0(e: &mut Engine, this: Ptr<NiTMap>, iterator: Ptr, key_out: Ptr, value_out: Ptr) {
    let item = e.mem.u32(iterator.addr());
    let it = Ptr::<VertexDistMapItem>::new(item);
    let key = e.get(it, VertexDistMapItem::m_key);
    e.mem.set_u32(key_out.addr(), key);
    let words = [
        e.get(it, VertexDistMapItem::m_val_word_0),
        e.get(it, VertexDistMapItem::m_val_word_1),
        e.get(it, VertexDistMapItem::m_val_word_2),
    ];
    for (i, word) in words.into_iter().enumerate() {
        e.mem
            .set_u32(value_out.addr().wrapping_add(4 * low_word(i as u64)), word);
    }
    let next = e.get(it, VertexDistMapItem::m_pkNext);
    if next != 0 {
        e.mem.set_u32(iterator.addr(), next);
        return;
    }
    let bucket = e.vcall(this.addr(), 4, &args![key]).u32();
    let mut index = bucket.wrapping_add(1);
    while index < e.get(this, NiTMap::m_uiHashSize) {
        let table = e.get(this, NiTMap::m_ppkHashTable);
        let head = e.mem.u32(table.wrapping_add(index.wrapping_mul(4)));
        if head != 0 {
            e.mem.set_u32(iterator.addr(), head);
            return;
        }
        index = index.wrapping_add(1);
    }
    e.mem.set_u32(iterator.addr(), 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004b_1e80, fn_004b1e80(Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x004b_9a20, fn_004b9a20(Ptr<NiTMap>, u32, u32, u32, u32)),
        entry!(0x004b_9bf0, fn_004b9bf0(Ptr<NiTMap>, Ptr, Ptr, Ptr)),
    ]
}
