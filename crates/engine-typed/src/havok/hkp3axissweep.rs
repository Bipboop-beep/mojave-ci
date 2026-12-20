//! The three-axis sweep broad phase (`hkp3AxisSweep`): its endpoint arrays' sorted insert and
//! removal, the markers of overlapping objects, the AABB cache and queries, ray and AABB casts,
//! batches of adds and removes, defragmentation and its destructor, with the small helpers they
//! share (the index range shifts, the array room and growth, the quantised endpoints and the
//! quick sorts).
//!
//! **Threads.** [`super::HAVOK`] is [`engine_core::typed::Threads::Both`]: the physics step's
//! broad phase runs on the main thread and on the Havok threads. **Floats.** The SSE steps keep
//! the exe's `f32` lane operations (`MINPS`/`MAXPS` keep the exe's operand choice, `RCPPS` goes
//! through [`engine_core::estimate::rcp`]); x87 sums and products round at the running thread's
//! precision through `engine_core::x87` (`x87_add`/`x87_sub`/`x87_mul`/`x87_div`, `x87_fistp32`).

use super::FAMILY;
use crate::havok::constraint_tools::hkpconstraintdrawer_link::copy_vector as copy_node;
use crate::havok::gsk_contacts::hkpgsk_dispatch::copy16 as copy_vec4;
use crate::havok::gsk_contacts::hkpgsk_dispatch::xorps as xor4;
use crate::image;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::Engine;

image! {
    /// `hkp3AxisSweep`, 0xe0 bytes: node and endpoint arrays, markers and the quantisation scale.
    pub struct Hkp3AxisSweep / Hkp3AxisSweepImage: 0xe0 {
        0x0 reserved_0: [u8; 160],
        0xa0 nodes: u32,
        0xa4 node_count: i32,
        0xa8 node_capacity: u32,
        0xac x_endpoints: u32,
        0xb0 x_count: i32,
        0xb4 x_capacity: u32,
        0xb8 y_endpoints: u32,
        0xbc y_count: i32,
        0xc0 y_capacity: u32,
        0xc4 z_endpoints: u32,
        0xc8 z_count: i32,
        0xcc z_capacity: u32,
        0xd0 marker_count: i32,
        0xd4 marker_bits: i32,
        0xd8 markers: u32,
        0xdc exponent_offset: f32,
    }
}

image! {
    /// One sweep node, 0x10 bytes: its minimum and maximum quantised Y, Z and X and its handle.
    pub struct HkpBpNode / HkpBpNodeImage: 0x10 {
        0x00 min_y: u16,
        0x02 min_z: u16,
        0x04 max_y: u16,
        0x06 max_z: u16,
        0x08 min_x: u16,
        0x0a max_x: u16,
        0x0c handle: u32,
    }
}

fn lane_greater(a: i16, b: i16) -> i16 {
    if a > b {
        -1
    } else {
        0
    }
}

const OFFSET_LOW: u32 = 0x40;

const SCALE: u32 = 0x60;

const SCALE_FLOAT: u32 = 0x010c_d5b0;

const SIGN_MASK: u32 = 0x010c_44d0;

fn add4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::addps(a, b)
}

fn load_mask(e: &Engine, addr: u32) -> [u32; 4] {
    [
        e.mem.u32(addr),
        e.mem.u32(addr + 4),
        e.mem.u32(addr + 8),
        e.mem.u32(addr + 12),
    ]
}

fn load_vec4(e: &Engine, addr: u32) -> Vec4 {
    [
        e.mem.f32(addr),
        e.mem.f32(addr + 4),
        e.mem.f32(addr + 8),
        e.mem.f32(addr + 12),
    ]
}

fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::mulps(a, b)
}

fn refined_reciprocal(e: &Engine, scale: u32) -> Vec4 {
    let mut x = load_vec4(e, scale);
    x[3] = e.mem.f32(ONES + 12);
    let r = x.map(rcp_estimate);
    let rx = mul4(r, x);
    sub4(add4(r, r), mul4(rx, r))
}

fn store_vec4(e: &mut Engine, addr: u32, v: Vec4) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(i).expect("index fits in a game word"),
            *lane,
        );
    }
}

const ONES: u32 = 0x010c_7170;

type Vec4 = [f32; 4];

fn rcp_estimate(x: f32) -> f32 {
    engine_core::estimate::rcp(x)
}

fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::subps(a, b)
}

const OFFSET_HIGH: u32 = 0x50;

const OFFSET_HIGH_32: u32 = 0x80;

const OFFSET_LOW_32: u32 = 0x70;

const SCALE_32: u32 = 0x90;

const INVERSE_SCALE_FLOAT: u32 = 0x010c_d5b4;

const WORLD_MAX: u32 = 0x30;

const WORLD_MIN: u32 = 0x20;

const ZERO_FLOAT: u32 = 0x0101_1d78;

fn x87_inverse(divisor: f32) -> f32 {
    f32::from_bits(x87_store32(x87_div(1.0, x87_load32(divisor.to_bits()))))
}

fn x87_inverse_m32(divisor: f32) -> f32 {
    f32::from_bits(x87_store32(x87_div(1.0, x87_m32(divisor.to_bits()))))
}

fn x87_fild64_div_m32(value: i64, divisor: f32) -> f32 {
    if divisor.is_nan() {
        #[allow(clippy::cast_precision_loss)]
        return f32::from_bits(x87_store32(x87_div(
            value as f64,
            x87_m32(divisor.to_bits()),
        )));
    }
    f32::from_bits(
        engine_core::x87::x87_fdiv(
            engine_core::units::crt::cvt::fild64(value),
            X87Ext::load32(divisor.to_bits()),
        )
        .store32(),
    )
}

const AXIS_ARRAYS: [u32; 3] = [0xac, 0xb8, 0xc4];

const AXIS_NODE_FIELDS: [[u32; 2]; 3] = [[8, 10], [0, 4], [2, 6]];

fn push_handle_pair(e: &mut Engine, pairs: u32, first: u32, second: u32) {
    array_make_room(e, pairs, 8);
    let size = e.mem.u32(pairs + 4);
    let slot = e.mem.u32(pairs) + size * 8;
    e.mem.set_u32(pairs + 4, size + 1);
    let first_handle = e.mem.u32(first + 0xc);
    e.mem.set_u32(slot, first_handle);
    let second_handle = e.mem.u32(second + 0xc);
    e.mem.set_u32(slot + 4, second_handle);
}

fn array_make_room(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let heap = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

fn remove_swap_u16(e: &mut Engine, marker: u32, value: u16) {
    let size = e.mem.i32(marker + 8);
    let data = e.mem.u32(marker + 4);
    let mut found = -1i32;
    let mut i = 0i32;
    while i < size {
        if e.mem.u16(data + 2 * i as u32) == value {
            found = i;
            break;
        }
        i += 1;
    }
    let new_size = size.wrapping_sub(1);
    e.mem.set_i32(marker + 8, new_size);
    if new_size != found {
        let data = e.mem.u32(marker + 4);
        let last = e
            .mem
            .u16(data.wrapping_add((new_size as u32).wrapping_mul(2)));
        e.mem
            .set_u16(data.wrapping_add((found as u32).wrapping_mul(2)), last);
    }
}

fn array_reserve_at_least(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let new_capacity = if wanted < doubled { doubled } else { wanted };
        let heap = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                new_capacity,
                element_size as i32
            )
        );
    }
}

fn copy_endpoint(e: &mut Engine, from: u32, to: u32) {
    let word = e.mem.u32(from);
    e.mem.set_u32(to, word);
}

const NODE_FIELD_TABLE: u32 = 0x011b_37a4;

fn push_pair(e: &mut Engine, pairs: u32, first: u32, second: u32) {
    array_make_room(e, pairs, 8);
    let size = e.mem.u32(pairs + 4);
    let slot = e.mem.u32(pairs) + size * 8;
    e.mem.set_u32(slot, first);
    e.mem.set_u32(slot + 4, second);
    e.mem.set_u32(pairs + 4, size + 1);
}

fn records_overlap(e: &Engine, first: u32, second: u32) -> bool {
    let high_low = e.mem.u32(first + 4).wrapping_sub(e.mem.u32(second));
    let low_high = e.mem.u32(second + 4).wrapping_sub(e.mem.u32(first));
    (high_low | low_high) & 0x8000_8000 == 0
}

const NOT_OWNED: u32 = 0x8000_0000;

const VTABLE: u32 = 0x010c_d5cc;

fn push_word(e: &mut Engine, array: u32, value: u32) {
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    if slot != 0 {
        e.mem.set_u32(slot, value);
    }
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn search_exponent_offset(e: &mut Engine, me: u32) -> f32 {
    let mut upper: f32 = x87_quiet(e.global(ELEVEN_FLOAT));
    let mut lower: f32 = x87_quiet(e.global(TEN_FLOAT));
    let unit: f32 = e.global(UNIT_FLOAT);
    store_vec4(e, me + SCALE, [unit; 4]);
    let scale = load_vec4(e, me + SCALE);
    let limit = load_vec4(e, QUANTISE_MAX);
    let add_lanes = load_vec4(e, QUANTISE_ADD);
    let half: f64 = x87_load64(e.global::<u64>(HALF_DOUBLE));
    for _ in 0..23 {
        let middle = x87_store32(x87_mul(
            x87_add(x87_load32(upper.to_bits()), x87_m32(lower.to_bits())),
            half,
        ));
        let shifted = f32::from_bits(x87_store32(x87_add(x87_load32(middle), 1.0)));
        let value = add4(
            maxps(
                minps(mul4(add4([shifted; 4], [0.0; 4]), scale), limit),
                [0.0; 4],
            ),
            add_lanes,
        );
        if u16::from_le_bytes(
            ((value[0].to_bits() >> 7) | 1).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ) >= 0xc
        {
            upper = f32::from_bits(middle);
        } else {
            lower = f32::from_bits(middle);
        }
    }
    let eleven: f64 = f64::from_bits(e.global::<u64>(ELEVEN_DOUBLE));
    f32::from_bits(x87_store32(x87_sub(
        x87_mul(
            x87_add(x87_load32(upper.to_bits()), x87_m32(lower.to_bits())),
            half,
        ),
        eleven,
    )))
}

const ELEVEN_DOUBLE: u32 = 0x0103_5718;

const ELEVEN_FLOAT: u32 = 0x0105_0cb0;

const HALF_DOUBLE: u32 = 0x0101_1588;

const QUANTISE_ADD: u32 = 0x011b_3770;

const QUANTISE_MAX: u32 = 0x011b_3790;

const TEN_FLOAT: u32 = 0x0101_7b78;

const UNIT_FLOAT: u32 = 0x0101_2068;

pub(in crate::havok) fn maxps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] > b[i] { a[i] } else { b[i] })
}

pub(in crate::havok) fn minps(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| if a[i] < b[i] { a[i] } else { b[i] })
}

// Typed from 00d10b30
pub fn new_node_raises_the_indices_above_its_endpoints(
    e: &mut Engine,
    _unused_1: u32,
    nodes: u32,
    count: u32,
    new_node: u32,
) {
    let field = |e: &Engine, off: u32| e.mem.u16(new_node + off) as i16;
    let low = [
        field(e, 0).wrapping_sub(1),
        field(e, 2).wrapping_sub(1),
        field(e, 0).wrapping_sub(1),
        field(e, 2).wrapping_sub(1),
    ];
    let high = [
        field(e, 4).wrapping_sub(2),
        field(e, 6).wrapping_sub(2),
        field(e, 4).wrapping_sub(2),
        field(e, 6).wrapping_sub(2),
    ];
    let x_low = field(e, 8).wrapping_sub(1);
    let x_high = field(e, 10).wrapping_sub(2);
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node < end {
        for lane in 0..4u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, low[lane as usize])
                .wrapping_add(lane_greater(a, high[lane as usize]));
            e.mem.set_u16(node + 2 * lane, a.wrapping_sub(step) as u16);
        }
        for lane in 4..6u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, x_low).wrapping_add(lane_greater(a, x_high));
            e.mem.set_u16(node + 2 * lane, a.wrapping_sub(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10c40
pub fn indices_above_a_limit_move_by_delta(
    e: &mut Engine,
    nodes: u32,
    count: u32,
    delta: i32,
    limits: u32,
) {
    let x_limit = (e.mem.u16(limits) as i16).wrapping_sub(1);
    let y_limit = (e.mem.u16(limits + 4) as i16).wrapping_sub(1);
    let z_limit = (e.mem.u16(limits + 8) as i16).wrapping_sub(1);
    let delta = i16::from_le_bytes((delta).to_le_bytes()[..2].try_into().unwrap());
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node < end {
        let thresholds = [y_limit, z_limit, y_limit, z_limit, x_limit, x_limit];
        for (lane, limit) in thresholds.iter().enumerate() {
            let at = node + 2 * u32::try_from(lane).expect("index fits in a game word");
            let a = e.mem.u16(at) as i16;
            let step = lane_greater(a, *limit) & delta;
            e.mem.set_u16(at, a.wrapping_add(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10d10
pub fn removed_node_lowers_the_indices_above_its_endpoints(
    e: &mut Engine,
    _unused_1: u32,
    nodes: u32,
    count: u32,
    removed: u32,
) {
    let field = |e: &Engine, off: u32| e.mem.u16(removed + off) as i16;
    let first = [field(e, 0), field(e, 2), field(e, 0), field(e, 2)];
    let second = [field(e, 4), field(e, 6), field(e, 4), field(e, 6)];
    let x_first = field(e, 8);
    let x_second = field(e, 10);
    let end = nodes.wrapping_add(count << 4);
    let mut node = nodes;
    while node != end {
        for lane in 0..4u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, first[lane as usize])
                .wrapping_add(lane_greater(a, second[lane as usize]));
            e.mem.set_u16(node + 2 * lane, a.wrapping_add(step) as u16);
        }
        for lane in 4..6u32 {
            let a = e.mem.u16(node + 2 * lane) as i16;
            let step = lane_greater(a, x_first).wrapping_add(lane_greater(a, x_second));
            e.mem.set_u16(node + 2 * lane, a.wrapping_add(step) as u16);
        }
        node = node.wrapping_add(16);
    }
}

// Typed from 00d10e10
pub fn get_extents(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, low: u32, high: u32) {
    let sign = load_mask(e, SIGN_MASK);
    let offset = load_vec4(e, this.addr() + OFFSET_LOW);
    store_vec4(e, low, xor4(offset, sign));
    let inverse = refined_reciprocal(e, this.addr() + SCALE);
    store_vec4(e, high, inverse);
    let scale: f32 = e.global(SCALE_FLOAT);
    let scaled = mul4([scale; 4], inverse);
    store_vec4(e, high, scaled);
    let low_now = load_vec4(e, low);
    store_vec4(e, high, add4(low_now, scaled));
}

// Typed from 00d10ea0
pub fn hkp_bp_axis_find(e: &mut Engine, _unused_1: u32, begin: u32, end: u32, value: u16) -> u32 {
    let mut begin = begin;
    let mut end = end;
    let mut span = end.wrapping_sub(begin);
    while (span & 0xffff_fffc) as i32 > 0x40 {
        let middle = begin.wrapping_add((((span as i32) >> 3) * 4) as u32);
        if e.mem.u16(middle) < value {
            begin = middle;
        } else {
            end = middle;
        }
        span = end.wrapping_sub(begin);
    }
    while e.mem.u16(begin) < value {
        begin += 4;
    }
    begin
}

// Typed from 00d10f00
pub fn shift_broad_phase(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    amount: u32,
    result: u32,
    third: u32,
) {
    let me = this.addr();
    let sign = load_mask(e, SIGN_MASK);
    let negated = xor4(load_vec4(e, amount), sign);
    let applied = e.with_stack(0x20, |e, block| {
        let negated_at = block.addr();
        let applied_at = block.addr() + 0x10;
        store_vec4(e, negated_at, negated);
        e.vcall(me, 0x50, &args![negated_at, applied_at, third]);
        load_vec4(e, applied_at)
    });
    let low = add4(load_vec4(e, me + OFFSET_LOW), applied);
    store_vec4(e, me + OFFSET_LOW, low);
    let inverse = refined_reciprocal(e, me + SCALE);
    let low_now = load_vec4(e, me + OFFSET_LOW);
    store_vec4(e, me + OFFSET_HIGH, add4(inverse, low_now));
    let low_32 = add4(load_vec4(e, me + OFFSET_LOW_32), applied);
    store_vec4(e, me + OFFSET_LOW_32, low_32);
    let inverse_32 = refined_reciprocal(e, me + SCALE_32);
    let low_32_now = load_vec4(e, me + OFFSET_LOW_32);
    store_vec4(e, me + OFFSET_HIGH_32, add4(inverse_32, low_32_now));
    store_vec4(e, result, xor4(applied, sign));
}

// Typed from 00d11020
pub fn set_32_bit_offset_and_scale(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    offset_low: u32,
    offset_high: u32,
    scale: u32,
) {
    let me = this.addr();
    let world_min = load_vec4(e, me + WORLD_MIN);
    copy_vec4(e, offset_low, me + OFFSET_LOW_32);
    copy_vec4(e, offset_high, me + OFFSET_HIGH_32);
    copy_vec4(e, scale, me + SCALE_32);
    let extent = sub4(load_vec4(e, me + WORLD_MAX), world_min);
    let low = load_vec4(e, offset_low);
    copy_vec4(e, offset_low, me + OFFSET_LOW);
    let inverse_scale: f32 = e.global(INVERSE_SCALE_FLOAT);
    store_vec4(
        e,
        me + OFFSET_HIGH,
        add4(mul4([inverse_scale; 4], extent), low),
    );
    let scale_float: f32 = e.global(SCALE_FLOAT);
    let zero: f32 = e.global(ZERO_FLOAT);
    let inverse = [
        x87_inverse(extent[0]),
        x87_inverse(extent[1]),
        x87_inverse_m32(extent[2]),
        zero,
    ];
    store_vec4(e, me + SCALE, mul4(inverse, [scale_float; 4]));
    // The last lane of the three vectors is cleared.
    for base in [SCALE, OFFSET_LOW, OFFSET_HIGH] {
        e.mem.set_u32(me + base + 12, 0);
    }
}

// Typed from 00d11790
pub fn fix_deterministic_order_after_node_id_was_decreased(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    node: u32,
) {
    let me = this.addr();
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let node_ptr = nodes + node * 16;
    for (axis, array) in AXIS_ARRAYS.iter().enumerate() {
        for field in AXIS_NODE_FIELDS[axis] {
            let endpoints = e.mem.u32(me + array);
            let mut index = e.mem.u16(node_ptr + field) as u32;
            let mut at = endpoints + index * 4;
            if e.mem.u16(at) == e.mem.u16(at - 4) {
                loop {
                    let before = e.mem.u16(at - 2) as u32;
                    if before <= node {
                        break;
                    }
                    let moved = e.mem.u32(at - 4);
                    e.mem.set_u32(at, moved);
                    e.mem.set_u16(
                        nodes + before * 16 + field,
                        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
                    );
                    index = index.wrapping_sub(1);
                    at -= 4;
                    if e.mem.u16(at) != e.mem.u16(at - 4) {
                        break;
                    }
                }
            }
            e.mem.set_u16(
                at + 2,
                u16::from_le_bytes([node.to_le_bytes()[0], node.to_le_bytes()[1]]),
            );
            e.mem.set_u16(
                node_ptr + field,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        }
    }
}

// Typed from 00d11960
pub fn two_elements_are_removed_from_an_array(e: &mut Engine, array: u32, first: u32, second: u32) {
    let data = e.mem.u32(array);
    let mut to = data.wrapping_add(first.wrapping_mul(4));
    let end = data.wrapping_add(second.wrapping_mul(4)).wrapping_sub(4);
    if to < end {
        let count = (end - to - 1) / 4 + 1;
        let mut from = to + 4;
        for _ in 0..count {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            from += 4;
            to += 4;
        }
    }
    let size = e.mem.i32(array + 4).wrapping_sub(2);
    let data_now = e.mem.u32(array);
    let top = data_now.wrapping_add((size as u32).wrapping_mul(4));
    e.mem.set_i32(array + 4, size);
    if to < top {
        let count = (top - to - 1) / 4 + 1;
        let mut from = to + 8;
        for _ in 0..count {
            let word = e.mem.u32(from);
            e.mem.set_u32(to, word);
            from += 4;
            to += 4;
        }
    }
}

// Typed from 00d11d00
pub fn ended_overlap_is_a_pair_or_leaves_the_marker(
    e: &mut Engine,
    markers: u32,
    first: u32,
    index: u16,
    second: u32,
    pairs: u32,
) {
    let second_handle = e.mem.u32(second + 0xc);
    if second_handle & 1 == 0 {
        push_handle_pair(e, pairs, first, second);
        return;
    }
    remove_swap_u16(e, (second_handle & 0xffff_fffe) + markers, index);
}

// Typed from 00d11da0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_bp_axis_insert(
    e: &mut Engine,
    this: u32,
    _unused_1: u32,
    node_id: u32,
    min_value: u16,
    max_value: u16,
    out_min: u32,
    out_max: u32,
) {
    let size = e.mem.i32(this + 4).wrapping_add(2);
    array_reserve_at_least(e, this, size, 4);
    let data = e.mem.u32(this);
    let mut at = data
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_sub(0xc);
    e.mem.set_i32(this + 4, size);
    copy_endpoint(e, at, at + 8);
    at = at.wrapping_sub(4);
    while max_value < e.mem.u16(at) {
        copy_endpoint(e, at, at + 8);
        at = at.wrapping_sub(4);
    }
    while max_value == e.mem.u16(at) && node_id < e.mem.u16(at + 2) as u32 {
        copy_endpoint(e, at, at + 8);
        at = at.wrapping_sub(4);
    }
    e.mem.set_u16(at + 8, max_value);
    e.mem.set_u16(
        at + 0xa,
        u16::from_le_bytes([node_id.to_le_bytes()[0], node_id.to_le_bytes()[1]]),
    );
    let data = e.mem.u32(this);
    e.mem.set_u16(
        out_max,
        u16::from_le_bytes(
            ((at.wrapping_sub(data) as i32 >> 2).wrapping_add(2)).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
    while min_value < e.mem.u16(at) {
        copy_endpoint(e, at, at + 4);
        at = at.wrapping_sub(4);
    }
    while min_value == e.mem.u16(at) && node_id < e.mem.u16(at + 2) as u32 {
        copy_endpoint(e, at, at + 4);
        at = at.wrapping_sub(4);
    }
    e.mem.set_u16(
        at + 6,
        u16::from_le_bytes([node_id.to_le_bytes()[0], node_id.to_le_bytes()[1]]),
    );
    e.mem.set_u16(at + 4, min_value);
    let data = e.mem.u32(this);
    e.mem.set_u16(
        out_min,
        u16::from_le_bytes(
            ((at.wrapping_sub(data) as i32 >> 2).wrapping_add(1)).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
}

// Typed from 00d11e80
pub fn hkp_bp_axis_insert_tail(
    e: &mut Engine,
    this: u32,
    nodes: u32,
    axis: u32,
    new_endpoints: u32,
    count: i32,
) -> i32 {
    let old_size = e.mem.i32(this + 4);
    let size = old_size.wrapping_add(count);
    array_reserve_at_least(e, this, size, 4);
    e.mem.set_i32(this + 4, size);
    let last_value = e.mem.u16(
        new_endpoints
            .wrapping_add((count as u32).wrapping_mul(4))
            .wrapping_sub(4),
    );
    let data = e.mem.u32(this);
    let mut to = data
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_sub(4);
    let mut from = data
        .wrapping_add((old_size as u32).wrapping_mul(4))
        .wrapping_sub(4);
    copy_endpoint(e, from, to);
    let update_node_field = |e: &mut Engine, from: u32, to: u32| {
        let flag = (e.mem.u16(from) & 1) as u32;
        let node = e.mem.u16(from + 2) as u32;
        let field = e
            .mem
            .u32(NODE_FIELD_TABLE + (flag + axis.wrapping_mul(2)) * 4);
        let data = e.mem.u32(this);
        e.mem.set_u16(
            nodes.wrapping_add(node << 4).wrapping_add(field),
            u16::from_le_bytes(
                (to.wrapping_sub(data) as i32 >> 2).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            ),
        );
    };
    update_node_field(e, from, to);
    from = from.wrapping_sub(4);
    to = to.wrapping_sub(4);
    while e.mem.u16(from) > last_value {
        copy_endpoint(e, from, to);
        update_node_field(e, from, to);
        from = from.wrapping_sub(4);
        to = to.wrapping_sub(4);
    }
    let data = e.mem.u32(this);
    (to.wrapping_sub(data) as i32 >> 2).wrapping_add(1)
}

// Typed from 00d138a0
pub fn collide_1_axis_one_list(e: &mut Engine, _unused_1: u32, list: u32, count: i32, pairs: u32) {
    let mut remaining = count.wrapping_sub(1);
    if remaining <= 0 {
        return;
    }
    let mut current = list;
    loop {
        let max_x = e.mem.u16(current + 0xa);
        let following = current.wrapping_add(0x10);
        let mut candidate = following;
        if e.mem.u16(current + 0x18) < max_x {
            loop {
                if records_overlap(e, current, candidate) && e.mem.u8(candidate + 0xc) & 1 == 0 {
                    let first = e.mem.u32(current + 0xc);
                    let second = e.mem.u32(candidate + 0xc);
                    push_pair(e, pairs, first, second);
                }
                let next_min = e.mem.u16(candidate + 0x18);
                candidate = candidate.wrapping_add(0x10);
                if next_min >= max_x {
                    break;
                }
            }
        }
        current = following;
        remaining -= 1;
        if remaining <= 0 {
            break;
        }
    }
}

// Typed from 00d13bd0
pub fn hkp_3_axis_sweep(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    world_min: u32,
    world_max: u32,
    marker_request: i32,
) -> Ptr<Hkp3AxisSweep> {
    let me = this.addr();
    let nodes_array = me + 0xa0;
    let x_array = me + AXIS_ARRAYS[0];
    let y_array = me + AXIS_ARRAYS[1];
    let z_array = me + AXIS_ARRAYS[2];
    typed_call!(
        FAMILY,
        0x00d9_7010,
        crate::havok::lifecycle::hkp3_axis_sweep_construct(e, Ptr::new(me))
    );
    e.mem.set_u32(me, VTABLE);
    copy_vec4(e, world_min, me + WORLD_MIN);
    copy_vec4(e, world_max, me + WORLD_MAX);
    for array in [nodes_array, x_array, y_array, z_array] {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
    }
    e.mem.set_u32(me + 0xd0, 0);
    e.mem.set_u32(me + 0xd4, 0);
    let mut requested = if marker_request == 0 {
        1
    } else {
        marker_request
    };
    let mut bits = -1i32;
    if requested > 0 {
        loop {
            requested >>= 1;
            bits += 1;
            if requested <= 0 {
                break;
            }
        }
    }
    array_reserve_at_least(e, nodes_array, 0xff, 0x10);
    let exponent_offset = search_exponent_offset(e, me);
    store_vec4(e, me + SCALE, [0.0; 4]);
    store_vec4(e, me + OFFSET_LOW, [0.0; 4]);
    store_vec4(e, me + OFFSET_HIGH, [0.0; 4]);
    e.mem.set_f32(me + 0xdc, exponent_offset);
    array_make_room(e, nodes_array, 0x10);
    let node_count = e.mem.u32(me + 0xa4);
    let sentinel = e.mem.u32(me + 0xa0).wrapping_add(node_count << 4);
    e.mem.set_u32(me + 0xa4, node_count.wrapping_add(1));
    e.mem.set_u16(sentinel + 2, 0);
    e.mem.set_u16(sentinel, 0);
    e.mem.set_u16(sentinel + 8, 0);
    e.mem.set_u32(sentinel + 0xc, 0);
    let marker_total = 1u32 << (bits as u32 & 31);
    array_reserve_at_least(
        e,
        x_array,
        marker_total.wrapping_mul(2).wrapping_add(0x1fe) as i32,
        4,
    );
    array_reserve_at_least(e, y_array, 0x200, 4);
    array_reserve_at_least(e, z_array, 0x200, 4);
    for array in [x_array, y_array, z_array] {
        push_word(e, array, 0);
    }
    e.mem.set_i32(me + 0xd4, bits);
    let marker_count = marker_total.wrapping_sub(1) as i32;
    e.mem.set_i32(me + 0xd0, marker_count);
    e.mem.set_u32(me + 0xd8, 0);
    if marker_count != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        let markers = typed_call!(
            FAMILY,
            0x00c8_5690,
            crate::havok::methods::hk_memory_router_easy_alloc(e, heap, (marker_count as u32) << 4)
        );
        e.mem.set_u32(me + 0xd8, markers);
    }
    if e.mem.i32(me + 0xd0) > 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let marker = e.mem.u32(me + 0xd8).wrapping_add(offset);
            e.mem.set_u32(marker + 4, 0);
            e.mem.set_u32(marker + 8, 0);
            e.mem.set_u32(marker + 0xc, NOT_OWNED);
            let node_id = e.mem.u16(me + 0xa4);
            let shift = 0x10u32.wrapping_sub(bits as u32) & 31;
            let value = u16::from_le_bytes(
                (index.wrapping_add(1).wrapping_shl(shift)).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            );
            e.mem.set_u16(marker, node_id);
            e.mem.set_u16(marker + 2, value);
            let endpoint = (node_id as u32) << 16 | value as u32;
            array_make_room(e, nodes_array, 0x10);
            let count = e.mem.u32(me + 0xa4);
            e.mem.set_u32(me + 0xa4, count.wrapping_add(1));
            let node = e.mem.u32(me + 0xa0).wrapping_add(count << 4);
            let x_index = e.mem.u16(me + 0xb0);
            e.mem.set_u16(node + 8, x_index);
            push_word(e, x_array, endpoint);
            let x_index = e.mem.u16(me + 0xb0);
            e.mem.set_u16(node + 0xa, x_index);
            push_word(e, x_array, endpoint | 1);
            e.mem.set_u32(node + 0xc, offset | 1);
            e.mem.set_u16(node + 2, 0);
            e.mem.set_u16(node, 0);
            e.mem.set_u16(node + 6, 1);
            e.mem.set_u16(node + 4, 1);
            index = index.wrapping_add(1);
            offset = offset.wrapping_add(0x10);
            if (index as i32) >= e.mem.i32(me + 0xd0) {
                break;
            }
        }
    }
    let first = e.mem.u32(me + 0xa0);
    copy_vec4(e, first, sentinel);
    let x_max = e.mem.u16(me + 0xb0);
    e.mem.set_u16(sentinel + 0xa, x_max);
    let y_max = e.mem.u16(me + 0xbc);
    e.mem.set_u16(sentinel + 4, y_max);
    let z_max = e.mem.u16(me + 0xc8);
    e.mem.set_u16(sentinel + 6, z_max);
    for array in [x_array, y_array, z_array] {
        push_word(e, array, 0xfffd);
    }
    this
}

// Typed from 00d19d10
pub fn index_of_the_smallest_of_three_floats(e: &mut Engine, values: u32, out: u32) -> u32 {
    let first = e.mem.f32(values);
    let second = e.mem.f32(values + 4);
    let third = e.mem.f32(values + 8);
    let (index, source) = if second > first {
        if third > first {
            (0, values)
        } else {
            (2, values + 8)
        }
    } else if third > second {
        (1, values + 4)
    } else {
        (2, values + 8)
    };
    let bits = x87_quiet_bits(e.mem.u32(source));
    e.mem.set_u32(out, bits);
    index
}

// Typed from 00d19fa0
pub fn quick_sort_recursive(e: &mut Engine, base: u32, lo: i32, hi: i32, comparator: u32) {
    visit_quick_sort_recursive(e, base, lo, hi, comparator)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_quick_sort_recursive(e: &mut Engine, base: u32, lo: i32, hi: i32, comparator: u32) {
    let at = |index: i32| base.wrapping_add((index as u32).wrapping_mul(4));
    let mut lo = lo;
    loop {
        let pivot = e.mem.u32(at(lo.wrapping_add(hi) >> 1));
        let pivot_value = u16::from_le_bytes([pivot.to_le_bytes()[0], pivot.to_le_bytes()[1]]);
        let pivot_id = (pivot >> 16) as u16;
        let mut i = lo;
        let mut j = hi;
        loop {
            loop {
                let value = e.mem.u16(at(i));
                if value > pivot_value || (value == pivot_value && e.mem.u16(at(i) + 2) >= pivot_id)
                {
                    break;
                }
                i = i.wrapping_add(1);
            }
            loop {
                let value = e.mem.u16(at(j));
                if !(pivot_value < value
                    || (pivot_value == value && pivot_id < e.mem.u16(at(j) + 2)))
                {
                    break;
                }
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let left = e.mem.u32(at(i));
                let right = e.mem.u32(at(j));
                e.mem.set_u32(at(j), left);
                e.mem.set_u32(at(i), right);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            typed_call!(
                FAMILY,
                0x00d1_9fa0,
                quick_sort_recursive(e, base, lo, j, comparator)
            );
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

// Typed from 00d1a220
pub fn value_only_sort_orders_endpoints_by_value(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    comparator: u32,
) {
    visit_value_only_sort_orders_endpoints_by_value(e, base, lo, hi, comparator)
}

#[allow(clippy::only_used_in_recursion)] // Forward the original argument to child nodes.
fn visit_value_only_sort_orders_endpoints_by_value(
    e: &mut Engine,
    base: u32,
    lo: i32,
    hi: i32,
    comparator: u32,
) {
    let at = |index: i32| base.wrapping_add((index as u32).wrapping_mul(4));
    let mut lo = lo;
    loop {
        let pivot = e.mem.u16(at(lo.wrapping_add(hi) >> 1));
        let mut i = lo;
        let mut j = hi;
        loop {
            while e.mem.u16(at(i)) < pivot {
                i = i.wrapping_add(1);
            }
            while pivot < e.mem.u16(at(j)) {
                j = j.wrapping_sub(1);
            }
            if j < i {
                break;
            }
            if j != i {
                let left = e.mem.u32(at(i));
                let right = e.mem.u32(at(j));
                e.mem.set_u32(at(j), left);
                e.mem.set_u32(at(i), right);
            }
            j = j.wrapping_sub(1);
            i = i.wrapping_add(1);
            if i > j {
                break;
            }
        }
        if lo < j {
            typed_call!(
                FAMILY,
                0x00d1_a220,
                value_only_sort_orders_endpoints_by_value(e, base, lo, j, comparator)
            );
        }
        if i >= hi {
            return;
        }
        lo = i;
    }
}

fn clear_bit(e: &mut Engine, bits: u32, value: u32) {
    let word = bits + (value >> 5) * 4;
    let v = e.mem.u32(word);
    e.mem.set_u32(word, v & !(1u32 << (value & 31)));
}

fn toggle_bit(e: &mut Engine, bits: u32, value: u32) {
    let word = bits + (value >> 5) * 4;
    let v = e.mem.u32(word);
    e.mem.set_u32(word, v ^ (1u32 << (value & 31)));
}

const QUANTISE_MAX_32: u32 = 0x011b_6d70;

const QUANTISE_MIN_32: u32 = 0x0126_7e30;

const AXIS_NAME: u32 = 0x0104_4b20;

const MARKERS_NAME: u32 = 0x010c_d5b8;

const NODES_NAME: u32 = 0x010c_d5c0;

type EndpointValues = [(u32, u32); 3];

fn move_object_endpoints(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    node_id: u32,
    values: &EndpointValues,
    enter_pairs: u32,
    exit_pairs: u32,
) {
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let markers = e.get(this, Hkp3AxisSweep::markers);
    for axis in 0..3 {
        let endpoints = e.mem.u32(this.addr() + AXIS_ARRAYS[axis]);
        let c = EndpointMove {
            nodes,
            endpoints,
            node_id,
            node: nodes + node_id * 16,
            markers,
            enter_pairs,
            exit_pairs,
            axis,
        };
        let (minimum, maximum) = values[axis];
        move_min_endpoint_down(e, &c, minimum);
        move_max_endpoint(e, &c, maximum);
        move_min_endpoint_up(e, &c, minimum);
    }
}

struct EndpointMove {
    nodes: u32,
    endpoints: u32,

    node_id: u32,
    node: u32,

    markers: u32,
    enter_pairs: u32,
    exit_pairs: u32,

    axis: usize,
}

fn move_max_endpoint(e: &mut Engine, c: &EndpointMove, value: u32) {
    let min_field = c.min_field();
    let max_field = c.max_field();
    let mut index = e.mem.u16(c.node + max_field) as u32;
    let mut at = c.endpoints + index * 4;
    let mut next = e.mem.u16(at + 4) as u32;
    while next < value {
        let other = c.nodes + (e.mem.u16(at + 6) as u32) * 16;
        copy_endpoint(e, at + 4, at);
        index = index.wrapping_add(1);
        if next & 1 == 0 {
            add_u16(e, other + min_field, -1);
            if overlaps_other_axes(e, c.axis, c.node, other) {
                notify_enter(e, c, other);
            }
        } else {
            add_u16(e, other + max_field, -1);
        }
        at += 4;
        next = e.mem.u16(at + 4) as u32;
    }
    while value == next {
        let after = e.mem.u16(at + 6) as u32;
        if !(after < c.node_id && after != 0) {
            break;
        }
        copy_endpoint(e, at + 4, at);
        add_u16(e, c.nodes + after * 16 + max_field, -1);
        next = e.mem.u16(at + 8) as u32;
        index = index.wrapping_add(1);
        at += 4;
    }
    let mut previous = e.mem.u16(at - 4) as u32;
    while value < previous {
        let other = c.nodes + (e.mem.u16(at - 2) as u32) * 16;
        copy_endpoint(e, at - 4, at);
        index = index.wrapping_sub(1);
        if previous & 1 == 0 {
            add_u16(e, other + min_field, 1);
            if overlaps_other_axes(e, c.axis, c.node, other) {
                notify_exit(e, c, other);
            }
        } else {
            add_u16(e, other + max_field, 1);
        }
        at -= 4;
        previous = e.mem.u16(at - 4) as u32;
    }
    while value == previous {
        let before = e.mem.u16(at - 2) as u32;
        if before <= c.node_id {
            break;
        }
        copy_endpoint(e, at - 4, at);
        add_u16(e, c.nodes + before * 16 + max_field, 1);
        index = index.wrapping_sub(1);
        at -= 4;
        previous = e.mem.u16(at - 4) as u32;
    }
    e.mem.set_u16(
        c.node + max_field,
        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at,
        u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at + 2,
        u16::from_le_bytes([c.node_id.to_le_bytes()[0], c.node_id.to_le_bytes()[1]]),
    );
}

fn move_min_endpoint_down(e: &mut Engine, c: &EndpointMove, value: u32) {
    let min_field = c.min_field();
    let max_field = c.max_field();
    let mut index = e.mem.u16(c.node + min_field) as u32;
    let mut at = c.endpoints + index * 4;
    let mut previous = e.mem.u16(at - 4) as u32;
    while value < previous {
        let other = c.nodes + (e.mem.u16(at - 2) as u32) * 16;
        copy_endpoint(e, at - 4, at);
        if previous & 1 == 0 {
            e.mem.set_u16(
                other + min_field,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
        } else {
            e.mem.set_u16(
                other + max_field,
                u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
            );
            if overlaps_other_axes(e, c.axis, c.node, other) {
                notify_enter(e, c, other);
            }
        }
        index = index.wrapping_sub(1);
        at -= 4;
        previous = e.mem.u16(at - 4) as u32;
    }
    while value == previous {
        let before = e.mem.u16(at - 2) as u32;
        if before <= c.node_id {
            break;
        }
        copy_endpoint(e, at - 4, at);
        e.mem.set_u16(
            c.nodes + before * 16 + min_field,
            u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
        );
        index = index.wrapping_sub(1);
        at -= 4;
        previous = e.mem.u16(at - 4) as u32;
    }
    e.mem.set_u16(
        at,
        u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at + 2,
        u16::from_le_bytes([c.node_id.to_le_bytes()[0], c.node_id.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        c.node + min_field,
        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
    );
}

fn move_min_endpoint_up(e: &mut Engine, c: &EndpointMove, value: u32) {
    let min_field = c.min_field();
    let max_field = c.max_field();
    let mut index = e.mem.u16(c.node + min_field) as u32;
    let mut at = c.endpoints + index * 4;
    let mut next = e.mem.u16(at + 4) as u32;
    while next < value {
        let other = c.nodes + (e.mem.u16(at + 6) as u32) * 16;
        copy_endpoint(e, at + 4, at);
        index = index.wrapping_add(1);
        if next & 1 == 0 {
            add_u16(e, other + min_field, -1);
        } else {
            add_u16(e, other + max_field, -1);
            if overlaps_other_axes(e, c.axis, c.node, other) {
                notify_exit(e, c, other);
            }
        }
        at += 4;
        next = e.mem.u16(at + 4) as u32;
    }
    while value == next {
        let after = e.mem.u16(at + 6) as u32;
        if c.node_id <= after {
            break;
        }
        copy_endpoint(e, at + 4, at);
        add_u16(e, c.nodes + after * 16 + min_field, -1);
        index = index.wrapping_add(1);
        at += 4;
        next = e.mem.u16(at + 4) as u32;
    }
    e.mem.set_u16(
        c.node + min_field,
        u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at,
        u16::from_le_bytes([value.to_le_bytes()[0], value.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        at + 2,
        u16::from_le_bytes([c.node_id.to_le_bytes()[0], c.node_id.to_le_bytes()[1]]),
    );
}

fn add_u16(e: &mut Engine, address: u32, delta: i16) {
    let v = e.mem.u16(address);
    e.mem.set_u16(
        address,
        v.wrapping_add(u16::from_le_bytes([
            delta.to_le_bytes()[0],
            delta.to_le_bytes()[1],
        ])),
    );
}

fn notify_enter(e: &mut Engine, c: &EndpointMove, other: u32) {
    if c.axis == 0 {
        typed_call!(
            FAMILY,
            0x00d1_1c60,
            crate::havok::entity_simulation::hkp3axissweep_update_offset(
                e,
                c.markers,
                c.node,
                u16::from_le_bytes([c.node_id.to_le_bytes()[0], c.node_id.to_le_bytes()[1]]),
                other,
                c.enter_pairs
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00d1_1bc0,
            crate::havok::entity_simulation::hkp3axissweep_update_in_order(
                e,
                c.node,
                other,
                c.enter_pairs
            )
        );
    }
}

fn notify_exit(e: &mut Engine, c: &EndpointMove, other: u32) {
    if c.axis == 0 {
        typed_call!(
            FAMILY,
            0x00d1_1d00,
            crate::havok::hkp3axissweep::ended_overlap_is_a_pair_or_leaves_the_marker(
                e,
                c.markers,
                c.node,
                u16::from_le_bytes([c.node_id.to_le_bytes()[0], c.node_id.to_le_bytes()[1]]),
                other,
                c.exit_pairs
            )
        );
    } else {
        typed_call!(
            FAMILY,
            0x00d1_1c10,
            crate::havok::entity_simulation::hkp3axissweep_update_in_order_2(
                e,
                c.node,
                other,
                c.exit_pairs
            )
        );
    }
}

fn overlaps_other_axes(e: &Engine, axis: usize, moving: u32, other: u32) -> bool {
    if axis == 0 {
        let high_other = e.mem.u32(other + 4).wrapping_sub(e.mem.u32(moving));
        let high_moving = e.mem.u32(moving + 4).wrapping_sub(e.mem.u32(other));
        return (high_other | high_moving) & 0x8000_8000 == 0;
    }

    let pairs: [[u32; 2]; 2] = if axis == 1 {
        [[2, 6], [8, 10]]
    } else {
        [[8, 10], [0, 4]]
    };
    let mut bits = 0u16;
    for [min_field, max_field] in pairs {
        bits |= e
            .mem
            .u16(other + max_field)
            .wrapping_sub(e.mem.u16(moving + min_field));
        bits |= e
            .mem
            .u16(moving + max_field)
            .wrapping_sub(e.mem.u16(other + min_field));
    }
    bits & 0x8000 == 0
}

fn collide_pair(e: &mut Engine, markers: u32, mode: i32, pairs: u32, object: u32, other: u32) {
    let other_handle = e.mem.u32(other + 0xc);
    if other_handle & 1 == 0 {
        let object_handle = e.mem.u32(object + 0xc);
        push_pair(e, pairs, object_handle, other_handle);
        return;
    }
    if mode == 1 {
        return;
    }
    let id = u16::from_le_bytes(
        (e.mem.u32(e.mem.u32(object + 0xc))).to_le_bytes()[..2]
            .try_into()
            .unwrap(),
    );
    let marker = (other_handle & 0xffff_fffe).wrapping_add(markers);
    if mode == 0 {
        marker_overlap_add(e, marker, id);
    } else {
        remove_swap_u16(e, marker, id);
    }
}

fn marker_overlap_add(e: &mut Engine, marker: u32, id: u16) {
    let overlap = marker + 4;
    array_make_room(e, overlap, 2);
    let size = e.mem.u32(overlap + 4);
    let slot = e.mem.u32(overlap).wrapping_add(size.wrapping_mul(2));
    e.mem.set_u16(slot, id);
    e.mem.set_u32(overlap + 4, size.wrapping_add(1));
}

fn alloc_node_bits(e: &mut Engine, node_count: i32, logical_shift: bool) -> StackBlock {
    let words = if logical_shift {
        ((node_count as u32) >> 5).wrapping_add(8) as i32
    } else {
        (node_count >> 5).wrapping_add(8)
    };
    stack_alloc(e, words.wrapping_mul(4), 2)
}

fn for_each_marked_node(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    bits: u32,
    mut visit: impl FnMut(&mut Engine, u32),
) {
    let mut cursor = e.get(this, Hkp3AxisSweep::nodes);
    let words = (e.get(this, Hkp3AxisSweep::node_count) >> 5) as u32;
    let end = bits.wrapping_add(words.wrapping_mul(4)).wrapping_add(4);
    let mut at = bits;
    while at < end {
        let mut word = e.mem.u32(at);
        let mut other = cursor;
        while word != 0 {
            if word & 0xff == 0 {
                other = other.wrapping_add(0x80);
                word >>= 8;
                continue;
            }
            if word & 1 != 0 {
                visit(e, other);
            }
            other = other.wrapping_add(0x10);
            word >>= 1;
        }
        cursor = cursor.wrapping_add(0x200);
        at = at.wrapping_add(4);
    }
}

fn stack_free(e: &mut Engine, block: &StackBlock, shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if (block.capacity as i32) >= 0 {
        let allocator = e.mem.u32(router + 0xc);
        e.vcall(
            allocator,
            0x10,
            &args![block.data, (block.capacity & CAPACITY_MASK) << shift],
        );
    }
}

struct StackBlock {
    data: u32,
    capacity: u32,
}

fn stack_alloc(e: &mut Engine, bytes: i32, shift: u32) -> StackBlock {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if bytes == 0 {
        return StackBlock {
            data: 0,
            capacity: NOT_OWNED,
        };
    }
    let allocator = e.mem.u32(router + 0xc);
    let (data, granted) = e.with_stack(4, |e, size_cell| {
        e.mem.set_i32(size_cell.addr(), bytes);
        let data = e.vcall(allocator, 0xc, &args![size_cell.addr()]).u32();
        (data, e.mem.i32(size_cell.addr()))
    });
    let rounding = if shift == 0 {
        0
    } else {
        (granted >> 31) & ((1 << shift) - 1)
    };
    let elements = granted.wrapping_add(rounding) >> shift;
    StackBlock {
        data,
        capacity: if elements == 0 {
            NOT_OWNED
        } else {
            elements as u32
        },
    }
}

fn for_each_node_in_box(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    bits: u32,
    low: u32,
    high: u32,
    mut visit: impl FnMut(&mut Engine, u32, u32),
) {
    for_each_marked_node(e, this, bits, |e, node| {
        let differences =
            high.wrapping_sub(e.mem.u32(node)) | e.mem.u32(node + 4).wrapping_sub(low);
        if differences & 0x8000_8000 != 0 {
            return;
        }
        let handle = e.mem.u32(node + 0xc);
        if handle & 1 == 0 {
            visit(e, node, handle);
        }
    });
}

fn mark_nodes_in_box(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, aabb: u32, bits: u32) -> (u32, u32) {
    let me = this.addr();
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let mut blocks = count >> 7;
    let mut at = bits;
    while blocks >= 0 {
        for i in 0..4 {
            e.mem.set_u32(at + 4 * i, 0);
        }
        at = at.wrapping_add(16);
        blocks -= 1;
    }
    let low = quantise_corner(e, me, aabb, OFFSET_LOW);
    let high = quantise_corner(e, me, aabb + 0x10, OFFSET_HIGH);
    let min_values = [0, 1, 2].map(|lane: usize| low[lane] & 0xfffe);
    let max_values = [0, 1, 2].map(|lane: usize| (high[lane] & 0xffff) | 1);
    let (min_x, min_y, min_z) = (min_values[0], min_values[1], min_values[2]);
    let (max_x, max_y, max_z) = (max_values[0], max_values[1], max_values[2]);
    let mut cursor = e.get(this, Hkp3AxisSweep::x_endpoints).wrapping_add(4);
    if e.get(this, Hkp3AxisSweep::marker_count) != 0 {
        let shift = 0x10u32.wrapping_sub(e.get(this, Hkp3AxisSweep::marker_bits) as u32) & 31;
        let index = (min_x as i32) >> shift;
        if index > 0 {
            let marker = e
                .get(this, Hkp3AxisSweep::markers)
                .wrapping_add((index as u32) << 4)
                .wrapping_sub(0x10);
            let marker_node = e.mem.u16(marker) as u32;
            toggle_bit(e, bits, marker_node);
            let mut left = e.mem.i32(marker + 8).wrapping_sub(1);
            let mut overlap = e.mem.u32(marker + 4);
            while left >= 0 {
                let other = e.mem.u16(overlap) as u32;
                overlap = overlap.wrapping_add(2);
                toggle_bit(e, bits, other);
                left -= 1;
            }
            let x = e.get(this, Hkp3AxisSweep::x_endpoints);
            let node = e
                .get(this, Hkp3AxisSweep::nodes)
                .wrapping_add((e.mem.u16(marker) as u32) << 4);
            let mut from = x + (e.mem.u16(node + 8) as u32) * 4 + 4;
            let to = x + (e.mem.u16(node + 0xa) as u32) * 4;
            while from < to {
                if e.mem.u8(from) & 1 == 0 {
                    clear_bit(e, bits, e.mem.u16(from + 2) as u32);
                }
                from += 4;
            }
            let x = e.get(this, Hkp3AxisSweep::x_endpoints);
            cursor = x + (e.mem.u16(node + 8) as u32) * 4 + 4;
        }
    }
    while (e.mem.u16(cursor) as u32) < min_x {
        toggle_bit(e, bits, e.mem.u16(cursor + 2) as u32);
        cursor += 4;
    }
    while (e.mem.u16(cursor) as u32) < max_x {
        if e.mem.u16(cursor) & 1 == 0 {
            toggle_bit(e, bits, e.mem.u16(cursor + 2) as u32);
        }
        cursor += 4;
    }
    let mut indices = [0u16; 4];
    for (slot, (array, min_value, max_value)) in [
        (AXIS_ARRAYS[1], min_y, max_y),
        (AXIS_ARRAYS[2], min_z, max_z),
    ]
    .into_iter()
    .enumerate()
    {
        let axis = me + array;
        let data = e.mem.u32(axis);
        let end = data
            .wrapping_add((e.mem.u32(axis + 4)).wrapping_mul(4))
            .wrapping_sub(8);
        let first = typed_call!(
            FAMILY,
            0x00d1_0ea0,
            crate::havok::hkp3axissweep::hkp_bp_axis_find(
                e,
                axis,
                data + 4,
                end,
                u16::from_le_bytes([min_value.to_le_bytes()[0], min_value.to_le_bytes()[1]])
            )
        );
        indices[slot] = u16::from_le_bytes(
            (first.wrapping_sub(data) as i32 >> 2).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        );
        let last = typed_call!(
            FAMILY,
            0x00d1_0ea0,
            crate::havok::hkp3axissweep::hkp_bp_axis_find(
                e,
                axis,
                data + 4,
                end,
                u16::from_le_bytes([max_value.to_le_bytes()[0], max_value.to_le_bytes()[1]])
            )
        );
        indices[2 + slot] = u16::from_le_bytes(
            (last.wrapping_sub(4).wrapping_sub(data) as i32 >> 2).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        );
    }
    let low = indices[0] as u32 | (indices[1] as u32) << 16;
    let high = indices[2] as u32 | (indices[3] as u32) << 16;
    (low, high)
}

fn quantise_corner(e: &Engine, this: u32, corner: u32, offset: u32) -> [u32; 4] {
    quantise_vec(e, this, load_vec4(e, corner), offset)
}

fn quantise_corner_first(e: &Engine, this: u32, corner: u32, offset: u32) -> [u32; 4] {
    let limit = load_vec4(e, QUANTISE_MAX);
    let add_lanes = load_vec4(e, QUANTISE_ADD);
    let scale = load_vec4(e, this + SCALE);
    let sum = add4(load_vec4(e, corner), load_vec4(e, this + offset));
    let value = add4(maxps(minps(mul4(sum, scale), limit), [0.0; 4]), add_lanes);
    value.map(|lane| lane.to_bits() >> 7)
}

fn quantise_vec(e: &Engine, this: u32, corner: Vec4, offset: u32) -> [u32; 4] {
    let limit = load_vec4(e, QUANTISE_MAX);
    let add_lanes = load_vec4(e, QUANTISE_ADD);
    let scale = load_vec4(e, this + SCALE);
    let sum = add4(load_vec4(e, this + offset), corner);
    let value = add4(maxps(minps(mul4(sum, scale), limit), [0.0; 4]), add_lanes);
    value.map(|lane| lane.to_bits() >> 7)
}

const NEG_TWO_FLOAT: u32 = 0x0104_a494;

const TINY_DOUBLE: u32 = 0x010c_9300;

const TWO_FLOAT: u32 = 0x0101_62c0;

fn collect_fraction(e: &mut Engine, collector: u32, handle: u32, second: u32, best: &mut f32) {
    let returned = crate::native::to_float(e.vcall(collector, 4, &args![handle, second]).st0);
    if returned <= *best || returned.is_nan() || best.is_nan() {
        *best = returned;
    }
}

fn pick_smallest(values: [f32; 3]) -> usize {
    if values[1] > values[0] {
        if values[2] > values[0] {
            0
        } else {
            2
        }
    } else if values[2] > values[1] {
        1
    } else {
        2
    }
}

fn xor_byte(e: &mut Engine, bytes: u32, id: u32, mask: u8) {
    let at = bytes.wrapping_add(id);
    let value = e.mem.u8(at);
    e.mem.set_u8(at, value ^ mask);
}

fn release_array(e: &mut Engine, heap: u32, array: u32, shift: u32) {
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            heap,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << shift],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}

const RUNNING_MAX_START: u32 = 0x0104_e148;

const RUNNING_MIN_START: u32 = 0x0104_da48;

fn release_stack_array(e: &mut Engine, array: u32, shift: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) >= 0 {
        let allocator = e.mem.u32(router + 0xc);
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << shift],
        );
    }
}

// Typed from 00d112c0
pub fn set_bits_based_on_x_interval(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    count: i32,
    min_x_value: i32,
    node: Ptr<HkpBpNode>,
    node_index: u16,
    bits: u32,
) {
    let me = this;
    let max_x = e.get(node, HkpBpNode::max_x) as u32;
    let min_x = e.get(node, HkpBpNode::min_x) as u32;
    let mut blocks = count >> 7;
    let mut at = bits;
    while blocks >= 0 {
        for i in 0..4 {
            e.mem.set_u32(at + 4 * i, 0);
        }
        at = at.wrapping_add(16);
        blocks -= 1;
    }
    let mut cursor = e.get(me, Hkp3AxisSweep::x_endpoints) + 4;
    let marker_count = e.get(me, Hkp3AxisSweep::marker_count);
    if marker_count != 0 {
        let shift = 0x10u32.wrapping_sub(e.get(me, Hkp3AxisSweep::marker_bits) as u32) & 0x1f;
        let index = min_x_value >> shift;
        if index > 0 {
            let marker = e.get(me, Hkp3AxisSweep::markers) + (index as u32) * 16 - 16;
            let marker_node = e.mem.u16(marker) as u32;
            toggle_bit(e, bits, marker_node);
            let mut left = e.mem.i32(marker + 8) - 1;
            let mut overlap = e.mem.u32(marker + 4);
            while left >= 0 {
                let other = e.mem.u16(overlap);
                if other != node_index {
                    toggle_bit(e, bits, other as u32);
                }
                overlap += 2;
                left -= 1;
            }
            let nodes = e.get(me, Hkp3AxisSweep::nodes);
            let x = e.get(me, Hkp3AxisSweep::x_endpoints);
            let marker_node_ptr = nodes + marker_node * 16;
            let from = x + (e.mem.u16(marker_node_ptr + 8) as u32) * 4 + 4;
            let to = x + (e.mem.u16(marker_node_ptr + 10) as u32) * 4;
            let mut p = from;
            while p < to {
                if e.mem.u8(p) & 1 == 0 {
                    clear_bit(e, bits, e.mem.u16(p + 2) as u32);
                }
                p += 4;
            }
            let x = e.get(me, Hkp3AxisSweep::x_endpoints);
            cursor = x + (e.mem.u16(marker_node_ptr + 8) as u32) * 4 + 4;
        }
    }
    let x = e.get(me, Hkp3AxisSweep::x_endpoints);
    let min_end = x + min_x * 4;
    while cursor < min_end {
        toggle_bit(e, bits, e.mem.u16(cursor + 2) as u32);
        cursor += 4;
    }
    let x = e.get(me, Hkp3AxisSweep::x_endpoints);
    cursor += 4;
    let max_end = x + max_x * 4;
    while cursor < max_end {
        if e.mem.u8(cursor) & 1 == 0 {
            toggle_bit(e, bits, e.mem.u16(cursor + 2) as u32);
        }
        cursor += 4;
    }
}

// Typed from 00d114e0
pub fn add_object(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, handle: u32, aabb: u32, pairs: u32) {
    let me = this.addr();
    let upper = load_vec4(e, QUANTISE_MAX_32);
    let lower = load_vec4(e, QUANTISE_MIN_32);
    let scale = load_vec4(e, me + SCALE_32);
    let mut integer_box = [0i32; 8];
    for half in 0..2usize {
        let offset = load_vec4(
            e,
            me + OFFSET_LOW_32 + 0x10 * u32::try_from(half).expect("index fits in a game word"),
        );
        let corner = load_vec4(
            e,
            aabb + 0x10 * u32::try_from(half).expect("index fits in a game word"),
        );
        let converted = maxps(minps(mul4(add4(offset, corner), scale), upper), lower);
        for (lane, value) in converted.iter().enumerate() {
            integer_box[4 * half + lane] =
                engine_core::x87::x87_fistp32(x87_load32(value.to_bits()));
        }
    }
    e.with_stack(0x20, |e, block| {
        for (i, v) in integer_box.iter().enumerate() {
            e.mem.set_i32(
                block.addr() + 4 * u32::try_from(i).expect("index fits in a game word"),
                *v,
            );
        }
        e.vcall(me, 0x14, &args![handle, block.addr(), pairs]);
    });
}

// Typed from 00d11650
pub fn get_aabb_from_node(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    node: Ptr<HkpBpNode>,
    out: u32,
) {
    let me = this.addr();
    let scale = load_vec4(e, me + SCALE);
    let inverse = [
        x87_inverse(scale[0]),
        x87_inverse(scale[1]),
        x87_inverse_m32(scale[2]),
    ];
    let x = e.get(this, Hkp3AxisSweep::x_endpoints);
    let y = e.get(this, Hkp3AxisSweep::y_endpoints);
    let z = e.get(this, Hkp3AxisSweep::z_endpoints);
    let value = |e: &Engine, array: u32, index: u16| e.mem.u16(array + 4 * index as u32) as f64;
    let min_x = value(e, x, e.get(node, HkpBpNode::min_x));
    let min_y = value(e, y, e.get(node, HkpBpNode::min_y));
    let min_z = value(e, z, e.get(node, HkpBpNode::min_z));
    let max_x = value(e, x, e.get(node, HkpBpNode::max_x));
    let max_y = value(e, y, e.get(node, HkpBpNode::max_y));
    let max_z = value(e, z, e.get(node, HkpBpNode::max_z));
    let zero: f32 = e.global(ZERO_FLOAT);
    let offset = load_vec4(e, me + OFFSET_LOW);
    let product = |v: f64, k: f32| f32::from_bits(x87_store32(x87_mul(v, x87_load32(k.to_bits()))));
    let low = [
        product(min_x, inverse[0]),
        product(min_y, inverse[1]),
        product(min_z, inverse[2]),
        zero,
    ];
    let high = [
        product(max_x, inverse[0]),
        product(max_y, inverse[1]),
        product(max_z, inverse[2]),
        zero,
    ];
    store_vec4(e, out, sub4(low, offset));
    store_vec4(e, out + 0x10, sub4(high, offset));
}

// Typed from 00d119e0
pub fn calc_content_statistics(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    collector: u32,
    _unused_2: u32,
) {
    let me = this.addr();
    let include_all = e.mem.u8(collector + 0x10) != 0;
    let report = |e: &mut Engine, name: u32, data: u32, used: u32, capacity: u32, shift: u32| {
        if (capacity as i32) >= 0 || include_all {
            let size = (capacity & CAPACITY_MASK) << shift;
            let allocated = typed_call!(
                FAMILY,
                0x00d0_6f80,
                crate::havok::methods::hk_statistics_collector_get_allocated_size(e, data, size)
            );
            e.vcall(collector, 0x14, &args![3u32, name, data, used, allocated]);
        }
    };
    let nodes = e.mem.u32(me + 0xa0);
    let capacity = e.mem.u32(me + 0xa8);
    let used = e.mem.u32(me + 0xa4) << 4;
    report(e, NODES_NAME, nodes, used, capacity, 4);
    for array in AXIS_ARRAYS {
        let data = e.mem.u32(me + array);
        let capacity = e.mem.u32(me + array + 8);
        let used = e.mem.u32(me + array + 4) << 2;
        report(e, AXIS_NAME, data, used, capacity, 2);
    }
    let marker_count = e.mem.i32(me + 0xd0);
    let markers = e.mem.u32(me + 0xd8);
    if marker_count != 0 {
        typed_call!(
            FAMILY,
            0x00d0_6fb0,
            crate::havok::components::hk_statistics_collector_add_normal_chunk(
                e,
                Ptr::new(collector),
                MARKERS_NAME,
                markers,
                ((marker_count as u32) << 4) as i32,
                0u32
            )
        );
    }
    let mut marker = 0u32;
    while (marker as i32) < e.mem.i32(me + 0xd0) {
        let at = e.mem.u32(me + 0xd8) + marker * 16;
        let data = e.mem.u32(at + 4);
        let capacity = e.mem.u32(at + 0xc);
        let used = e.mem.u32(at + 8).wrapping_mul(2);
        report(e, MARKERS_NAME, data, used, capacity, 1);
        marker += 1;
    }
}

// Typed from 00d12040
pub fn update_aabbs(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    handles: u32,
    boxes: u32,
    count: i32,
    enter_pairs: u32,
    exit_pairs: u32,
) {
    let me = this.addr();
    let end = handles.wrapping_add((count as u32).wrapping_mul(4));
    let mut handle = handles;
    let mut aabb = boxes;
    let zero = [0.0f32; 4];
    while handle < end {
        let limit = load_vec4(e, QUANTISE_MAX);
        let add_lanes = load_vec4(e, QUANTISE_ADD);
        let scale = load_vec4(e, me + SCALE);
        let quantise = |v: Vec4, offset: Vec4| -> Vec4 {
            add4(
                maxps(minps(mul4(add4(v, offset), scale), limit), zero),
                add_lanes,
            )
        };
        let low = quantise(load_vec4(e, aabb), load_vec4(e, me + OFFSET_LOW));
        let high = quantise(load_vec4(e, aabb + 0x10), load_vec4(e, me + OFFSET_HIGH));
        let low_bits = low.map(|v| v.to_bits() >> 7);
        let high_bits = high.map(|v| v.to_bits() >> 7);
        let values: EndpointValues =
            [0usize, 1, 2].map(|axis| (low_bits[axis] & 0xfffe, (high_bits[axis] & 0xffff) | 1));
        let node_id = e.mem.u32(e.mem.u32(handle));
        move_object_endpoints(e, this, node_id, &values, enter_pairs, exit_pairs);
        aabb += 0x20;
        handle += 4;
    }
}

// Typed from 00d12b80
pub fn update_aabbs_uint32(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    handles: u32,
    boxes: u32,
    count: i32,
    enter_pairs: u32,
    exit_pairs: u32,
) {
    let end = handles.wrapping_add((count as u32).wrapping_mul(4));
    let mut handle = handles;
    let mut aabb = boxes;
    while handle < end {
        let word = |e: &Engine, i: u32| e.mem.u32(aabb + 4 * i);
        let maximum = |e: &Engine, i: u32| {
            let mut v = word(e, i) >> 15;
            if v != 0xffff {
                v += 1;
            }
            v | 1
        };
        let values: EndpointValues = [
            ((word(e, 0) >> 15) & 0xfffe, maximum(e, 4)),
            ((word(e, 1) >> 15) & 0xfffe, maximum(e, 5)),
            ((word(e, 2) >> 15) & 0xfffe, maximum(e, 6)),
        ];
        let node_id = e.mem.u32(e.mem.u32(handle));
        move_object_endpoints(e, this, node_id, &values, enter_pairs, exit_pairs);
        aabb += 0x20;
        handle += 4;
    }
}

// Typed from 00d13620
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn collide_1_axis(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    list_a: u32,
    count_a: i32,
    list_b: u32,
    count_b: i32,
    mode: i32,
    pairs: u32,
) {
    let markers = e.get(this, Hkp3AxisSweep::markers);
    let mut a = list_a;
    let mut count_a = count_a;
    let mut b = list_b;
    let mut count_b = count_b;
    loop {
        let remaining = if e.mem.u16(a + 8) > e.mem.u16(b + 8) {
            let b_max = e.mem.u16(b + 0xa);
            if e.mem.u16(a + 8) < b_max {
                let mut candidate = a;
                loop {
                    if records_overlap(e, b, candidate) {
                        collide_pair(e, markers, mode, pairs, candidate, b);
                    }
                    let next_min = e.mem.u16(candidate + 0x18);
                    candidate = candidate.wrapping_add(0x10);
                    if next_min >= b_max {
                        break;
                    }
                }
            }
            b = b.wrapping_add(0x10);
            count_b = count_b.wrapping_sub(1);
            count_b
        } else {
            let a_max = e.mem.u16(a + 0xa);
            if e.mem.u16(b + 8) < a_max {
                let mut candidate = b;
                loop {
                    if records_overlap(e, a, candidate) {
                        collide_pair(e, markers, mode, pairs, a, candidate);
                    }
                    let next_min = e.mem.u16(candidate + 0x18);
                    candidate = candidate.wrapping_add(0x10);
                    if next_min >= a_max {
                        break;
                    }
                }
            }
            a = a.wrapping_add(0x10);
            count_a = count_a.wrapping_sub(1);
            count_a
        };
        if remaining <= 0 {
            break;
        }
    }
}

// Typed from 00d13950
pub fn calc_aabb_cache_internal(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, nodes: u32, cache: u32) {
    let me = this.addr();
    let count = e.mem.i32(nodes + 4);
    let capacity = count.wrapping_mul(2).wrapping_add(2) as u32;
    let storage = cache.wrapping_add(0x24);
    let arrays = [cache, cache + 0xc, cache + 0x18];
    if cache != 0 {
        for (index, array) in arrays.iter().enumerate() {
            let data =
                storage
                    .wrapping_add(capacity.wrapping_mul(
                        4 * u32::try_from(index).expect("index fits in a game word"),
                    ));
            e.mem.set_u32(*array, data);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, capacity | NOT_OWNED);
        }
    }
    for array in arrays {
        push_word(e, array, 0);
    }
    // The stack slot that holds the comparator argument of the sort keeps the address of the
    // last endpoint copied (or `this`); the call passes it with its low byte cleared.
    let mut scratch = me;
    let list = e.mem.u32(nodes);
    let mut index = 0i32;
    while index < count {
        let node = e.mem.u32(list.wrapping_add((index as u32).wrapping_mul(4)));
        for (axis, array) in arrays.iter().enumerate() {
            let endpoints = e.mem.u32(me + AXIS_ARRAYS[axis]);
            for field in AXIS_NODE_FIELDS[axis] {
                let source = endpoints.wrapping_add((e.mem.u16(node + field) as u32) * 4);
                scratch = source;
                let value = e.mem.u32(source);
                push_word(e, *array, value);
            }
        }
        index += 1;
    }
    for array in arrays {
        let size = e.mem.i32(array + 4);
        if size.wrapping_sub(1) > 1 {
            let base = e.mem.u32(array).wrapping_add(4);
            typed_call!(
                FAMILY,
                0x00d1_9fa0,
                crate::havok::hkp3axissweep::quick_sort_recursive(
                    e,
                    base,
                    0i32,
                    size.wrapping_sub(2),
                    scratch & 0xffff_ff00
                )
            );
        }
    }
    for array in arrays {
        push_word(e, array, 0xfffc);
    }
}

// Typed from 00d14100
pub fn re_query_single_object(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, object: u32, pairs: u32) {
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let block = alloc_node_bits(e, count, false);
    let id = e.mem.u32(object);
    let node = e.get(this, Hkp3AxisSweep::nodes).wrapping_add(id << 4);
    let x_endpoints = e.get(this, Hkp3AxisSweep::x_endpoints);
    let min_x_value = e.mem.u16(x_endpoints + (e.mem.u16(node + 8) as u32) * 4);
    typed_call!(
        FAMILY,
        0x00d1_12c0,
        crate::havok::hkp3axissweep::set_bits_based_on_x_interval(
            e,
            this.cast(),
            count,
            min_x_value as i32,
            Ptr::new(node),
            u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            block.data
        )
    );
    for_each_marked_node(e, this, block.data, |e, other| {
        if !records_overlap(e, other, node) {
            return;
        }
        let handle = e.mem.u32(other + 0xc);
        if handle & 1 == 0 {
            push_pair(e, pairs, object, handle);
        }
    });
    stack_free(e, &block, 2);
}

// Typed from 00d14600
pub fn remove_object(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, handle: u32, pairs: u32) {
    let me = this.addr();
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let id = e.mem.u32(handle);
    let nodes_array = me + 0xa0;
    let node = e.mem.u32(nodes_array).wrapping_add(id << 4);
    let block = alloc_node_bits(e, count, true);
    let x_endpoints = e.get(this, Hkp3AxisSweep::x_endpoints);
    let min_x_value = e.mem.u16(x_endpoints + (e.mem.u16(node + 8) as u32) * 4);
    typed_call!(
        FAMILY,
        0x00d1_12c0,
        crate::havok::hkp3axissweep::set_bits_based_on_x_interval(
            e,
            this.cast(),
            count,
            min_x_value as i32,
            Ptr::new(node),
            u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            block.data
        )
    );
    for_each_marked_node(e, this, block.data, |e, other| {
        if !records_overlap(e, other, node) {
            return;
        }
        let other_handle = e.mem.u32(other + 0xc);
        if other_handle & 1 == 0 {
            push_pair(e, pairs, handle, other_handle);
        } else {
            let markers = e.get(this, Hkp3AxisSweep::markers);
            remove_swap_u16(
                e,
                (other_handle & 0xffff_fffe).wrapping_add(markers),
                u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            );
        }
    });
    stack_free(e, &block, 2);
    let word = |e: &Engine, offset: u32| e.mem.u16(node + offset) as u32;
    let (min_x, max_x) = (word(e, 8), word(e, 0xa));
    typed_call!(
        FAMILY,
        0x00d1_1960,
        crate::havok::hkp3axissweep::two_elements_are_removed_from_an_array(
            e,
            me + AXIS_ARRAYS[0],
            min_x,
            max_x
        )
    );
    let (min_y, max_y) = (word(e, 0), word(e, 4));
    typed_call!(
        FAMILY,
        0x00d1_1960,
        crate::havok::hkp3axissweep::two_elements_are_removed_from_an_array(
            e,
            me + AXIS_ARRAYS[1],
            min_y,
            max_y
        )
    );
    let (min_z, max_z) = (word(e, 2), word(e, 6));
    typed_call!(
        FAMILY,
        0x00d1_1960,
        crate::havok::hkp3axissweep::two_elements_are_removed_from_an_array(
            e,
            me + AXIS_ARRAYS[2],
            min_z,
            max_z
        )
    );
    let nodes = e.mem.u32(nodes_array);
    typed_call!(
        FAMILY,
        0x00d1_0d10,
        crate::havok::hkp3axissweep::removed_node_lowers_the_indices_above_its_endpoints(
            e,
            me,
            nodes,
            count as u32,
            node
        )
    );
    if id < (count as u32).wrapping_sub(1) {
        let last = e
            .mem
            .u32(nodes_array)
            .wrapping_add((count as u32) << 4)
            .wrapping_sub(0x10);
        copy_vec4(e, last, node);
        let id16 = u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]);
        let x = e.mem.u32(me + AXIS_ARRAYS[0]);
        let moved_min_x = e.mem.u16(node + 8) as u32;
        e.mem.set_u16(x + moved_min_x * 4 + 2, id16);
        let x = e.mem.u32(me + AXIS_ARRAYS[0]);
        let moved_max_x = e.mem.u16(node + 0xa) as u32;
        e.mem.set_u16(x + moved_max_x * 4 + 2, id16);
        let moved_handle = e.mem.u32(node + 0xc);
        if moved_handle & 1 == 0 {
            for (axis, field) in [(1usize, 0u32), (1, 4), (2, 2), (2, 6)] {
                let endpoints = e.mem.u32(me + AXIS_ARRAYS[axis]);
                let index = e.mem.u16(node + field) as u32;
                e.mem.set_u16(endpoints + index * 4 + 2, id16);
            }
            let moved_handle = e.mem.u32(node + 0xc);
            e.mem.set_u32(moved_handle, id);
        } else {
            let markers = e.get(this, Hkp3AxisSweep::markers);
            e.mem
                .set_u16((moved_handle & 0xffff_fffe).wrapping_add(markers), id16);
        }
        if e.get(this, Hkp3AxisSweep::marker_count) != 0 && e.mem.u8(node + 0xc) & 1 == 0 {
            let moved_min_x = e.mem.u16(node + 8);
            let x = e.mem.u32(me + AXIS_ARRAYS[0]);
            let shift = 0x10u16.wrapping_sub(e.mem.u16(me + 0xd4)) as u32 & 31;
            let mut first = (e.mem.u16(x + moved_min_x as u32 * 4) as u32 >> shift) as i32;
            if first > 0 {
                let markers = e.get(this, Hkp3AxisSweep::markers);
                let marker_node = e
                    .mem
                    .u16(markers.wrapping_add((first as u32) << 4).wrapping_sub(0x10))
                    as u32;
                let nodes = e.mem.u32(nodes_array);
                if e.mem.u16(nodes + (marker_node << 4) + 0xa) > moved_min_x {
                    first -= 1;
                }
            }
            let moved_max_x = e.mem.u16(node + 0xa) as u32;
            let last_marker = (e.mem.u16(x + moved_max_x * 4) as u32 >> shift) as i32 - 1;
            if first <= last_marker {
                let old_id = u16::from_le_bytes(
                    (count.wrapping_sub(1) as u32).to_le_bytes()[..2]
                        .try_into()
                        .unwrap(),
                );
                let mut offset = (first as u32) << 4;
                let mut remaining = last_marker.wrapping_sub(first).wrapping_add(1);
                loop {
                    let markers = e.get(this, Hkp3AxisSweep::markers);
                    let marker = markers.wrapping_add(offset);
                    let size = e.mem.i32(marker + 8);
                    let data = e.mem.u32(marker + 4);
                    let mut found = -1i32;
                    let mut index = 0i32;
                    while index < size {
                        if e.mem.u16(data.wrapping_add((index as u32).wrapping_mul(2))) == old_id {
                            found = index;
                            break;
                        }
                        index += 1;
                    }
                    let data = e.mem.u32(marker + 4);
                    e.mem
                        .set_u16(data.wrapping_add((found as u32).wrapping_mul(2)), id16);
                    offset = offset.wrapping_add(0x10);
                    remaining -= 1;
                    if remaining == 0 {
                        break;
                    }
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00d1_1790,
            crate::havok::hkp3axissweep::fix_deterministic_order_after_node_id_was_decreased(
                e,
                this.cast(),
                id
            )
        );
    }
    let wanted = count.wrapping_sub(1);
    array_reserve_at_least(e, nodes_array, wanted, 0x10);
    e.mem.set_i32(nodes_array + 4, wanted);
}

// Typed from 00d14ef0
pub fn query_single_aabb(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, aabb: u32, pairs: u32) {
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let block = alloc_node_bits(e, count, false);
    let (low, high) = mark_nodes_in_box(e, this, aabb, block.data);
    for_each_node_in_box(e, this, block.data, low, high, |e, _node, handle| {
        push_pair(e, pairs, 0, handle);
    });
    stack_free(e, &block, 2);
}

// Typed from 00d154a0
pub fn query_single_aabb_with_collector(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    aabb: u32,
    collector: u32,
) {
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let block = alloc_node_bits(e, count, false);
    let (low, high) = mark_nodes_in_box(e, this, aabb, block.data);
    for_each_node_in_box(e, this, block.data, low, high, |e, _node, handle| {
        e.vcall(collector, 4, &args![handle, 0u32]);
    });
    stack_free(e, &block, 2);
}

// Typed from 00d159a0
pub fn calc_aabb_cache(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, aabb: u32, cache: u32) {
    let count = e.get(this, Hkp3AxisSweep::node_count);
    e.with_stack(0xc, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 4, 0);
        e.mem.set_u32(array + 8, NOT_OWNED);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
        if capacity < count {
            let allocator = e.mem.u32(router + 0xc);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(array),
                    count,
                    4u32 as i32
                )
            );
        }
        let node_count = e.get(this, Hkp3AxisSweep::node_count);
        let block = alloc_node_bits(e, node_count, false);
        let (low, high) = mark_nodes_in_box(e, this, aabb, block.data);
        for_each_node_in_box(e, this, block.data, low, high, |e, node, _handle| {
            let size = e.mem.u32(array + 4);
            let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
            e.mem.set_u32(slot, node);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
        });
        stack_free(e, &block, 2);
        typed_call!(
            FAMILY,
            0x00d1_3950,
            crate::havok::hkp3axissweep::calc_aabb_cache_internal(e, this.cast(), array, cache)
        );
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0xc);
        let capacity = e.mem.u32(array + 8);
        let data = e.mem.u32(array);
        e.mem.set_u32(array + 4, 0);
        if (capacity as i32) >= 0 {
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & CAPACITY_MASK) << 2],
            );
        }
    });
}

// Typed from 00d15f10
pub fn calc_aabb_cache_ov2(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, objects: u32, cache: u32) {
    let size = e.mem.u32(objects + 4);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        (size.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top),
    );
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let data = e.mem.u32(objects);
    let mut stored = 0u32;
    while (stored as i32) < size as i32 {
        let object = e.mem.u32(data.wrapping_add(stored.wrapping_mul(4)));
        let node = (e.mem.u32(object + 0x14) << 4).wrapping_add(nodes);
        stored += 1;
        e.mem.set_u32(
            top.wrapping_add(stored.wrapping_mul(4)).wrapping_sub(4),
            node,
        );
    }
    e.with_stack(0xc, |e, local| {
        let array = local.addr();
        e.mem.set_u32(array, top);
        e.mem.set_u32(array + 4, stored);
        e.mem.set_u32(array + 8, size | NOT_OWNED);
        typed_call!(
            FAMILY,
            0x00d1_3950,
            crate::havok::hkp3axissweep::calc_aabb_cache_internal(e, this.cast(), array, cache)
        );
    });
    // The router is asked for twice more: its bump pointer is restored, then the heap
    // allocator is fetched for a free that the not-owned bit makes unreachable.
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
}

// Typed from 00d15fc0
pub fn defragment(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) {
    let me = this.addr();
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let copy = stack_alloc(e, count.wrapping_shl(4), 4);
    let pairs = stack_alloc(e, count.wrapping_mul(4), 2);
    let map = stack_alloc(e, count.wrapping_mul(4), 2);
    let mut index = 0i32;
    let mut offset = 0u32;
    while index < e.get(this, Hkp3AxisSweep::node_count) {
        let node = e.get(this, Hkp3AxisSweep::nodes).wrapping_add(offset);
        copy_vec4(e, node, copy.data.wrapping_add(offset));
        let min_x = e
            .mem
            .u16(e.get(this, Hkp3AxisSweep::nodes).wrapping_add(offset) + 8);
        let pair = pairs.data.wrapping_add((index as u32).wrapping_mul(4));
        e.mem.set_u16(pair, min_x);
        e.mem.set_u16(
            pair + 2,
            u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
        );
        index += 1;
        offset = offset.wrapping_add(0x10);
    }
    if count.wrapping_sub(1) > 1 {
        // The comparator argument is stack the exe never initialised beyond its low byte.
        typed_call!(
            FAMILY,
            0x00d1_a220,
            crate::havok::hkp3axissweep::value_only_sort_orders_endpoints_by_value(
                e,
                pairs.data + 4,
                0i32,
                count.wrapping_sub(2),
                0
            )
        );
    }
    let mut new_index = 0i32;
    let mut offset = 0u32;
    while new_index < e.get(this, Hkp3AxisSweep::node_count) {
        let old = e
            .mem
            .u16(pairs.data.wrapping_add((new_index as u32).wrapping_mul(4)) + 2)
            as u32;
        e.mem.set_i32(map.data.wrapping_add(old << 2), new_index);
        let to = e.get(this, Hkp3AxisSweep::nodes).wrapping_add(offset);
        copy_vec4(e, copy.data.wrapping_add(old << 4), to);
        new_index += 1;
        offset = offset.wrapping_add(0x10);
    }
    let mut node_index = 1i32;
    let mut offset = 0x10u32;
    while node_index < e.get(this, Hkp3AxisSweep::node_count) {
        let handle = e
            .mem
            .u32(e.get(this, Hkp3AxisSweep::nodes).wrapping_add(offset) + 0xc);
        if handle & 1 == 0 {
            e.mem.set_i32(handle, node_index);
        } else {
            let markers = e.get(this, Hkp3AxisSweep::markers);
            e.mem.set_u16(
                (handle & 0xffff_fffe).wrapping_add(markers),
                u16::from_le_bytes([node_index.to_le_bytes()[0], node_index.to_le_bytes()[1]]),
            );
        }
        node_index += 1;
        offset = offset.wrapping_add(0x10);
    }
    let remap = |e: &Engine, old: u16| e.mem.u16(map.data.wrapping_add((old as u32) << 2));
    let mut marker_index = 0i32;
    let mut offset = 0u32;
    while marker_index < e.get(this, Hkp3AxisSweep::marker_count) {
        let marker = e.get(this, Hkp3AxisSweep::markers).wrapping_add(offset);
        let mut element = e.mem.i32(marker + 8).wrapping_sub(1);
        while element >= 0 {
            let at = e
                .mem
                .u32(marker + 4)
                .wrapping_add((element as u32).wrapping_mul(2));
            let mapped = remap(e, e.mem.u16(at));
            e.mem.set_u16(at, mapped);
            element -= 1;
        }
        marker_index += 1;
        offset = offset.wrapping_add(0x10);
    }
    for array in AXIS_ARRAYS {
        let mut endpoint = 0i32;
        while endpoint < e.mem.i32(me + array + 4) {
            let at = e.mem.u32(me + array) + (endpoint as u32) * 4 + 2;
            let mapped = remap(e, e.mem.u16(at));
            e.mem.set_u16(at, mapped);
            endpoint += 1;
        }
    }
    let mut node_index = 1i32;
    while node_index < e.get(this, Hkp3AxisSweep::node_count) {
        typed_call!(
            FAMILY,
            0x00d1_1790,
            crate::havok::hkp3axissweep::fix_deterministic_order_after_node_id_was_decreased(
                e,
                this.cast(),
                node_index as u32
            )
        );
        node_index += 1;
    }
    stack_free(e, &map, 2);
    stack_free(e, &pairs, 2);
    stack_free(e, &copy, 4);
}

// Typed from 00d16300
pub fn cast_ray(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    input: u32,
    collectors: u32,
    stride: u32,
) {
    let me = this.addr();
    let origin = load_vec4(e, input);
    let quantised = quantise_vec(e, me, origin, OFFSET_LOW);
    let origin_values = [0, 1, 2].map(|lane: usize| quantised[lane] & 0xffff);
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let bytes = stack_alloc(e, count.wrapping_add(0x10), 0);
    let mut blocks = count >> 4;
    let mut at = bytes.data;
    while blocks >= 0 {
        for i in 0..4 {
            e.mem.set_u32(at + 4 * i, 0);
        }
        at = at.wrapping_add(16);
        blocks -= 1;
    }
    let override_arrays = e.mem.u32(input + 0x1c);
    let arrays = if override_arrays != 0 {
        override_arrays
    } else {
        me + 0xac
    };
    let mut start_cursor = [0u32; 3];
    let mut mask = 0x11u8;
    for axis in 0..3usize {
        let array = arrays + 12 * u32::try_from(axis).expect("index fits in a game word");
        let data = e.mem.u32(array);
        let size = e.mem.i32(array + 4);
        let coordinate = origin_values[axis];
        let value_at =
            |e: &Engine, at: u32, offset: u32| u32::from(e.mem.u16(at.wrapping_add(offset)));
        let middle =
            e.mem
                .u16(data.wrapping_add(((size >> 1) as u32).wrapping_mul(4))) as u32;
        if coordinate < middle {
            let limit = data
                .wrapping_add((size as u32).wrapping_mul(4))
                .wrapping_sub(0x10);
            let mut at = data.wrapping_add(4);
            if at < limit {
                loop {
                    if value_at(e, at, 0xc) > coordinate {
                        break;
                    }
                    for offset in [2, 6, 0xa, 0xe] {
                        let id = value_at(e, at, offset);
                        xor_byte(e, bytes.data, id, mask);
                    }
                    at = at.wrapping_add(0x10);
                    if at >= limit {
                        break;
                    }
                }
            }
            while value_at(e, at, 0) <= coordinate {
                let id = value_at(e, at, 2);
                xor_byte(e, bytes.data, id, mask);
                at = at.wrapping_add(4);
            }
            start_cursor[axis] = at;
        } else {
            let first = data.wrapping_add(0x10);
            let mut at = data
                .wrapping_add((size as u32).wrapping_mul(4))
                .wrapping_sub(8);
            if at >= first {
                loop {
                    if value_at(e, at, 0u32.wrapping_sub(0xc)) <= coordinate {
                        break;
                    }
                    for offset in [
                        2u32,
                        0u32.wrapping_sub(2),
                        0u32.wrapping_sub(6),
                        0u32.wrapping_sub(0xa),
                    ] {
                        let id = value_at(e, at, offset);
                        xor_byte(e, bytes.data, id, mask);
                    }
                    at = at.wrapping_sub(0x10);
                    if at < first {
                        break;
                    }
                }
            }
            while value_at(e, at, 0) > coordinate {
                let id = value_at(e, at, 2);
                xor_byte(e, bytes.data, id, mask);
                at = at.wrapping_sub(4);
            }
            start_cursor[axis] = at.wrapping_add(4);
        }
        mask = mask.wrapping_add(mask);
    }

    // The fractions, taken from the router's bump pointer, start at 1.
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let saved_top = e.mem.u32(router);
    let ray_total = e.mem.i32(input + 0x10);
    e.mem.set_u32(
        router,
        ((ray_total as u32).wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80)
            .wrapping_add(saved_top),
    );
    let results = saved_top;
    let mut ray = 0u32;
    while (e.mem.i32(input + 0x10) as i64) > ray as i64 {
        e.mem.set_f32(results + 4 * ray, 1.0);
        ray += 1;
    }

    // The nodes that contain the origin on all axes are hit by every ray.
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let words = (e.get(this, Hkp3AxisSweep::node_count) >> 2) as u32;
    let limit = bytes
        .data
        .wrapping_add(words.wrapping_mul(4))
        .wrapping_add(4);
    let marks_something =
        |e: &Engine, at: u32| e.mem.u32(at).wrapping_add(0x0101_0101) & 0x0808_0808 != 0;
    let mut at = bytes.data;
    while at < limit {
        if marks_something(e, at) {
            let first_node = nodes.wrapping_add(at.wrapping_sub(bytes.data).wrapping_mul(16));
            for position in 0..4u32 {
                if e.mem.u8(at + position) != 0x77 {
                    continue;
                }
                let handle_at = first_node.wrapping_add(position * 16).wrapping_add(0xc);
                if e.mem.u8(handle_at) & 1 != 0 {
                    continue;
                }
                let handle = e.mem.u32(handle_at);
                let mut collector = collectors;
                let mut ray = 0u32;
                while (e.mem.i32(input + 0x10) as i64) > ray as i64 {
                    let mut fraction = x87_quiet(e.mem.f32(results + 4 * ray));
                    collect_fraction(e, collector, handle, ray, &mut fraction);
                    e.mem.set_f32(results + 4 * ray, fraction);
                    collector = collector.wrapping_add(stride);
                    ray += 1;
                }
            }
            at = at.wrapping_add(4);
        } else if marks_something(e, at + 4) {
            at = at.wrapping_add(4);
        } else if marks_something(e, at + 8) {
            at = at.wrapping_add(8);
        } else {
            at = at.wrapping_add(12);
        }
    }
    e.mem.set_u8(bytes.data, 0x88);

    // Each ray, from the origin.
    let tiny = x87_load64(e.global::<u64>(TINY_DOUBLE));
    let exponent_offset = e.get(this, Hkp3AxisSweep::exponent_offset);
    let mut step = [0i32; 3];
    let mut collector = collectors;
    let mut ray = 0u32;
    while (ray as i32) < e.mem.i32(input + 0x10) {
        let mut cursor = start_cursor;
        let mut best = x87_quiet(e.mem.f32(results + 4 * ray));
        let end_at = e
            .mem
            .u32(input + 0x18)
            .wrapping_mul(ray)
            .wrapping_add(e.mem.u32(input + 0x14));
        let end = load_vec4(e, end_at);
        let delta = sub4(end, origin);
        let mut inverse = [0f32; 3];
        let mut offset_time = [0f32; 3];
        for axis in 0..3usize {
            let scale = e
                .mem
                .f32(me + SCALE + 4 * u32::try_from(axis).expect("index fits in a game word"));
            let offset = e
                .mem
                .f32(me + OFFSET_LOW + 4 * u32::try_from(axis).expect("index fits in a game word"));
            let scaled_bits = x87_store32(x87_mul(
                x87_load32(delta[axis].to_bits()),
                x87_m32(scale.to_bits()),
            ));
            let scaled = f32::from_bits(scaled_bits);
            let magnitude_bits = x87_load32(scaled_bits).abs();
            let magnitude = f32::from_bits(x87_store32(magnitude_bits));
            let origin_scaled_bits = x87_store32(x87_mul(
                x87_add(
                    x87_load32(offset.to_bits()),
                    x87_m32(origin[axis].to_bits()),
                ),
                x87_m32(scale.to_bits()),
            ));
            let degenerate = x87_mul(x87_load32(origin_scaled_bits), tiny)
                > x87_load32(magnitude.to_bits())
                || {
                    let end_scaled_bits = x87_store32(x87_mul(
                        x87_add(x87_load32(end[axis].to_bits()), x87_m32(offset.to_bits())),
                        x87_m32(scale.to_bits()),
                    ));
                    x87_mul(x87_load32(end_scaled_bits), tiny) > x87_load32(magnitude.to_bits())
                };
            if degenerate {
                inverse[axis] = 0.0;
                offset_time[axis] = x87_quiet(e.mem.f32(NEG_TWO_FLOAT));
            } else {
                step[axis] = 4;
                let reciprocal_bits = x87_store32(x87_div(1.0, x87_load32(scaled_bits)));
                if scaled < 0.0 {
                    step[axis] = -4;
                    cursor[axis] = cursor[axis].wrapping_sub(4);
                }
                inverse[axis] = f32::from_bits(reciprocal_bits);
                let distance_bits = x87_store32(x87_sub(
                    x87_load32(origin_scaled_bits),
                    x87_m32(exponent_offset.to_bits()),
                ));
                offset_time[axis] = f32::from_bits(x87_store32(x87_mul(
                    x87_load32(reciprocal_bits),
                    x87_m32(distance_bits),
                )));
            }
        }
        let time_at = |e: &Engine, cursor: u32, axis: usize| {
            let value = e.mem.u16(cursor) as f64;
            f32::from_bits(x87_store32(x87_sub(
                x87_mul(value, x87_m32(inverse[axis].to_bits())),
                x87_m32(offset_time[axis].to_bits()),
            )))
        };
        let mut next = [0f32; 3];
        for axis in 0..3usize {
            next[axis] = time_at(e, cursor[axis], axis);
        }
        let mut axis = pick_smallest(next);
        let mut soonest = x87_quiet(next[axis]);
        while !(best)
            .partial_cmp(&(soonest))
            .is_some_and(|order| order.is_lt())
        {
            let toggle = 1u8 << (axis + 4);
            loop {
                let at = cursor[axis];
                let id = u32::from(e.mem.u16(at + 2));
                xor_byte(e, bytes.data, id, toggle);
                if e.mem.u8(bytes.data + id) >= 0x70 {
                    if id == 0 {
                        next[axis] = x87_quiet(e.mem.f32(TWO_FLOAT));
                        break;
                    }
                    let node = e
                        .get(this, Hkp3AxisSweep::nodes)
                        .wrapping_add(id.wrapping_shl(4));
                    let handle = e.mem.u32(node + 0xc);
                    if handle & 1 == 0 {
                        collect_fraction(e, collector, handle, ray, &mut best);
                    }
                }
                let following = at.wrapping_add(step[axis] as u32);
                cursor[axis] = following;
                if e.mem.u16(at) != e.mem.u16(following) {
                    next[axis] = time_at(e, following, axis);
                    break;
                }
            }
            axis = pick_smallest(next);
            soonest = x87_quiet(next[axis]);
        }
        if (ray as i32) < e.mem.i32(input + 0x10).wrapping_sub(1) {
            // The low nibbles go over the high ones again, two words at a time.
            let end_of_bytes = bytes
                .data
                .wrapping_add(((count >> 2) as u32).wrapping_mul(4))
                .wrapping_add(4);
            let mut at = bytes.data;
            if at < end_of_bytes {
                loop {
                    for word_at in [at, at + 4] {
                        let low = e.mem.u32(word_at) & 0x0f0f_0f0f;
                        e.mem.set_u32(word_at, (low << 4) | low);
                    }
                    at = at.wrapping_add(8);
                    if at >= end_of_bytes {
                        break;
                    }
                }
            }
        }
        collector = collector.wrapping_add(stride);
        ray += 1;
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, results);
    stack_free(e, &bytes, 0);
}

// Typed from 00d16c50
pub fn cast_aabb(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, input: u32, collector: u32) {
    let me = this.addr();
    let center = load_vec4(e, input);
    let extent = load_vec4(e, input + 0x20);
    let upper = add4(center, extent);
    let lower = sub4(center, extent);
    let quantised_low = quantise_vec(e, me, lower, OFFSET_LOW);
    let quantised_high = quantise_vec(e, me, upper, OFFSET_LOW);
    let mut first_value = [0u32; 3];
    let mut last_value = [0u32; 3];
    for axis in 0..3 {
        first_value[axis] = quantised_low[axis] & 0xffff;
        last_value[axis] = quantised_high[axis] & 0xffff;
    }
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let bytes = stack_alloc(e, count.wrapping_add(0x10), 0);
    let mut blocks = count >> 4;
    let mut at = bytes.data;
    while blocks >= 0 {
        for i in 0..4 {
            e.mem.set_u32(at + 4 * i, 0);
        }
        at = at.wrapping_add(16);
        blocks -= 1;
    }
    let override_arrays = e.mem.u32(input + 0x30);
    let arrays = if override_arrays != 0 {
        override_arrays
    } else {
        me + 0xac
    };

    // The bits of the nodes that overlap the box at the start, and the two cursors per axis.
    let mut near_cursor = [0u32; 3];
    let mut far_cursor = [0u32; 3];
    for axis in 0..3usize {
        let array = arrays + 12 * u32::try_from(axis).expect("index fits in a game word");
        let data = e.mem.u32(array);
        let size = e.mem.i32(array + 4);
        let coordinate = first_value[axis];
        let end = last_value[axis];
        let mask = 1u8 << axis;
        let middle =
            e.mem
                .u16(data.wrapping_add(((size >> 1) as u32).wrapping_mul(4))) as u32;
        let id_at = |e: &Engine, at: u32, offset: u32| e.mem.u16(at.wrapping_add(offset)) as u32;
        if coordinate < middle {
            let limit = data
                .wrapping_add((size as u32).wrapping_mul(4))
                .wrapping_sub(0x10);
            let mut at = data.wrapping_add(4);
            if at < limit {
                loop {
                    if id_at(e, at, 0xc) > coordinate {
                        break;
                    }
                    for offset in [2, 6, 0xa, 0xe] {
                        let id = id_at(e, at, offset);
                        xor_byte(e, bytes.data, id, mask);
                    }
                    at = at.wrapping_add(0x10);
                    if at >= limit {
                        break;
                    }
                }
            }
            while id_at(e, at, 0) <= coordinate {
                let id = id_at(e, at, 2);
                xor_byte(e, bytes.data, id, mask);
                at = at.wrapping_add(4);
            }
            near_cursor[axis] = at;
            while id_at(e, at, 0) <= end {
                let toggle = (e.mem.u8(at) & 1).wrapping_sub(1) & mask;
                let id = id_at(e, at, 2);
                xor_byte(e, bytes.data, id, toggle);
                at = at.wrapping_add(4);
            }
            far_cursor[axis] = at;
        } else {
            let first = data.wrapping_add(0x10);
            let mut at = data
                .wrapping_add((size as u32).wrapping_mul(4))
                .wrapping_sub(8);
            if at >= first {
                loop {
                    if id_at(e, at, 0u32.wrapping_sub(0xc)) <= end {
                        break;
                    }
                    for offset in [
                        2u32,
                        0u32.wrapping_sub(2),
                        0u32.wrapping_sub(6),
                        0u32.wrapping_sub(0xa),
                    ] {
                        let id = id_at(e, at, offset);
                        xor_byte(e, bytes.data, id, mask);
                    }
                    at = at.wrapping_sub(0x10);
                    if at < first {
                        break;
                    }
                }
            }
            while id_at(e, at, 0) > end {
                let id = id_at(e, at, 2);
                xor_byte(e, bytes.data, id, mask);
                at = at.wrapping_sub(4);
            }
            far_cursor[axis] = at.wrapping_add(4);
            while id_at(e, at, 0) > coordinate {
                let toggle = 0u8.wrapping_sub(e.mem.u8(at) & 1) & mask;
                let id = id_at(e, at, 2);
                xor_byte(e, bytes.data, id, toggle);
                at = at.wrapping_sub(4);
            }
            near_cursor[axis] = at.wrapping_add(4);
        }
    }

    // The nodes inside the box at the start are hit at fraction 0.
    let mut best = 1.0f32;
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let words = (e.get(this, Hkp3AxisSweep::node_count) >> 2) as u32;
    let limit = bytes
        .data
        .wrapping_add(words.wrapping_mul(4))
        .wrapping_add(4);
    let mut at = bytes.data;
    let mut node = nodes;
    while at < limit {
        let word = e.mem.u32(at);
        if word.wrapping_add(0x0101_0101) & 0x0808_0808 != 0 {
            for position in 0..4u32 {
                if e.mem.u8(at + position) == 7 {
                    let handle = e
                        .mem
                        .u32(node.wrapping_add(position * 16).wrapping_add(0xc));
                    if handle & 1 == 0 {
                        collect_fraction(e, collector, handle, 0, &mut best);
                    }
                }
            }
        }
        node = node.wrapping_add(0x40);
        at = at.wrapping_add(4);
    }

    // The movement per axis: the step direction, the inverse of the scaled movement, and the
    // times the near and far sides of the box meet the first endpoint.
    let to = load_vec4(e, input + 0x10);
    let movement = sub4(to, center);
    let negative_two = x87_quiet(e.mem.f32(NEG_TWO_FLOAT));
    let tiny = x87_load64(e.global::<u64>(TINY_DOUBLE));
    let exponent_offset = e.get(this, Hkp3AxisSweep::exponent_offset);
    let mut low_side = lower;
    let mut high_side = upper;
    let mut step = [0i32; 3];
    let mut near_flag = [0u32; 3];
    let mut far_flag = [0u32; 3];
    let mut inverse = [0f32; 3];
    let mut start_time = [0f32; 3];
    let mut end_time = [0f32; 3];
    for axis in 0..3usize {
        let scale = e
            .mem
            .f32(me + SCALE + 4 * u32::try_from(axis).expect("index fits in a game word"));
        let offset = e
            .mem
            .f32(me + OFFSET_LOW + 4 * u32::try_from(axis).expect("index fits in a game word"));
        let scaled_bits = x87_store32(x87_mul(
            x87_load32(movement[axis].to_bits()),
            x87_m32(scale.to_bits()),
        ));
        let scaled = f32::from_bits(scaled_bits);
        let magnitude = f32::from_bits(x87_store32(x87_load32(scaled_bits).abs()));
        if scaled > 0.0 {
            step[axis] = 4;
            near_flag[axis] = 0;
            far_flag[axis] = 1;
        } else {
            let low = x87_quiet(low_side[axis]);
            let high = x87_quiet(high_side[axis]);
            low_side[axis] = high;
            high_side[axis] = low;
            step[axis] = -4;
            std::mem::swap(&mut near_cursor[axis], &mut far_cursor[axis]);
            near_cursor[axis] = near_cursor[axis].wrapping_sub(4);
            far_cursor[axis] = far_cursor[axis].wrapping_sub(4);
            near_flag[axis] = 1;
            far_flag[axis] = 0;
        }
        let low_scaled_bits = x87_store32(x87_mul(
            x87_add(
                x87_load32(low_side[axis].to_bits()),
                x87_m32(offset.to_bits()),
            ),
            x87_m32(scale.to_bits()),
        ));
        let end_scaled_bits = x87_store32(x87_mul(
            x87_add(x87_load32(offset.to_bits()), x87_m32(to[axis].to_bits())),
            x87_m32(scale.to_bits()),
        ));
        if x87_mul(x87_load32(low_scaled_bits), tiny) > x87_load32(magnitude.to_bits())
            || x87_mul(x87_load32(end_scaled_bits), tiny) > x87_load32(magnitude.to_bits())
        {
            inverse[axis] = 0.0;
            start_time[axis] = negative_two;
            end_time[axis] = negative_two;
        } else {
            let reciprocal_bits = x87_store32(x87_div(1.0, x87_load32(scaled_bits)));
            inverse[axis] = f32::from_bits(reciprocal_bits);
            let near_distance_bits = x87_store32(x87_sub(
                x87_load32(low_scaled_bits),
                x87_m32(exponent_offset.to_bits()),
            ));
            start_time[axis] = f32::from_bits(x87_store32(x87_mul(
                x87_load32(near_distance_bits),
                x87_load32(reciprocal_bits),
            )));
            let high_scaled_bits = x87_store32(x87_mul(
                x87_add(
                    x87_load32(high_side[axis].to_bits()),
                    x87_m32(offset.to_bits()),
                ),
                x87_m32(scale.to_bits()),
            ));
            let far_distance_bits = x87_store32(x87_sub(
                x87_load32(high_scaled_bits),
                x87_m32(exponent_offset.to_bits()),
            ));
            end_time[axis] = f32::from_bits(x87_store32(x87_mul(
                x87_load32(reciprocal_bits),
                x87_m32(far_distance_bits),
            )));
        }
    }

    // The sweep: `times` is the next time of each near cursor (`[0..3]`) and far cursor
    // (`[4..7]`) in memory, since `00d19d10` picks from them by address.
    e.with_stack(0x30, |e, frame| {
        let near_times = frame.addr();
        let far_times = frame.addr() + 0x10;
        let scratch = frame.addr() + 0x20;
        for axis in 0..3usize {
            let near_value = e.mem.u16(near_cursor[axis]) as f64;
            let far_value = e.mem.u16(far_cursor[axis]) as f64;
            let near = f32::from_bits(x87_store32(x87_sub(
                x87_mul(near_value, x87_load32(inverse[axis].to_bits())),
                x87_m32(start_time[axis].to_bits()),
            )));
            let far = f32::from_bits(x87_store32(x87_sub(
                x87_mul(far_value, x87_load32(inverse[axis].to_bits())),
                x87_m32(end_time[axis].to_bits()),
            )));
            e.mem.set_f32(
                near_times + 4 * u32::try_from(axis).expect("index fits in a game word"),
                near,
            );
            e.mem.set_f32(
                far_times + 4 * u32::try_from(axis).expect("index fits in a game word"),
                far,
            );
        }
        e.mem.set_u8(bytes.data, 8);
        let times = |e: &Engine, base: u32| [0u32, 4, 8].map(|o| e.mem.f32(base + o));
        let mut near_axis = pick_smallest(times(e, near_times));
        let mut far_axis = pick_smallest(times(e, far_times));
        loop {
            let near_time = e
                .mem
                .f32(near_times + 4 * u32::try_from(near_axis).expect("index fits in a game word"));
            let far_time = e
                .mem
                .f32(far_times + 4 * u32::try_from(far_axis).expect("index fits in a game word"));
            if near_time > far_time {
                if best < far_time {
                    break;
                }
                // The far cursor of `far_axis` moves.
                let axis = far_axis;
                loop {
                    let cursor = far_cursor[axis];
                    let value = u32::from(e.mem.u16(cursor));
                    let id = u32::from(e.mem.u16(cursor + 2));
                    let toggle = ((value & 1) ^ far_flag[axis]) << axis;
                    xor_byte(e, bytes.data, id, toggle.to_le_bytes()[0]);
                    if e.mem.u8(bytes.data + id) >= 7 {
                        if id == 0 {
                            let two = x87_quiet(e.mem.f32(TWO_FLOAT));
                            e.mem.set_f32(
                                far_times
                                    + 4 * u32::try_from(axis).expect("index fits in a game word"),
                                two,
                            );
                            far_axis = typed_call!(
                                FAMILY,
                                0x00d1_9d10,
                                crate::havok::hkp3axissweep::index_of_the_smallest_of_three_floats(
                                    e, far_times, scratch
                                )
                            ) as usize;
                            break;
                        }
                        let node = e
                            .get(this, Hkp3AxisSweep::nodes)
                            .wrapping_add(id.wrapping_shl(4));
                        if toggle != 0 {
                            let handle = e.mem.u32(node + 0xc);
                            if handle & 1 == 0 {
                                collect_fraction(e, collector, handle, 0, &mut best);
                            }
                        }
                    }
                    let next = cursor.wrapping_add(step[axis] as u32);
                    far_cursor[axis] = next;
                    if e.mem.u16(cursor) != e.mem.u16(next) {
                        let value = e.mem.u16(next) as f64;
                        let time = f32::from_bits(x87_store32(x87_sub(
                            x87_mul(x87_load32(inverse[axis].to_bits()), value),
                            x87_m32(end_time[axis].to_bits()),
                        )));
                        e.mem.set_f32(
                            far_times + 4 * u32::try_from(axis).expect("index fits in a game word"),
                            time,
                        );
                        far_axis = typed_call!(
                            FAMILY,
                            0x00d1_9d10,
                            crate::havok::hkp3axissweep::index_of_the_smallest_of_three_floats(
                                e, far_times, scratch
                            )
                        ) as usize;
                        break;
                    }
                }
            } else {
                if best < near_time {
                    break;
                }
                // The near cursor of `near_axis` moves.
                let axis = near_axis;
                loop {
                    let cursor = near_cursor[axis];
                    let value = e.mem.u8(cursor);
                    let id = u32::from(e.mem.u16(cursor + 2));
                    let toggle = ((value & 1) ^ (near_flag[axis]).to_le_bytes()[0]) << axis;
                    xor_byte(e, bytes.data, id, toggle);
                    if e.mem.u8(bytes.data + id) > 8 {
                        let two = x87_quiet(e.mem.f32(TWO_FLOAT));
                        e.mem.set_f32(
                            near_times
                                + 4 * u32::try_from(axis).expect("index fits in a game word"),
                            two,
                        );
                        near_axis = typed_call!(
                            FAMILY,
                            0x00d1_9d10,
                            crate::havok::hkp3axissweep::index_of_the_smallest_of_three_floats(
                                e, near_times, scratch
                            )
                        ) as usize;
                        break;
                    }
                    let next = cursor.wrapping_add(step[axis] as u32);
                    near_cursor[axis] = next;
                    if e.mem.u16(cursor) != e.mem.u16(next) {
                        let value = e.mem.u16(next) as f64;
                        let time = f32::from_bits(x87_store32(x87_sub(
                            x87_mul(x87_load32(inverse[axis].to_bits()), value),
                            x87_m32(start_time[axis].to_bits()),
                        )));
                        e.mem.set_f32(
                            near_times
                                + 4 * u32::try_from(axis).expect("index fits in a game word"),
                            time,
                        );
                        near_axis = typed_call!(
                            FAMILY,
                            0x00d1_9d10,
                            crate::havok::hkp3axissweep::index_of_the_smallest_of_three_floats(
                                e, near_times, scratch
                            )
                        ) as usize;
                        break;
                    }
                }
            }
        }
    });
    stack_free(e, &bytes, 0);
}

// Typed from 00d175f0
pub fn shift_all_objects(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    shift: u32,
    applied: u32,
    pairs: u32,
) {
    let me = this.addr();
    let mut lanes = load_vec4(e, shift);
    let mut shifts = [0i32; 3];
    for axis in 0..3 {
        let scale = e
            .mem
            .f32(me + SCALE + 4 * u32::try_from(axis).expect("index fits in a game word"));
        let product = x87_mul(x87_load32(scale.to_bits()), x87_m32(lanes[axis].to_bits()));
        let raw = typed_call!(
            crate::crt::FAMILY,
            0x00ec_62f6,
            crate::crt::math::ftol2_x87(e, product)
        );
        let even = raw & 0xffff_ffff_ffff_fffe;
        shifts[axis] = i32::from_le_bytes(even.to_le_bytes()[..4].try_into().unwrap());
        lanes[axis] = x87_fild64_div_m32(i64::from_le_bytes(even.to_le_bytes()), scale);
    }
    store_vec4(e, applied, lanes);
    e.with_stack(0xc, |e, exits| {
        let exits = exits.addr();
        e.mem.set_u32(exits, 0);
        e.mem.set_u32(exits + 4, 0);
        e.mem.set_u32(exits + 8, NOT_OWNED);
        for axis in 0..3usize {
            let array = me + AXIS_ARRAYS[axis];
            let amount = shifts[axis];
            let size = e.mem.i32(array + 4);
            let (mut index, end, step) = if amount < 0 {
                (1i32, size.wrapping_sub(1), 1i32)
            } else {
                (size.wrapping_sub(2), 0i32, -1i32)
            };
            if index == end {
                continue;
            }
            loop {
                let at = e
                    .mem
                    .u32(array)
                    .wrapping_add((index as u32).wrapping_mul(4));
                let value = e.mem.u16(at) as u32;
                if value.wrapping_sub(2) <= 0xfff9 {
                    let bit = value & 1;
                    let sum = amount.wrapping_add(value as i32);
                    let moved = ((sum as u32) & 0xffff_fffe) | bit;
                    let new_value = if (moved as i32) < 0 {
                        bit
                    } else if (moved as i32) < 0xfffc {
                        moved
                    } else {
                        bit | 0xfffc
                    };
                    e.mem.set_u16(
                        at,
                        u16::from_le_bytes([
                            new_value.to_le_bytes()[0],
                            new_value.to_le_bytes()[1],
                        ]),
                    );
                    if new_value == 0 || new_value == 0xfffd {
                        let endpoint_node = e
                            .get(this, Hkp3AxisSweep::nodes)
                            .wrapping_add((e.mem.u16(at + 2) as u32) << 4);
                        let mut values = [(0u32, 0u32); 3];
                        for (slot, array_offset) in AXIS_ARRAYS.iter().enumerate() {
                            let data = e.mem.u32(me + array_offset);
                            let [min_field, max_field] = AXIS_NODE_FIELDS[slot];
                            let min_index = e.mem.u16(endpoint_node + min_field) as u32;
                            let max_index = e.mem.u16(endpoint_node + max_field) as u32;
                            values[slot] = (
                                e.mem.u16(data.wrapping_add(min_index * 4)) as u32,
                                e.mem.u16(data.wrapping_add(max_index * 4)) as u32,
                            );
                        }
                        let handle = e.mem.u32(endpoint_node + 0xc);
                        let node_id = e.mem.u32(handle);
                        move_object_endpoints(e, this, node_id, &values, pairs, exits);
                    }
                }
                index = index.wrapping_add(step);
                if index == end {
                    break;
                }
            }
        }
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(exits + 4, 0);
        let capacity = e.mem.u32(exits + 8);
        if (capacity as i32) >= 0 {
            let heap = e.mem.u32(router + 0x10);
            let data = e.mem.u32(exits);
            e.vcall(heap, 0x10, &args![data, (capacity & CAPACITY_MASK) << 3]);
        }
        e.mem.set_u32(exits, 0);
        e.mem.set_u32(exits + 8, NOT_OWNED);
        typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    });
}

// Typed from 00d182e0
pub fn hkp_3_axis_sweep_destructor(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) {
    let me = this.addr();
    e.mem.set_u32(me, VTABLE);
    let mut index = 0i32;
    let mut offset = 0u32;
    while index < e.mem.i32(me + 0xd0) {
        let overlap = e.mem.u32(me + 0xd8).wrapping_add(offset) + 4;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        release_array(e, heap, overlap, 1);
        index += 1;
        offset = offset.wrapping_add(0x10);
    }
    let markers = e.mem.u32(me + 0xd8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(e, heap, markers)
    );
    for array in AXIS_ARRAYS.iter().rev() {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let heap = e.mem.u32(router + 0x10);
        release_array(e, heap, me + array, 2);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let heap = e.mem.u32(router + 0x10);
    release_array(e, heap, me + 0xa0, 4);
    typed_call!(
        FAMILY,
        0x00d9_70c0,
        crate::havok::methods::hkp_broad_phase_destruct(e, Ptr::new(me))
    );
}

// Typed from 00d18400
pub fn add_object_batch(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    handles: u32,
    boxes: u32,
    pairs: u32,
) {
    let me = this.addr();
    if e.mem.i32(boxes + 4) < 1 {
        return;
    }
    let count = e.mem.i32(handles + 4);
    let old_count = e.get(this, Hkp3AxisSweep::node_count);
    let doubled = count.wrapping_mul(2);
    let new_x = stack_alloc(e, doubled.wrapping_mul(4), 2);
    let new_y = stack_alloc(e, doubled.wrapping_mul(4), 2);
    let new_z = stack_alloc(e, doubled.wrapping_mul(4), 2);
    let new_arrays = [new_x.data, new_y.data, new_z.data];
    e.with_stack(0x30, |e, frame| {
        let candidates = frame.addr();
        let query_box = frame.addr() + 0x10;
        e.mem.set_u32(candidates, 0);
        e.mem.set_u32(candidates + 4, 0);
        e.mem.set_u32(candidates + 8, NOT_OWNED);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if ((e.mem.u32(candidates + 8) & CAPACITY_MASK) as i32) < old_count {
            let allocator = e.mem.u32(router + 0xc);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(candidates),
                    old_count,
                    4u32 as i32
                )
            );
        }
        let wanted = e.get(this, Hkp3AxisSweep::node_count).wrapping_add(count);
        array_reserve_at_least(e, me + 0xa0, wanted, 0x10);
        e.mem.set_i32(me + 0xa4, wanted);

        // The new endpoints, per object, and the union of the boxes.
        let start_min = e.mem.f32(RUNNING_MIN_START);
        let start_max = e.mem.f32(RUNNING_MAX_START);
        let mut running_min = [start_min; 4];
        let mut running_max = [start_max; 4];
        let mut index = 0i32;
        while index < count {
            let box_at = e
                .mem
                .u32(boxes)
                .wrapping_add((index as u32).wrapping_mul(0x20));
            running_min = minps(running_min, load_vec4(e, box_at));
            running_max = maxps(running_max, load_vec4(e, box_at + 0x10));
            let low = quantise_corner_first(e, me, box_at, OFFSET_LOW);
            let high = quantise_corner_first(e, me, box_at + 0x10, OFFSET_HIGH);
            let handle = e.mem.u32(
                e.mem
                    .u32(handles)
                    .wrapping_add((index as u32).wrapping_mul(4)),
            );
            let id = (old_count as u32).wrapping_add(index as u32);
            let nodes = e.get(this, Hkp3AxisSweep::nodes);
            e.mem.set_u32(
                nodes.wrapping_add(id.wrapping_mul(16)).wrapping_add(0xc),
                handle,
            );
            e.mem.set_u32(handle, id);
            for axis in 0..3 {
                let at = new_arrays[axis].wrapping_add((index as u32).wrapping_mul(8));
                e.mem.set_u16(at, (low[axis] & 0xfffe) as u16);
                e.mem.set_u16(
                    at + 2,
                    u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
                );
                e.mem.set_u16(
                    at + 4,
                    u16::from_le_bytes(
                        ((high[axis] & 0xffff) | 1).to_le_bytes()[..2]
                            .try_into()
                            .unwrap(),
                    ),
                );
                e.mem.set_u16(
                    at + 6,
                    u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
                );
            }
            index += 1;
        }
        e.mem.set_i32(me + 0xa4, old_count);

        // The old nodes that overlap the union of the new boxes.
        let bits = alloc_node_bits(e, old_count, false);
        store_vec4(e, query_box, running_min);
        store_vec4(e, query_box + 0x10, running_max);
        let (low, high) = mark_nodes_in_box(e, this, query_box, bits.data);
        for_each_node_in_box(e, this, bits.data, low, high, |e, node, _handle| {
            let size = e.mem.u32(candidates + 4);
            let slot = e.mem.u32(candidates).wrapping_add(size.wrapping_mul(4));
            e.mem.set_u32(slot, node);
            e.mem.set_u32(candidates + 4, size.wrapping_add(1));
        });
        let bits_end = bits
            .data
            .wrapping_add(((old_count >> 5) as u32).wrapping_mul(4))
            .wrapping_add(4);
        stack_free(e, &bits, 2);

        // The nodes join the sweep: sort the new endpoints, merge them into the arrays.
        let wanted = e.get(this, Hkp3AxisSweep::node_count).wrapping_add(count);
        array_reserve_at_least(e, me + 0xa0, wanted, 0x10);
        e.mem.set_i32(me + 0xa4, wanted);
        let nodes = e.get(this, Hkp3AxisSweep::nodes);
        for new in new_arrays {
            if doubled > 1 {
                typed_call!(
                    FAMILY,
                    0x00d1_9fa0,
                    crate::havok::hkp3axissweep::quick_sort_recursive(
                        e,
                        new,
                        0i32,
                        doubled.wrapping_sub(1),
                        bits_end & 0xffff_ff00
                    )
                );
            }
        }
        let mut ends = [0i32; 3];
        for axis in 0..3 {
            ends[axis] = typed_call!(
                FAMILY,
                0x00d1_1e80,
                crate::havok::hkp3axissweep::hkp_bp_axis_insert_tail(
                    e,
                    me + AXIS_ARRAYS[axis],
                    nodes,
                    u32::try_from(axis).expect("index fits in a game word"),
                    new_arrays[axis],
                    doubled
                )
            );
        }
        typed_call!(
            FAMILY,
            0x00d1_9d90,
            crate::havok::hkp3axissweep::merge_x(e, me + 0xac, nodes, ends[0], new_x.data, doubled)
        );
        typed_call!(
            FAMILY,
            0x00d1_9e40,
            crate::havok::hkp3axissweep::merge_y(e, me + 0xb8, nodes, ends[1], new_y.data, doubled)
        );
        typed_call!(
            FAMILY,
            0x00d1_9ef0,
            crate::havok::hkp3axissweep::merge_z(e, me + 0xc4, nodes, ends[2], new_z.data, doubled)
        );
        if e.get(this, Hkp3AxisSweep::marker_count) != 0 {
            let mut marker_index = 0i32;
            while marker_index < e.get(this, Hkp3AxisSweep::marker_count) {
                let marker = e
                    .get(this, Hkp3AxisSweep::markers)
                    .wrapping_add((marker_index as u32).wrapping_shl(4));
                let node = (e.mem.u16(marker) as u32)
                    .wrapping_shl(4)
                    .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
                let max_y = e.mem.u16(node + 4).wrapping_add(u16::from_le_bytes([
                    doubled.to_le_bytes()[0],
                    doubled.to_le_bytes()[1],
                ]));
                e.mem.set_u16(node + 4, max_y);
                let max_z = e.mem.u16(node + 6).wrapping_add(u16::from_le_bytes([
                    doubled.to_le_bytes()[0],
                    doubled.to_le_bytes()[1],
                ]));
                e.mem.set_u16(node + 6, max_z);
                marker_index += 1;
            }
        }

        // The new nodes, sorted by `min_x`.
        let new_nodes = stack_alloc(e, count.wrapping_add(1).wrapping_mul(16), 4);
        let new_keys = stack_alloc(e, count.wrapping_add(4).wrapping_mul(4), 2);
        let new_scratch = stack_alloc(e, count.wrapping_add(4).wrapping_mul(4), 2);
        let mut position = 0u32;
        while (position as i32) < count {
            let id = (old_count as u32).wrapping_add(position);
            let node = e
                .get(this, Hkp3AxisSweep::nodes)
                .wrapping_add(id.wrapping_shl(4));
            let key_at = new_keys.data.wrapping_add(position.wrapping_mul(4));
            e.mem.set_u16(
                key_at + 2,
                u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            );
            let min_x = e.mem.u16(node + 8);
            e.mem.set_u16(key_at, min_x);
            position += 1;
        }
        let end_key = new_keys.data.wrapping_add((count as u32).wrapping_mul(4));
        e.mem.set_u16(end_key + 4, 0xffff);
        e.mem.set_u16(end_key, 0xffff);
        e.mem.set_u16(end_key + 8, 0xffff);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_fcf0,
            crate::havok::world_utilities::hkradixsort_sdk::hk_radix_sort_sort16(
                e,
                crate::word_as(new_keys.data),
                crate::word_as((count.wrapping_add(3) as u32 & 0xffff_fffc) as i32),
                crate::word_as(new_scratch.data)
            )
        );
        for position in 0..count.max(0) as u32 {
            let id = e.mem.u16(new_keys.data + 4 * position + 2) as u32;
            let node = id
                .wrapping_shl(4)
                .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
            copy_node(e, node, new_nodes.data + 16 * position);
        }
        let new_nodes_end = new_nodes.data.wrapping_add((count as u32).wrapping_shl(4));
        e.mem.set_u16(new_nodes_end + 8, 0xffff);
        stack_free(e, &new_scratch, 2);
        stack_free(e, &new_keys, 2);

        // The collected old nodes, sorted by `min_x`.
        let found = e.mem.i32(candidates + 4);
        let old_nodes = stack_alloc(e, found.wrapping_add(1).wrapping_mul(16), 4);
        let old_keys = stack_alloc(e, found.wrapping_add(4).wrapping_mul(4), 2);
        let old_scratch = stack_alloc(e, found.wrapping_add(4).wrapping_mul(4), 2);
        let nodes = e.get(this, Hkp3AxisSweep::nodes);
        let mut position = 0i32;
        while position < found {
            let node = e.mem.u32(
                e.mem
                    .u32(candidates)
                    .wrapping_add((position as u32).wrapping_mul(4)),
            );
            let key_at = old_keys
                .data
                .wrapping_add((position as u32).wrapping_mul(4));
            e.mem.set_u16(
                key_at + 2,
                u16::from_le_bytes(
                    (node.wrapping_sub(nodes) as i32 >> 4).to_le_bytes()[..2]
                        .try_into()
                        .unwrap(),
                ),
            );
            let min_x = e.mem.u16(node + 8);
            e.mem.set_u16(key_at, min_x);
            position += 1;
        }
        let end_key = old_keys.data.wrapping_add((found as u32).wrapping_mul(4));
        e.mem.set_u16(end_key + 4, 0xffff);
        e.mem.set_u16(end_key, 0xffff);
        e.mem.set_u16(end_key + 8, 0xffff);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_fcf0,
            crate::havok::world_utilities::hkradixsort_sdk::hk_radix_sort_sort16(
                e,
                crate::word_as(old_keys.data),
                crate::word_as((found.wrapping_add(3) as u32 & 0xffff_fffc) as i32),
                crate::word_as(old_scratch.data)
            )
        );
        for position in 0..found.max(0) as u32 {
            let id = e.mem.u16(old_keys.data + 4 * position + 2) as u32;
            let node = id
                .wrapping_shl(4)
                .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
            copy_node(e, node, old_nodes.data + 16 * position);
        }
        let old_nodes_end = old_nodes.data.wrapping_add((found as u32).wrapping_shl(4));
        e.mem.set_u16(old_nodes_end + 8, 0xffff);
        stack_free(e, &old_scratch, 2);
        stack_free(e, &old_keys, 2);

        typed_call!(
            FAMILY,
            0x00d1_38a0,
            crate::havok::hkp3axissweep::collide_1_axis_one_list(
                e,
                me,
                new_nodes.data,
                count,
                pairs
            )
        );
        typed_call!(
            FAMILY,
            0x00d1_3620,
            crate::havok::hkp3axissweep::collide_1_axis(
                e,
                this.cast(),
                new_nodes.data,
                count,
                old_nodes.data,
                found,
                0i32,
                pairs
            )
        );
        stack_free(e, &old_nodes, 4);
        stack_free(e, &new_nodes, 4);
        e.mem.set_u32(candidates + 4, 0);
        release_stack_array(e, candidates, 2);
        e.mem.set_u32(candidates, 0);
        e.mem.set_u32(candidates + 8, NOT_OWNED);
    });
    stack_free(e, &new_z, 2);
    stack_free(e, &new_y, 2);
    stack_free(e, &new_x, 2);
}

// Typed from 00d193e0
pub fn remove_object_batch(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, objects: u32, pairs: u32) {
    let me = this.addr();
    let total = e.get(this, Hkp3AxisSweep::node_count);
    let removed_count = e.mem.i32(objects + 4);
    e.with_stack(0x40, |e, frame| {
        let tombstone = frame.addr();
        let bounds = frame.addr() + 0x10;
        let removed = frame.addr() + 0x20;
        let mapping = frame.addr() + 0x2c;

        // The removed nodes' copies, then the box and the sort keys.
        let copies = stack_alloc(e, removed_count.wrapping_add(1).wrapping_mul(16), 4);
        let first_object = e.mem.u32(e.mem.u32(objects));
        let first_node = e
            .mem
            .u32(first_object)
            .wrapping_shl(4)
            .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
        copy_node(e, first_node, bounds);
        let keys = stack_alloc(e, removed_count.wrapping_add(4).wrapping_mul(4), 2);
        let mut index = 0u32;
        while (index as i32) < removed_count {
            let element = e
                .mem
                .u32(e.mem.u32(objects).wrapping_add(index.wrapping_mul(4)));
            let id = e.mem.u32(element);
            let node = id
                .wrapping_shl(4)
                .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
            let key_at = keys.data.wrapping_add(index.wrapping_mul(4));
            e.mem.set_u16(
                key_at + 2,
                u16::from_le_bytes([id.to_le_bytes()[0], id.to_le_bytes()[1]]),
            );
            let min_x = e.mem.u16(node + 8);
            e.mem.set_u16(key_at, min_x);
            if min_x < e.mem.u16(bounds + 8) {
                e.mem.set_u16(bounds + 8, min_x);
            }
            let min_y = e.mem.u16(node);
            if min_y < e.mem.u16(bounds) {
                e.mem.set_u16(bounds, min_y);
            }
            let min_z = e.mem.u16(node + 2);
            if min_z < e.mem.u16(bounds + 2) {
                e.mem.set_u16(bounds + 2, min_z);
            }
            let max_x = e.mem.u16(node + 0xa);
            if max_x > e.mem.u16(bounds + 0xa) {
                e.mem.set_u16(bounds + 0xa, max_x);
            }
            let max_y = e.mem.u16(node + 4);
            if max_y > e.mem.u16(bounds + 4) {
                e.mem.set_u16(bounds + 4, max_y);
            }
            let max_z = e.mem.u16(node + 6);
            if max_z > e.mem.u16(bounds + 6) {
                e.mem.set_u16(bounds + 6, max_z);
            }
            index += 1;
        }
        let scratch = stack_alloc(e, removed_count.wrapping_add(4).wrapping_mul(4), 2);
        let end_key = keys
            .data
            .wrapping_add((removed_count as u32).wrapping_mul(4));
        e.mem.set_u16(end_key + 4, 0xffff);
        e.mem.set_u16(end_key, 0xffff);
        e.mem.set_u16(end_key + 8, 0xffff);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_fcf0,
            crate::havok::world_utilities::hkradixsort_sdk::hk_radix_sort_sort16(
                e,
                crate::word_as(keys.data),
                crate::word_as((removed_count.wrapping_add(3) as u32 & 0xffff_fffc) as i32),
                crate::word_as(scratch.data)
            )
        );
        if removed_count > 0 {
            for position in 0..removed_count as u32 {
                let id = e.mem.u16(keys.data + 4 * position + 2) as u32;
                let node = id
                    .wrapping_shl(4)
                    .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
                copy_node(e, node, copies.data + 16 * position);
                let handle = e.mem.u32(node + 0xc);
                e.mem.set_u32(handle, 0);
                e.mem.set_u32(node + 0xc, tombstone);
            }
        }
        let copies_end = copies
            .data
            .wrapping_add((removed_count as u32).wrapping_shl(4));
        e.mem.set_u16(copies_end + 8, 0xffff);
        stack_free(e, &scratch, 2);
        stack_free(e, &keys, 2);

        // The ids of the nodes that moved, as a local array on the stack allocator.
        let marker_count = e.get(this, Hkp3AxisSweep::marker_count);
        let wanted = marker_count.wrapping_add(removed_count);
        e.mem.set_u32(removed, 0);
        e.mem.set_u32(removed + 4, 0);
        e.mem.set_u32(removed + 8, NOT_OWNED);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        if ((e.mem.u32(removed + 8) & CAPACITY_MASK) as i32) < wanted {
            let allocator = e.mem.u32(router + 0xc);
            typed_call!(
                FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    Ptr::new(allocator),
                    Ptr::new(removed),
                    wanted,
                    4u32 as i32
                )
            );
        }

        // The map from old to new node index and the nodes that may overlap the box.
        let map = stack_alloc(e, total.wrapping_mul(4), 2);
        e.mem.set_u32(mapping, map.data);
        e.mem.set_u32(
            mapping + 4,
            if map.capacity == NOT_OWNED {
                0
            } else {
                map.capacity
            },
        );
        e.mem.set_u32(mapping + 8, map.capacity);
        let candidates = stack_alloc(
            e,
            total
                .wrapping_sub(removed_count)
                .wrapping_add(4)
                .wrapping_mul(4),
            2,
        );
        let set_map = |e: &mut Engine, at: i32, value: i32| {
            e.mem
                .set_i32(map.data.wrapping_add((at as u32).wrapping_mul(4)), value);
        };
        let mut last = total.wrapping_sub(1);
        e.mem.set_u32(map.data, 0);
        let mut current = 1i32;
        let mut survivors = 0u32;
        if last >= current {
            loop {
                let nodes = e.get(this, Hkp3AxisSweep::nodes);
                let last_node = nodes.wrapping_add((last as u32).wrapping_shl(4));
                let current_node = nodes.wrapping_add((current as u32).wrapping_shl(4));
                if e.mem.u32(last_node + 0xc) == tombstone {
                    set_map(e, last, -1);
                    last = last.wrapping_sub(1);
                    current = current.wrapping_sub(1);
                } else {
                    let mut test_overlap = true;
                    if e.mem.u32(current_node + 0xc) == tombstone {
                        copy_node(e, last_node, current_node);
                        set_map(e, last, current);
                        last = last.wrapping_sub(1);
                        set_map(e, current, -1);
                        let size = e.mem.u32(removed + 4);
                        let slot = e.mem.u32(removed).wrapping_add(size.wrapping_mul(4));
                        e.mem.set_i32(slot, current);
                        e.mem.set_u32(removed + 4, size.wrapping_add(1));
                        let handle = e.mem.u32(current_node + 0xc);
                        if handle & 1 == 0 {
                            e.mem.set_i32(handle, current);
                        } else {
                            let markers = e.get(this, Hkp3AxisSweep::markers);
                            e.mem.set_u16(
                                markers.wrapping_add(handle & 0xffff_fffe),
                                u16::from_le_bytes([
                                    current.to_le_bytes()[0],
                                    current.to_le_bytes()[1],
                                ]),
                            );
                            test_overlap = false;
                        }
                    } else {
                        set_map(e, current, current);
                    }
                    if test_overlap {
                        let high_minus_low =
                            e.mem.u32(current_node + 4).wrapping_sub(e.mem.u32(bounds));
                        let low_minus_high =
                            e.mem.u32(bounds + 4).wrapping_sub(e.mem.u32(current_node));
                        if (high_minus_low | low_minus_high) & 0x8000_8000 == 0 {
                            let node_min_x = e.mem.u16(current_node + 8);
                            let signs = e
                                .mem
                                .u16(current_node + 0xa)
                                .wrapping_sub(e.mem.u16(bounds + 8))
                                | e.mem.u16(current_node + 4).wrapping_sub(e.mem.u16(bounds))
                                | e.mem.u16(bounds + 4).wrapping_sub(e.mem.u16(current_node))
                                | e.mem.u16(bounds + 0xa).wrapping_sub(node_min_x);
                            if signs & 0x8000 == 0 {
                                let at = candidates.data.wrapping_add(survivors.wrapping_mul(4));
                                e.mem.set_u16(at, node_min_x);
                                e.mem.set_u16(
                                    at + 2,
                                    u16::from_le_bytes([
                                        current.to_le_bytes()[0],
                                        current.to_le_bytes()[1],
                                    ]),
                                );
                                survivors += 1;
                            }
                        }
                    }
                }
                current = current.wrapping_add(1);
                if current > last {
                    break;
                }
            }
        }
        let new_count = last.wrapping_add(1);
        array_reserve_at_least(e, me + 0xa0, new_count, 0x10);
        e.mem.set_i32(me + 0xa4, new_count);

        // The surviving candidates, sorted by `min_x`.
        let neighbours = stack_alloc(e, (survivors as i32).wrapping_add(1).wrapping_mul(16), 4);
        let neighbour_scratch =
            stack_alloc(e, (survivors as i32).wrapping_add(4).wrapping_mul(4), 2);
        let end_candidate = candidates.data.wrapping_add(survivors.wrapping_mul(4));
        e.mem.set_u16(end_candidate, 0xffff);
        e.mem.set_u16(end_candidate + 8, 0xffff);
        e.mem.set_u16(end_candidate + 4, 0xffff);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d9_fcf0,
            crate::havok::world_utilities::hkradixsort_sdk::hk_radix_sort_sort16(
                e,
                crate::word_as(candidates.data),
                crate::word_as((survivors.wrapping_add(3) & 0xffff_fffc) as i32),
                crate::word_as(neighbour_scratch.data)
            )
        );
        for position in 0..survivors {
            let id = e.mem.u16(candidates.data + 4 * position + 2) as u32;
            let node = id
                .wrapping_shl(4)
                .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
            copy_node(e, node, neighbours.data + 16 * position);
        }
        let neighbours_end = neighbours.data.wrapping_add(survivors.wrapping_shl(4));
        e.mem.set_u16(neighbours_end + 8, 0xffff);
        stack_free(e, &neighbour_scratch, 2);

        typed_call!(
            FAMILY,
            0x00d1_38a0,
            crate::havok::hkp3axissweep::collide_1_axis_one_list(
                e,
                me,
                copies.data,
                removed_count,
                pairs
            )
        );
        typed_call!(
            FAMILY,
            0x00d1_3620,
            crate::havok::hkp3axissweep::collide_1_axis(
                e,
                this.cast(),
                copies.data,
                removed_count,
                neighbours.data,
                survivors as i32,
                1i32,
                pairs
            )
        );
        let nodes = e.get(this, Hkp3AxisSweep::nodes);
        typed_call!(
            FAMILY,
            0x00d1_a040,
            crate::havok::hkp3axissweep::compact_x(e, me + 0xac, nodes, mapping)
        );
        let nodes = e.get(this, Hkp3AxisSweep::nodes);
        typed_call!(
            FAMILY,
            0x00d1_a0e0,
            crate::havok::hkp3axissweep::compact_y(e, me + 0xb8, nodes, mapping)
        );
        let nodes = e.get(this, Hkp3AxisSweep::nodes);
        typed_call!(
            FAMILY,
            0x00d1_a180,
            crate::havok::hkp3axissweep::compact_z(e, me + 0xc4, nodes, mapping)
        );

        // The markers' nodes lose the removed endpoints and their overlap lists are remapped.
        if e.get(this, Hkp3AxisSweep::marker_count) != 0 {
            let shrink = u16::from_le_bytes(
                (removed_count.wrapping_mul(2)).to_le_bytes()[..2]
                    .try_into()
                    .unwrap(),
            );
            let mut marker_index = 0i32;
            while marker_index < e.get(this, Hkp3AxisSweep::marker_count) {
                let marker = e
                    .get(this, Hkp3AxisSweep::markers)
                    .wrapping_add((marker_index as u32).wrapping_shl(4));
                let node = (e.mem.u16(marker) as u32)
                    .wrapping_shl(4)
                    .wrapping_add(e.get(this, Hkp3AxisSweep::nodes));
                let max_y = e.mem.u16(node + 4).wrapping_sub(shrink);
                e.mem.set_u16(node + 4, max_y);
                let max_z = e.mem.u16(node + 6).wrapping_sub(shrink);
                e.mem.set_u16(node + 6, max_z);
                let mut kept = 0u32;
                let mut position = 0i32;
                while position < e.mem.i32(marker + 8) {
                    let overlap = e.mem.u32(marker + 4);
                    let old = e
                        .mem
                        .u16(overlap.wrapping_add((position as u32).wrapping_mul(2)))
                        as u32;
                    let mapped = e.mem.i32(map.data.wrapping_add(old.wrapping_mul(4)));
                    if mapped >= 0 {
                        e.mem.set_u16(
                            overlap.wrapping_add(kept.wrapping_mul(2)),
                            u16::from_le_bytes([mapped.to_le_bytes()[0], mapped.to_le_bytes()[1]]),
                        );
                        kept += 1;
                    }
                    position += 1;
                }
                array_reserve_at_least(e, marker + 4, kept as i32, 2);
                e.mem.set_u32(marker + 8, kept);
                marker_index += 1;
            }
        }
        let mut moved = 0u32;
        while (moved as i32) < e.mem.i32(removed + 4) {
            let node = e
                .mem
                .u32(e.mem.u32(removed).wrapping_add(moved.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00d1_1790,
                crate::havok::hkp3axissweep::fix_deterministic_order_after_node_id_was_decreased(
                    e,
                    this.cast(),
                    node
                )
            );
            moved += 1;
        }
        stack_free(e, &neighbours, 4);
        stack_free(e, &candidates, 2);
        stack_free(e, &map, 2);
        e.mem.set_u32(removed + 4, 0);
        release_stack_array(e, removed, 2);
        e.mem.set_u32(removed, 0);
        e.mem.set_u32(removed + 8, NOT_OWNED);
        stack_free(e, &copies, 4);
    });
}

impl EndpointMove {
    fn min_field(&self) -> u32 {
        AXIS_NODE_FIELDS[self.axis][0]
    }

    fn max_field(&self) -> u32 {
        AXIS_NODE_FIELDS[self.axis][1]
    }
}

fn low_half(word: u32) -> u16 {
    let [lo, hi, _, _] = word.to_le_bytes();
    u16::from_le_bytes([lo, hi])
}

fn merge_endpoints_from_back(
    e: &mut Engine,
    table: u32,
    array: u32,
    nodes: u32,
    end: i32,
    new_endpoints: u32,
    count: i32,
) {
    let data = e.mem.u32(array);
    let mut old_at = data
        .wrapping_add((end.wrapping_sub(count) as u32).wrapping_mul(4))
        .wrapping_sub(4);
    let mut new_at = new_endpoints
        .wrapping_add((count as u32).wrapping_mul(4))
        .wrapping_sub(4);
    let mut old_value = e.mem.u16(old_at) as u32;
    let mut new_value = e.mem.u16(new_at) as u32;
    let mut index = end.wrapping_sub(1);
    let mut to = data.wrapping_add((index as u32).wrapping_mul(4));
    loop {
        let from = if old_value > new_value {
            old_at
        } else {
            new_at
        };
        let endpoint = e.mem.u32(from);
        e.mem.set_u32(to, endpoint);
        let field = e.mem.u32(table + (e.mem.u16(from) as u32 & 1) * 4);
        let id = e.mem.u16(from + 2) as u32;
        e.mem.set_u16(
            nodes.wrapping_add(id << 4).wrapping_add(field),
            low_half(index as u32),
        );
        to = to.wrapping_sub(4);
        index = index.wrapping_sub(1);
        if old_value > new_value {
            old_at = old_at.wrapping_sub(4);
            old_value = e.mem.u16(old_at) as u32;
            continue;
        }
        new_at = new_at.wrapping_sub(4);
        new_value = e.mem.u16(new_at) as u32;
        if new_at < new_endpoints {
            break;
        }
    }
}

fn compact_endpoints(e: &mut Engine, table: u32, array: u32, nodes: u32, mapping: u32) {
    let data = e.mem.u32(array);
    let end = data.wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    let mut cursor = data;
    let mut to = data;
    let mut kept = 0u32;
    while cursor < end {
        let id = e.mem.u16(cursor + 2) as u32;
        let table_base = e.mem.u32(mapping);
        let mapped = e.mem.i32(table_base.wrapping_add(id.wrapping_mul(4)));
        if mapped >= 0 {
            let endpoint = e.mem.u32(cursor);
            e.mem.set_u32(to, endpoint);
            e.mem.set_u16(to + 2, low_half(mapped as u32));
            let field = e.mem.u32(table + (e.mem.u16(cursor) as u32 & 1) * 4);
            e.mem.set_u16(
                (mapped as u32)
                    .wrapping_shl(4)
                    .wrapping_add(field)
                    .wrapping_add(nodes),
                low_half(kept),
            );
            to += 4;
            kept += 1;
        }
        cursor += 4;
    }
    array_reserve_at_least(e, array, kept as i32, 4);
    e.mem.set_u32(array + 4, kept);
}

// Typed from 00d11470
pub fn boxes_overlap(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    first_index: u32,
    second_index: u32,
) -> bool {
    let nodes = e.get(this, Hkp3AxisSweep::nodes);
    let second = nodes + e.mem.u32(second_index) * 16;
    let first = nodes + e.mem.u32(first_index) * 16;
    let word = |e: &Engine, node: u32, off: u32| e.mem.u16(node + off);
    let mut bits = word(e, second, 10).wrapping_sub(word(e, first, 8));
    bits |= word(e, first, 10).wrapping_sub(word(e, second, 8));
    bits |= word(e, second, 4).wrapping_sub(word(e, first, 0));
    bits |= word(e, first, 4).wrapping_sub(word(e, second, 0));
    if bits & 0x8000 != 0 {
        return false;
    }
    let high = e.mem.u32(second + 4).wrapping_sub(e.mem.u32(first));
    let low = e.mem.u32(first + 4).wrapping_sub(e.mem.u32(second));
    (high | low) & 0x8000_8000 == 0
}

// Typed from 00d19d90
pub fn merge_x(e: &mut Engine, array: u32, nodes: u32, end: i32, new_endpoints: u32, count: i32) {
    merge_endpoints_from_back(e, NODE_FIELD_TABLE, array, nodes, end, new_endpoints, count);
}

// Typed from 00d19e40
pub fn merge_y(e: &mut Engine, array: u32, nodes: u32, end: i32, new_endpoints: u32, count: i32) {
    merge_endpoints_from_back(
        e,
        NODE_FIELD_TABLE + 8,
        array,
        nodes,
        end,
        new_endpoints,
        count,
    );
}

// Typed from 00d19ef0
pub fn merge_z(e: &mut Engine, array: u32, nodes: u32, end: i32, new_endpoints: u32, count: i32) {
    merge_endpoints_from_back(
        e,
        NODE_FIELD_TABLE + 16,
        array,
        nodes,
        end,
        new_endpoints,
        count,
    );
}

// Typed from 00d1a040
pub fn compact_x(e: &mut Engine, array: u32, nodes: u32, mapping: u32) {
    compact_endpoints(e, NODE_FIELD_TABLE, array, nodes, mapping);
}

// Typed from 00d1a0e0
pub fn compact_y(e: &mut Engine, array: u32, nodes: u32, mapping: u32) {
    compact_endpoints(e, NODE_FIELD_TABLE + 8, array, nodes, mapping);
}

// Typed from 00d1a180
pub fn compact_z(e: &mut Engine, array: u32, nodes: u32, mapping: u32) {
    compact_endpoints(e, NODE_FIELD_TABLE + 16, array, nodes, mapping);
}

// Typed from 00d142b0
pub fn add_integer_box(
    e: &mut Engine,
    this: Ptr<Hkp3AxisSweep>,
    handle: u32,
    aabb: u32,
    pairs: u32,
) {
    let me = this.addr();
    let mut bounds = [(0u16, 0u16); 3];
    for (axis, range) in bounds.iter_mut().enumerate() {
        let at = aabb.wrapping_add(4 * u32::try_from(axis).expect("three axes"));
        let upper = e.mem.u32(at.wrapping_add(16)) >> 15;
        let high = if upper == 0xffff { upper } else { upper + 1 };
        *range = (((e.mem.u32(at) >> 15) & 0xfffe) as u16, low_half(high | 1));
    }
    let node_id = e.get(this, Hkp3AxisSweep::node_count) as u32;
    let array = me + 0xa0;
    array_make_room(e, array, 16);
    let count = e.mem.u32(array + 4);
    let node = e.mem.u32(array).wrapping_add(count << 4);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
    let nodes = e.mem.u32(array);
    for (axis, (low_at, high_at)) in [(8, 10), (0, 4), (2, 6)].into_iter().enumerate() {
        let (low, high) = bounds[axis];
        typed_call!(
            FAMILY,
            0x00d1_1da0,
            crate::havok::hkp3axissweep::hkp_bp_axis_insert(
                e,
                me + AXIS_ARRAYS[axis],
                nodes,
                node_id,
                low,
                high,
                node + low_at,
                node + high_at
            )
        );
    }
    typed_call!(
        FAMILY,
        0x00d1_0b30,
        crate::havok::hkp3axissweep::new_node_raises_the_indices_above_its_endpoints(
            e, me, nodes, node_id, node
        )
    );
    e.mem.set_u32(node + 12, handle);
    e.mem.set_u32(handle, node_id);
    let count = e.get(this, Hkp3AxisSweep::node_count);
    let block = alloc_node_bits(e, count, false);
    typed_call!(
        FAMILY,
        0x00d1_12c0,
        crate::havok::hkp3axissweep::set_bits_based_on_x_interval(
            e,
            this,
            count,
            i32::from(bounds[0].0),
            Ptr::new(node),
            low_half(node_id),
            block.data
        )
    );
    for_each_marked_node(e, this, block.data, |e, other| {
        if !records_overlap(e, other, node) {
            return;
        }
        let other_handle = e.mem.u32(other + 12);
        if other_handle & 1 == 0 {
            push_pair(e, pairs, handle, other_handle);
        } else {
            let markers = e.get(this, Hkp3AxisSweep::markers);
            marker_overlap_add(
                e,
                markers.wrapping_add(other_handle & !1),
                low_half(node_id),
            );
        }
    });
    stack_free(e, &block, 2);
}

/// The batch's 46 registered entries.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x00d1_0b30, new_node_raises_the_indices_above_its_endpoints(u32, u32, u32, u32)),
        entry!(0x00d1_0c40, indices_above_a_limit_move_by_delta(u32, u32, i32, u32)),
        entry!(0x00d1_0d10, removed_node_lowers_the_indices_above_its_endpoints(u32, u32, u32, u32)),
        entry!(0x00d1_0e10, get_extents(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_0ea0, hkp_bp_axis_find(u32, u32, u32, u16) -> u32),
        entry!(0x00d1_0f00, shift_broad_phase(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_1020, set_32_bit_offset_and_scale(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_12c0, set_bits_based_on_x_interval(Ptr<Hkp3AxisSweep>, i32, i32, Ptr<HkpBpNode>, u16, u32)),
        entry!(0x00d1_1470, boxes_overlap(Ptr<Hkp3AxisSweep>, u32, u32) -> bool),
        entry!(0x00d1_14e0, add_object(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_1650, get_aabb_from_node(Ptr<Hkp3AxisSweep>, Ptr<HkpBpNode>, u32)),
        entry!(0x00d1_1790, fix_deterministic_order_after_node_id_was_decreased(Ptr<Hkp3AxisSweep>, u32)),
        entry!(0x00d1_1960, two_elements_are_removed_from_an_array(u32, u32, u32)),
        entry!(0x00d1_19e0, calc_content_statistics(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_1d00, ended_overlap_is_a_pair_or_leaves_the_marker(u32, u32, u16, u32, u32)),
        entry!(0x00d1_1da0, hkp_bp_axis_insert(u32, u32, u32, u16, u16, u32, u32)),
        entry!(0x00d1_1e80, hkp_bp_axis_insert_tail(u32, u32, u32, u32, i32) -> i32),
        entry!(0x00d1_2040, update_aabbs(Ptr<Hkp3AxisSweep>, u32, u32, i32, u32, u32)),
        entry!(0x00d1_2b80, update_aabbs_uint32(Ptr<Hkp3AxisSweep>, u32, u32, i32, u32, u32)),
        entry!(0x00d1_3620, collide_1_axis(Ptr<Hkp3AxisSweep>, u32, i32, u32, i32, i32, u32)),
        entry!(0x00d1_38a0, collide_1_axis_one_list(u32, u32, i32, u32)),
        entry!(0x00d1_3950, calc_aabb_cache_internal(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_3bd0, hkp_3_axis_sweep(Ptr<Hkp3AxisSweep>, u32, u32, i32) -> Ptr<Hkp3AxisSweep>),
        entry!(0x00d1_4100, re_query_single_object(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_42b0, add_integer_box(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_4600, remove_object(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_4ef0, query_single_aabb(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_54a0, query_single_aabb_with_collector(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_59a0, calc_aabb_cache(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_5f10, calc_aabb_cache_ov2(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_5fc0, defragment(Ptr<Hkp3AxisSweep>)),
        entry!(0x00d1_6300, cast_ray(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_6c50, cast_aabb(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_75f0, shift_all_objects(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_82e0, hkp_3_axis_sweep_destructor(Ptr<Hkp3AxisSweep>)),
        entry!(0x00d1_8400, add_object_batch(Ptr<Hkp3AxisSweep>, u32, u32, u32)),
        entry!(0x00d1_93e0, remove_object_batch(Ptr<Hkp3AxisSweep>, u32, u32)),
        entry!(0x00d1_9d10, index_of_the_smallest_of_three_floats(u32, u32) -> u32),
        entry!(0x00d1_9d90, merge_x(u32, u32, i32, u32, i32)),
        entry!(0x00d1_9e40, merge_y(u32, u32, i32, u32, i32)),
        entry!(0x00d1_9ef0, merge_z(u32, u32, i32, u32, i32)),
        entry!(0x00d1_9fa0, quick_sort_recursive(u32, i32, i32, u32)),
        entry!(0x00d1_a040, compact_x(u32, u32, u32)),
        entry!(0x00d1_a0e0, compact_y(u32, u32, u32)),
        entry!(0x00d1_a180, compact_z(u32, u32, u32)),
        entry!(0x00d1_a220, value_only_sort_orders_endpoints_by_value(u32, i32, i32, u32)),
    ]
}
