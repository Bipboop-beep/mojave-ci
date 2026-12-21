//! Exercise the three-axis sweep broad phase slots and helpers at both precisions.

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::havok::hkp3axissweep as sweep;
use engine_typed::havok::hkp3axissweep::{Hkp3AxisSweep, HkpBpNode};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ARRAY_GROW: u32 = 0x00c9_0940;
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const BASE_CONSTRUCTOR: u32 = 0x00d9_7010;
const BASE_DESTRUCTOR: u32 = 0x00d9_70c0;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const EASY_ALLOC: u32 = 0x00c8_5690;
const EASY_FREE: u32 = 0x00c8_56c0;
const ELEVEN_DOUBLE: u32 = 0x0103_5718;
const ELEVEN_FLOAT: u32 = 0x0105_0cb0;
const FLOAT_TO_INT64: u32 = 0x00ec_62f6;
const HALF_DOUBLE: u32 = 0x0101_1588;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const NEG_TWO_FLOAT: u32 = 0x0104_a494;
const NODE_FIELD_TABLE: u32 = 0x011b_37a4;
const ONES: u32 = 0x010c_7170;
const QUANTISE_ADD: u32 = 0x011b_3770;
const QUANTISE_MAX: u32 = 0x011b_3790;
const QUANTISE_MAX_32: u32 = 0x011b_6d70;
const QUANTISE_MIN_32: u32 = 0x0126_7e30;
const RADIX_SORT_16: u32 = 0x00d9_fcf0;
const RUNNING_MAX_START: u32 = 0x0104_e148;
const RUNNING_MIN_START: u32 = 0x0104_da48;
const SCALE_FLOAT: u32 = 0x010c_d5b0;
const SIGN_MASK: u32 = 0x010c_44d0;
const STATISTICS_ADD_NORMAL_CHUNK: u32 = 0x00d0_6fb0;
const STATISTICS_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const TEN_FLOAT: u32 = 0x0101_7b78;
const TINY_DOUBLE: u32 = 0x010c_9300;
const TWO_FLOAT: u32 = 0x0101_62c0;
const UNIT_FLOAT: u32 = 0x0101_2068;
const VTABLE: u32 = 0x010c_d5cc;
const ZERO_FLOAT: u32 = 0x0101_1d78;
const ALLOCATOR_VTABLES: u32 = 0x0030_3000;
const BUMP_REGION: u32 = 0x0034_0000;
const COLLECTOR_VTABLE: u32 = 0x0030_4000;
const FAKE_COLLECT: u32 = 0x7000_0004;
const FAKE_HEAP_NOOP: u32 = 0x7000_0003;
const FAKE_STACK_ALLOC: u32 = 0x7000_0001;
const FAKE_STACK_FREE: u32 = 0x7000_0002;
const FAKE_STATISTICS: u32 = 0x7000_0005;
const HEAP_ALLOCATOR: u32 = 0x0030_2000;
const ROUTER: u32 = 0x0030_0000;
const STACK_ALLOCATOR: u32 = 0x0030_1000;

fn fake_allocated_size(_: &mut Engine, a: &[u32]) -> Ret {
    a[1].into_ret()
}

fn fake_collect(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        st0: e.mem.f32(a[0] + 8) as f64,
        ..Ret::default()
    }
}

fn fake_easy_alloc(e: &mut Engine, a: &[u32]) -> Ret {
    e.mem.alloc(a[1]).into_ret()
}

fn fake_float_to_int64(_: &mut Engine, a: &[u32]) -> Ret {
    let value = f64::from_bits(a[0] as u64 | (a[1] as u64) << 32);
    (value as i64 as u64).into_ret()
}

fn fake_grow(e: &mut Engine, a: &[u32]) -> Ret {
    let capacity = e.mem.u32(a[1] + 8) & CAPACITY_MASK;
    grow_to(e, a[1], (capacity * 2).max(4), a[2]);
    Ret::default()
}

fn fake_radix_sort(e: &mut Engine, a: &[u32]) -> Ret {
    let mut entries: Vec<u32> = (0..a[1]).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
    entries.sort_by_key(|entry| entry & 0xffff);
    for (i, entry) in entries.iter().enumerate() {
        e.mem.set_u32(a[0] + 4 * i as u32, *entry);
    }
    Ret::default()
}

fn fake_reserve(e: &mut Engine, a: &[u32]) -> Ret {
    grow_to(e, a[1], a[2], a[3]);
    Ret::default()
}

fn fake_router(_: &mut Engine, _: &[u32]) -> Ret {
    ROUTER.into_ret()
}

fn fake_stack_alloc(e: &mut Engine, a: &[u32]) -> Ret {
    let bytes = e.mem.u32(a[1]);
    e.mem.alloc(bytes).into_ret()
}

fn noop(_: &mut Engine, _: &[u32]) -> Ret {
    Ret::default()
}

fn put_f32s(e: &mut Engine, addr: u32, values: &[f32]) {
    e.map(addr, 4 * values.len() as u32);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_f32(addr + 4 * i as u32, *v);
    }
}

fn put_nodes(e: &mut Engine, nodes: &[[u16; 6]]) -> u32 {
    let at = e.mem.alloc(16 * nodes.len() as u32 + 16);
    for (i, node) in nodes.iter().enumerate() {
        for (field, value) in node.iter().enumerate() {
            e.mem.set_u16(at + 16 * i as u32 + 2 * field as u32, *value);
        }
    }
    at
}

fn put_u32s(e: &mut Engine, addr: u32, values: &[u32]) {
    e.map(addr, 4 * values.len() as u32);
    for (i, v) in values.iter().enumerate() {
        e.mem.set_u32(addr + 4 * i as u32, *v);
    }
}

fn grow_to(e: &mut Engine, array: u32, capacity: u32, element: u32) {
    let old = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let data = e.mem.alloc(capacity.max(1) * element);
    if old != 0 {
        let bytes = e.mem.bytes(old, size * element);
        e.mem.write(data, &bytes);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
}

const OFFSET_LOW: u32 = 0x40;
const SCALE: u32 = 0x60;

fn store_vec4(e: &mut Engine, addr: u32, v: Vec4) {
    for (i, lane) in v.iter().enumerate() {
        e.mem.set_f32(addr + 4 * i as u32, *lane);
    }
}

type Vec4 = [f32; 4];

fn word_array(e: &mut Engine, words: &[u32]) -> u32 {
    let array = e.mem.alloc(12);
    let capacity = words.len() as u32 + 16;
    let data = e.mem.alloc(capacity * 4);
    for (i, w) in words.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, *w);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, words.len() as u32);
    e.mem.set_u32(array + 8, capacity);
    array
}

const OFFSET_LOW_32: u32 = 0x70;
const SCALE_32: u32 = 0x90;

fn load_vec4(e: &Engine, addr: u32) -> Vec4 {
    [
        e.mem.f32(addr),
        e.mem.f32(addr + 4),
        e.mem.f32(addr + 8),
        e.mem.f32(addr + 12),
    ]
}

fn vec_at(e: &mut Engine, v: Vec4) -> u32 {
    let at = e.mem.alloc(16);
    store_vec4(e, at, v);
    at
}

const WORLD_MAX: u32 = 0x30;
const WORLD_MIN: u32 = 0x20;

fn ep(value: u32, id: u32) -> u32 {
    value | (id << 16)
}

const NOT_OWNED: u32 = 0x8000_0000;

fn empty_array(e: &mut Engine) -> u32 {
    let array = e.mem.alloc(12);
    e.mem.set_u32(array + 8, NOT_OWNED);
    array
}

fn handle_of(e: &mut Engine, id: u32) -> u32 {
    let handle = e.mem.alloc(4);
    e.mem.set_u32(handle, id);
    handle
}

fn records(e: &mut Engine, spans: &[(u16, u16, u32)]) -> u32 {
    let list = e.mem.alloc(16 * spans.len() as u32 + 16);
    for (i, (min_x, max_x, handle)) in spans.iter().enumerate() {
        record(
            e,
            list + 16 * i as u32,
            0x0001_0001,
            0x0005_0005,
            *min_x,
            *max_x,
            *handle,
        );
    }
    record(e, list + 16 * spans.len() as u32, 0, 0, 0xffff, 0xffff, 0);
    list
}

fn record(e: &mut Engine, at: u32, low: u32, high: u32, min_x: u16, max_x: u16, handle: u32) {
    e.mem.set_u32(at, low);
    e.mem.set_u32(at + 4, high);
    e.mem.set_u16(at + 8, min_x);
    e.mem.set_u16(at + 10, max_x);
    e.mem.set_u32(at + 12, handle);
}

const BOXES: [[(u32, u32); 3]; 4] = [
    [(0x1000, 0x2001), (0x1000, 0x2001), (0x1000, 0x2001)],
    [(0x1800, 0x4801), (0x1800, 0x3001), (0x1800, 0x3001)],
    [(0x5000, 0x6001), (0x1000, 0x2001), (0x1000, 0x2001)],
    [(0x1400, 0x1c01), (0x7000, 0x7801), (0x1000, 0x2001)],
];

fn add_box(e: &mut Engine, this: Ptr<Hkp3AxisSweep>, b: [(u32, u32); 3], pairs: u32) -> u32 {
    let handle = e.mem.alloc(8);
    let at = int_box(e, b);
    e.call(0x00d1_42b0, &args![this, handle, at, pairs]);
    handle
}

fn node_at(e: &Engine, this: Ptr<Hkp3AxisSweep>, id: u32) -> u32 {
    e.mem.u32(this.addr() + 0xa0) + 16 * id
}

fn int_box(e: &mut Engine, b: [(u32, u32); 3]) -> u32 {
    let at = e.mem.alloc(32);
    for (axis, (min, max)) in b.iter().enumerate() {
        e.mem.set_u32(at + 4 * axis as u32, min << 15);
        e.mem.set_u32(at + 0x10 + 4 * axis as u32, (max - 1) << 15);
    }
    at
}

const OFFSET_HIGH: u32 = 0x50;
const OFFSET_HIGH_32: u32 = 0x80;

fn identity_quantisation(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) {
    let me = this.addr();
    store_vec4(e, me + SCALE, [1.0; 4]);
    store_vec4(e, me + OFFSET_LOW, [0.0; 4]);
    store_vec4(e, me + OFFSET_HIGH, [0.0; 4]);
}

fn cache_block(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) -> u32 {
    let size = e.call(0x00d1_1630, &args![this]).i32();
    e.mem.alloc(size as u32)
}

fn float_box(e: &mut Engine, low: [f32; 3], high: [f32; 3]) -> u32 {
    let at = e.mem.alloc(32);
    store_vec4(e, at, [low[0], low[1], low[2], 0.0]);
    store_vec4(e, at + 0x10, [high[0], high[1], high[2], 0.0]);
    at
}

fn collector_with(e: &mut Engine, fraction: f32) -> u32 {
    let collector = e.mem.alloc(16);
    e.mem.set_u32(collector, COLLECTOR_VTABLE);
    e.mem.set_f32(collector + 8, fraction);
    collector
}

fn endpoint_array(e: &mut Engine, words: &[u32]) -> u32 {
    let arr = e.mem.alloc(12);
    let size = words.len() as u32;
    let data = e.mem.alloc(4 * size);
    for (i, &word) in words.iter().enumerate() {
        e.mem.set_u32(data + 4 * i as u32, word);
    }
    e.mem.set_u32(arr, data);
    e.mem.set_u32(arr + 4, size);
    e.mem.set_u32(arr + 8, size);
    arr
}

fn merge_args(e: &mut Engine, low: u32) -> Vec<u32> {
    put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
    let nodes = e.mem.alloc(128);
    let array = endpoint_array(e, &[0, 0x10010, 0x20030, 0, 0]);
    let added = endpoint_array(e, &[0x70000 | low, 0x70041]);
    vec![array, nodes, 5, e.mem.u32(added), 2]
}

fn compact_args(e: &mut Engine, remove_first: bool) -> Vec<u32> {
    put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
    e.register(0x00c8_5750, |_, _| Ret::default());
    let nodes = e.mem.alloc(128);
    let array = endpoint_array(e, &[0, 0x10010, 0x20030, 0x10031, 0x20041]);
    let map = endpoint_array(
        e,
        if remove_first {
            &[0, u32::MAX, 1]
        } else {
            &[0, 1, u32::MAX]
        },
    );
    vec![array, nodes, map]
}

fn overlap_args(e: &mut Engine, axis: u32, gap: u32, reverse: bool) -> Vec<u32> {
    let sweep = e.mem.alloc(0x100);
    let nodes = e.mem.alloc(32);
    let indices = e.mem.alloc(8);
    e.mem.set_u32(sweep + 0xa0, nodes);
    e.mem.set_u32(indices, 0);
    e.mem.set_u32(indices + 4, 1);
    for offset in [0, 16] {
        e.mem.set_u32(nodes + offset, 0x0001_0001);
        e.mem.set_u32(nodes + offset + 4, 0x0005_0005);
        e.mem.set_u16(nodes + offset + 8, 2);
        e.mem.set_u16(nodes + offset + 10, 6);
    }
    // X occupies the trailing pair of words, Y and Z the packed pairs.
    let (lo, hi) = [(8, 10), (0, 4), (2, 6)][axis as usize];
    let edge = e.mem.u16(nodes + hi);
    let start = edge - 4 + gap as u16;
    e.mem.set_u16(nodes + 16 + lo, start);
    e.mem.set_u16(nodes + 16 + hi, start + 4);
    let (a, b) = if reverse {
        (indices + 4, indices)
    } else {
        (indices, indices + 4)
    };
    vec![sweep, a, b]
}

fn install_sweep(e: &mut Engine) {
    put_f32s(e, QUANTISE_MAX, &[65532.0; 4]);
    put_f32s(e, QUANTISE_ADD, &[65536.0; 4]);
    put_f32s(e, QUANTISE_MAX_32, &[2147352576.0; 4]);
    put_f32s(e, QUANTISE_MIN_32, &[0.0; 4]);
    put_u32s(e, SIGN_MASK, &[0x8000_0000; 4]);
    put_f32s(e, ONES, &[1.0; 4]);
    put_f32s(e, SCALE_FLOAT, &[65532.0, 1.0 / 65532.0]);
    put_f32s(e, ZERO_FLOAT, &[0.0]);
    put_u32s(e, NODE_FIELD_TABLE, &[8, 10, 0, 4, 2, 6]);
    put_f32s(e, TEN_FLOAT, &[10.0]);
    put_f32s(e, ELEVEN_FLOAT, &[11.0]);
    put_f32s(e, UNIT_FLOAT, &[1.0]);
    put_f32s(e, NEG_TWO_FLOAT, &[-2.0]);
    put_f32s(e, TWO_FLOAT, &[2.0]);
    put_u32s(e, RUNNING_MIN_START, &[0x7f7f_ffee]);
    put_u32s(e, RUNNING_MAX_START, &[0xff7f_ffee]);
    e.map(HALF_DOUBLE, 8);
    e.mem.set_f64(HALF_DOUBLE, 0.5);
    e.map(ELEVEN_DOUBLE, 8);
    e.mem.set_f64(ELEVEN_DOUBLE, 11.0);
    e.map(TINY_DOUBLE, 8);
    e.mem.set_f64(TINY_DOUBLE, 1.1920928955078125e-07);
    let slots: [u32; 30] = [
        0x00d1_a2d0,
        0x00c9_0350,
        0x00d1_19e0,
        0x00d1_0ac0,
        0x00d1_14e0,
        0x00d1_42b0,
        0x00d1_8400,
        0x00d1_4600,
        0x00d1_93e0,
        0x00d1_1620,
        0x00d1_2040,
        0x00d1_2b80,
        0x00d1_5fc0,
        0x00d1_0ff0,
        0x00d1_1fa0,
        0x00d1_19c0,
        0x00d1_0e10,
        0x00d1_4ef0,
        0x00d1_4100,
        0x00d1_1470,
        0x00d1_75f0,
        0x00d1_0f00,
        0x00d1_a2a0,
        0x00d1_6300,
        0x00d1_1630,
        0x00d1_5f10,
        0x00d1_59a0,
        0x00d1_6c50,
        0x00d1_1020,
        0x00d1_54a0,
    ];
    e.put_vtable(VTABLE, &slots);

    e.map(ROUTER, 0x20);
    e.map(BUMP_REGION, 0x2_0000);
    e.mem.set_u32(ROUTER, BUMP_REGION);
    e.mem.set_u32(ROUTER + 0xc, STACK_ALLOCATOR);
    e.mem.set_u32(ROUTER + 0x10, HEAP_ALLOCATOR);
    e.put_vtable(
        ALLOCATOR_VTABLES,
        &[
            FAKE_HEAP_NOOP,
            FAKE_HEAP_NOOP,
            FAKE_HEAP_NOOP,
            FAKE_STACK_ALLOC,
            FAKE_STACK_FREE,
        ],
    );

    e.map(STACK_ALLOCATOR, 8);
    e.map(HEAP_ALLOCATOR, 8);
    e.mem.set_u32(STACK_ALLOCATOR, ALLOCATOR_VTABLES);
    e.mem.set_u32(HEAP_ALLOCATOR, ALLOCATOR_VTABLES);
    e.put_vtable(COLLECTOR_VTABLE, &[0, FAKE_COLLECT]);
    e.register(MEMORY_ROUTER, fake_router);
    e.register(ARRAY_GROW, fake_grow);
    e.register(ARRAY_RESERVE, fake_reserve);
    e.register(EASY_ALLOC, fake_easy_alloc);
    e.register(EASY_FREE, noop);
    e.register(BASE_CONSTRUCTOR, noop);
    e.register(BASE_DESTRUCTOR, noop);
    e.register(STATISTICS_ALLOCATED_SIZE, fake_allocated_size);
    e.register(STATISTICS_ADD_NORMAL_CHUNK, noop);
    e.register(RADIX_SORT_16, fake_radix_sort);
    e.register(FLOAT_TO_INT64, fake_float_to_int64);
    e.register(FAKE_STACK_ALLOC, fake_stack_alloc);
    e.register(FAKE_STACK_FREE, noop);
    e.register(FAKE_HEAP_NOOP, noop);
    e.register(FAKE_COLLECT, fake_collect);
    e.register(FAKE_STATISTICS, noop);
}

fn snapshot_axes(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) -> u32 {
    let arrays = e.mem.alloc(36);
    for axis in 0..3 {
        let source = this.addr() + 0xac + 12 * axis;
        let count = e.mem.u32(source + 4);
        let data = e.mem.u32(source);
        let copy = e.mem.alloc(4 * count);
        for i in 0..count {
            let word = e.mem.u32(data + 4 * i);
            e.mem.set_u32(copy + 4 * i, word);
        }
        let at = arrays + 12 * axis;
        e.mem.set_u32(at, copy);
        e.mem.set_u32(at + 4, count);
        e.mem.set_u32(at + 8, count | NOT_OWNED);
    }
    arrays
}

fn populate_sweep(e: &mut Engine, this: Ptr<Hkp3AxisSweep>) -> [u32; 4] {
    let pairs = empty_array(e);
    let mut handles = [0; 4];
    for (i, b) in BOXES.iter().enumerate() {
        handles[i] = add_box(e, this, *b, pairs);
    }
    handles
}

fn prepared_sweep(e: &mut Engine) -> Ptr<Hkp3AxisSweep> {
    install_sweep(e);

    let this = e.new_object::<Hkp3AxisSweep>();
    let min = vec_at(e, [-100.0, -100.0, -100.0, 0.0]);
    let max = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
    e.call(0x00d1_3bd0, &args![this, min, max, 4])
        .ptr::<Hkp3AxisSweep>();
    let low = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
    let high = vec_at(e, [100.0, 100.0, 100.0, 0.0]);
    let scale = vec_at(e, [1.0e7, 1.0e7, 1.0e7, 0.0]);
    e.call(0x00d1_1020, &args![this, low, high, scale]);

    this
}

mod sweep_ops {
    use super::*;
    #[test]
    fn new_node_raises_the_indices_above_its_endpoints() {
        Diff::new(entry!(
            0x00d1_0b30,
            sweep::new_node_raises_the_indices_above_its_endpoints(u32, u32, u32, u32)
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            install_sweep(e);

            let new_node = put_nodes(e, &[[2, 3, 5, 6, 4, 7]]);
            let nodes = put_nodes(e, &[[1, 2, 6, 7, 3, 9], [4, 3, 4, 5, 4, 6]]);
            args![0, nodes, case.word(0), new_node].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn indices_above_a_limit_move_by_delta() {
        Diff::new(entry!(
            0x00d1_0c40,
            sweep::indices_above_a_limit_move_by_delta(u32, u32, i32, u32)
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 10])])
        .setup(|e, case| {
            install_sweep(e);

            let nodes = put_nodes(e, &[[1, 4, 3, 2, 4, 5]]);
            let limits = e.mem.alloc(16);
            e.mem.set_u16(limits, 5);
            e.mem.set_u16(limits + 4, 3);
            e.mem.set_u16(limits + 8, 4);
            args![nodes, 1, case.word(0), limits].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn removed_node_lowers_the_indices_above_its_endpoints() {
        Diff::new(entry!(
            0x00d1_0d10,
            sweep::removed_node_lowers_the_indices_above_its_endpoints(u32, u32, u32, u32)
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_sweep(e);

            let removed = put_nodes(e, &[[2, 3, 5, 6, 4, 7]]);
            let nodes = put_nodes(e, &[[1, 4, 8, 7, 5, 9]]);
            args![0, nodes, case.word(0), removed].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_extents() {
        Diff::new(entry!(
            0x00d1_0e10,
            sweep::get_extents(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 8])])
        .setup(|e, case| {
            install_sweep(e);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            store_vec4(e, me + OFFSET_LOW, [100.37, 50.19, -20.13, 0.0]);
            store_vec4(e, me + SCALE, [case.word(0) as f32 + 0.37, 4.19, 7.73, 1.0]);
            let low = e.mem.alloc(16);
            let high = e.mem.alloc(16);
            args![this, low, high].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_find() {
        Diff::new(entry!(0x00d1_0ea0, sweep::hkp_bp_axis_find(u32, u32, u32, u16) -> u32))
            .max_calls(2000)
            .inputs(&[Input::Of(&[1, 100, 101, 197])])
            .setup(|e, case| {
                install_sweep(e);

                let words: Vec<u32> = (0..100u32).map(|i| 2 * i).collect();
                let array = word_array(e, &words);
                let data = e.mem.u32(array);
                let end = data + 99 * 4;
                args![0, data, end, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn shift_broad_phase() {
        Diff::new(entry!(
            0x00d1_0f00,
            sweep::shift_broad_phase(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(|e, case| {
            install_sweep(e);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            e.mem.set_u32(me, VTABLE);
            e.register(0x00d1_75f0, |e, a| {
                let seen = load_vec4(e, a[1]);
                e.map(0x0030_5000, 0x20);
                store_vec4(e, 0x0030_5000, seen);
                store_vec4(e, a[2], [3.17, 4.29, 5.41, 0.0]);
                e.mem.set_u32(0x0030_5010, a[3]);
                Ret::default()
            });
            store_vec4(e, me + OFFSET_LOW, [10.13, 20.29, 30.41, 0.0]);
            store_vec4(e, me + SCALE, [2.17, 3.31, 5.19, 1.0]);
            store_vec4(e, me + OFFSET_LOW_32, [1.13, 2.29, 3.41, 0.0]);
            store_vec4(e, me + SCALE_32, [4.13, 6.29, 7.41, 1.0]);
            let amount = vec_at(e, [case.word(0) as f32 + 0.37, -2.19, 0.53, 0.0]);
            let result = e.mem.alloc(16);
            args![this, amount, result, 0x1234].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn set_32_bit_offset_and_scale() {
        Diff::new(entry!(
            0x00d1_1020,
            sweep::set_32_bit_offset_and_scale(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 7, 32])])
        .setup(|e, case| {
            install_sweep(e);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();
            store_vec4(e, me + WORLD_MIN, [-100.37, -50.19, -0.13, 0.0]);
            store_vec4(e, me + WORLD_MAX, [100.71, 50.83, 7.29, 0.0]);
            let low = vec_at(e, [100.37, 50.19, 0.13, 5.29]);
            let high = vec_at(e, [101.41, 51.23, 1.17, 6.31]);
            let scale = vec_at(e, [case.word(0) as f32 + 0.17, 8.29, 9.41, 3.13]);
            args![this, low, high, scale].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn fix_deterministic_order_after_node_id_was_decreased() {
        Diff::new(entry!(
            0x00d1_1790,
            sweep::fix_deterministic_order_after_node_id_was_decreased(Ptr<Hkp3AxisSweep>, u32)
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[8, 10])])
        .setup(|e, case| {
            install_sweep(e);

            let this = e.new_object::<Hkp3AxisSweep>();
            let me = this.addr();

            let nodes = put_nodes(
                e,
                &[
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [1, 1, 2, 2, 2, 3],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [0; 6],
                    [1, 1, 2, 2, 1, 4],
                ],
            );
            e.mem.set_u32(me + 0xa0, nodes);
            e.mem.set_u32(me + 0xa4, 10);
            let x = word_array(
                e,
                &[0, ep(case.word(0), 9), ep(10, 3), ep(11, 3), ep(12, 9)],
            );
            let y = word_array(e, &[0, ep(5, 3), ep(6, 3)]);
            let z = word_array(e, &[0, ep(5, 3), ep(6, 3)]);
            for (array, source) in [(0xac, x), (0xb8, y), (0xc4, z)] {
                for word in 0..3 {
                    let value = e.mem.u32(source + 4 * word);
                    e.mem.set_u32(me + array + 4 * word, value);
                }
            }
            args![this, 3].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn two_elements_are_removed_from_an_array() {
        Diff::new(entry!(
            0x00d1_1960,
            sweep::two_elements_are_removed_from_an_array(u32, u32, u32)
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[3, 5, 9])])
        .setup(|e, case| {
            install_sweep(e);

            let words: Vec<u32> = (0..10).collect();
            let array = word_array(e, &words);
            args![array, 2, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn ended_overlap_is_a_pair_or_leaves_the_marker() {
        Diff::new(entry!(
            0x00d1_1d00,
            sweep::ended_overlap_is_a_pair_or_leaves_the_marker(u32, u32, u16, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            install_sweep(e);

            let pairs = empty_array(e);
            let markers = e.mem.alloc(0x40);
            let nodes = put_nodes(e, &[[0; 6], [0; 6]]);
            e.mem.set_u32(nodes + 0xc, 0x111);
            if case.word(0) == 0 {
                e.mem.set_u32(nodes + 0x1c, 0x222);
            } else {
                let data = e.mem.alloc(4);
                e.mem.set_u16(data, 9);
                e.mem.set_u16(data + 2, 11);
                e.mem.set_u32(markers + 4, data);
                e.mem.set_u32(markers + 8, 2);
                e.mem.set_u32(nodes + 0x1c, 1);
            }
            args![markers, nodes, 9, nodes + 16, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_insert() {
        Diff::new(entry!(
            0x00d1_1da0,
            sweep::hkp_bp_axis_insert(u32, u32, u32, u16, u16, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x10, 0x30, 0x44])])
        .setup(|e, case| {
            install_sweep(e);

            let array = word_array(e, &[0, ep(0x20, 1), ep(0x40, 2), 0xfffd]);
            let out = e.mem.alloc(8);
            args![array, 0, 9, case.word(0), 0x50, out, out + 4].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_bp_axis_insert_tail() {
        Diff::new(
            entry!(0x00d1_1e80, sweep::hkp_bp_axis_insert_tail(u32, u32, u32, u32, i32) -> i32),
        )
        .goes_by_address(&[0x00c8_5750])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x05, 0x15, 0x23])])
        .setup(|e, case| {
            install_sweep(e);

            let nodes = put_nodes(e, &[[0; 6]; 4]);
            let array = word_array(e, &[0, ep(0x10, 1), ep(0x20, 2), ep(0x30, 3), 0xfffd]);
            let new = word_array(e, &[ep(case.word(0), 7), ep(0x25, 7)]);
            let new_data = e.mem.u32(new);
            args![array, nodes, 0, new_data, 2].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collide_1_axis_one_list() {
        Diff::new(entry!(
            0x00d1_38a0,
            sweep::collide_1_axis_one_list(u32, u32, i32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 3])])
        .setup(|e, case| {
            install_sweep(e);

            let (h1, h2, h3) = (handle_of(e, 4), handle_of(e, 5), handle_of(e, 6));
            let list = records(e, &[(10, 30, h1), (20, 25, h2), (35, 40, h3)]);
            let pairs = empty_array(e);
            args![0, list, case.word(0), pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_3_axis_sweep() {
        Diff::new(entry!(
            0x00d1_3bd0,
            sweep::hkp_3_axis_sweep(Ptr<Hkp3AxisSweep>, u32, u32, i32) -> Ptr<Hkp3AxisSweep>
        ))
        .goes_by_address(&[0x00d9_7010, 0x00c8_5750, 0x00c9_08c0, 0x00c8_5690])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 4, 8])])
        .setup(|e, case| {
            install_sweep(e);

            let this = e.new_object::<Hkp3AxisSweep>();
            let min = vec_at(e, [-100.37, -50.19, -25.13, 0.0]);
            let max = vec_at(e, [100.71, 50.83, 25.49, 0.0]);

            args![this, min, max, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn index_of_the_smallest_of_three_floats() {
        Diff::new(
            entry!(0x00d1_9d10, sweep::index_of_the_smallest_of_three_floats(u32, u32) -> u32),
        )
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            install_sweep(e);

            let values = e.mem.alloc(12);
            let out = e.mem.alloc(4);
            let triple = [
                [1.0f32, 2.0, 3.0],
                [2.0, 1.0, 3.0],
                [3.0, 2.0, 1.0],
                [2.0, 2.0, 2.0],
                [2.0, 3.0, 1.0],
                [1.37, 1.19, 1.73],
            ][case.word(0) as usize];
            for (i, v) in triple.iter().enumerate() {
                e.mem.set_f32(values + 4 * i as u32, *v);
            }
            args![values, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn quick_sort_recursive() {
        Diff::new(entry!(
            0x00d1_9fa0,
            sweep::quick_sort_recursive(u32, i32, i32, u32)
        ))
        .goes_by_address(&[0x00d1_9fa0])
        .max_calls(2000)
        .inputs(&[Input::Of(&[2, 3, 4])])
        .setup(|e, case| {
            install_sweep(e);

            let array = word_array(
                e,
                &[ep(5, 3), ep(2, 9), ep(5, 1), ep(2, 4), ep(9, 0), ep(1, 7)],
            );
            let data = e.mem.u32(array);
            args![data, 1, case.word(0), 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn value_only_sort_orders_endpoints_by_value() {
        Diff::new(entry!(
            0x00d1_a220,
            sweep::value_only_sort_orders_endpoints_by_value(u32, i32, i32, u32)
        ))
        .goes_by_address(&[0x00d1_a220])
        .max_calls(2000)
        .inputs(&[Input::Of(&[2, 4, 6])])
        .setup(|e, case| {
            install_sweep(e);

            let words = [
                ep(5, 3),
                ep(2, 9),
                ep(5, 1),
                ep(2, 4),
                ep(9, 0),
                ep(1, 7),
                ep(0xfffc, 2),
            ];
            let array = word_array(e, &words);
            let data = e.mem.u32(array);
            args![data, 0, case.word(0), 0].to_vec()
        })
        .run()
        .assert_same();
    }
}

mod spatial_ops {
    use super::*;
    #[test]
    fn boxes_overlap() {
        Diff::new(entry!(
            0x00d1_1470,
            sweep::boxes_overlap(Ptr<Hkp3AxisSweep>, u32, u32) -> bool
        ))
        .family(&engine_typed::havok::HAVOK)
        // Identical, overlapping, touching, and separated on each axis, in both orders.
        .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 2, 4, 5]), Input::Flag])
        .setup(|e, case| overlap_args(e, case.word(0), case.word(1), case.word(2) != 0))
        .run()
        .assert_same();
    }
    #[test]
    fn merge_x() {
        Diff::new(entry!(0x00d1_9d90, sweep::merge_x(u32, u32, i32, u32, i32)))
            .family(&engine_typed::havok::HAVOK)
            .inputs(&[Input::Of(&[0x08, 0x20, 0x38])])
            .setup(|e, case| merge_args(e, case.word(0)))
            .run()
            .assert_same();
    }
    #[test]
    fn merge_y() {
        Diff::new(entry!(0x00d1_9e40, sweep::merge_y(u32, u32, i32, u32, i32)))
            .family(&engine_typed::havok::HAVOK)
            .inputs(&[Input::Of(&[0x08, 0x20, 0x38])])
            .setup(|e, case| merge_args(e, case.word(0)))
            .run()
            .assert_same();
    }
    #[test]
    fn merge_z() {
        Diff::new(entry!(0x00d1_9ef0, sweep::merge_z(u32, u32, i32, u32, i32)))
            .family(&engine_typed::havok::HAVOK)
            .inputs(&[Input::Of(&[0x08, 0x20, 0x38])])
            .setup(|e, case| merge_args(e, case.word(0)))
            .run()
            .assert_same();
    }
    #[test]
    fn compact_x() {
        Diff::new(entry!(0x00d1_a040, sweep::compact_x(u32, u32, u32)))
            .goes_by_address(&[0x00c8_5750])
            .inputs(&[Input::Flag])
            .setup(|e, case| compact_args(e, case.word(0) != 0))
            .run()
            .assert_same();
    }
    #[test]
    fn compact_y() {
        Diff::new(entry!(0x00d1_a0e0, sweep::compact_y(u32, u32, u32)))
            .goes_by_address(&[0x00c8_5750])
            .inputs(&[Input::Flag])
            .setup(|e, case| compact_args(e, case.word(0) != 0))
            .run()
            .assert_same();
    }
    #[test]
    fn compact_z() {
        Diff::new(entry!(0x00d1_a180, sweep::compact_z(u32, u32, u32)))
            .goes_by_address(&[0x00c8_5750])
            .inputs(&[Input::Flag])
            .setup(|e, case| compact_args(e, case.word(0) != 0))
            .run()
            .assert_same();
    }
    #[test]
    fn set_bits_based_on_x_interval() {
        Diff::new(entry!(
            0x00d1_12c0,
            sweep::set_bits_based_on_x_interval(
                Ptr<Hkp3AxisSweep>,
                i32,
                i32,
                Ptr<HkpBpNode>,
                u16,
                u32,
            )
        ))
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x1000, 0x2000])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            let count = e.get(this, Hkp3AxisSweep::node_count);

            let bits = e.mem.alloc(64);
            e.mem.set_u32(bits, 0xffff_ffff);

            let a = Ptr::<()>::new(node_at(e, this, 4));
            args![this, count, case.word(0), a, 4, bits].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn inserting_integer_bounds() {
        Diff::new(entry!(
            0x00d1_42b0,
            sweep::add_integer_box(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .inputs(&[Input::Of(&[2, 12, 26])])
        .setup(|e, case| {
            let this = prepared_sweep(e);
            let pairs = empty_array(e);
            let handle = e.mem.alloc(8);
            let bounds = int_box(e, [(case.word(0), 29), (18, 41), (26, 51)]);
            args![this, handle, bounds, pairs].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00d1_1da0, 0x00d1_0b30, 0x00d1_12c0])
        .run()
        .assert_same();
    }
    #[test]
    fn add_object() {
        Diff::new(entry!(
            0x00d1_14e0,
            sweep::add_object(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 1000])])
        .setup(|e, case| {
            let this = prepared_sweep(e);
            let me = this.addr();
            store_vec4(e, me + OFFSET_LOW_32, [100.13, 100.29, 100.41, 0.17]);
            store_vec4(e, me + OFFSET_HIGH_32, [100.37, 100.19, 100.73, 0.31]);
            store_vec4(e, me + SCALE_32, [1.37, 2.71, 0.63, 1.19]);
            e.register(0x00d1_42b0, |e, a| {
                e.map(0x0030_5000, 0x40);
                let bytes = e.mem.bytes(a[2], 32);
                e.mem.write(0x0030_5000, &bytes);
                Ret::default()
            });
            let aabb = e.mem.alloc(32);
            store_vec4(e, aabb, [case.word(0) as f32 + 0.37, 0.19, -200.0, 0.0]);
            store_vec4(e, aabb + 0x10, [1.0e30, 1.73, 0.89, 0.0]);

            args![this, 0xaaa0, aabb, 0xbbb0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_aabb_from_node() {
        Diff::new(entry!(
            0x00d1_1650,
            sweep::get_aabb_from_node(Ptr<Hkp3AxisSweep>, Ptr<HkpBpNode>, u32)
        ))
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2, 3, 4])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);
            let me = this.addr();
            store_vec4(e, me + SCALE, [3.17, 7.31, 11.43, 0.0]);
            store_vec4(e, me + OFFSET_LOW, [1.23, -4.56, 7.89, 0.0]);

            let out = e.mem.alloc(32);
            let node = Ptr::<()>::new(node_at(e, this, case.word(0)));
            args![this, node, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_content_statistics() {
        Diff::new(entry!(
            0x00d1_19e0,
            sweep::calc_content_statistics(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00d0_6f80, 0x00d0_6fb0])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            if case.word(0) != 0 {
                populate_sweep(e, this);
            }

            let collector = e.mem.alloc(0x20);
            e.mem.set_u32(collector, COLLECTOR_VTABLE + 0x100);
            e.put_vtable(COLLECTOR_VTABLE + 0x100, &[0, 0, 0, 0, 0, FAKE_STATISTICS]);

            args![this, collector, 0].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_aabbs() {
        Diff::new(entry!(
            0x00d1_2040,
            sweep::update_aabbs(Ptr<Hkp3AxisSweep>, u32, u32, i32, u32, u32)
        ))
        .goes_by_address(&[0x00d1_1bc0, 0x00d1_1c10, 0x00d1_1c60, 0x00d1_1d00])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let handles = populate_sweep(e, this);

            identity_quantisation(e, this);
            let first_handle = handles[case.word(0) as usize];
            let handles = e.mem.alloc(4);
            e.mem.set_u32(handles, first_handle);
            let boxes = e.mem.alloc(32);
            store_vec4(e, boxes, [4096.0, 28672.0, 4096.0, 0.0]);
            store_vec4(e, boxes + 0x10, [8192.0, 29696.0, 8192.0, 0.0]);
            let entered = empty_array(e);
            let exited = empty_array(e);
            args![this, handles, boxes, 1, entered, exited].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn update_aabbs_uint32() {
        Diff::new(entry!(
            0x00d1_2b80,
            sweep::update_aabbs_uint32(Ptr<Hkp3AxisSweep>, u32, u32, i32, u32, u32)
        ))
        .goes_by_address(&[0x00d1_1bc0, 0x00d1_1c10, 0x00d1_1c60, 0x00d1_1d00])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let handles = populate_sweep(e, this);

            let first_handle = handles[case.word(0) as usize];
            let handles = e.mem.alloc(4);
            e.mem.set_u32(handles, first_handle);
            let boxes = int_box(e, [(0x1000, 0x2001), (0x7000, 0x7401), (0x1000, 0x2001)]);
            let entered = empty_array(e);
            let exited = empty_array(e);
            args![this, handles, boxes, 1, entered, exited].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn collide_1_axis() {
        Diff::new(entry!(
            0x00d1_3620,
            sweep::collide_1_axis(Ptr<Hkp3AxisSweep>, u32, i32, u32, i32, i32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[Input::Of(&[20, 30, 35])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let markers = e.mem.alloc(0x40);
            e.mem.set_u32(this.addr() + 0xd8, markers);
            let (h1, h2, h3) = (handle_of(e, 4), handle_of(e, 5), handle_of(e, 6));
            let a = records(e, &[(10, 30, h1)]);
            let b = records(e, &[(case.word(0) as u16, 40, h2), (50, 60, h3)]);
            let pairs = empty_array(e);
            args![this, a, 1, b, 2, 0, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache_internal() {
        Diff::new(entry!(
            0x00d1_3950,
            sweep::calc_aabb_cache_internal(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00d1_9fa0])
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            let list = e.mem.alloc(8);
            e.mem.set_u32(list, node_at(e, this, 4));
            e.mem.set_u32(list + 4, node_at(e, this, 5));
            let nodes = e.mem.alloc(12);
            e.mem.set_u32(nodes, list);
            e.mem.set_u32(nodes + 4, case.word(0));
            e.mem.set_u32(nodes + 8, 2);
            let cache = cache_block(e, this);
            args![this, nodes, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn re_query_single_object() {
        Diff::new(entry!(
            0x00d1_4100,
            sweep::re_query_single_object(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_12c0, 0x00c9_0940])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let handles = populate_sweep(e, this);

            let pairs = empty_array(e);
            args![this, handles[case.word(0) as usize], pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn remove_object() {
        Diff::new(entry!(
            0x00d1_4600,
            sweep::remove_object(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d1_12c0,
            0x00c9_0940,
            0x00d1_1960,
            0x00d1_0d10,
            0x00d1_1790,
        ])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let handles = populate_sweep(e, this);

            let pairs = empty_array(e);
            args![this, handles[case.word(0) as usize], pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_single_aabb() {
        Diff::new(entry!(
            0x00d1_4ef0,
            sweep::query_single_aabb(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_0ea0, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 6400, 30000])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            identity_quantisation(e, this);
            let pairs = empty_array(e);
            let low = case.word(0) as f32;
            let query = float_box(e, [low; 3], [low + 256.0; 3]);
            args![this, query, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_single_aabb_with_collector() {
        Diff::new(entry!(
            0x00d1_54a0,
            sweep::query_single_aabb_with_collector(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_0ea0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 6400, 30000])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            identity_quantisation(e, this);
            let collector = e.mem.alloc(16);
            e.mem.set_u32(collector, COLLECTOR_VTABLE);
            let low = case.word(0) as f32;
            let query = float_box(e, [low; 3], [low + 256.0; 3]);

            args![this, query, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache() {
        Diff::new(entry!(
            0x00d1_59a0,
            sweep::calc_aabb_cache(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00d1_0ea0, 0x00d1_3950])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 6400, 30000])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            identity_quantisation(e, this);
            let low = case.word(0) as f32;
            let query = float_box(e, [low; 3], [low + 256.0; 3]);
            let cache = cache_block(e, this);
            args![this, query, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn calc_aabb_cache_ov2() {
        Diff::new(entry!(
            0x00d1_5f10,
            sweep::calc_aabb_cache_ov2(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_3950])
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            let first = e.mem.alloc(0x20);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(first + 0x14, 4);
            e.mem.set_u32(second + 0x14, 5);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, first);
            e.mem.set_u32(data + 4, second);
            let objects = e.mem.alloc(12);
            e.mem.set_u32(objects, data);
            e.mem.set_u32(objects + 4, case.word(0));
            e.mem.set_u32(objects + 8, 2);
            let cache = cache_block(e, this);
            args![this, objects, cache].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn defragment() {
        Diff::new(entry!(0x00d1_5fc0, sweep::defragment(Ptr<Hkp3AxisSweep>)))
            .goes_by_address(&[0x00c8_5750, 0x00d1_a220, 0x00d1_1790])
            .max_calls(2000)
            .inputs(&[Input::Of(&[1, 2, 4])])
            .setup(|e, case| {
                let this = prepared_sweep(e);

                let pairs = empty_array(e);
                let mut handles = [0; 4];
                for (i, b) in BOXES.iter().take(case.word(0) as usize).enumerate() {
                    handles[i] = add_box(e, this, *b, pairs);
                }

                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn cast_ray() {
        Diff::new(entry!(
            0x00d1_6300,
            sweep::cast_ray(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Flag])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            // An explicit cache of the empty sweep must skip the populated world.
            let arrays = if case.word(1) != 0 {
                snapshot_axes(e, this)
            } else {
                0
            };
            populate_sweep(e, this);

            let input = e.mem.alloc(0x20);
            let end = if case.word(0) == 2 {
                let me = this.addr();
                store_vec4(e, me + SCALE, [1.37, 2.71, 0.63, 0.0]);
                store_vec4(e, me + OFFSET_LOW, [10.13, -20.29, 30.41, 0.0]);
                store_vec4(e, input, [4500.37, 7000.19, 7000.73, 0.0]);
                vec_at(e, [30000.81, 5123.43, 9876.17, 0.0])
            } else {
                identity_quantisation(e, this);
                store_vec4(e, input, [4500.0, 7000.0, 7000.0, 0.0]);
                vec_at(e, [30000.0, 7000.0, 7000.0, 0.0])
            };
            let collector = collector_with(e, case.word(0) as f32 * 0.25);
            e.mem.set_u32(input + 0x10, 1);
            e.mem.set_u32(input + 0x14, end);
            e.mem.set_u32(input + 0x18, 16);

            e.mem.set_u32(input + 0x1c, arrays);
            args![this, input, collector, 16].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_aabb() {
        Diff::new(entry!(
            0x00d1_6c50,
            sweep::cast_aabb(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d1_9d10])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 4]), Input::Flag])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            // An explicit cache of the empty sweep must skip the populated world.
            let arrays = if case.word(1) != 0 {
                snapshot_axes(e, this)
            } else {
                0
            };
            populate_sweep(e, this);

            let input = e.mem.alloc(0x40);
            if case.word(0) == 2 {
                let me = this.addr();
                store_vec4(e, me + SCALE, [1.37, 2.71, 0.63, 0.0]);
                store_vec4(e, me + OFFSET_LOW, [10.13, -20.29, 30.41, 0.0]);
                store_vec4(e, input, [4500.37, 7000.19, 7000.73, 0.0]);
                store_vec4(e, input + 0x10, [30000.81, 5123.43, 9876.17, 0.0]);
                store_vec4(e, input + 0x20, [100.17, 150.23, 200.31, 0.0]);
            } else {
                identity_quantisation(e, this);
                store_vec4(e, input, [4500.0, 7000.0, 7000.0, 0.0]);
                store_vec4(e, input + 0x10, [30000.0, 7000.0, 7000.0, 0.0]);
                store_vec4(e, input + 0x20, [100.0, 100.0, 100.0, 0.0]);
            }
            let collector = collector_with(e, case.word(0) as f32 * 0.25);

            e.mem.set_u32(input + 0x30, arrays);
            args![this, input, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn shift_all_objects() {
        Diff::new(entry!(
            0x00d1_75f0,
            sweep::shift_all_objects(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, FLOAT_TO_INT64])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 8, 64])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            populate_sweep(e, this);

            let me = this.addr();
            store_vec4(e, me + SCALE, [1.37, 2.71, 0.63, 0.0]);
            let shift = vec_at(e, [case.word(0) as f32 + 0.37, -6.19, 3.73, 0.0]);
            let applied = e.mem.alloc(16);
            let pairs = empty_array(e);
            args![this, shift, applied, pairs].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_3_axis_sweep_destructor() {
        Diff::new(entry!(
            0x00d1_82e0,
            sweep::hkp_3_axis_sweep_destructor(Ptr<Hkp3AxisSweep>)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_56c0, 0x00d9_70c0])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            if case.word(0) != 0 {
                populate_sweep(e, this);
            }

            let me = this.addr();
            let _markers = e.get(this, Hkp3AxisSweep::markers);
            e.mem.set_u32(me, 0);

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn add_object_batch() {
        Diff::new(entry!(
            0x00d1_8400,
            sweep::add_object_batch(Ptr<Hkp3AxisSweep>, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00d1_0ea0,
            0x00d1_9fa0,
            0x00d1_1e80,
            0x00d9_fcf0,
            0x00d1_38a0,
            0x00d1_3620,
        ])
        .allow_nan_payloads()
        .control_words(ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[6144, 8192, 10240])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            identity_quantisation(e, this);
            let handles_data = e.mem.alloc(8);
            let first = e.mem.alloc(4);
            let second = e.mem.alloc(4);
            e.mem.set_u32(handles_data, first);
            e.mem.set_u32(handles_data + 4, second);
            let handles = e.mem.alloc(12);
            e.mem.set_u32(handles, handles_data);
            e.mem.set_u32(handles + 4, 2);
            e.mem.set_u32(handles + 8, 2);
            let boxes_data = e.mem.alloc(64);
            store_vec4(e, boxes_data, [4096.0; 4]);
            store_vec4(e, boxes_data + 0x10, [8192.0; 4]);
            store_vec4(e, boxes_data + 0x20, [case.word(0) as f32; 4]);
            store_vec4(e, boxes_data + 0x30, [18432.0, 12288.0, 12288.0, 12288.0]);
            let boxes = e.mem.alloc(12);
            e.mem.set_u32(boxes, boxes_data);
            e.mem.set_u32(boxes + 4, 2);
            e.mem.set_u32(boxes + 8, 2);
            let pairs = empty_array(e);
            args![this, handles, boxes, pairs].to_vec()
        })
        .goes_by_address(&[0x00d1_9d90, 0x00d1_9e40, 0x00d1_9ef0])
        .run()
        .assert_same();
    }

    #[test]
    fn remove_object_batch() {
        Diff::new(entry!(
            0x00d1_93e0,
            sweep::remove_object_batch(Ptr<Hkp3AxisSweep>, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d9_fcf0,
            0x00c9_08c0,
            0x00d1_38a0,
            0x00d1_3620,
            0x00d1_1790,
        ])
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let this = prepared_sweep(e);

            let handles = populate_sweep(e, this);

            let data = e.mem.alloc(8);
            e.mem.set_u32(data, handles[case.word(0) as usize]);
            e.mem.set_u32(data + 4, handles[3]);
            let objects = e.mem.alloc(12);
            e.mem.set_u32(objects, data);
            e.mem.set_u32(objects + 4, 2);
            e.mem.set_u32(objects + 8, 2);
            let pairs = empty_array(e);
            args![this, objects, pairs].to_vec()
        })
        .goes_by_address(&[0x00d1_a040, 0x00d1_a0e0, 0x00d1_a180])
        .run()
        .assert_same();
    }
}
