use engine_core::abi::RetVal;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_core::{args, entry, Engine, Ptr, Ret};
use engine_typed::havok::animation_tracks;
use std::{cell::RefCell, rc::Rc};
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const ALIGN: u32 = 0x00e3_1850;
const ALIGNMENTS: u32 = 0x010e_b3b8;
const ALIGN_FOR_KIND: u32 = 0x00e3_18a0;
const ALLOCATOR: u32 = 0x00a1_10c0;
const ANIMATION_CONSTRUCTOR: u32 = 0x00e2_f500;
const ANIM_BASE: u32 = 0x0900_0000;
const BLOCK_AND_TIME: u32 = 0x00e3_4720;
const BLOCK_BYTES: u32 = 0x64;
const BLOCK_DECODE: u32 = 0x00e5_1a60;
const BLOCK_SIZE: u32 = 0x2c;
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
const BYTES_PER_COMPONENT: u32 = 0x010e_b4d4;
const BYTE_ARRAY: u32 = 0x40;
const CACHE_BASE: u32 = 0x0901_0000;
const CACHE_KEY_SLOT: u32 = 0x0900_0040;
const CALC_TRACK_STATS: u32 = 0x00e4_ebb0;
const CHANGED_ANSWER: u32 = 0x5555_0000;
const CHUNK_DOUBLE: u32 = 0x0900_000c;
const COMPONENT_COUNTS: u32 = 0x010e_b73c;
const COMPRESSION_ARRAY_GROW: u32 = 0x00c9_0940;
const COMPRESSION_ARRAY_RESERVE: u32 = 0x00c9_08c0;
const COMPRESSION_CAPACITY_MASK: u32 = 0x3fff_ffff;
const COMPRESSION_ELEMENT_SIZES: u32 = 0x010e_b3d0;
const COMPRESSION_HALF_F32: u32 = 0x0101_6248;
const COMPRESSION_MEMORY_ROUTER: u32 = 0x00c8_5750;
const COMPRESSION_THREE_F32: u32 = 0x0101_7718;
const COMPRESSION_ZERO_F32: u32 = 0x0101_1d78;
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const DATA: u32 = 0x6c;
const DECODERS: u32 = 0x011b_e4b8;
const DECOMPRESS: u32 = 0x00e3_00b0;
const DEGREE_DOUBLE: u32 = 0x0900_0002;
const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;
const DELTA_GET_FRAME_AND_DELTA: u32 = 0x00e2_f7c0;
const DELTA_PROFILE_SLOT: u32 = 0x0126_835c;
const DELTA_TLS_GET_VALUE: u32 = 0x00fd_f044;
const ELEMENT_SIZES: u32 = 0x010e_b3d0;
const ENDIAN_FRAME_SIZE: u32 = 0x5c;
const FIRST_FLOAT_ARRAY: u32 = 0x38;
const FIT_CURVE: u32 = 0x00e5_8740;
const FLOATS_PER_FRAME: u32 = 0x34;
const FLOAT_SAMPLE: u32 = 0x00e3_3f10;
const FRAMES_DOUBLE: u32 = 0x0900_0101;
const FRAME_COUNT_SLOT: u32 = 0x0900_0020;
const FREE_DOUBLE: u32 = 0x0900_0010;
const HALF_F32: u32 = 0x0101_6248;
const HALF_F64: u32 = 0x0101_1588;
const HALF_VECTOR: u32 = 0x010c_71d0;
const IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const IDENTITY_SCALE: u32 = 0x0126_8720;
const INITIALIZE: u32 = 0x00e3_1d50;
const INVERSE_DELTA_TRANSFORM: u32 = 0x00e5_92a0;
const KEY: u32 = 0x1234;
const LARGEST_DOUBLE: u32 = 0x0900_0102;
const LAST_BLOCK_BYTES: u32 = 0x68;
const LENGTH_EPSILON: u32 = 0x0104_da4c;
const LOGGER: u32 = 0x0126_8360;
const LOG_CATEGORY_DOUBLE: u32 = 0x0900_0103;
const LOG_FLUSH_DOUBLE: u32 = 0x0900_0105;
const LOG_MESSAGE_DOUBLE: u32 = 0x0900_0104;
const MASK_XYZ: u32 = 0x010c_4c10;
const MEMSET: u32 = 0x00ec_61c0;
const MEM_COPY: u32 = 0x00cb_1260;
const MINUS_ONE: u32 = 0x0101_2054;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const NORMALISE_QUATERNION: u32 = 0x0056_11c0;
const NOT_OWNED: u32 = 0x8000_0000;
const NO_PARENT: u16 = 0xffff;
const NO_ROTATION: Vec4 = [0.0; 4];
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_FRAMES: u32 = 0x28;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
const ONES: u32 = 0x010c_7170;
const ONES_INTERPOLATE: u32 = 0x010e_c7f0;
const ONE_F32: u32 = 0x0101_2068;
const ONE_LANES: u32 = 0x010c_7170;
const PACKED_OFFSETS: u32 = 0x00e5_2fa0;
const PAD_ZEROS: u32 = 0x00e3_1800;
const POSE_IDENTITY: Vec4 = [0.0, 0.0, 0.0, 1.0];
const POSE_MODEL_SPACE_CHANGED: u32 = 0x00cd_9fe0;
const POSE_QUATERNION_SET_MUL: u32 = 0x00c6_6320;
const PROFILE_SLOT: u32 = 0x0126_835c;
const PUSH_BYTE: u32 = 0x00e3_17c0;
const PUSH_FLOAT: u32 = 0x00e3_1b00;
const PUSH_WORD: u32 = 0x00e3_1ad0;
const QUANTISATION_BYTE_0: u32 = 0x30;
const QUANTISATION_BYTE_1: u32 = 0x31;
const QUANTISE_BYTE: u32 = 0x00e3_0f70;
const QUANTISE_WORD: u32 = 0x00e3_0fb0;
const RECOMPOSE_DYNAMIC_RANGE: u32 = 0x60;
const RECOMPOSE_STATIC_RANGE: u32 = 0x5c;
const ROTATION: Vec4 = [0.0, 0.0, 0.6, 0.8];
const ROTATION_BIAS: u32 = 0x010c_71e0;
const ROTATION_SAMPLE: u32 = 0x00e3_3dc0;
const ROW_PASS: u32 = 0x00e5_1140;
const SAMPLE_CHUNKS_FRAME_SIZE: u32 = 0x7c;
const SAMPLE_TRACKS_FRAME_SIZE: u32 = 0x84;
const SCALE_SAMPLE: u32 = 0x00e3_3e90;
const SECOND_FLOAT_ARRAY: u32 = 0x3c;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
const SIGN_MASK: u32 = 0x010c_44d0;
const SKELETON_BONES: u32 = 0x18;
const SKELETON_BONE_COUNT: u32 = 0x1c;
const SKELETON_PARENTS: u32 = 0xc;
const SKELETON_REFERENCE_POSE: u32 = 0x24;
const SPLINE_IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const SPLINE_IDENTITY_TRANSFORM: u32 = 0x0126_8700;
const STATIC_DATA_SIZE: u32 = 0x44;
const STATIC_FLOATS: u32 = 0x54;
const STATIC_OR_ANIMATED: u32 = 0x00e3_3a30;
const STORE_KNOTS: u32 = 0x00e3_1ca0;
const STORE_ROTATION: u32 = 0x00e3_19e0;
const STORE_VECTOR: u32 = 0x00e3_1b20;
const STREAM_DROP: u32 = 0x00cc_00e0;
const STREAM_FLOAT: u32 = 0x00cc_0320;
const STREAM_INIT: u32 = 0x00cb_1600;
const STREAM_INT: u32 = 0x00cc_0280;
const STREAM_TEXT: u32 = 0x00cc_01c0;
const STREAM_UNSIGNED: u32 = 0x00cc_02d0;
const STRING_COMPARE: u32 = 0x00cb_0fe0;
const SWAP_FLAG: u32 = 0x4c;
const THREE_F32: u32 = 0x0101_7718;
const THREE_VECTOR: u32 = 0x010c_71c0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TRACK_DESCRIPTION: u32 = 0x4c;
const TRANSLATION_SAMPLE: u32 = 0x00e3_3e10;
const TWO_POW_32_F32: u32 = 0x0109_9378;
const WAVELET_CALC_DYNAMIC_STATS: u32 = 0x00e4_e610;
const WAVELET_CALC_QUANTIZED_SIZE: u32 = 0x00e5_1da0;
const WAVELET_EXPAND_REAL: u32 = 0x00e5_1660;
const WAVELET_PROFILE_SLOT: u32 = 0x0126_835c;
const WAVELET_RECOMPOSE: u32 = 0x00e4_f640;
const WAVELET_TLS_GET_VALUE: u32 = 0x00fd_f044;
const WRITE_ELEMENT: u32 = 0x00e3_0f50;
const XYZ_MASK: u32 = 0x010c_4c10;
const ZERO_F32: u32 = 0x0101_1d78;
const ANIMATION_CALLS: &[u32] = &[
    0x0056_11c0,
    0x00c6_6320,
    0x00c8_5750,
    0x00c9_08c0,
    0x00c9_0940,
    0x00cb_1260,
    0x00cb_1600,
    0x00cc_00e0,
    0x00cc_01c0,
    0x00cd_9f10,
    0x00cd_9f60,
    0x00cd_a180,
    0x00cd_a340,
    0x00e2_f7c0,
    0x00e2_f910,
    0x00e2_fa60,
    0x00e3_00b0,
    0x00e3_06d0,
    0x00e3_07b0,
    0x00e3_0f20,
    0x00e3_0f40,
    0x00e3_10c0,
    0x00e3_1180,
    0x00e3_11f0,
    0x00e3_1410,
    0x00e3_1470,
    0x00e3_14c0,
    0x00e3_19e0,
    0x00e3_1b20,
    0x00e3_1ca0,
    0x00e3_1d50,
    0x00e3_3330,
    0x00e3_3a30,
    0x00e3_3dc0,
    0x00e3_3e10,
    0x00e3_3e90,
    0x00e3_3f10,
    0x00e3_46a0,
    0x00e3_4720,
    0x00e3_49c0,
    0x00e3_4ab0,
    0x00e3_4bb0,
    0x00e3_4d80,
    0x00e3_4e80,
    0x00e4_e610,
    0x00e5_1da0,
    0x00ec_61c0,
];

type Vec4 = [f32; 4];
fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn init_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(addr + 4 * lane as u32, value);
    }
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(addr + 4 * lane as u32, value);
    }
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
}
type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Floats = Rc<RefCell<Vec<f32>>>;
type FreeLog = Rc<RefCell<Vec<(u32, u32)>>>;
type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;
type Recomposed = Rc<RefCell<Vec<(Vec<u32>, Vec<f32>)>>>;
type Samples = Rc<RefCell<Vec<(u32, Vec<u32>, u32)>>>;
type Vectors = Rc<RefCell<Vec<[Vec4; 3]>>>;
type Words = Rc<RefCell<Vec<u32>>>;
type Written = Rc<RefCell<Vec<(u32, Vec4, u32)>>>;
struct Rig {
    pose: u32,
    skeleton: u32,
    local: u32,
    model: u32,
    flags: u32,
    reference: u32,
    floats: u32,
}
fn install_allocator(e: &mut Engine) -> (u32, FreeLog) {
    let freed: FreeLog = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&freed);
    e.register_double(FREE_DOUBLE, move |_, a| {
        sink.borrow_mut().push((a[1], a[2]));
        Ret::default()
    });
    e.register_double(CHUNK_DOUBLE, |e, a| {
        let bytes = e.mem.u32(a[1]);
        Ret {
            eax: e.mem.alloc(bytes),
            ..Ret::default()
        }
    });
    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0xc, CHUNK_DOUBLE);
    e.mem.set_u32(vtable + 0x10, FREE_DOUBLE);
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, vtable);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(COMPRESSION_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    (allocator, freed)
}

fn make_rig(e: &mut Engine, parents: &[u16], marked: &[u8], slots: u32, synced: [u8; 2]) -> Rig {
    let count = parents.len() as u32;
    let skeleton = e.mem.alloc(0x40);
    let pose = e.mem.alloc(0x40);
    let parent_array = e.mem.alloc(2 * count);
    let records = e.mem.alloc(8 * count);
    for (k, parent) in parents.iter().enumerate() {
        e.mem.set_u16(parent_array + 2 * k as u32, *parent);
        e.mem.set_u8(records + 8 * k as u32 + 4, marked[k]);
    }
    let reference = e.mem.alloc(0x30 * count);
    e.mem.set_u32(skeleton + 0xc, parent_array);
    e.mem.set_u32(skeleton + 0x18, records);
    e.mem.set_u32(skeleton + 0x1c, count);
    e.mem.set_u32(skeleton + 0x24, reference);
    e.mem.set_u32(skeleton + 0x34, slots);
    let local = e.mem.alloc(0x30 * count);
    let model = e.mem.alloc(0x30 * count);
    let flags = e.mem.alloc(4 * count);
    let floats = e.mem.alloc(4 * slots + 16);
    e.mem.set_u32(pose, skeleton);
    for (array, data) in [(0x4, local), (0x10, model), (0x1c, flags)] {
        e.mem.set_u32(pose + array, data);
        e.mem.set_u32(pose + array + 4, count);
        e.mem.set_u32(pose + array + 8, count);
    }
    e.mem.set_u32(pose + 0x2c, floats);
    e.mem.set_u32(pose + 0x30, slots);
    e.mem.set_u32(pose + 0x34, slots);
    e.mem.set_u8(pose + 0x28, synced[0]);
    e.mem.set_u8(pose + 0x29, synced[1]);
    Rig {
        pose,
        skeleton,
        local,
        model,
        flags,
        reference,
        floats,
    }
}

// Profiling timestamps use the host clock. Compare a full stream, as in agent_world;
// record labels and cursor steps are checked against the executable instead.
fn profile(e: &mut Engine) -> (u32, u32) {
    let stream = e.mem.alloc(0x20);
    let records = e.mem.alloc(0x400);
    e.mem.set_u32(stream + 4, records);
    e.mem.set_u32(stream + 0xc, records);
    e.set_global(DELTA_PROFILE_SLOT, 3u32);
    e.register_double(DELTA_TLS_GET_VALUE, move |_, a| {
        assert_eq!(a[0], 3);
        Ret {
            eax: stream,
            ..Ret::default()
        }
    });
    (stream, records)
}

fn object(e: &mut Engine, calls: &Calls, base: u32, offsets: &[(u32, u32)]) -> u32 {
    let table = e.mem.alloc(0x80);
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, table);
    for &(offset, answer) in offsets {
        e.mem.set_u32(table + offset, base + offset);
        recorder(e, calls, base + offset, answer);
    }
    this
}

fn recorder(e: &mut Engine, calls: &Calls, address: u32, answer: u32) {
    let log = Rc::clone(calls);
    e.register_double(address, move |_, a| {
        log.borrow_mut().push((address, a.to_vec()));
        Ret {
            eax: answer,
            ..Ret::default()
        }
    });
}

fn chunk_records(e: &mut Engine, anim: u32, data: u32, block: u32, next: u32) -> u32 {
    let chunks = e.mem.alloc(0x40);
    for (chunk, pointer, misaligned) in [
        (0u32, anim - 3, 3u8),
        (0xc, data - 2, 2),
        (0x18, block, 0),
        (0x24, next, 0),
    ] {
        e.mem.set_u32(chunks + chunk, pointer);
        e.mem.set_u8(chunks + chunk + 8, misaligned);
    }
    chunks
}

fn stats_double(e: &mut Engine, stats: [u32; 11]) {
    e.register_double(CALC_TRACK_STATS, move |e, a| {
        for (index, value) in stats.into_iter().enumerate() {
            e.mem.set_u32(a[4] + 4 * index as u32, value);
        }
        Ret::default()
    });
}

fn cache_setup(e: &mut Engine) -> (u32, u32, u32) {
    let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT), (0x40, CACHE_KEY_SLOT)]);
    e.mem.set_u32(animation + 0x2c, 4);
    let slots: Vec<(u32, u32)> = (0x0c..=0x30)
        .step_by(4)
        .map(|slot| (slot, 0x0900_0500 + slot))
        .collect();
    let cache = fake_object(e, &slots);
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, cache);
    for (_, target) in slots {
        answer(e, target, 0);
    }
    (animation, cache, holder)
}

fn answer(e: &mut Engine, address: u32, value: u32) {
    e.register_double(address, move |_, _| Ret {
        eax: value,
        ..Ret::default()
    });
}

fn fake_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x80);
    for (offset, target) in slots {
        e.mem.set_u32(vtable + offset, *target);
    }
    let object = e.mem.alloc(0x80);
    e.mem.set_u32(object, vtable);
    object
}

fn block_animation(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x2c, 4);
    e.mem.set_u32(this + 0x30, 5);
    e.mem.set_f32(this + 0x3c, 100.0);
    e.mem.set_f32(this + 0x40, 0.25);
    this
}

fn compression_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.set_global(COMPRESSION_ZERO_F32, 0.0f32);
    e.set_global(ONE_F32, 1.0f32);
    e.set_global(COMPRESSION_THREE_F32, 3.0f32);
    e.set_global(COMPRESSION_HALF_F32, 0.5f32);
    e.mem.set_f64(HALF_F64, 0.5);
    e.set_global(TWO_POW_32_F32, 4294967296.0f32);
}

fn frame_and_delta(e: &mut Engine, calls: &Calls, frame: u32, delta: f32) {
    let log = Rc::clone(calls);
    e.register_double(DELTA_GET_FRAME_AND_DELTA, move |e, a| {
        log.borrow_mut()
            .push((DELTA_GET_FRAME_AND_DELTA, a.to_vec()));
        e.mem.set_u32(a[2], frame);
        e.mem.set_f32(a[3], delta);
        Ret::default()
    });
}

fn recomposer(e: &mut Engine) -> (Words, Floats) {
    let words = Rc::new(RefCell::new(Vec::new()));
    let floats = Rc::new(RefCell::new(Vec::new()));
    let (kept_words, kept_floats) = (Rc::clone(&words), Rc::clone(&floats));
    e.register_double(WAVELET_RECOMPOSE, move |e, a| {
        let description: Vec<u32> = (0..8).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
        let dynamic = description[6];
        kept_floats
            .borrow_mut()
            .extend((0..2).map(|i| e.mem.f32(dynamic + 4 * i)));
        kept_words.borrow_mut().extend(description);
        kept_words.borrow_mut().extend([a[1], a[2]]);
        Ret::default()
    });
    (words, floats)
}

fn record_samplers(e: &mut Engine) -> Samples {
    let log: Samples = Rc::new(RefCell::new(Vec::new()));
    for address in [
        TRANSLATION_SAMPLE,
        ROTATION_SAMPLE,
        SCALE_SAMPLE,
        FLOAT_SAMPLE,
    ] {
        let sink = Rc::clone(&log);
        e.register_double(address, move |e, a| {
            let mut shown = a.to_vec();
            let cursor_at = shown.remove(5);
            let cursor = e.mem.u32(cursor_at);
            sink.borrow_mut().push((address, shown, cursor));
            Ret::default()
        });
    }
    log
}

fn animation(e: &mut Engine, calls: &Calls) -> (u32, u32) {
    let anim = object(e, calls, ANIM_BASE, &[(0x40, KEY), (0x20, 10), (0x10, 0)]);
    let data = e.mem.alloc(0x800);
    for (offset, value) in [
        (NUM_TRANSFORM_TRACKS, 2),
        (NUM_FLOAT_TRACKS, 1),
        (NUM_FRAMES, 10),
        (BLOCK_SIZE, 4),
        (FLOATS_PER_FRAME, 2),
        (FIRST_FLOAT_ARRAY, 0x100),
        (SECOND_FLOAT_ARRAY, 0x180),
        (BYTE_ARRAY, 0x200),
        (STATIC_DATA_SIZE, 0x20),
        (TRACK_DESCRIPTION, 0x40),
        (STATIC_FLOATS, 0x60),
        (RECOMPOSE_STATIC_RANGE, 3),
        (RECOMPOSE_DYNAMIC_RANGE, 5),
        (BLOCK_BYTES, 0x100),
        (LAST_BLOCK_BYTES, 0x80),
        (DATA, data),
    ] {
        e.mem.set_u32(anim + offset, value);
    }
    e.mem.set_u8(anim + QUANTISATION_BYTE_0, 0x0a);
    e.mem.set_u8(anim + QUANTISATION_BYTE_1, 0x0b);
    e.mem.set_f32(data + 0x100, 10.0);
    e.mem.set_f32(data + 0x104, 20.0);
    e.mem.set_f32(data + 0x180, 2000.0);
    e.mem.set_f32(data + 0x184, 2001.0);
    e.mem.set_u8(data + 0x200, 5);
    e.mem.set_u8(data + 0x201, 6);
    (anim, data)
}

fn pose_put_transform(e: &mut Engine, base: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
    store_vec(e, base, translation);
    store_vec(e, base + 0x10, rotation);
    store_vec(e, base + 0x20, scale);
}

fn vector_array(e: &mut Engine, vectors: &[Vec4]) -> u32 {
    let array = e.mem.alloc(12);
    let data = e.mem.alloc(16 * vectors.len().max(1) as u32);
    for (i, vector) in vectors.iter().enumerate() {
        store_vec(e, data + 16 * i as u32, *vector);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, vectors.len() as u32);
    e.mem.set_u32(array + 8, vectors.len() as u32);
    array
}

fn install_callees(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
    let passes = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&passes);
    e.register_double(DECOMPRESS, move |e, a| {
        let pass = log.borrow().len() as f32;
        log.borrow_mut().push(a.to_vec());
        let (table, count, block_size) = (a[0], a[1], a[2]);
        for row in 0..count {
            for column in 0..block_size {
                e.mem.set_f32(
                    table + 4 * (row * block_size + column),
                    (row * 10 + column) as f32 + 100.0 * pass,
                );
            }
        }
        Ret::default()
    });
    e.register_double(WAVELET_CALC_DYNAMIC_STATS, |e, a| {
        for (offset, value) in [(0x1c, 1u32), (0x20, 2), (0x24, 3), (0x28, 4)] {
            e.mem.set_u32(a[4] + offset, value);
        }
        Ret::default()
    });
    e.register_double(WAVELET_RECOMPOSE, |_, _| Ret::default());
    passes
}

fn make_array(e: &mut Engine, capacity: u32) -> u32 {
    let array = e.mem.alloc(12);
    let data = e.mem.alloc(2 * capacity);
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    array
}

fn calls_to(calls: &Calls, address: u32) -> Vec<Vec<u32>> {
    calls
        .borrow()
        .iter()
        .filter(|(a, _)| *a == address)
        .map(|(_, words)| words.clone())
        .collect()
}

fn put_transform(e: &mut Engine, at: u32, translation: Vec4, rotation: Vec4, scale: Vec4) {
    store_vec(e, at, translation);
    store_vec(e, at + 0x10, rotation);
    store_vec(e, at + 0x20, scale);
}

fn aligned(e: &mut Engine, size: u32) -> u32 {
    (e.mem.alloc(size + 0x10) + 0xf) & !0xf
}

fn setup(e: &mut Engine) -> (u32, u32) {
    let anim = e.mem.alloc(0x80);
    for (offset, value) in [
        (0x10, 2),
        (0x14, 1),
        (0x2c, 4),
        (0x34, 3),
        (0x38, 0x100),
        (0x3c, 0x200),
        (0x40, 0x300),
        (0x44, 0x400),
        (0x48, 0x500),
        (0x4c, 5),
        (0x50, 6),
    ] {
        e.mem.set_u32(anim + offset, value);
    }
    e.mem.set_u8(anim + 0x30, 0x12);
    e.mem.set_u8(anim + 0x31, 0x34);
    let chunks = e.mem.alloc(0x40);
    e.mem.set_u32(chunks, anim - 2);
    e.mem.set_u8(chunks + 8, 2);
    e.mem.set_u32(chunks + 0xc, 0x6000 - 3);
    e.mem.set_u8(chunks + 0x14, 3);
    e.mem.set_u32(chunks + 0x18, 0x7000 - 5);
    e.mem.set_u8(chunks + 0x20, 5);
    e.mem.set_u32(chunks + 0x24, 0x8000 - 7);
    e.mem.set_u8(chunks + 0x2c, 7);
    (anim, chunks)
}

fn chunked(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x80);
    for (offset, value) in [
        (NUM_FRAMES, 10),
        (BLOCK_SIZE, 4),
        (BLOCK_BYTES, 0x40),
        (LAST_BLOCK_BYTES, 0x28),
        (DATA, 0x2005),
        (STATIC_DATA_SIZE, 0x21),
    ] {
        e.mem.set_u32(this + offset, value);
    }
    this
}

fn check_local_child(e: &Engine, rig: &Rig) {
    let [t, q, s] = pose_get_transform(e, rig.local + 0x30);
    assert_eq!(t, [10.0, 20.0, 30.0, 5.0]);
    assert_eq!(q, [0.5, 0.25, 0.0, 1.0]);
    for (got, want) in s.iter().zip([3.0, 2.0, 2.0]) {
        assert!(close(*got, want), "{got} {want}");
    }
    assert_eq!(s[3], 0.0);
}

fn pose_get_transform(e: &Engine, base: u32) -> [Vec4; 3] {
    [
        load_vec(e, base),
        load_vec(e, base + 0x10),
        load_vec(e, base + 0x20),
    ]
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() <= 4.0e-7 * b.abs()
}

fn install_stream(e: &mut Engine) -> u32 {
    let records = e.mem.alloc(0x40);
    let stream = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 4, records);
    e.mem.set_u32(stream + 0xc, records);
    e.set_global(WAVELET_PROFILE_SLOT, 5u32);
    e.register_double(WAVELET_TLS_GET_VALUE, move |_, _| Ret {
        eax: stream,
        ..Ret::default()
    });
    stream
}

fn wavelet_install_router(e: &mut Engine) -> u32 {
    let router = e.mem.alloc(0x20);
    let base = e.mem.alloc(0x400);
    e.mem.set_u32(router, base);
    e.register_double(COMPRESSION_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    router
}

type DecompressCalls = Rc<RefCell<Vec<(&'static str, Vec<u32>)>>>;

fn decompress_doubles(e: &mut Engine) -> DecompressCalls {
    let log: DecompressCalls = Rc::new(RefCell::new(Vec::new()));
    let sizes = Rc::clone(&log);
    e.register_double(WAVELET_CALC_QUANTIZED_SIZE, move |e, a| {
        let width = u32::from(e.mem.u8(a[1]));
        let other = u32::from(e.mem.u8(a[1] + 1));
        sizes.borrow_mut().push(("size", vec![a[0], width, other]));
        Ret {
            eax: 20,
            ..Ret::default()
        }
    });
    let decodes = Rc::clone(&log);
    e.register_double(BLOCK_DECODE, move |e, a| {
        let (width, quantised) = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
        decodes
            .borrow_mut()
            .push(("decode", vec![a[0], width, quantised, a[3]]));
        Ret {
            eax: 10,
            ..Ret::default()
        }
    });
    let expands = Rc::clone(&log);
    e.register_double(WAVELET_EXPAND_REAL, move |e, a| {
        let width = u32::from(e.mem.u8(a[1]));
        expands
            .borrow_mut()
            .push(("expand", vec![a[0], width, a[2], a[3]]));
        Ret::default()
    });
    let passes = Rc::clone(&log);
    e.register_double(ROW_PASS, move |_, a| {
        passes.borrow_mut().push(("pass", a.to_vec()));
        Ret::default()
    });
    log
}

fn install_individual_block_doubles(e: &mut Engine) {
    e.register_double(DELTA_GET_FRAME_AND_DELTA, |e, a| {
        e.mem.set_u32(a[2], 5);
        e.mem.set_f32(a[3], 0.25);
        Ret::default()
    });
    e.register_double(BLOCK_AND_TIME, |e, a| {
        e.mem.set_u32(a[3], 1);
        e.mem.set_f32(a[4], 0.5);
        e.mem.set_u8(a[5], 0x77);
        Ret::default()
    });
}

fn make_skeleton(e: &mut Engine, parents: &[u16], flags: &[u8]) -> u32 {
    let skeleton = e.mem.alloc(0x30);
    let parent_array = e.mem.alloc(2 * parents.len() as u32);
    let bones = e.mem.alloc(8 * parents.len() as u32);
    for (i, parent) in parents.iter().enumerate() {
        e.mem.set_u16(parent_array + 2 * i as u32, *parent);
        e.mem.set_u8(bones + 8 * i as u32 + 4, flags[i]);
    }
    e.mem.set_u32(skeleton + SKELETON_PARENTS, parent_array);
    e.mem.set_u32(skeleton + SKELETON_BONES, bones);
    e.mem
        .set_u32(skeleton + SKELETON_BONE_COUNT, parents.len() as u32);
    skeleton
}

fn engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    store_vec(e, ONES, [1.0; 4]);
    store_vec(e, ONES_INTERPOLATE, [1.0; 4]);
    e.mem.set_f32(MINUS_ONE, -1.0);
    e.mem.set_f32(LENGTH_EPSILON, f32::from_bits(0x3400_0000));
    store_vec(e, THREE_VECTOR, [3.0; 4]);
    store_vec(e, HALF_VECTOR, [0.5; 4]);
    store_vec(e, ROTATION_BIAS, [-0.5; 4]);
    store_bits(e, IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
    e.mem.set_f32(ZERO_F32, 0.0);
    e.mem.set_f32(HALF_F32, 0.5);
    e.mem.set_f32(THREE_F32, 3.0);
    store_bits(e, SIGN_MASK, [0x8000_0000; 4]);
    store_bits(
        e,
        CONJUGATE_MASK,
        [0x8000_0000, 0x8000_0000, 0x8000_0000, 0],
    );
    store_bits(e, XYZ_MASK, [u32::MAX, u32::MAX, u32::MAX, 0]);
}

fn cache(e: &mut Engine, calls: &Calls, pending: u32, existing: u32, fresh: u32) -> u32 {
    object(
        e,
        calls,
        CACHE_BASE,
        &[
            (0x2c, 0),
            (0x28, pending),
            (0xc, existing),
            (0x10, fresh),
            (0x18, 0x99),
            (0x1c, 0x99),
            (0x20, 0x99),
            (0x24, 0x99),
            (0x30, 0x99),
        ],
    )
}

fn cache_doubles(e: &mut Engine, answers: &[(u32, u32)]) -> (u32, u32) {
    let (animation, _cache, holder) = cache_setup(e);
    for (slot, value) in answers {
        answer(e, 0x0900_0500 + slot, *value);
    }
    (animation, holder)
}

fn partial_animation(e: &mut Engine) -> (u32, u32, u32) {
    let this = e.mem.alloc(0x100);
    let data = aligned(e, 0x200);
    let offsets = e.mem.alloc(8);
    put_words(e, offsets, &[0x10, 0x40]);
    let float_offsets = e.mem.alloc(8);
    put_words(e, float_offsets, &[0x08, 0x20]);
    e.mem.set_u32(this + 0x10, 2);
    e.mem.set_u32(this + 0x34, 0x77);
    e.mem.set_u32(this + 0x44, offsets);
    e.mem.set_u32(this + 0x50, float_offsets);
    e.mem.set_u32(this + 0x74, data);
    let headers = e.mem.alloc(0x10);
    put_bytes(
        e,
        headers,
        &[0x8d, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66],
    );
    put_bytes(e, data + 8 + 0x40, &[0x13, 0x05]);
    (this, data, headers)
}

fn put_words(e: &mut Engine, at: u32, words: &[u32]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(at + 4 * i as u32, *word);
    }
}

fn put_bytes(e: &mut Engine, at: u32, bytes: &[u8]) {
    for (i, byte) in bytes.iter().enumerate() {
        e.mem.set_u8(at + i as u32, *byte);
    }
}

fn pose_engine(e: &mut Engine) -> Log {
    e.map(0x0100_0000, 0x0030_0000);
    store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
    store_vec(e, ONE_LANES, [1.0; 4]);
    store_bits(e, SIGN_BITS, [0x8000_0000; 4]);
    store_bits(e, SIGN_BITS_XYZ, [0x8000_0000, 0x8000_0000, 0x8000_0000, 0]);
    store_bits(e, MASK_XYZ, [u32::MAX, u32::MAX, u32::MAX, 0]);
    e.mem.set_f32(BOX_MINIMUM_START, 1.0e30);
    e.mem.set_f32(BOX_MAXIMUM_START, -1.0e30);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router + 0x10, ALLOCATOR);
    e.register_double(COMPRESSION_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    let log: Log = Rc::default();
    let l = Rc::clone(&log);
    e.register_double(POSE_QUATERNION_SET_MUL, move |e, a| {
        l.borrow_mut().push((POSE_QUATERNION_SET_MUL, a.to_vec()));
        let (p, q) = (load_vec(e, a[1]), load_vec(e, a[2]));
        store_vec(e, a[0], add(p, q));
        Ret::default()
    });
    let l = Rc::clone(&log);
    e.register_double(MEM_COPY, move |e, a| {
        l.borrow_mut().push((MEM_COPY, a.to_vec()));
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &data);
        Ret::default()
    });
    let l = Rc::clone(&log);
    e.register_double(COMPRESSION_ARRAY_RESERVE, move |e, a| {
        l.borrow_mut().push((COMPRESSION_ARRAY_RESERVE, a.to_vec()));
        regrow(e, a[1], a[2], a[3]);
        Ret::default()
    });
    let l = Rc::clone(&log);
    e.register_double(POSE_MODEL_SPACE_CHANGED, move |_, a| {
        l.borrow_mut().push((POSE_MODEL_SPACE_CHANGED, a.to_vec()));
        Ret {
            eax: CHANGED_ANSWER,
            ..Ret::default()
        }
    });
    log
}

fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
    let data = e.mem.alloc(capacity * element);
    let size = e.mem.u32(array + 4);
    if size > 0 {
        let old = e.mem.bytes(e.mem.u32(array), size * element);
        e.mem.write(data, &old);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
}

fn local_rig(e: &mut Engine, root_flags: u32) -> Rig {
    let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
    pose_put_transform(
        e,
        rig.model,
        [1.0, 2.0, 3.0, 0.0],
        POSE_IDENTITY,
        [2.0, 4.0, 8.0, 1.0],
    );
    pose_put_transform(
        e,
        rig.model + 0x30,
        [11.0, 22.0, 33.0, 5.0],
        [0.5, 0.25, 0.0, 0.0],
        [6.0, 8.0, 16.0, 3.0],
    );
    pose_put_transform(e, rig.local, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
    pose_put_transform(e, rig.local + 0x30, [-1.0; 4], [-2.0; 4], [-3.0; 4]);
    set_flags_of(e, &rig, &[root_flags, 1]);
    rig
}

fn set_flags_of(e: &mut Engine, rig: &Rig, flags: &[u32]) {
    for (k, word) in flags.iter().enumerate() {
        e.mem.set_u32(rig.flags + 4 * k as u32, *word);
    }
}

fn endian_animation(e: &mut Engine) -> (u32, u32) {
    let animation = e.mem.alloc(0x80);
    let data = e.mem.alloc(0x200);
    e.mem.set_u32(animation + 0x44, 4);
    e.mem.set_u32(animation + 0x64, data);
    e.mem.set_u8(data, 1);
    e.mem.set_u32(animation + 0x10, 2);
    e.mem.set_u32(animation + 0x14, 1);
    e.mem.set_u32(animation + 0x48, 0x40);
    e.mem.set_u32(animation + 0x38, 0x60);
    e.mem.set_u32(animation + 0x3c, 0x80);
    e.mem.set_u32(animation + 0x54, 0xa0);
    e.mem.set_u32(animation + 0x58, 2);
    for (at, value) in [(4u32, 0x1234u16), (6, 0xabcd), (8, 0x0102)] {
        e.mem.set_u16(data + at, value);
    }
    for (at, value) in [
        (0x40u32, 0x1122_3344u32),
        (0x44, 0x7f80_0001),
        (0x48, 0x5555_5555),
        (0x60, 0x0102_0304),
        (0x64, 0x0a0b_0c0d),
        (0x68, 0x7777_7777),
        (0x80, 0x1111_1111),
        (0x84, 0x2233_4455),
        (0x88, 0x7777_7777),
        (0xa0, 0xaabb_ccdd),
        (0xa4, 0x1020_3040),
        (0xa8, 0x7777_7777),
    ] {
        e.mem.set_u32(data + at, value);
    }
    (animation, data)
}

fn spline_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    put_words(e, ALIGNMENTS, &[4, 1, 2, 1, 2, 4]);
    put_words(e, ELEMENT_SIZES, &[4, 5, 6, 3, 2, 16]);
    put_words(e, BYTES_PER_COMPONENT, &[1, 2]);
    put_words(e, COMPONENT_COUNTS, &[0, 1, 1, 2, 1, 2, 2, 3]);
    put_words(
        e,
        DEGREE_FUNCTIONS,
        &[0, 0x00e3_3610, 0x00e3_3670, 0x00e3_3760],
    );
    store_vec(e, SPLINE_IDENTITY_TRANSFORM, [1.5, 2.5, 3.5, 4.5]);
    store_vec(e, IDENTITY_SCALE, [1.0, 1.0, 1.0, 0.5]);
    store_bits(e, SPLINE_IDENTITY_QUATERNION, [0, 0, 0, 0x3f80_0000]);
}

fn install_block_doubles(e: &mut Engine) {
    e.register_double(DELTA_GET_FRAME_AND_DELTA, |e, a| {
        e.mem.set_u32(a[2], 9);
        e.mem.set_f32(a[3], 0.5);
        Ret::default()
    });
    e.register_double(BLOCK_AND_TIME, |e, a| {
        e.mem.set_u32(a[3], 1);
        e.mem.set_f32(a[4], 0.25);
        e.mem.set_u8(a[5], 0x42);
        Ret::default()
    });
}

fn put_floats(e: &mut Engine, at: u32, values: &[f32]) {
    for (i, value) in values.iter().enumerate() {
        e.mem.set_f32(at + 4 * i as u32, *value);
    }
}

fn table_doubles(e: &mut Engine, data: u32, table: u32) {
    let entry = Rc::new(RefCell::new(0u32));
    let noted = Rc::clone(&entry);
    e.register_double(BLOCK_DECODE, move |_, a| {
        *noted.borrow_mut() = a[0] - (data + 0x20);
        Ret {
            eax: 0,
            ..Ret::default()
        }
    });
    e.register_double(WAVELET_EXPAND_REAL, move |e, a| {
        let row = (a[2] - table) / (4 * a[3]);
        let entry = *entry.borrow();
        for column in 0..a[3] {
            e.mem
                .set_f32(a[2] + 4 * column, (row * 10 + column + entry) as f32);
        }
        Ret::default()
    });
}

fn install_set_mul(e: &mut Engine) {
    e.register_double(POSE_QUATERNION_SET_MUL, |e, a| {
        let left = load_vec(e, a[1]);
        store_vec(e, a[0], left);
        Ret::default()
    });
}

fn chain_model() -> [[Vec4; 3]; 3] {
    [
        [[1.0, 2.0, 3.0, 0.0], POSE_IDENTITY, [2.0, 2.0, 2.0, 1.0]],
        [[11.0, 22.0, 33.0, 0.0], POSE_IDENTITY, [6.0, 6.0, 6.0, 1.0]],
        [
            [111.0, 222.0, 333.0, 0.0],
            POSE_IDENTITY,
            [24.0, 24.0, 24.0, 1.0],
        ],
    ]
}

fn individual_animation(e: &mut Engine, transform_tracks: u32, float_tracks: u32) -> u32 {
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x10, transform_tracks);
    e.mem.set_u32(this + 0x14, float_tracks);
    e.mem.set_u32(this + 0x74, 0x1000);
    e.mem.set_u32(this + 0x44, 0x2000);
    let transform_table = e.mem.alloc(0x40);
    let float_table = e.mem.alloc(0x40);
    for n in 0..4u32 {
        let value = 0x7000_0000 + 0x10 * (n + 1);
        e.mem
            .set_u32(transform_table + 4 * (transform_tracks + n), value);
        e.mem.set_u32(float_table + 4 * (float_tracks + n), value);
    }
    e.mem.set_u32(this + 0x5c, transform_table);
    e.mem.set_u32(this + 0x68, float_table);
    this
}

fn wavelet_block_animation(e: &mut Engine) -> (u32, u32) {
    let animation = e.mem.alloc(0x80);
    let data = e.mem.alloc(0x400);
    e.mem.set_u32(animation + 0x64, data);
    e.mem.set_u32(animation + 0x5c, 0x20);
    e.mem.set_u32(animation + 0x54, 0x100);
    e.mem.set_u32(animation + 0x58, 3);
    e.mem.set_u32(animation + 0x60, 0x90);
    e.mem.set_u32(animation + 0x2c, 4);
    for (index, entry) in [0x10u32, 0x35, 0x62].into_iter().enumerate() {
        e.mem.set_u32(data + 0x100 + 4 * index as u32, entry);
    }
    (animation, data)
}

fn wavelet_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
}

fn install_router(e: &mut Engine, stack: u32, allocator: u32) -> u32 {
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router, stack);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(COMPRESSION_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    router
}

fn install_big_stream(e: &mut Engine) -> u32 {
    let records = e.mem.alloc(0xc0);
    let stream = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 4, records);
    e.mem.set_u32(stream + 0xc, records);
    e.set_global(WAVELET_PROFILE_SLOT, 5u32);
    e.register_double(WAVELET_TLS_GET_VALUE, move |_, _| Ret {
        eax: stream,
        ..Ret::default()
    });
    stream
}

fn delta_engine(e: &mut Engine) {
    e.map(0x0100_0000, 0x0030_0000);
    e.map(0x00fd_f000, 0x1000);
}

fn assert_close(got: Vec4, want: Vec4, tolerance: f32) {
    for lane in 0..4 {
        assert!(
            (got[lane] - want[lane]).abs() <= tolerance,
            "lane {lane}: {got:?} against {want:?}"
        );
    }
}

fn record_recompose(e: &mut Engine) -> Recomposed {
    let seen: Recomposed = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(WAVELET_RECOMPOSE, move |e, a| {
        let words = (0..8).map(|i| e.mem.u32(a[0] + 4 * i)).collect();
        let result = e.mem.u32(a[0] + 0x18);
        let floats = (0..6).map(|i| e.mem.f32(result + 4 * i)).collect();
        sink.borrow_mut().push((words, floats));
        Ret::default()
    });
    seen
}

fn profile_stream(e: &mut Engine) -> u32 {
    let records = e.mem.alloc(0x30);
    let stream = e.mem.alloc(0x10);
    e.mem.set_u32(stream + 4, records);
    e.mem.set_u32(stream + 0xc, records);
    e.set_global(PROFILE_SLOT, 5u32);
    e.register_double(TLS_GET_VALUE, move |_, _| Ret {
        eax: stream,
        ..Ret::default()
    });
    stream
}

fn flagged_skeleton(e: &mut Engine) -> u32 {
    let skeleton = make_skeleton(e, &[0xffff, 0, 1, 0xffff], &[0, 1, 1, 1]);
    let reference = e.mem.alloc(0xc0);
    store_vec(e, reference + 0x30, [1.0, 0.0, 0.0, 0.0]);
    store_vec(e, reference + 0x60, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, reference + 0x90, [7.0, 8.0, 9.0, 0.0]);
    e.mem.set_u32(skeleton + SKELETON_REFERENCE_POSE, reference);
    skeleton
}

fn delta_install_router(e: &mut Engine) -> (u32, u32) {
    let arena = e.mem.alloc(0x1000);
    let router = e.mem.alloc(0x20);
    e.mem.set_u32(router, arena);
    e.mem.set_u32(router + 0x10, 0x0abc_0000);
    e.register_double(COMPRESSION_MEMORY_ROUTER, move |_, _| Ret {
        eax: router,
        ..Ret::default()
    });
    (router, arena)
}

fn get_transform(e: &Engine, at: u32) -> [Vec4; 3] {
    [
        load_vec(e, at),
        load_vec(e, at + 0x10),
        load_vec(e, at + 0x20),
    ]
}

fn chain(e: &mut Engine, flags: &[u32; 3], synced: [u8; 2]) -> Rig {
    let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 0, synced);
    let locals = [
        ([1.0, 2.0, 3.0, 0.0], POSE_IDENTITY, [2.0, 2.0, 2.0, 1.0]),
        ([10.0, 20.0, 30.0, 0.0], NO_ROTATION, [3.0, 3.0, 3.0, 1.0]),
        (
            [100.0, 200.0, 300.0, 0.0],
            NO_ROTATION,
            [4.0, 4.0, 4.0, 1.0],
        ),
    ];
    for (k, (t, q, s)) in locals.into_iter().enumerate() {
        pose_put_transform(e, rig.local + 0x30 * k as u32, t, q, s);
        pose_put_transform(
            e,
            rig.model + 0x30 * k as u32,
            [-1.0; 4],
            [-2.0; 4],
            [-3.0; 4],
        );
    }
    set_flags_of(e, &rig, flags);
    rig
}

fn install_array_doubles(e: &mut Engine) {
    e.register_double(COMPRESSION_ARRAY_GROW, |e, a| {
        let capacity = ((e.mem.u32(a[1] + 8) & COMPRESSION_CAPACITY_MASK) * 2).max(4);
        move_array(e, a[1], capacity, a[2]);
        Ret::default()
    });
    e.register_double(COMPRESSION_ARRAY_RESERVE, |e, a| {
        move_array(e, a[1], a[2], a[3]);
        Ret::default()
    });
}

fn move_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
    let old = e.mem.u32(array);
    let size = e.mem.u32(array + 4);
    let data = e.mem.alloc(capacity * element);
    for byte in 0..capacity * element {
        e.mem.set_u8(data + byte, 0xa5);
    }
    for byte in 0..size * element {
        let value = e.mem.u8(old + byte);
        e.mem.set_u8(data + byte, value);
    }
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 8, capacity);
}

fn sampling_animation(e: &mut Engine) -> (u32, u32) {
    let (animation, data) = wavelet_block_animation(e);
    let object = fake_object(e, &[(0x20, FRAME_COUNT_SLOT), (0x40, CACHE_KEY_SLOT)]);
    let vtable = e.mem.u32(object);
    e.mem.set_u32(animation, vtable);
    answer(e, FRAME_COUNT_SLOT, 9);
    answer(e, CACHE_KEY_SLOT, 9);
    e.mem.set_f32(animation + 0xc, 1.0);
    for (offset, value) in [
        (0x10, 2),
        (0x14, 1),
        (0x34, 3),
        (0x38, 0x180),
        (0x3c, 0x190),
        (0x40, 0x1a0),
        (0x44, 0x1c0),
        (0x48, 0x1d0),
        (0x4c, 5),
        (0x50, 6),
    ] {
        e.mem.set_u32(animation + offset, value);
    }
    (animation, data)
}

fn expansion(e: &mut Engine, calls: &Calls, later: u32) {
    let log = Rc::clone(calls);
    e.register_double(WAVELET_EXPAND_REAL, move |e, a| {
        let record = a[1];
        let first = e.mem.f32(record + 8);
        log.borrow_mut().push((
            WAVELET_EXPAND_REAL,
            vec![
                a[0],
                e.mem.u32(record) & 0xffff,
                e.mem.u32(record + 4),
                e.mem.u32(record + 8),
                a[2],
                a[3],
            ],
        ));
        let shift = if a[0] >= later { 100.0 } else { 0.0 };
        for k in 0..a[3] {
            e.mem.set_f32(a[2] + 4 * k, first + k as f32 + shift);
        }
        Ret::default()
    });
    recorder(e, calls, INVERSE_DELTA_TRANSFORM, 0);
    recorder(e, calls, WAVELET_CALC_QUANTIZED_SIZE, 100);
}

fn prepare_sample_scale_reads_the_scale_with_the_identity_scale_as_default(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(STATIC_OR_ANIMATED, move |e, a| {
        sink.borrow_mut().push((a.to_vec(), load_vec(e, a[6])));
        Ret::default()
    });
    let this = e.mem.alloc(0x80);
    e.mem.set_f32(this + 0x40, 4.0);
    let cursor = e.mem.alloc(4);
    let base = e.mem.alloc(0x10);
    let out = aligned(e, 0x10);
    e.mem.set_u32(cursor, base + 2);
    if stage == 0 {
        return args![this, 0.25f32, 3u32, 0x40u32, 2u32, cursor, out].to_vec();
    }

    e.call(
        0x00e3_3e90,
        &args![this, 0.25f32, 3u32, 0x40u32, 2u32, cursor, out],
    );
    {
        let seen = seen.borrow();
        let (_args, _defaults) = &seen[0];
    }
    args![this, 0.25f32, 3u32, 0u32, 2u32, cursor, out].to_vec()
}

fn prepare_untransform_pose_removes_one_transform_from_each_pose(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_set_mul(e);
    let (base, poses, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
    put_transform(e, base, [1.0, 2.0, 3.0, 0.0], IDENTITY, [2.0; 4]);
    put_transform(
        e,
        poses,
        [2.0, 2.0, 2.0, 0.0],
        IDENTITY,
        [4.0, 4.0, 4.0, 0.0],
    );
    put_transform(
        e,
        poses + 0x30,
        [5.0, 5.0, 5.0, 0.0],
        IDENTITY,
        [8.0, 6.0, 2.0, 0.0],
    );
    if stage == 0 {
        return args![2i32, base, poses, out].to_vec();
    }

    e.call(0x00cd_e010, &args![2i32, base, poses, out]);
    let first = get_transform(e, out);

    assert_close(first[2], [2.0, 2.0, 2.0, 0.0], 1e-4);
    let second = get_transform(e, out + 0x30);

    assert_close(second[2], [4.0, 3.0, 1.0, 0.0], 1e-4);

    args![0i32, base, poses, out].to_vec()
}

fn prepare_sample_translation_reads_the_translation_with_the_identity_translation_as_default(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(STATIC_OR_ANIMATED, move |e, a| {
        sink.borrow_mut().push((a.to_vec(), load_vec(e, a[6])));
        Ret::default()
    });
    let this = e.mem.alloc(0x80);
    e.mem.set_f32(this + 0x40, 2.0);
    let cursor = e.mem.alloc(4);
    let base = e.mem.alloc(0x10);
    let out = aligned(e, 0x10);
    e.mem.set_u32(cursor, base + 1);
    if stage == 0 {
        return args![this, 0.5f32, 9u32, 0x1234_5601u32, 1u32, cursor, out].to_vec();
    }

    e.call(
        0x00e3_3e10,
        &args![this, 0.5f32, 9u32, 0x1234_5601u32, 1u32, cursor, out],
    );
    {
        let seen = seen.borrow();
        let (_args, _defaults) = &seen[0];
    }

    e.mem.set_u32(cursor, base + 5);
    args![this, 0.5f32, 9u32, 0x1234_5600u32, 1u32, cursor, out].to_vec()
}

fn prepare_full_cache_key_is_the_block_number_plus_the_base(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let this = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x2c, 8);
    e.mem.set_u32(this + 0x6c, 100);
    if stage == 0 {
        return args![this, 21u32].to_vec();
    }

    e.call(0x00e3_4b40, &args![this, 21u32]);
    args![this, 7u32].to_vec()
}

fn prepare_initialize_compresses_one_block_of_one_track_and_reports(e: &mut Engine) -> Vec<u32> {
    compression_engine(e);
    let (_, _freed) = install_allocator(e);
    install_array_doubles(e);
    e.register_double(PAD_ZEROS, |e, a| {
        let size = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[1] + 4, size + a[0]);
        Ret::default()
    });
    e.register_double(ALIGN, |_, _| Ret::default());
    e.register_double(FIT_CURVE, |e, a| {
        e.mem.set_u32(a[5], 5);
        e.mem.set_u32(a[7], 3);
        Ret::default()
    });
    e.register_double(STORE_KNOTS, |_, _| Ret::default());
    e.register_double(STORE_ROTATION, |_, _| Ret::default());
    let vectors: Vectors = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&vectors);
    e.register_double(STORE_VECTOR, move |e, a| {
        sink.borrow_mut()
            .push([load_vec(e, a[3]), load_vec(e, a[4]), load_vec(e, a[5])]);
        Ret::default()
    });
    for address in [STREAM_INIT, STREAM_DROP] {
        e.register_double(address, |_, _| Ret::default());
    }
    for address in [STREAM_TEXT, STREAM_INT, STREAM_UNSIGNED, STREAM_FLOAT] {
        e.register_double(address, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
    }

    let source_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(source_vtable + 0x20, FRAMES_DOUBLE);
    e.register_double(FRAMES_DOUBLE, |_, _| Ret {
        eax: 4,
        ..Ret::default()
    });
    let source = e.mem.alloc(0x40);
    e.mem.set_u32(source, source_vtable);
    let transforms = e.mem.alloc(4 * 0x30);
    for frame in 0..4u32 {
        let at = transforms + 0x30 * frame;
        store_vec(e, at, [frame as f32, 2.0, 3.0, 7.0]);
        store_vec(e, at + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, at + 0x20, [2.0, 1.0, 1.0, 9.0]);
    }
    e.mem.set_u32(source + 0x28, transforms);
    e.mem.set_u32(source + 0x2c, 2);
    e.mem.set_u32(source + 0x38, 3);

    let vtable = e.mem.alloc(0x40);
    e.mem.set_u32(vtable + 0x2c, LARGEST_DOUBLE);
    e.register_double(LARGEST_DOUBLE, |_, _| Ret {
        eax: 0x40,
        ..Ret::default()
    });
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this, vtable);
    e.mem.set_f32(this + 0xc, 3.0);
    e.mem.set_u32(this + 0x10, 1);
    let bytes = e.mem.alloc(0x400);
    e.mem.set_u32(this + 0x74, bytes);
    e.mem.set_u32(this + 0x7c, 0x400);
    for at in [0x44, 0x50, 0x5c, 0x68] {
        init_array(e, this + at);
    }

    let record = e.mem.alloc(0x1c);
    for at in [0, 4, 8, 0xc] {
        e.mem.set_f32(record + at, 0.1);
    }
    for at in [0x10, 0x12, 0x14, 0x16] {
        e.mem.set_u16(record + at, 3);
    }
    for (i, byte) in [7u8, 1, 2, 3].into_iter().enumerate() {
        e.mem.set_u8(record + 0x18 + i as u32, byte);
    }
    let indices = e.mem.alloc(4);
    let params = e.mem.alloc(0x24);
    e.mem.set_u32(params, record);
    e.mem.set_u32(params + 0xc, indices);
    let settings = e.mem.alloc(4);
    e.mem.set_u16(settings, 4);
    e.mem.set_u8(settings + 2, 1);

    let logger_vtable = e.mem.alloc(0x40);
    e.mem.set_u32(logger_vtable + 0x1c, LOG_CATEGORY_DOUBLE);
    e.mem.set_u32(logger_vtable + 0xc, LOG_MESSAGE_DOUBLE);
    e.mem.set_u32(logger_vtable + 0x20, LOG_FLUSH_DOUBLE);
    for address in [LOG_CATEGORY_DOUBLE, LOG_MESSAGE_DOUBLE, LOG_FLUSH_DOUBLE] {
        e.register_double(address, |_, _| Ret::default());
    }
    let logger = e.mem.alloc(8);
    e.mem.set_u32(logger, logger_vtable);
    e.mem.set_u32(LOGGER, logger);
    args![this, source, params, settings].to_vec()
}

fn prepare_data_chunks_are_four_for_the_last_frame_of_a_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let this = e.mem.alloc(0x80);
    e.mem.set_u32(this + 0x2c, 8);
    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][0];
    if stage == 0 {
        return args![this, frame, 0xdead_u32].to_vec();
    }

    let _got = e.call(0x00e3_49a0, &args![this, frame, 0xdead_u32]).u32();

    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][1];
    if stage == 1 {
        return args![this, frame, 0xdead_u32].to_vec();
    }

    let _got = e.call(0x00e3_49a0, &args![this, frame, 0xdead_u32]).u32();

    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][2];
    if stage == 2 {
        return args![this, frame, 0xdead_u32].to_vec();
    }

    let _got = e.call(0x00e3_49a0, &args![this, frame, 0xdead_u32]).u32();

    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][3];
    if stage == 3 {
        return args![this, frame, 0xdead_u32].to_vec();
    }

    let _got = e.call(0x00e3_49a0, &args![this, frame, 0xdead_u32]).u32();

    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][4];
    if stage == 4 {
        return args![this, frame, 0xdead_u32].to_vec();
    }

    let _ = e.call(0x00e3_49a0, &args![this, frame, 0xdead_u32]).u32();

    let (frame, _expected) = [(0u32, 3u32), (6, 3), (7, 4), (8, 3), (15, 4), (16, 3)][5];
    args![this, frame, 0xdead_u32].to_vec()
}

fn prepare_the_full_cache_key_is_the_block_number_plus_the_data_word(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let animation = e.mem.alloc(0x80);
    e.mem.set_u32(animation + 0x2c, 4);
    e.mem.set_u32(animation + 0x64, 100);
    if stage == 0 {
        return args![animation, 10u32].to_vec();
    }

    e.call(0x00e2_f9f0, &args![animation, 10u32]);
    args![animation, 3u32].to_vec()
}

fn prepare_the_last_frame_of_a_block_needs_four_data_chunks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let animation = e.mem.alloc(0x80);
    e.mem.set_u32(animation + 0x2c, 4);
    if stage == 0 {
        return args![animation, 3u32, 0u32].to_vec();
    }

    e.call(0x00e2_f8c0, &args![animation, 3u32, 0u32]);
    if stage == 1 {
        return args![animation, 7u32, 0u32].to_vec();
    }

    e.call(0x00e2_f8c0, &args![animation, 7u32, 0u32]);
    if stage == 2 {
        return args![animation, 2u32, 0u32].to_vec();
    }

    e.call(0x00e2_f8c0, &args![animation, 2u32, 0u32]);
    if stage == 3 {
        return args![animation, 4u32, 9u32].to_vec();
    }

    e.call(0x00e2_f8c0, &args![animation, 4u32, 9u32]);
    e.mem.set_u32(animation + 0x2c, 1);
    args![animation, 5u32, 0u32].to_vec()
}

fn prepare_the_local_transform_getter_marks_every_model_transform_stale(
    e: &mut Engine,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
    set_flags_of(e, &rig, &[1, 0]);
    args![rig.pose].to_vec()
}

fn prepare_transform_pose_composes_one_transform_with_each_pose(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_set_mul(e);
    let (base, poses, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
    put_transform(e, base, [10.0, 0.0, 0.0, 0.0], ROTATION, [2.0; 4]);
    put_transform(
        e,
        poses,
        [1.0, 0.0, 0.0, 0.0],
        IDENTITY,
        [1.0, 2.0, 3.0, 4.0],
    );
    put_transform(
        e,
        poses + 0x30,
        [0.0, 1.0, 0.0, 0.0],
        IDENTITY,
        [5.0, 6.0, 7.0, 8.0],
    );
    if stage == 0 {
        return args![2i32, base, poses, out].to_vec();
    }

    e.call(0x00cd_df20, &args![2i32, base, poses, out]);
    let first = get_transform(e, out);
    assert_close(first[0], [10.28, 0.96, 0.0, 0.0], 1e-5);

    let second = get_transform(e, out + 0x30);
    assert_close(second[0], [9.04, 0.28, 0.0, 0.0], 1e-5);

    args![0i32, base, poses, out].to_vec()
}

fn prepare_world_pose_to_local_pose_removes_the_parent(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    install_set_mul(e);
    let parents = e.mem.alloc(4);
    e.mem.set_i16(parents, -1);
    e.mem.set_i16(parents + 2, 0);
    let (root, world, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
    put_transform(e, root, [0.0; 4], IDENTITY, [1.0; 4]);
    put_transform(
        e,
        world,
        [1.0, 2.0, 3.0, 0.0],
        IDENTITY,
        [2.0, 2.0, 2.0, 0.0],
    );
    put_transform(
        e,
        world + 0x30,
        [4.0, 6.0, 8.0, 0.0],
        IDENTITY,
        [4.0, 2.0, 8.0, 0.0],
    );
    if stage == 0 {
        return args![2i32, parents, root, world, out].to_vec();
    }

    e.call(0x00cd_dd20, &args![2i32, parents, root, world, out]);
    let first = get_transform(e, out);

    assert_close(first[2], [2.0, 2.0, 2.0, 0.0], 1e-4);
    let second = get_transform(e, out + 0x30);

    assert_close(second[2], [2.0, 1.0, 4.0, 0.0], 1e-4);

    args![0i32, parents, root, world, out].to_vec()
}

fn prepare_the_parent_translation_w_lane_takes_the_raw_rotation_dot_term(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let rig_of = |e: &mut Engine, flags: [u32; 2]| {
        let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
        pose_put_transform(
            e,
            rig.model,
            [1.0, 2.0, 3.0, 4.0],
            [0.5, 0.5, 0.5, 0.5],
            [1.0, 1.0, 1.0, 1.0],
        );
        pose_put_transform(
            e,
            rig.model + 0x30,
            [1.0, 2.0, 3.0, 4.0],
            [0.5, 0.5, 0.5, 0.5],
            [1.0, 1.0, 1.0, 1.0],
        );
        pose_put_transform(e, rig.local + 0x30, [-9.0; 4], [-9.0; 4], [-9.0; 4]);
        set_flags_of(e, &rig, &flags);
        rig
    };
    let _want: Vec4 = [0.0, 0.0, 0.0, -6.0];
    let _ = pose_engine(e);
    let rig = rig_of(e, [1, 1]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a690, &args![rig.pose]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    if stage == 1 {
        return args![rig.pose, 1u32].to_vec();
    }

    e.call(0x00cd_a8e0, &args![rig.pose, 1u32]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    if stage == 2 {
        return args![rig.pose, 0u32].to_vec();
    }

    e.call(0x00cd_a8e0, &args![rig.pose, 0u32]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    args![rig.pose, 0u32, 1u32].to_vec()
}

fn prepare_a_first_half_that_sums_to_zero_keeps_the_raw_rotation_signs(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let rig_of = |e: &mut Engine, flags: [u32; 2]| {
        let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
        let rotation: Vec4 = [0.5, -0.5, 0.5, -0.5];
        pose_put_transform(e, rig.model, [0.0; 4], rotation, [1.0; 4]);
        pose_put_transform(e, rig.model + 0x30, [0.0; 4], rotation, [1.0; 4]);
        pose_put_transform(e, rig.local + 0x30, [-9.0; 4], [-9.0; 4], [-9.0; 4]);
        set_flags_of(e, &rig, &flags);
        rig
    };
    let _want: [u32; 4] = [0x8000_0000, 0, 0, 0];
    let _ = pose_engine(e);
    let rig = rig_of(e, [1, 1]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a690, &args![rig.pose]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    if stage == 1 {
        return args![rig.pose, 0u32].to_vec();
    }

    e.call(0x00cd_a8e0, &args![rig.pose, 0u32]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    if stage == 2 {
        return args![rig.pose, 1u32].to_vec();
    }

    e.call(0x00cd_a8e0, &args![rig.pose, 1u32]);

    let _ = pose_engine(e);
    let rig = rig_of(e, [0, 1]);
    args![rig.pose, 0u32, 1u32].to_vec()
}

fn prepare_accessing_a_bone_local_transform_marks_its_descendants(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = chain(e, &[0, 0, 0], [1, 1]);
    if stage == 0 {
        return args![rig.pose, 0u32].to_vec();
    }

    let _ = e.call(0x00cd_a8e0, &args![rig.pose, 0u32]).u32();

    let _ = pose_engine(e);
    let rig = chain(e, &[0, 1, 1], [1, 1]);
    for k in 0..3u32 {
        pose_put_transform(
            e,
            rig.model + 0x30 * k,
            [1.0, 2.0, 3.0, 0.0],
            POSE_IDENTITY,
            [1.0; 4],
        );
    }
    args![rig.pose, 1u32].to_vec()
}

fn prepare_syncing_the_local_space_inverts_the_parent(e: &mut Engine, stage: u32) -> Vec<u32> {
    pose_engine(e);
    let rig = local_rig(e, 1);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a690, &args![rig.pose]);

    check_local_child(e, &rig);

    let _ = pose_engine(e);
    let rig = local_rig(e, 2);
    store_vec(e, rig.local, [1.0, 2.0, 3.0, 0.0]);
    store_vec(e, rig.local + 0x10, POSE_IDENTITY);
    store_vec(e, rig.local + 0x20, [2.0, 4.0, 8.0, 1.0]);
    for offset in [0u32, 0x10, 0x20] {
        store_vec(e, rig.model + offset, [-9.0; 4]);
    }
    if stage == 1 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a690, &args![rig.pose]);

    check_local_child(e, &rig);

    let _ = pose_engine(e);
    let rig = local_rig(e, 1);
    e.mem.set_u8(rig.pose + 0x29, 1);
    args![rig.pose].to_vec()
}

fn prepare_syncing_the_local_space_turns_the_parent_translation_back(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
    let s = std::f32::consts::FRAC_1_SQRT_2;
    pose_put_transform(
        e,
        rig.model,
        [0.0, 0.0, 100.0, 0.0],
        [s, 0.0, 0.0, s],
        [1.0, 1.0, 1.0, 1.0],
    );

    pose_put_transform(
        e,
        rig.model + 0x30,
        [5.0, 0.0, 100.0, 0.0],
        [s, 0.0, 0.0, s],
        [1.0, 1.0, 1.0, 1.0],
    );
    set_flags_of(e, &rig, &[1, 1]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a690, &args![rig.pose]);
    let [t, _, _] = pose_get_transform(e, rig.local + 0x30);
    for (_got, _want) in t[..3].iter().zip([5.0, 0.0, 0.0]) {}

    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 0, [1, 0]);
    pose_put_transform(
        e,
        rig.model,
        [0.0, 0.0, 100.0, 0.0],
        [s, 0.0, 0.0, s],
        [1.0, 1.0, 1.0, 1.0],
    );
    pose_put_transform(
        e,
        rig.model + 0x30,
        [5.0, 0.0, 100.0, 0.0],
        [s, 0.0, 0.0, s],
        [1.0, 1.0, 1.0, 1.0],
    );
    set_flags_of(e, &rig, &[0, 1]);
    args![rig.pose, 0u32, 1u32].to_vec()
}

fn prepare_find_outlying_lanes_flags_the_lanes_outside_the_bounds_or_the_reference(
    e: &mut Engine,
) -> Vec<u32> {
    compression_engine(e);
    let mut vectors = Vec::new();
    for lanes in [
        [1.0, 2.0, 3.0, f32::NAN],
        [1.0, 1.0, 3.0, 1.0],
        [1.0, 2.0, 3.0, 1.0],
        [1.0, 2.0, 9.0, 1.0],
    ] {
        let at = e.mem.alloc(16);
        store_vec(e, at, lanes);
        vectors.push(at);
    }
    args![vectors[0], vectors[1], vectors[2], 0.5f32, vectors[3]].to_vec()
}

fn prepare_copying_transforms_in_marks_the_other_space_stale(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 0, [1, 0]);
    let data = e.mem.alloc(0x90);
    for k in 0..0x24u32 {
        e.mem.set_u32(data + 4 * k, 0x100 + k);
    }
    let source = e.mem.alloc(4);
    e.mem.set_u32(source, data);
    set_flags_of(e, &rig, &[7, 7, 7]);
    if stage == 0 {
        return args![rig.pose, source].to_vec();
    }

    e.call(0x00cd_9f10, &args![rig.pose, source]);

    args![rig.pose, source].to_vec()
}

fn prepare_vector_minimum_takes_the_lane_wise_minimum(e: &mut Engine, stage: u32) -> Vec<u32> {
    compression_engine(e);
    let array = vector_array(
        e,
        &[
            [1.0, 5.0, -2.0, f32::NAN],
            [2.0, 3.0, -1.0, 1.0],
            [0.5, 9.0, -3.0, 2.0],
        ],
    );
    let out = e.mem.alloc(16);
    if stage == 0 {
        return args![out, array].to_vec();
    }

    e.call(0x00e3_1470, &args![out, array]);

    let single = vector_array(e, &[[1.0, 2.0, 3.0, 4.0]]);
    args![out, single].to_vec()
}

fn prepare_vector_maximum_takes_the_lane_wise_maximum(e: &mut Engine, stage: u32) -> Vec<u32> {
    compression_engine(e);
    let array = vector_array(
        e,
        &[
            [1.0, 5.0, -2.0, f32::NAN],
            [2.0, 3.0, -1.0, 1.0],
            [0.5, 9.0, -3.0, 2.0],
        ],
    );
    let out = e.mem.alloc(16);
    if stage == 0 {
        return args![out, array].to_vec();
    }

    e.call(0x00e3_14c0, &args![out, array]);

    let single = vector_array(e, &[[1.0, 2.0, 3.0, 4.0]]);
    args![out, single].to_vec()
}

fn prepare_handing_a_block_back_asks_for_the_key_and_unlocks(e: &mut Engine) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let anim = object(e, &calls, ANIM_BASE, &[(0x40, KEY)]);
    e.mem.set_u32(anim + 0x2c, 4);
    let cache = object(e, &calls, CACHE_BASE, &[(0x2c, 0), (0x1c, 0), (0x30, 0x77)]);
    let holder = e.mem.alloc(8);
    e.mem.set_u32(holder, cache);
    args![anim, 9u32, holder, 3u32].to_vec()
}

fn prepare_vector_mean_averages_the_vectors(e: &mut Engine, stage: u32) -> Vec<u32> {
    compression_engine(e);
    let array = vector_array(
        e,
        &[
            [1.0, 2.0, 3.0, 4.0],
            [2.0, 4.0, 6.0, 8.0],
            [3.0, 6.0, 9.0, 12.0],
        ],
    );
    let out = e.mem.alloc(16);
    if stage == 0 {
        return args![out, array].to_vec();
    }

    e.call(0x00e3_1410, &args![out, array]);
    let _ = (1.0f64 / 3.0) as f32;

    let empty = vector_array(e, &[]);
    args![out, empty].to_vec()
}

fn prepare_fill_default_lanes_copies_static_lanes_then_default_lanes(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let statics = aligned(e, 0x10);
    let defaults = aligned(e, 0x10);
    let out = aligned(e, 0x10);
    store_vec(e, statics, [1.0, 2.0, 3.0, 4.0]);
    store_vec(e, defaults, [5.0, 6.0, 7.0, 8.0]);
    store_vec(e, out, [9.0; 4]);
    if stage == 0 {
        return args![0x05u32, statics, defaults, out].to_vec();
    }

    e.call(0x00e3_46a0, &args![0x05u32, statics, defaults, out]);

    store_vec(e, out, [9.0; 4]);
    store_bits(e, statics, [0x7f80_0001, 0, 0, 0]);
    args![0x31u32, statics, defaults, out].to_vec()
}

fn prepare_accumulated_scale_multiplies_the_scales_up_the_parents(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let skeleton = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);
    let transforms = e.mem.alloc(0x90);
    let scales = [
        [2.0, 3.0, 4.0, 0.0],
        [1.0, 2.0, 1.0, 5.0],
        [3.0, 3.0, 3.0, 1.0],
    ];
    for (i, scale) in scales.into_iter().enumerate() {
        store_vec(e, transforms + 0x30 * i as u32 + 0x20, scale);
    }
    let out = e.mem.alloc(16);
    if stage == 0 {
        return args![skeleton, transforms, 2i32, out].to_vec();
    }

    e.call(0x00cd_d600, &args![skeleton, transforms, 2i32, out]);
    if stage == 1 {
        return args![skeleton, transforms, 1i32, out].to_vec();
    }

    e.call(0x00cd_d600, &args![skeleton, transforms, 1i32, out]);
    args![skeleton, transforms, -1i32, out].to_vec()
}

fn prepare_local_pose_to_world_pose_composes_with_the_parent_or_the_root(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_set_mul(e);
    let parents = e.mem.alloc(4);
    e.mem.set_i16(parents, -1);
    e.mem.set_i16(parents + 2, 0);
    let (root, local, out) = (e.mem.alloc(0x30), e.mem.alloc(0x60), e.mem.alloc(0x60));
    put_transform(e, root, [10.0, 0.0, 0.0, 0.0], ROTATION, [2.0; 4]);
    put_transform(
        e,
        local,
        [1.0, 2.0, 3.0, 0.0],
        IDENTITY,
        [3.0, 1.0, 1.0, 1.0],
    );
    put_transform(
        e,
        local + 0x30,
        [1.0, 0.0, 0.0, 0.0],
        IDENTITY,
        [1.0, 2.0, 3.0, 4.0],
    );
    if stage == 0 {
        return args![2i32, parents, root, local, out].to_vec();
    }

    e.call(0x00cd_dad0, &args![2i32, parents, root, local, out]);
    let first = get_transform(e, out);

    assert_close(first[0], [8.36, 1.52, 3.0, 2.88], 1e-5);

    let second = get_transform(e, out + 0x30);
    assert_close(second[0], [8.64, 2.48, 3.0, 2.88], 1e-5);

    args![0i32, parents, root, local, out].to_vec()
}

fn prepare_copy_float_track_copies_the_values_of_a_float_track(e: &mut Engine) -> Vec<u32> {
    compression_engine(e);
    let values = e.mem.alloc(40);
    for i in 0..10u32 {
        e.mem.set_u32(values + 4 * i, 0x4100_0000 + i);
    }
    let out = e.mem.alloc(4);
    let buffer = e.mem.alloc(32);
    e.mem.set_u32(out, buffer);
    args![values, 3i32, 2i32, 1i32, 2i32, out].to_vec()
}

fn prepare_get_max_size_of_combined_data_chunks_finds_the_largest_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let this = e.mem.alloc(0x100);
    let offsets = e.mem.alloc(0x10);
    put_words(e, offsets, &[0, 0x30, 0x7c]);
    e.mem.set_u32(this + 0x44, offsets);
    e.mem.set_u32(this + 0x48, 3);
    e.mem.set_u32(this + 0x78, 0xa5);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00e3_3400, &args![this]);
    e.mem.set_u32(this + 0x48, 0);
    args![this].to_vec()
}

fn prepare_find_knot_span_bisects_the_knot_bytes(e: &mut Engine, stage: u32) -> Vec<u32> {
    spline_engine(e);
    let knots = e.mem.alloc(8);
    put_bytes(e, knots, &[10, 20, 30, 40, 50, 60]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][0];
    if stage == 0 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][1];
    if stage == 1 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][2];
    if stage == 2 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][3];
    if stage == 3 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][4];
    if stage == 4 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][5];
    if stage == 5 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][6];
    if stage == 6 {
        return args![4u32, 1u32, key, knots].to_vec();
    }

    e.call(0x00e3_2d90, &args![4u32, 1u32, key, knots]);
    let key = [25u32, 35, 55, 60, 200, 10, 3, 0x1_0019][7];
    args![4u32, 1u32, key, knots].to_vec()
}

fn prepare_flag_descendants_marks_the_bones_below_a_bone(e: &mut Engine, stage: u32) -> Vec<u32> {
    engine(e);
    let skeleton = make_skeleton(e, &[0xffff, 0, 1, 0, 2], &[0; 5]);
    let buffer = e.mem.alloc(16);
    for i in 0..16 {
        e.mem.set_u8(buffer + i, 0xaa);
    }
    if stage == 0 {
        return args![skeleton, 1u32, buffer, 0u32].to_vec();
    }

    e.call(0x00cd_d410, &args![skeleton, 1u32, buffer, 0u32]);
    let _bytes: Vec<u8> = (0..7).map(|i| e.mem.u8(buffer + i)).collect();

    if stage == 1 {
        return args![skeleton, 0u32, buffer, 1u32].to_vec();
    }

    e.call(0x00cd_d410, &args![skeleton, 0u32, buffer, 1u32]);
    let _bytes: Vec<u8> = (0..5).map(|i| e.mem.u8(buffer + i)).collect();

    args![skeleton, 4u32, buffer, 0u32].to_vec()
}

fn prepare_clearing_the_cache_keys_visits_every_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let anim = object(e, &calls, ANIM_BASE, &[(0x20, 20)]);
    e.mem.set_u32(anim + 0x2c, 8);
    e.mem.set_u32(anim + 0x34, 2);
    e.mem.set_u32(anim + 0x6c, 1000);
    let cache = object(e, &calls, CACHE_BASE, &[(0x14, 0)]);
    if stage == 0 {
        return args![anim, cache].to_vec();
    }

    e.call(0x00e3_4b50, &args![anim, cache]);
    let cleared = calls_to(&calls, CACHE_BASE + 0x14);

    for _words in cleared.iter() {}

    calls.borrow_mut().clear();
    e.register_double(ANIM_BASE + 0x20, |_, _| Ret {
        eax: 0,
        ..Ret::default()
    });
    args![anim, cache].to_vec()
}

fn prepare_syncing_the_model_space_composes_the_stale_bones_once(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = chain(e, &[3, 2, 6], [0, 1]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a340, &args![rig.pose]);
    let expected = chain_model();
    for _want in expected.iter() {}

    let (_m, _l) = (rig.model, rig.local);

    set_flags_of(e, &rig, &[2, 2, 2]);
    store_vec(e, rig.local, [9.0; 4]);
    if stage == 1 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a340, &args![rig.pose]);

    e.mem.set_u8(rig.pose + 0x28, 0);
    set_flags_of(e, &rig, &[0, 0, 0]);
    store_vec(e, rig.model + 0x60, [5.0; 4]);
    args![rig.pose].to_vec()
}

fn prepare_find_bone_with_name_compares_the_names_without_their_low_bit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let skeleton = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);
    let bones = e.mem.u32(skeleton + SKELETON_BONES);
    for (i, name) in [0x0500_0000u32, 0x0500_0100 | 1, 0x0500_0200]
        .into_iter()
        .enumerate()
    {
        e.mem.set_u32(bones + 8 * i as u32, name);
    }
    let compare = 0x0900_0100;
    e.register_double(compare, |_, a| Ret {
        eax: u32::from(a[1] != 0x0500_0100),
        ..Ret::default()
    });
    if stage == 0 {
        return args![skeleton, 0x0600_0000u32, compare].to_vec();
    }

    let _ = e
        .call(0x00cd_d390, &args![skeleton, 0x0600_0000u32, compare])
        .u32();

    e.register_double(compare, |_, _| Ret::default());
    if stage == 1 {
        return args![skeleton, 0x0600_0000u32, compare].to_vec();
    }

    e.call(0x00cd_d390, &args![skeleton, 0x0600_0000u32, compare]);

    e.register_double(compare, |_, _| Ret {
        eax: 7,
        ..Ret::default()
    });
    if stage == 2 {
        return args![skeleton, 0x0600_0000u32, compare].to_vec();
    }

    e.call(0x00cd_d390, &args![skeleton, 0x0600_0000u32, compare]);

    e.mem.set_u32(skeleton + SKELETON_BONE_COUNT, 0);
    args![skeleton, 0x0600_0000u32, compare].to_vec()
}

fn prepare_find_bone_with_name_defaults_to_the_case_insensitive_compare(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let skeleton = make_skeleton(e, &[0xffff, 0], &[0; 2]);
    let bones = e.mem.u32(skeleton + SKELETON_BONES);
    e.mem.set_u32(bones, 0x0500_0000);
    e.mem.set_u32(bones + 8, 0x0500_0100);
    e.register_double(STRING_COMPARE, |_, a| Ret {
        eax: u32::from(a[1] != 0x0500_0100),
        ..Ret::default()
    });
    args![skeleton, 0x0600_0000u32, 0u32].to_vec()
}

fn prepare_compose_ancestors_composes_a_bone_with_all_its_ancestors(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    install_set_mul(e);
    let parents = e.mem.alloc(6);
    for (i, parent) in [-1i16, 0, 1].into_iter().enumerate() {
        e.mem.set_i16(parents + 2 * i as u32, parent);
    }
    let (transforms, out) = (e.mem.alloc(0x90), e.mem.alloc(0x30));
    put_transform(e, transforms, [0.0, 0.0, 3.0, 0.0], IDENTITY, [2.0; 4]);
    put_transform(
        e,
        transforms + 0x30,
        [0.0, 2.0, 0.0, 0.0],
        IDENTITY,
        [3.0; 4],
    );
    put_transform(
        e,
        transforms + 0x60,
        [1.0, 0.0, 0.0, 0.0],
        ROTATION,
        [1.0, 2.0, 3.0, 4.0],
    );
    if stage == 0 {
        return args![2i32, parents, transforms, out].to_vec();
    }

    e.call(0x00cd_dbf0, &args![2i32, parents, transforms, out]);
    let result = get_transform(e, out);
    assert_close(result[0], [1.0, 2.0, 3.0, 0.0], 1e-6);

    args![0i32, parents, transforms, out].to_vec()
}

fn prepare_write_quantized_track_writes_the_header_and_the_quantised_knots(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compression_engine(e);
    let (_allocator, _) = install_allocator(e);
    install_array_doubles(e);
    e.register_double(PUSH_WORD, |_, _| Ret::default());
    e.register_double(PUSH_BYTE, |_, _| Ret::default());
    let this = e.mem.alloc(0x100);
    e.mem.set_f32(this + 0xc, 2.0);
    e.mem.set_u32(this + 0x28, 5);
    let array = this + 0x74;
    let first = e.mem.alloc(1);
    e.mem.set_u32(array, first);
    e.mem.set_u32(array + 8, 1);
    let values = e.mem.alloc(4);
    let data = e.mem.alloc(12);
    for (i, value) in [0.0f32, 0.5, 1e10].into_iter().enumerate() {
        e.mem.set_f32(data + 4 * i as u32, value);
    }
    e.mem.set_u32(values, data);
    if stage == 0 {
        return args![this, 1u32, 0u32, values].to_vec();
    }

    e.call(0x00e3_1ca0, &args![this, 1u32, 0u32, values]);
    let _ = e.mem.u32(array);

    args![this, 0xffff_fffeu32, 0u32, values].to_vec()
}

fn prepare_the_frame_and_delta_split_the_scaled_time(e: &mut Engine, stage: u32) -> Vec<u32> {
    wavelet_engine(e);
    let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT)]);
    answer(e, FRAME_COUNT_SLOT, 11);
    e.mem.set_f32(animation + 0xc, 2.0);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![animation, 0.5f32, out, out + 4].to_vec();
    }

    e.call(0x00e2_f7c0, &args![animation, 0.5f32, out, out + 4]);

    if stage == 1 {
        return args![animation, 1.0f32, out, out + 4].to_vec();
    }

    e.call(0x00e2_f7c0, &args![animation, 1.0f32, out, out + 4]);

    args![animation, -0.5f32, out, out + 4].to_vec()
}

fn prepare_a_time_beyond_the_last_frame_clamps_to_the_frame_before_it(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT)]);
    answer(e, FRAME_COUNT_SLOT, 11);
    e.mem.set_f32(animation + 0xc, 2.0);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![animation, 4.0f32, out, out + 4].to_vec();
    }

    e.call(0x00e2_f7c0, &args![animation, 4.0f32, out, out + 4]);

    args![animation, 1.8f32, out, out + 4].to_vec()
}

fn prepare_a_nan_time_gives_frame_zero_and_a_nan_delta(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT)]);
    answer(e, FRAME_COUNT_SLOT, 11);
    e.mem.set_f32(animation + 0xc, 2.0);
    let out = e.mem.alloc(8);
    args![animation, f32::from_bits(0x7fc0_0000), out, out + 4].to_vec()
}

fn prepare_an_unsigned_frame_count_below_two_wraps_the_clamp_limit(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let animation = fake_object(e, &[(0x20, FRAME_COUNT_SLOT)]);
    answer(e, FRAME_COUNT_SLOT, 1);
    e.mem.set_f32(animation + 0xc, 1.0);
    let out = e.mem.alloc(8);
    if stage == 0 {
        return args![animation, 0.5f32, out, out + 4].to_vec();
    }

    e.call(0x00e2_f7c0, &args![animation, 0.5f32, out, out + 4]);

    answer(e, FRAME_COUNT_SLOT, 0);
    args![animation, 0.0f32, out, out + 4].to_vec()
}

fn prepare_clearing_the_cache_keys_visits_each_block_once(e: &mut Engine, stage: u32) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, cache, _) = cache_setup(e);
    answer(e, FRAME_COUNT_SLOT, 10);
    e.mem.set_u32(animation + 0x34, 3);
    e.mem.set_u32(animation + 0x64, 50);
    if stage == 0 {
        return args![animation, cache].to_vec();
    }

    e.call(0x00e2_fa00, &args![animation, cache]);

    answer(e, FRAME_COUNT_SLOT, 1);
    if stage == 1 {
        return args![animation, cache].to_vec();
    }

    e.call(0x00e2_fa00, &args![animation, cache]);

    answer(e, FRAME_COUNT_SLOT, 0);
    if stage == 2 {
        return args![animation, cache].to_vec();
    }

    e.call(0x00e2_fa00, &args![animation, cache]);

    answer(e, FRAME_COUNT_SLOT, 10);
    e.mem.set_u32(animation + 0x2c, 0xffff_ffff);
    args![animation, cache].to_vec()
}

fn prepare_the_data_chunks_describe_the_animation_the_data_and_one_or_two_blocks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, data) = wavelet_block_animation(e);
    let out = e.mem.alloc(0x40);
    if stage == 0 {
        return args![animation, 9u32, 0u32, out, 4u32].to_vec();
    }

    e.call(0x00e2_fac0, &args![animation, 9u32, 0u32, out, 4u32]);

    let _ = data + 0x20 + 0x62;

    let _ = data + 0x20 + 0x10;

    let other = e.mem.alloc(0x40);
    args![animation, 5u32, 0u32, other, 3u32].to_vec()
}

fn prepare_the_reference_pose_replaces_the_local_transforms_and_zeroes_the_slots(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0], &[0; 2], 3, [1, 0]);
    for k in 0..0x18u32 {
        e.mem.set_u32(rig.reference + 4 * k, 0x200 + k);
    }
    for k in 0..4u32 {
        e.mem.set_f32(rig.floats + 4 * k, 7.0);
    }
    set_flags_of(e, &rig, &[5, 6]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a110, &args![rig.pose]);

    let _slots: Vec<f32> = (0..4).map(|k| e.mem.f32(rig.floats + 4 * k)).collect();

    let count = [0, u32::MAX][0];

    e.mem.set_u32(rig.skeleton + 0x34, count);
    e.mem.set_f32(rig.floats, 7.0);
    if stage == 1 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a110, &args![rig.pose]);

    let count = [0, u32::MAX][1];

    e.mem.set_u32(rig.skeleton + 0x34, count);
    e.mem.set_f32(rig.floats, 7.0);
    args![rig.pose].to_vec()
}

fn prepare_decode_control_points_decodes_the_control_points_around_the_span(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    e.register_double(0x0900_0001, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    put_words(e, DECODERS, &[0x0900_0001]);
    let data = e.mem.alloc(0x40);
    let cursor = e.mem.alloc(4);
    let out = e.mem.alloc(0x40);
    e.mem.set_u32(cursor, data + 1);
    if stage == 0 {
        return args![cursor, 0u32, 5u32, 2i32, 4u32, out].to_vec();
    }

    e.call(0x00e3_3030, &args![cursor, 0u32, 5u32, 2i32, 4u32, out]);

    e.mem.set_u32(cursor, data);
    args![cursor, 0u32, 1u32, -1i32, 0u32, out].to_vec()
}

fn prepare_accessing_a_bone_model_transform_marks_its_children_or_descendants(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0, 0, 1], &[0; 4], 0, [1, 1]);
    for k in 0..4u32 {
        pose_put_transform(
            e,
            rig.local + 0x30 * k,
            [1.0 + k as f32, 0.0, 0.0, 0.0],
            POSE_IDENTITY,
            [1.0; 4],
        );
    }
    pose_put_transform(e, rig.model, [0.0; 4], POSE_IDENTITY, [1.0; 4]);
    set_flags_of(e, &rig, &[0, 2, 0, 0]);
    if stage == 0 {
        return args![rig.pose, 0u32, 0u32].to_vec();
    }

    let _ = e.call(0x00cd_ad80, &args![rig.pose, 0u32, 0u32]).u32();

    let _ = pose_engine(e);
    let rig = chain(e, &[2, 0, 0], [1, 1]);
    args![rig.pose, 0u32, 1u32].to_vec()
}

fn prepare_a_bone_model_transform_walks_up_to_the_first_bone_that_is_current(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = chain(e, &[2, 2, 2], [0, 1]);
    if stage == 0 {
        return args![rig.pose, 2u32].to_vec();
    }

    let _ = e.call(0x00cd_a180, &args![rig.pose, 2u32]).u32();

    let _ = pose_engine(e);
    let rig = chain(e, &[2, 0, 2], [0, 1]);
    pose_put_transform(
        e,
        rig.model + 0x30,
        [11.0, 22.0, 33.0, 0.0],
        POSE_IDENTITY,
        [6.0; 4],
    );
    if stage == 1 {
        return args![rig.pose, 2u32].to_vec();
    }

    e.call(0x00cd_a180, &args![rig.pose, 2u32]);

    args![rig.pose, 1u32].to_vec()
}

fn prepare_the_bounding_box_folds_in_every_model_translation(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT; 3], &[0; 3], 0, [1, 1]);
    let translations = [
        [1.0, 5.0, 3.0, 0.0],
        [-2.0, 7.0, 9.0, 0.0],
        [4.0, -1.0, 0.0, 1.0],
    ];
    for (k, t) in translations.into_iter().enumerate() {
        pose_put_transform(e, rig.model + 0x30 * k as u32, t, POSE_IDENTITY, [1.0; 4]);
    }
    let out = e.mem.alloc(0x20);
    if stage == 0 {
        return args![rig.pose, out].to_vec();
    }

    e.call(0x00cd_a610, &args![rig.pose, out]);

    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT], &[0], 0, [1, 1]);
    e.mem.set_u32(rig.skeleton + 0x1c, 0);
    let out = e.mem.alloc(0x20);
    args![rig.pose, out].to_vec()
}

fn prepare_data_chunks_describe_the_object_the_static_data_and_the_blocks(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let this = chunked(e);
    let out = e.mem.alloc(0x40);
    if stage == 0 {
        return args![this, 5u32, 0xdead_u32, out, 3u32].to_vec();
    }

    e.call(0x00e3_4c10, &args![this, 5u32, 0xdead_u32, out, 3u32]);

    if stage == 1 {
        return args![this, 5u32, 0xdead_u32, out, 4u32].to_vec();
    }

    e.call(0x00e3_4c10, &args![this, 5u32, 0xdead_u32, out, 4u32]);

    args![this, 9u32, 0xdead_u32, out, 4u32].to_vec()
}

fn prepare_a_block_is_decompressed_from_its_table_entry_with_the_animations_bytes(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    wavelet_install_router(e);
    let _ = install_big_stream(e);
    let _ = decompress_doubles(e);
    let (animation, data) = wavelet_block_animation(e);
    e.mem.set_u8(animation + 0x30, 0x08);
    e.mem.set_u8(animation + 0x31, 0x05);
    e.mem.set_u32(animation + 0x38, 0x180);
    e.mem.set_u32(animation + 0x3c, 0x190);
    e.mem.set_u32(animation + 0x40, 0x1a0);
    e.mem.set_f32(data + 0x180, -0.25);
    e.mem.set_f32(data + 0x190, 1.0);
    e.mem.set_u8(data + 0x1a0, 6);
    let dest = 0x0a00_0000u32;
    args![animation, 6u32, dest, 1u32].to_vec()
}

fn prepare_write_flagged_bones_writes_the_flagged_bones_to_another_pose(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let skeleton = flagged_skeleton(e);
    let (poses, out) = (e.mem.alloc(0xc0), e.mem.alloc(0xc0));
    store_vec(e, poses + 0x30, [1.0, 0.0, 0.0, 0.0]);
    store_vec(e, poses + 0x60, [0.0, 1.0, 0.0, 0.0]);
    store_vec(e, poses + 0x90, [7.0, 8.0, 9.0, 0.0]);
    put_transform(e, out, [5.0, 0.0, 0.0, 0.0], ROTATION, [1.0; 4]);
    for i in 1..4 {
        put_transform(e, out + 0x30 * i, [9.0; 4], ROTATION, [1.0; 4]);
    }
    args![skeleton, poses, out].to_vec()
}

fn prepare_copy_transform_track_copies_the_transforms_of_a_track_into_three_vector_arrays(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compression_engine(e);
    let transforms = e.mem.alloc(6 * 0x30);
    for word in 0..6 * 12u32 {
        e.mem.set_u32(transforms + 4 * word, 0x4000_0000 + word);
    }

    e.mem.set_u32(transforms + 3 * 0x30, 0x7f80_0001);
    let mut pointers = Vec::new();
    for _ in 0..3 {
        let pointer = e.mem.alloc(4);
        let buffer = e.mem.alloc(32);
        e.mem.set_u32(pointer, buffer);
        pointers.push(pointer);
    }
    if stage == 0 {
        return args![
            transforms,
            2i32,
            2i32,
            1i32,
            1i32,
            pointers[0],
            pointers[1],
            pointers[2]
        ]
        .to_vec();
    }

    e.call(
        0x00e3_10c0,
        &args![
            transforms,
            2i32,
            2i32,
            1i32,
            1i32,
            pointers[0],
            pointers[1],
            pointers[2]
        ],
    );
    for (frame, element) in [3u32, 5].into_iter().enumerate() {
        let _ = |n: u32| {
            if element * 12 + n == 36 {
                0x7f80_0001
            } else {
                0x4000_0000 + element * 12 + n
            }
        };
        let at = 16 * frame as u32;
        let _ = e.mem.u32(pointers[0]) + at;
        let _ = e.mem.u32(pointers[1]) + at;
        let _ = e.mem.u32(pointers[2]) + at;
    }

    let first = e.mem.u32(pointers[0]);
    e.mem.set_u32(first, 0xdead);
    args![
        transforms,
        2i32,
        0i32,
        1i32,
        1i32,
        pointers[0],
        pointers[1],
        pointers[2]
    ]
    .to_vec()
}

fn prepare_blend_cubic_points_weights_four_points_with_the_cubic_basis(e: &mut Engine) -> Vec<u32> {
    spline_engine(e);
    let knots = e.mem.alloc(0x20);
    let points = aligned(e, 0x40);
    let out = aligned(e, 0x10);
    put_floats(e, knots, &[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]);
    store_vec(e, points, [48.0, 0.0, 0.0, 0.0]);
    store_vec(e, points + 0x10, [0.0, 48.0, 0.0, 0.0]);
    store_vec(e, points + 0x20, [0.0, 0.0, 48.0, 0.0]);
    store_vec(e, points + 0x30, [0.0, 0.0, 0.0, 48.0]);
    args![2.5f32, 3u32, knots, points, out].to_vec()
}

fn prepare_the_largest_combined_chunks_are_found_per_block(e: &mut Engine, stage: u32) -> Vec<u32> {
    delta_engine(e);
    let this = chunked(e);
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00e3_4c90, &args![this]);
    e.mem.set_u32(this + NUM_FRAMES, 0);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00e3_4c90, &args![this]);

    e.mem.set_u32(this + NUM_FRAMES, 3);
    args![this].to_vec()
}

fn prepare_the_combined_chunk_record_sits_at_0x18_of_the_exe_frame(e: &mut Engine) -> Vec<u32> {
    delta_engine(e);
    let this = chunked(e);
    e.mem.set_u32(this + NUM_FRAMES, 3);

    let _ = e.next_stack_local(0x24);
    args![this].to_vec()
}

fn prepare_get_block_and_time_splits_the_frame_into_block_fraction_and_key(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let this = block_animation(e);
    let outs = e.mem.alloc(0x10);
    let (block, fraction, byte) = (outs, outs + 4, outs + 8);
    if stage == 0 {
        return args![this, 9u32, 0.5f32, block, fraction, byte].to_vec();
    }

    e.call(
        0x00e3_4720,
        &args![this, 9u32, 0.5f32, block, fraction, byte],
    );

    if stage == 1 {
        return args![this, 100u32, 0.5f32, block, fraction, byte].to_vec();
    }

    e.call(
        0x00e3_4720,
        &args![this, 100u32, 0.5f32, block, fraction, byte],
    );

    if stage == 2 {
        return args![this, 0u32, 0.0f32, block, fraction, byte].to_vec();
    }

    e.call(
        0x00e3_4720,
        &args![this, 0u32, 0.0f32, block, fraction, byte],
    );

    args![this, 0xffff_fff0u32, 0.5f32, block, fraction, byte].to_vec()
}

fn prepare_place_flagged_bones_places_the_flagged_bones_by_their_reference_translation(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    let skeleton = flagged_skeleton(e);
    let poses = e.mem.alloc(0xc0);
    put_transform(e, poses, [5.0, 0.0, 0.0, 0.0], ROTATION, [1.0; 4]);
    for i in 1..4 {
        put_transform(e, poses + 0x30 * i, [9.0; 4], ROTATION, [1.0; 4]);
    }
    args![skeleton, poses].to_vec()
}

fn prepare_decompress_expands_every_track_into_its_own_stride(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    expansion(e, &calls, u32::MAX);
    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    let widths = e.mem.alloc(8);
    e.mem.set_f32(first, 1.0);
    e.mem.set_f32(first + 4, 2.0);
    e.mem.set_f32(second, 10.0);
    e.mem.set_f32(second + 4, 20.0);
    e.mem.set_u8(widths, 5);
    e.mem.set_u8(widths + 1, 6);
    let dest = e.mem.alloc(0x100);
    let data = 0x0777_0000u32;

    let words = |widths: u32| args![dest, 2u32, 3u32, 4u32, 0x0907u32, first, second, widths, data];
    if stage == 0 {
        return (words(widths)).to_vec();
    }

    e.call(0x00e3_49c0, &words(widths));

    let _ = calls_to(&calls, WAVELET_CALC_QUANTIZED_SIZE);

    calls.borrow_mut().clear();
    if stage == 1 {
        return (words(0)).to_vec();
    }

    e.call(0x00e3_49c0, &words(0));
    let _ = calls_to(&calls, WAVELET_EXPAND_REAL);

    calls.borrow_mut().clear();
    args![dest, 0u32, 3u32, 4u32, 0x0907u32, first, second, widths, data].to_vec()
}

fn prepare_the_decompression_record_sits_at_0x10_of_the_exe_frame(e: &mut Engine) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    expansion(e, &calls, u32::MAX);
    let records = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&records);
    e.register_double(WAVELET_CALC_QUANTIZED_SIZE, move |_, a| {
        sink.borrow_mut().push(a[1]);
        100u32.into_ret()
    });
    let first = e.mem.alloc(8);
    let second = e.mem.alloc(8);
    let dest = e.mem.alloc(0x100);
    let _ = e.next_stack_local(0x1c);
    args![
        dest,
        1u32,
        3u32,
        4u32,
        0x0907u32,
        first,
        second,
        0u32,
        0x0777_0000u32
    ]
    .to_vec()
}

fn prepare_write_normalized_vectors_normalises_and_writes_the_vectors_for_the_mask(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compression_engine(e);
    e.mem.set_u32(COMPRESSION_ELEMENT_SIZES + 8, 16);
    let written: Written = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&written);
    e.register_double(WRITE_ELEMENT, move |e, a| {
        sink.borrow_mut().push((a[0], load_vec(e, a[1]), a[2]));
        Ret::default()
    });
    e.register_double(NORMALISE_QUATERNION, |e, a| {
        let v = load_vec(e, a[0]);
        store_vec(e, a[0], mul(v, [2.0; 4]));
        Ret::default()
    });
    e.register_double(PAD_ZEROS, |e, a| {
        let size = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[1] + 4, size + a[0]);
        Ret::default()
    });
    e.register_double(ALIGN_FOR_KIND, |_, _| Ret::default());
    let this = e.mem.alloc(0x100);
    let data = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x74, data);
    e.mem.set_u32(this + 0x78, 4);
    let vectors = vector_array(e, &[[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]);
    let single = e.mem.alloc(16);
    store_vec(e, single, [9.0; 4]);
    if stage == 0 {
        return args![this, 0x10u8, 2u32, single, 1i32, vectors].to_vec();
    }

    e.call(
        0x00e3_19e0,
        &args![this, 0x10u8, 2u32, single, 1i32, vectors],
    );

    written.borrow_mut().clear();
    e.mem.set_u32(this + 0x78, 4);
    if stage == 1 {
        return args![this, 0x0fu8, 2u32, single, 1i32, vectors].to_vec();
    }

    e.call(
        0x00e3_19e0,
        &args![this, 0x0fu8, 2u32, single, 1i32, vectors],
    );

    written.borrow_mut().clear();
    if stage == 2 {
        return args![this, 0u8, 2u32, single, 1i32, vectors].to_vec();
    }

    e.call(0x00e3_19e0, &args![this, 0u8, 2u32, single, 1i32, vectors]);
    args![this, 0xf0u8, 2u32, single, -1i32, vectors].to_vec()
}

fn prepare_write_quantized_bounds_writes_the_bounds_and_the_quantised_samples(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    compression_engine(e);
    e.register_double(QUANTISE_BYTE, |_, a| Ret {
        eax: 0x1234_0000 | (a[2] >> 23),
        ..Ret::default()
    });
    e.register_double(QUANTISE_WORD, |_, a| Ret {
        eax: 0x5678_0000 | (a[2] >> 16),
        ..Ret::default()
    });
    for address in [ALIGN, PUSH_FLOAT, PUSH_BYTE, PUSH_WORD] {
        e.register_double(address, |_, _| Ret::default());
    }
    let this = e.mem.alloc(0x100);
    let _ = this + 0x74;
    let mean = e.mem.alloc(16);
    store_vec(e, mean, [9.0, 10.0, 11.0, 12.0]);
    let low = e.mem.alloc(16);
    store_vec(e, low, [1.0, 2.0, 3.0, 4.0]);
    let high = e.mem.alloc(16);
    store_vec(e, high, [5.0, 6.0, 7.0, 8.0]);
    let samples = vector_array(e, &[[2.0, 0.0, 0.0, 0.0], [4.0, 0.0, 0.0, 0.0]]);
    let _ = |value: f32| value.to_bits();
    let _ = |e: &Engine| -> Vec<(u32, Vec<u32>)> {
        e.call_log
            .clone()
            .unwrap()
            .into_iter()
            .filter(|(address, _)| *address != 0x00e3_1b20)
            .collect()
    };
    if stage == 0 {
        return args![this, 0x12u8, 0u32, mean, low, high, 1i32, samples].to_vec();
    }

    e.call(
        0x00e3_1b20,
        &args![this, 0x12u8, 0u32, mean, low, high, 1i32, samples],
    );

    args![this, 0x12u8, 1u32, mean, low, high, 1i32, samples].to_vec()
}

fn prepare_a_block_is_decompressed_with_the_frames_it_holds(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, data) = animation(e, &calls);
    let (_stream, _records) = profile(e);
    expansion(e, &calls, u32::MAX);
    let dest = e.mem.alloc(0x100);
    if stage == 0 {
        return args![anim, 9u32, dest, 2u32].to_vec();
    }

    e.call(0x00e3_4d80, &args![anim, 9u32, dest, 2u32]);

    let _ = data + 0x220;

    calls.borrow_mut().clear();
    e.mem.set_u32(anim + NUM_FRAMES, 3);
    args![anim, 2u32, dest, 1u32].to_vec()
}

fn prepare_sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _log = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 5, [1, 1]);

    e.mem.set_u32(rig.pose + 0x18, 6);
    e.mem.set_u32(rig.pose + 0x0c, 2);
    e.mem.set_u32(rig.pose + 0x24, 0);

    e.mem.set_u32(rig.pose + 0x34, 8);
    e.mem.set_u32(rig.pose + 0x30, 2);
    for k in 0..8u32 {
        e.mem.set_u32(rig.floats + 4 * k, 0x77);
    }
    let data = e.mem.alloc(0x90);
    let source = e.mem.alloc(4);
    e.mem.set_u32(source, data);
    if stage == 0 {
        return args![rig.pose, 1u32, 0u32, source].to_vec();
    }

    e.call(0x00cd_b150, &args![rig.pose, 1u32, 0u32, source]);
    let _ = e.mem.u32(rig.pose + 0x10);
    let _ = e.mem.u32(rig.pose + 4);
    let _ = e.mem.u32(rig.pose + 0x1c);

    let _slots: Vec<u32> = (0..8).map(|k| e.mem.u32(rig.floats + 4 * k)).collect();

    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0, 1], &[0; 3], 5, [1, 1]);
    e.mem.set_u32(rig.pose + 0x34, 1);
    e.mem.set_u32(rig.pose + 0x30, 1);
    let data = e.mem.alloc(0x90);
    let source = e.mem.alloc(4);
    e.mem.set_u32(source, data);
    args![rig.pose, 0u32, 0u32, source].to_vec()
}

fn prepare_reference_translations_follow_the_parents_and_mark_the_bones(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    let _ = pose_engine(e);
    let rig = make_rig(e, &[NO_PARENT, 0, 1, NO_PARENT], &[1, 1, 0, 0], 0, [1, 1]);
    store_vec(e, rig.reference, [5.0, 6.0, 7.0, 8.0]);
    store_vec(e, rig.reference + 0x30, [1.0, 1.0, 1.0, 0.0]);
    for k in 0..4u32 {
        pose_put_transform(e, rig.model + 0x30 * k, [-1.0; 4], POSE_IDENTITY, [1.0; 4]);
    }
    set_flags_of(e, &rig, &[0, 0, 0x18, 4]);
    if stage == 0 {
        return args![rig.pose].to_vec();
    }

    e.call(0x00cd_a4c0, &args![rig.pose]);

    e.mem.set_u8(rig.pose + 0x28, 0);
    store_vec(e, rig.local, [3.0, 3.0, 3.0, 3.0]);
    set_flags_of(e, &rig, &[2, 0, 0, 0]);
    args![rig.pose].to_vec()
}

fn prepare_interpolate_transform_interpolates_two_transforms(e: &mut Engine) -> Vec<u32> {
    engine(e);
    e.register_double(NORMALISE_QUATERNION, |_, _| Ret::default());
    let (from, to, out, weight) = (
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(16),
    );
    put_transform(e, from, [0.0; 4], IDENTITY, [1.0, 2.0, 3.0, 4.0]);
    put_transform(
        e,
        to,
        [4.0, 8.0, 12.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [5.0, 6.0, 7.0, 8.0],
    );
    store_vec(e, weight, [0.25, 9.0, 9.0, 9.0]);
    args![from, to, weight, out].to_vec()
}

fn prepare_interpolate_transform_negates_the_target_rotation_when_the_dot_is_negative(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    e.register_double(NORMALISE_QUATERNION, |_, _| Ret::default());
    let (from, to, out, weight) = (
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(16),
    );
    put_transform(e, from, [0.0; 4], IDENTITY, [1.0; 4]);
    put_transform(e, to, [0.0; 4], [0.0, 0.0, 0.0, -1.0], [1.0; 4]);
    store_vec(e, weight, [0.5, 0.0, 0.0, 0.0]);
    if stage == 0 {
        return args![from, to, weight, out].to_vec();
    }

    e.call(0x00cd_e740, &args![from, to, weight, out]);

    put_transform(e, to, [0.0; 4], [f32::NAN, 0.0, 0.0, -1.0], [1.0; 4]);
    args![from, to, weight, out].to_vec()
}

fn prepare_interpolate_transform_sets_the_identity_for_a_short_rotation(
    e: &mut Engine,
) -> Vec<u32> {
    engine(e);
    e.register_double(NORMALISE_QUATERNION, |_, _| Ret::default());
    let (from, to, out, weight) = (
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(0x30),
        e.mem.alloc(16),
    );
    put_transform(e, from, [0.0; 4], [0.0; 4], [1.0; 4]);
    put_transform(e, to, [0.0; 4], [0.0; 4], [1.0; 4]);
    store_vec(e, weight, [0.5, 0.0, 0.0, 0.0]);
    args![from, to, weight, out].to_vec()
}

fn prepare_normalize_rotations_normalises_the_rotations_in_groups_of_four_and_a_tail(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let transforms = e.mem.alloc(0x30 * 6);
    let rotations = [
        [0.0, 0.0, 0.0, 2.0],
        [0.0, 3.0, 0.0, 4.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
    ];
    for (i, rotation) in rotations.into_iter().enumerate() {
        let at = transforms + 0x30 * i as u32;
        put_transform(e, at, [1.0, 2.0, 3.0, 4.0], rotation, [5.0; 4]);
    }
    if stage == 0 {
        return args![transforms, 6i32].to_vec();
    }

    e.call(0x00cd_d660, &args![transforms, 6i32]);
    fn rotation_of(e: &Engine, transforms: u32, i: u32) -> Vec4 {
        load_vec(e, transforms + 0x30 * i + 0x10)
    }
    assert_close(rotation_of(e, transforms, 0), [0.0, 0.0, 0.0, 1.0], 1e-3);
    assert_close(rotation_of(e, transforms, 1), [0.0, 0.6, 0.0, 0.8], 1e-3);

    assert_close(rotation_of(e, transforms, 3), [1.0, 0.0, 0.0, 0.0], 1e-3);

    assert_close(rotation_of(e, transforms, 4), [1.0, 0.0, 0.0, 0.0], 1e-3);

    for i in 0..6 {
        let _ = transforms + 0x30 * i;
    }
    args![transforms, 0i32].to_vec()
}

fn prepare_evaluate_basis_builds_the_basis_functions_and_blends_the_points(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    spline_engine(e);
    let knots = e.mem.alloc(0x20);
    let points = aligned(e, 0x40);
    let out = aligned(e, 0x10);
    store_vec(e, points, [1.0, 2.0, 3.0, 4.0]);
    store_vec(e, points + 0x10, [5.0, 6.0, 7.0, 8.0]);
    put_floats(e, knots, &[0.0, 1.0]);
    if stage == 0 {
        return args![0.25f32, 1i32, knots, points, out].to_vec();
    }

    e.call(0x00e3_3440, &args![0.25f32, 1i32, knots, points, out]);

    put_floats(e, knots, &[0.0, 0.0, 1.0, 1.0]);
    store_vec(e, points, [4.0, 0.0, 0.0, 0.0]);
    store_vec(e, points + 0x10, [0.0, 4.0, 0.0, 0.0]);
    store_vec(e, points + 0x20, [0.0, 0.0, 4.0, 0.0]);
    if stage == 1 {
        return args![0.5f32, 2i32, knots, points, out].to_vec();
    }

    e.call(0x00e3_3440, &args![0.5f32, 2i32, knots, points, out]);
    if stage == 2 {
        return args![0.5f32, 0i32, knots, points, out].to_vec();
    }

    e.call(0x00e3_3440, &args![0.5f32, 0i32, knots, points, out]);
    args![0.5f32, -1i32, knots, points, out].to_vec()
}

fn prepare_sample_individual_transform_tracks_samples_the_requested_tracks_and_zeroes_the_rest(
    e: &mut Engine,
) -> Vec<u32> {
    spline_engine(e);
    install_individual_block_doubles(e);
    let _ = record_samplers(e);
    let this = individual_animation(e, 3, 0);
    let headers = e.mem.alloc(0x20);
    put_bytes(
        e,
        headers,
        &[
            0x01, 0x10, 0x20, 0x30, 0x8d, 0x11, 0x22, 0x33, 0x42, 0x01, 0x02, 0x03,
        ],
    );
    e.register_double(PACKED_OFFSETS, move |_, a| Ret {
        eax: if a[3] >= 0x7000_0000 {
            a[3] - 0x7000_0000 + 0x100
        } else {
            headers + a[3]
        },
        ..Ret::default()
    });
    let indices = e.mem.alloc(0x10);
    for (i, number) in [1u16, 0xffff, 3, 0, 2].iter().enumerate() {
        e.mem.set_u16(indices + 2 * i as u32, *number);
    }
    let out = e.mem.alloc(5 * 0x30);
    for word in 0..5 * 12 {
        e.mem.set_u32(out + 4 * word, 0xaaaa_aaaa);
    }
    args![this, 1.5f32, indices, 5u32, out].to_vec()
}

fn prepare_constructor_builds_the_params_runs_initialize_and_destroys_them(
    e: &mut Engine,
) -> Vec<u32> {
    compression_engine(e);
    let (_, _freed) = install_allocator(e);
    install_array_doubles(e);
    e.register_double(ANIMATION_CONSTRUCTOR, |_, _| Ret::default());
    let snapshot: Rc<RefCell<Vec<u32>>> = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&snapshot);
    e.register_double(INITIALIZE, move |e, a| {
        let params = a[2];
        let mut seen = Vec::new();
        for array in [params, params + 0xc, params + 0x18] {
            for word in 0..3 {
                seen.push(e.mem.u32(array + 4 * word));
            }
        }
        let records = e.mem.u32(params);
        for word in 0..7 {
            seen.push(e.mem.u32(records + 4 * word));
        }
        for (array, count) in [(params + 0xc, 3), (params + 0x18, 2)] {
            let data = e.mem.u32(array);
            for index in 0..count {
                seen.push(e.mem.u32(data + 4 * index));
            }
        }
        *sink.borrow_mut() = seen;
        Ret::default()
    });
    let source = e.mem.alloc(0x20);
    e.mem.set_u32(source + 0x10, 3);
    e.mem.set_u32(source + 0x14, 2);
    let record = e.mem.alloc(0x1c);
    for word in 0..7u32 {
        e.mem.set_u32(record + 4 * word, 0x100 + word);
    }
    let settings = e.mem.alloc(4);
    let this = e.mem.alloc(0x100);
    args![this, source, record, settings].to_vec()
}

fn prepare_sample_block_tracks_samples_the_transform_and_float_tracks_of_a_chunk(
    e: &mut Engine,
) -> Vec<u32> {
    spline_engine(e);
    let _ = record_samplers(e);
    e.register_double(BLOCK_AND_TIME, |e, a| {
        e.mem.set_u32(a[3], 1);
        e.mem.set_f32(a[4], 0.25);
        e.mem.set_u8(a[5], 0x42);
        Ret::default()
    });
    let this = e.mem.alloc(0x100);
    e.mem.set_u32(this + 0x34, 0x100);
    e.mem.set_u32(this + 0x10, 2);
    let data = aligned(e, 0x40);
    put_bytes(
        e,
        data + 2,
        &[0x8d, 0x11, 0x22, 0x33, 0x00, 0x44, 0x55, 0x66, 0x13, 0x05],
    );
    let table = aligned(e, 0x20);
    e.mem.set_u32(table + 4, 0x50);
    let chunk = e.mem.alloc(0x30);
    e.mem.set_u32(chunk, this);
    e.mem.set_u32(chunk + 0xc, data);
    e.mem.set_u8(chunk + 0x14, 2);
    e.mem.set_u32(chunk + 0x18, table);
    e.mem.set_u8(chunk + 0x20, 4);
    let transforms = e.mem.alloc(0x60);
    let floats = e.mem.alloc(8);
    args![9u32, 0.5f32, 2u32, transforms, 2u32, floats, chunk].to_vec()
}

fn prepare_the_cache_answers_a_pending_an_existing_or_a_new_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, _data) = animation(e, &calls);
    let (_stream, _records) = profile(e);
    expansion(e, &calls, u32::MAX);
    let pending = e.mem.alloc(8);
    let free = e.mem.alloc(8);
    let block = e.mem.alloc(0x100);
    let holder = e.mem.alloc(8);

    e.mem.set_u8(pending, 1);
    let cache_object = cache(e, &calls, pending, 0, 0);
    e.mem.set_u32(holder, cache_object);
    if stage == 0 {
        return args![holder, anim, 9u32, 3u32].to_vec();
    }

    let _got = e.call(0x00e3_4e80, &args![holder, anim, 9u32, 3u32]).u32();

    let _ = calls_to(&calls, CACHE_BASE + 0x28);

    calls.borrow_mut().clear();
    e.mem.set_u8(pending, 0);
    let cache_object = cache(e, &calls, pending, 0xaaa0, 0);
    e.mem.set_u32(holder, cache_object);
    if stage == 1 {
        return args![holder, anim, 9u32, 3u32].to_vec();
    }

    let _got = e.call(0x00e3_4e80, &args![holder, anim, 9u32, 3u32]).u32();

    calls.borrow_mut().clear();
    let cache_object = cache(e, &calls, free, 0, 0);
    e.mem.set_u32(holder, cache_object);
    if stage == 2 {
        return args![holder, anim, 9u32, 3u32].to_vec();
    }

    let _ = e.call(0x00e3_4e80, &args![holder, anim, 9u32, 3u32]).u32();

    calls.borrow_mut().clear();
    let cache_object = cache(e, &calls, free, 0, block);
    e.mem.set_u32(holder, cache_object);
    args![holder, anim, 9u32, 3u32].to_vec()
}

fn prepare_decompress_quantises_each_row_with_the_default_width(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    let _ = decompress_doubles(e);
    let minimums = e.mem.alloc(8);
    let ranges = e.mem.alloc(8);
    e.mem.set_f32(minimums, -0.5);
    e.mem.set_f32(minimums + 4, 2.0);
    e.mem.set_f32(ranges, 1.0);
    e.mem.set_f32(ranges + 4, 4.0);
    let dest = 0x0a00_0000u32;
    args![dest, 2u32, 4u32, 0x0805u32, minimums, ranges, 0u32, 0x7000u32].to_vec()
}

fn prepare_decompress_takes_each_rows_width_from_the_width_array(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    let _ = decompress_doubles(e);
    let minimums = e.mem.alloc(8);
    let ranges = e.mem.alloc(8);
    let widths = e.mem.alloc(4);
    e.mem.set_f32(minimums, -1.0);
    e.mem.set_f32(minimums + 4, -0.5);
    e.mem.set_f32(ranges, 1.0);
    e.mem.set_f32(ranges + 4, 1.0);

    e.mem.set_u8(widths, 3);
    e.mem.set_u8(widths + 1, 32);
    args![
        0x0a00_0000u32,
        2u32,
        2u32,
        0x0805u32,
        minimums,
        ranges,
        widths,
        0x7000u32
    ]
    .to_vec()
}

fn prepare_decompress_of_a_nan_range_quantises_to_zero_and_zero_rows_decode_nothing(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    let log = decompress_doubles(e);
    let minimums = e.mem.alloc(4);
    let ranges = e.mem.alloc(4);
    e.mem.set_f32(minimums, -1.0);
    e.mem.set_u32(ranges, 0x7fc0_0000);
    if stage == 0 {
        return args![
            0x0a00_0000u32,
            1u32,
            2u32,
            0x0402u32,
            minimums,
            ranges,
            0u32,
            0x7000u32
        ]
        .to_vec();
    }

    e.call(
        0x00e3_00b0,
        &args![
            0x0a00_0000u32,
            1u32,
            2u32,
            0x0402u32,
            minimums,
            ranges,
            0u32,
            0x7000u32
        ],
    );

    log.borrow_mut().clear();
    args![
        0x0a00_0000u32,
        0u32,
        2u32,
        0x0402u32,
        minimums,
        ranges,
        0u32,
        0x7000u32
    ]
    .to_vec()
}

fn prepare_a_cache_entry_that_is_not_ready_answers_zero(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let _ = install_big_stream(e);
    let flag = e.mem.alloc(4);
    e.mem.set_u8(flag, 1);
    let (animation, holder) = cache_doubles(e, &[(0x28, flag)]);
    answer(e, CACHE_KEY_SLOT, 9);
    args![holder, animation, 5u32, 3u32].to_vec()
}

fn prepare_a_cached_block_is_answered_after_its_slot_is_read(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let _ = install_big_stream(e);
    let flag = e.mem.alloc(4);
    let (animation, holder) = cache_doubles(e, &[(0x28, flag), (0x0c, 0x0a00_1000)]);
    answer(e, CACHE_KEY_SLOT, 9);
    args![holder, animation, 5u32, 3u32].to_vec()
}

fn prepare_a_missing_block_with_no_room_answers_zero(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    install_big_stream(e);
    let flag = e.mem.alloc(4);
    let (animation, holder) = cache_doubles(e, &[(0x28, flag)]);
    answer(e, CACHE_KEY_SLOT, 9);
    args![holder, animation, 5u32, 3u32].to_vec()
}

fn prepare_a_missing_block_is_decompressed_into_the_entry_the_cache_gave(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    wavelet_install_router(e);
    install_big_stream(e);
    let _ = decompress_doubles(e);
    let flag = e.mem.alloc(4);
    let (animation, holder) = cache_doubles(e, &[(0x28, flag), (0x10, 0x0a00_2000)]);

    let (blocks, data) = wavelet_block_animation(e);
    for offset in [0x2c, 0x54, 0x58, 0x5c, 0x60, 0x64] {
        let value = e.mem.u32(blocks + offset);
        e.mem.set_u32(animation + offset, value);
    }
    e.mem.set_u32(animation + 0x38, 0x180);
    e.mem.set_u32(animation + 0x3c, 0x190);
    e.mem.set_u32(animation + 0x40, 0x1a0);
    e.mem.set_f32(data + 0x180, -0.25);
    e.mem.set_f32(data + 0x190, 1.0);
    answer(e, CACHE_KEY_SLOT, 9);
    args![holder, animation, 5u32, 1u32].to_vec()
}

fn prepare_the_endian_pass_reverses_halfwords_and_the_counted_dwords(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, _data) = endian_animation(e);

    stats_double(e, [1, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0]);
    args![animation].to_vec()
}

fn prepare_the_endian_pass_swaps_nothing_for_other_types_or_empty_data(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, data) = endian_animation(e);
    stats_double(e, [1, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0]);
    e.mem.set_u32(animation + 0x44, 3);
    if stage == 0 {
        return args![animation].to_vec();
    }

    e.call(0x00e2_fc10, &args![animation]);

    e.mem.set_u32(animation + 0x44, 4);
    e.mem.set_u8(data, 0);
    args![animation].to_vec()
}

fn prepare_a_non_positive_first_count_swaps_no_dwords_and_zero_halfwords_none(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, _data) = endian_animation(e);
    e.mem.set_u32(animation + 0x10, 0);
    e.mem.set_u32(animation + 0x14, 0);
    e.mem.set_u32(animation + 0x58, 0);

    stats_double(e, [0xffff_ffff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    args![animation].to_vec()
}

fn prepare_the_endian_pass_keeps_its_statistics_at_0x24_of_the_exe_frame(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    let (animation, _) = endian_animation(e);
    stats_double(e, [1, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0]);
    let _ = e.next_stack_local(ENDIAN_FRAME_SIZE);
    args![animation].to_vec()
}

fn prepare_sample_partial_tracks_samples_the_tracks_between_two_profile_records(
    e: &mut Engine,
) -> Vec<u32> {
    spline_engine(e);
    let _ = profile_stream(e);
    install_block_doubles(e);
    let _ = record_samplers(e);
    let (this, _data, headers) = partial_animation(e);
    e.register_double(PACKED_OFFSETS, move |_, a| Ret {
        eax: if a[3] == 0x8000_0000 { headers } else { 0x5000 },
        ..Ret::default()
    });
    let transforms = e.mem.alloc(0x60);
    let floats = e.mem.alloc(8);
    args![this, 1.5f32, 2u32, transforms, 2u32, floats, 0u32].to_vec()
}

fn prepare_sample_partial_tracks_stops_when_the_headers_are_missing(e: &mut Engine) -> Vec<u32> {
    spline_engine(e);
    let _ = profile_stream(e);
    install_block_doubles(e);
    let _ = record_samplers(e);
    let (this, _, _) = partial_animation(e);
    e.register_double(PACKED_OFFSETS, |_, a| Ret {
        eax: if a[3] == 0x8000_0000 { 0 } else { 0x5000 },
        ..Ret::default()
    });
    let transforms = e.mem.alloc(0x60);
    let floats = e.mem.alloc(8);
    args![this, 1.5f32, 2u32, transforms, 2u32, floats, 0u32].to_vec()
}

fn prepare_the_animation_data_is_byte_swapped_in_place(e: &mut Engine, stage: u32) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let this = e.mem.alloc(0x80);
    let data = e.mem.alloc(0x400);
    for (offset, value) in [
        (SWAP_FLAG, 4),
        (NUM_TRANSFORM_TRACKS, 2),
        (NUM_FLOAT_TRACKS, 1),
        (STATIC_FLOATS, 0x40),
        (FIRST_FLOAT_ARRAY, 0x100),
        (SECOND_FLOAT_ARRAY, 0x200),
        (DATA, data),
    ] {
        e.mem.set_u32(this + offset, value);
    }
    e.mem.set_u8(data, 1);
    for (i, value) in [0x1122u16, 0x3344, 0x5566].into_iter().enumerate() {
        e.mem.set_u16(data + 4 + 2 * i as u32, value);
    }

    let log = Rc::clone(&calls);
    e.register_double(CALC_TRACK_STATS, move |e, a| {
        log.borrow_mut().push((CALC_TRACK_STATS, a.to_vec()));

        for _word in 0..14 {}
        for (index, value) in [2u32, 1, 1, 1, 0, 0, 0, 3, 2, 1, 0].into_iter().enumerate() {
            e.mem.set_u32(a[4] + 4 * index as u32, value);
        }
        Ret::default()
    });
    for index in 0..5 {
        e.mem.set_u32(data + 0x40 + 4 * index, 0x0102_0304 + index);
    }
    for index in 0..6 {
        e.mem.set_u32(data + 0x100 + 4 * index, 0x1112_1314 + index);
        e.mem.set_u32(data + 0x200 + 4 * index, 0x2122_2324 + index);
    }

    e.mem.set_u32(data + 0x40 + 16, 0x7f80_0001);
    e.mem.set_u32(data + 0x100 + 20, 0x0100_807f);

    e.with_stack(0x100, |e, frame| {
        for offset in (0..0x100).step_by(4) {
            e.mem.set_u32(frame.addr() + offset, 0x5555_5555);
        }
    });
    if stage == 0 {
        return args![this].to_vec();
    }

    e.call(0x00e3_5050, &args![this]);
    let _ = calls_to(&calls, CALC_TRACK_STATS);

    for _index in 0..4 {}

    for _index in 0..5 {}

    for _index in 0..6 {}

    let _ = e.mem.u32(data + 0x40);
    e.mem.set_u32(this + SWAP_FLAG, 3);
    if stage == 1 {
        return args![this].to_vec();
    }

    e.call(0x00e3_5050, &args![this]);

    e.mem.set_u32(this + SWAP_FLAG, 4);
    e.mem.set_u8(data, 0);
    args![this].to_vec()
}

fn prepare_the_swap_statistics_sit_at_0x20_of_the_exe_frame(e: &mut Engine) -> Vec<u32> {
    delta_engine(e);
    let this = e.mem.alloc(0x80);
    let data = e.mem.alloc(0x400);
    e.mem.set_u32(this + SWAP_FLAG, 4);
    e.mem.set_u32(this + DATA, data);
    e.mem.set_u8(data, 1);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(CALC_TRACK_STATS, move |_, a| {
        sink.borrow_mut().push(a[4]);
        Ret::default()
    });
    let _ = e.next_stack_local(0x58);
    args![this].to_vec()
}

fn prepare_get_descendants_marks_and_pushes_the_bones_below(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let stack = e.mem.alloc(0x400);
    for i in 0..0x400 {
        e.mem.set_u8(stack + i, 0xff);
    }
    let _ = install_router(e, stack, 0x1234);
    let skeleton = make_skeleton(e, &[0xffff, 0, 0, 1, 2, 3], &[0; 6]);
    let out = make_array(e, 8);
    if stage == 0 {
        return args![skeleton, 1u32, out, true].to_vec();
    }

    e.call(0x00cd_e450, &args![skeleton, 1u32, out, true]);

    let _marks: Vec<u8> = (0..8).map(|i| e.mem.u8(stack + i)).collect();

    let out = make_array(e, 8);
    if stage == 1 {
        return args![skeleton, 1u32, out, false].to_vec();
    }

    e.call(0x00cd_e450, &args![skeleton, 1u32, out, false]);

    let out = make_array(e, 8);
    if stage == 2 {
        return args![skeleton, 4u32, out, true].to_vec();
    }

    e.call(0x00cd_e450, &args![skeleton, 4u32, out, true]);

    e.mem
        .set_u16(e.mem.u32(skeleton + SKELETON_PARENTS) + 8, 0xffff);
    let out = make_array(e, 8);
    args![skeleton, 0u32, out, false].to_vec()
}

fn prepare_get_descendants_grows_a_full_output_array_and_frees_a_moved_stack_array(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    engine(e);
    let stack = e.mem.alloc(0x400);
    let router = install_router(e, stack, 0x2000_0000);

    let vtable = e.mem.alloc(0x20);
    e.mem.set_u32(vtable + 0x10, 0x0900_0200);
    let allocator = e.mem.alloc(8);
    e.mem.set_u32(allocator, vtable);
    e.mem.set_u32(router + 0x10, allocator);
    e.register_double(0x0900_0200, |_, _| Ret::default());
    let skeleton = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);

    let out = make_array(e, 1);
    e.mem.set_u32(out + 4, 1);
    e.register_double(COMPRESSION_ARRAY_GROW, |e, a| {
        let new_data = e.mem.alloc(16);
        let old_data = e.mem.u32(a[1]);
        e.mem.set_u16(new_data, e.mem.u16(old_data));
        e.mem.set_u32(a[1], new_data);
        e.mem.set_u32(a[1] + 8, 8);
        Ret::default()
    });
    if stage == 0 {
        return args![skeleton, 0u32, out, true].to_vec();
    }

    e.call(0x00cd_e450, &args![skeleton, 0u32, out, true]);

    let big = make_skeleton(e, &[0xffff, 0, 1], &[0; 3]);
    e.mem.set_u32(big + SKELETON_BONE_COUNT, 0x4000_0003);
    let moved = e.mem.alloc(16);
    e.register_double(COMPRESSION_ARRAY_RESERVE, move |e, a| {
        e.mem.set_u32(a[1], moved);
        e.mem.set_u32(a[1] + 8, 0x10);
        Ret::default()
    });
    e.register_double(MEMSET, move |e, _| {
        e.mem.set_u32(big + SKELETON_BONE_COUNT, 3);
        Ret::default()
    });
    let out = make_array(e, 8);
    args![big, 1u32, out, false].to_vec()
}

fn prepare_fill_static_lanes_fills_static_lanes_without_animated_bits(e: &mut Engine) -> Vec<u32> {
    spline_engine(e);
    let stream = aligned(e, 0x20);
    put_floats(e, stream + 4, &[1.5, 2.5]);
    let cursor = e.mem.alloc(4);
    e.mem.set_u32(cursor, stream + 1);
    let defaults = aligned(e, 0x10);
    store_vec(e, defaults, [7.0, 8.0, 9.0, 10.0]);
    let out = aligned(e, 0x10);
    args![cursor, 0u32, 1.0f32, 0.0f32, 0x03u32, 0u32, defaults, out].to_vec()
}

fn prepare_fill_static_lanes_dequantises_bytes_between_the_minimum_and_the_maximum(
    e: &mut Engine,
) -> Vec<u32> {
    spline_engine(e);
    put_words(e, DEGREE_FUNCTIONS + 4, &[DEGREE_DOUBLE]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(DEGREE_DOUBLE, move |e, a| {
        let knots = (e.mem.f32(a[2]), e.mem.f32(a[2] + 4));
        let points: Vec<Vec4> = (0..2).map(|k| load_vec(e, a[3] + 16 * k)).collect();
        sink.borrow_mut().push((a.to_vec(), knots, points));
        Ret::default()
    });
    let stream = aligned(e, 0x40);
    put_bytes(e, stream, &[1, 0, 1, 0, 0, 5, 5]);

    put_floats(e, stream + 8, &[10.0, 20.0, -1.0, 1.0, 7.0]);
    put_bytes(e, stream + 28, &[0, 51, 255, 255]);
    let cursor = e.mem.alloc(4);
    e.mem.set_u32(cursor, stream);
    let defaults = aligned(e, 0x10);
    store_vec(e, defaults, [1.0, 2.0, 3.0, 9.0]);
    let out = aligned(e, 0x10);
    args![cursor, 7u32, 2.0f32, 0.75f32, 0x34u32, 0u32, defaults, out].to_vec()
}

fn prepare_fill_static_lanes_dequantises_words_for_the_other_kinds(e: &mut Engine) -> Vec<u32> {
    spline_engine(e);
    put_words(e, DEGREE_FUNCTIONS + 4, &[DEGREE_DOUBLE]);
    let seen = Rc::new(RefCell::new(Vec::new()));
    let sink = Rc::clone(&seen);
    e.register_double(DEGREE_DOUBLE, move |e, a| {
        let points: Vec<Vec4> = (0..2).map(|k| load_vec(e, a[3] + 16 * k)).collect();
        sink.borrow_mut().push(points);
        Ret::default()
    });
    let stream = aligned(e, 0x40);
    put_bytes(e, stream, &[1, 0, 1, 0, 0, 5, 5]);
    put_floats(e, stream + 8, &[100.0, 200.0]);
    put_bytes(e, stream + 16, &[0, 0, 0xff, 0xff]);
    let cursor = e.mem.alloc(4);
    e.mem.set_u32(cursor, stream);
    let defaults = aligned(e, 0x10);
    store_vec(e, defaults, [1.0, 2.0, 3.0, 9.0]);
    let out = aligned(e, 0x10);
    args![cursor, 7u32, 1.0f32, 0.0f32, 0x10u32, 1u32, defaults, out].to_vec()
}

fn prepare_three_chunks_blend_two_neighbouring_columns(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    let _ = install_stream(e);
    let _ = install_callees(e);
    let _ = record_recompose(e);
    let (_, chunks) = setup(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    args![6u32, 0.25f32, 2u32, transforms, 1u32, floats, chunks, 3u32].to_vec()
}

fn prepare_four_chunks_add_the_second_block_and_other_counts_use_the_stats(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    install_stream(e);
    let _ = install_callees(e);
    let _ = record_recompose(e);
    let (_, chunks) = setup(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    args![5u32, 0.25f32, 3u32, transforms, 0u32, floats, chunks, 4u32].to_vec()
}

fn prepare_sampling_from_chunks_keeps_its_blocks_at_the_exe_frame_offsets(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    wavelet_install_router(e);
    install_stream(e);
    install_callees(e);
    let (_, chunks) = setup(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);

    let _ = e.next_stack_local(SAMPLE_CHUNKS_FRAME_SIZE);
    args![5u32, 0.25f32, 3u32, transforms, 0u32, floats, chunks, 4u32].to_vec()
}

fn prepare_track_sampling_blends_frames_and_reads_the_next_block_after_a_block_end(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, data) = animation(e, &calls);
    profile(e);
    expansion(e, &calls, u32::MAX);
    let (_router, _arena) = delta_install_router(e);
    let (_words, floats) = recomposer(e);

    frame_and_delta(e, &calls, 1, 0.25);
    if stage == 0 {
        return args![anim, 0.5f32, 2u32, 0x1111u32, 1u32, 0x2222u32, 0u32].to_vec();
    }

    e.call(
        0x00e3_59f0,
        &args![anim, 0.5f32, 2u32, 0x1111u32, 1u32, 0x2222u32, 0u32],
    );

    let _ = calls_to(&calls, DELTA_GET_FRAME_AND_DELTA);

    let _ = data + 0x40;
    let _ = data + 0x60;

    let _ = calls_to(&calls, WAVELET_EXPAND_REAL);

    calls.borrow_mut().clear();
    floats.borrow_mut().clear();
    frame_and_delta(e, &calls, 3, 0.5);
    args![anim, 0.5f32, 2u32, 0x1111u32, 1u32, 0x2222u32, 0u32].to_vec()
}

fn prepare_track_sampling_reads_cached_blocks_and_hands_them_back(e: &mut Engine) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, _data) = animation(e, &calls);
    profile(e);
    expansion(e, &calls, u32::MAX);
    let (_router, _arena) = delta_install_router(e);
    let (_words, _floats) = recomposer(e);
    let cached = e.mem.alloc(0x100);
    for track in 0..2u32 {
        for k in 0..4u32 {
            e.mem
                .set_f32(cached + 16 * track + 4 * k, (50 + 10 * track + k) as f32);
        }
    }
    let pending = e.mem.alloc(8);
    let cache_object = cache(e, &calls, pending, cached, 0);
    frame_and_delta(e, &calls, 1, 0.25);
    args![anim, 0.5f32, 2u32, 0x1111u32, 1u32, 0x2222u32, cache_object].to_vec()
}

fn prepare_track_counts_that_differ_are_recounted(e: &mut Engine, stage: u32) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, _data) = animation(e, &calls);
    profile(e);
    expansion(e, &calls, u32::MAX);
    let (_router, _arena) = delta_install_router(e);
    let (_words, _floats) = recomposer(e);
    let log = Rc::clone(&calls);
    e.register_double(WAVELET_CALC_DYNAMIC_STATS, move |e, a| {
        log.borrow_mut()
            .push((WAVELET_CALC_DYNAMIC_STATS, a.to_vec()));

        e.mem.set_u32(a[4] + 0x1c, 1);
        Ret::default()
    });
    frame_and_delta(e, &calls, 1, 0.25);
    if stage == 0 {
        return args![anim, 0.5f32, 3u32, 0x1111u32, 0u32, 0x2222u32, 0u32].to_vec();
    }

    e.call(
        0x00e3_59f0,
        &args![anim, 0.5f32, 3u32, 0x1111u32, 0u32, 0x2222u32, 0u32],
    );

    let _ = calls_to(&calls, WAVELET_CALC_DYNAMIC_STATS);

    calls.borrow_mut().clear();
    args![anim, 0.5f32, 2u32, 0x1111u32, 4u32, 0x2222u32, 0u32].to_vec()
}

fn prepare_chunk_sampling_blends_inside_a_block_or_adds_the_next_block(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    delta_engine(e);
    let calls: Calls = Rc::default();
    let (anim, data) = animation(e, &calls);
    let block = e.mem.alloc(0x400);
    let next = e.mem.alloc(0x400);
    let chunks = chunk_records(e, anim, data, block, next);
    profile(e);
    expansion(e, &calls, next);
    let (_router, arena) = delta_install_router(e);
    let (words, floats) = recomposer(e);
    if stage == 0 {
        return args![1u32, 0.25f32, 2u32, 0x1111u32, 1u32, 0x2222u32, chunks, 3u32].to_vec();
    }

    e.call(
        0x00e3_54b0,
        &args![1u32, 0.25f32, 2u32, 0x1111u32, 1u32, 0x2222u32, chunks, 3u32],
    );

    let _ = words.borrow().clone();
    let _ = data + 0x40;
    let _ = data + 0x60;
    let _ = arena + 0x80;

    let _ = calls_to(&calls, WAVELET_EXPAND_REAL);

    calls.borrow_mut().clear();
    words.borrow_mut().clear();
    floats.borrow_mut().clear();
    args![3u32, 0.5f32, 2u32, 0x1111u32, 1u32, 0x2222u32, chunks, 4u32].to_vec()
}

fn prepare_a_frame_inside_a_block_interpolates_between_two_columns(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let base = e.mem.u32(router);
    let _ = install_big_stream(e);
    decompress_doubles(e);
    let (animation, data) = sampling_animation(e);
    table_doubles(e, data, base);
    let _ = record_recompose(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    args![animation, 0.3125f32, 2u32, transforms, 1u32, floats, 0u32].to_vec()
}

fn prepare_the_last_column_of_a_block_blends_in_column_zero_of_the_next_block(
    e: &mut Engine,
) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let base = e.mem.u32(router);
    let _ = install_big_stream(e);
    decompress_doubles(e);
    let (animation, data) = sampling_animation(e);
    table_doubles(e, data, base);
    let _ = record_recompose(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    args![animation, 0.4375f32, 2u32, transforms, 1u32, floats, 0u32].to_vec()
}

fn prepare_a_block_from_the_cache_is_used_in_place_and_given_back(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let _ = e.mem.u32(router);
    install_big_stream(e);
    decompress_doubles(e);
    let (animation, _data) = sampling_animation(e);
    let _ = record_recompose(e);

    let cached = e.mem.alloc(0x80);
    for row in 0..3u32 {
        for column in 0..4u32 {
            e.mem
                .set_f32(cached + 16 * row + 4 * column, (row * 10 + column) as f32);
        }
    }
    let flag = e.mem.alloc(4);
    let (_, cache, holder) = cache_setup(e);
    e.mem.set_u32(holder, cache);
    answer(e, 0x0900_0528, flag);
    answer(e, 0x0900_050c, cached);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    args![animation, 0.3125f32, 2u32, transforms, 1u32, floats, cache].to_vec()
}

fn prepare_other_track_counts_ask_for_the_dynamic_statistics(
    e: &mut Engine,
    stage: u32,
) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let base = e.mem.u32(router);
    install_big_stream(e);
    decompress_doubles(e);
    let (animation, data) = sampling_animation(e);

    e.register_double(WAVELET_CALC_DYNAMIC_STATS, |e, a| {
        for (offset, value) in [(0x1c, 1u32), (0x20, 2), (0x24, 3), (0x28, 4)] {
            e.mem.set_u32(a[4] + offset, value);
        }
        Ret::default()
    });
    table_doubles(e, data, base);
    let seen = record_recompose(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);
    if stage == 0 {
        return args![animation, 0.3125f32, 3u32, transforms, 0u32, floats, 0u32].to_vec();
    }

    e.call(
        0x00e3_0980,
        &args![animation, 0.3125f32, 3u32, transforms, 0u32, floats, 0u32],
    );

    let (_words, _) = seen.borrow()[0].clone();

    args![animation, 0.3125f32, 2u32, transforms, 2u32, floats, 0u32].to_vec()
}

fn prepare_sampling_tracks_keeps_its_slots_at_the_exe_frame_offsets(e: &mut Engine) -> Vec<u32> {
    wavelet_engine(e);
    let router = wavelet_install_router(e);
    let base = e.mem.u32(router);
    install_big_stream(e);
    decompress_doubles(e);
    let (animation, data) = sampling_animation(e);
    table_doubles(e, data, base);
    record_recompose(e);
    let transforms = e.mem.alloc(0x20);
    let floats = e.mem.alloc(0x20);

    let _ = e.next_stack_local(SAMPLE_TRACKS_FRAME_SIZE);
    args![animation, 0.3125f32, 2u32, transforms, 1u32, floats, 0u32].to_vec()
}

#[test]
fn animation_hka_spline_compressed_animation_sample_scale() {
    Diff::new(entry!(
        0x00e3_3e90,
        animation_tracks::hka_spline_compressed_animation_sample_scale(
            Ptr, f32, u32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sample_scale_reads_the_scale_with_the_identity_scale_as_default(e, 0),
        1 => prepare_sample_scale_reads_the_scale_with_the_identity_scale_as_default(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_untransform_pose() {
    Diff::new(entry!(
        0x00cd_e010,
        animation_tracks::untransform_pose(i32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_untransform_pose_removes_one_transform_from_each_pose(e, 0),
        1 => prepare_untransform_pose_removes_one_transform_from_each_pose(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_sample_translation() {
    Diff::new(entry!(0x00e3_3e10, animation_tracks::sample_translation(Ptr, f32, u32, u32, u32, u32, u32)))
       .goes_by_address(ANIMATION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_sample_translation_reads_the_translation_with_the_identity_translation_as_default(e, 0),
1=>prepare_sample_translation_reads_the_translation_with_the_identity_translation_as_default(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_get_full_cache_key() {
    Diff::new(entry!(0x00e3_4b40, animation_tracks::get_full_cache_key(Ptr, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_full_cache_key_is_the_block_number_plus_the_base(e, 0),
            1 => prepare_full_cache_key_is_the_block_number_plus_the_base(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_initialize() {
    Diff::new(entry!(
        0x00e3_1d50,
        animation_tracks::hka_spline_compressed_animation_initialize(Ptr, u32, u32, u32)
    ))
    .goes_by_address(&[0x00cc_0280, 0x00cc_02d0, 0x00cc_0320, 0x00e5_8740])
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00e3_1800, 0x00e3_1850])
    .setup(|e, _| prepare_initialize_compresses_one_block_of_one_track_and_reports(e))
    .goes_by_address(&[0x00e3_1650])
    .run()
    .assert_same();
}

#[test]
fn animation_get_num_data_chunks() {
    Diff::new(entry!(0x00e3_49a0, animation_tracks::get_num_data_chunks(Ptr, u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 0),
            1 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 1),
            2 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 2),
            3 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 3),
            4 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 4),
            5 => prepare_data_chunks_are_four_for_the_last_frame_of_a_block(e, 5),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_hka_wavelet_compressed_animation_get_full_cache_key() {
    Diff::new(entry!(0x00e2_f9f0, animation_tracks::hka_wavelet_compressed_animation_get_full_cache_key(Ptr, u32) -> u32))
       .goes_by_address(ANIMATION_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_full_cache_key_is_the_block_number_plus_the_data_word(e, 0),
1=>prepare_the_full_cache_key_is_the_block_number_plus_the_data_word(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_hka_wavelet_compressed_animation_get_num_data_chunks() {
    Diff::new(entry!(0x00e2_f8c0, animation_tracks::hka_wavelet_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32))
       .goes_by_address(ANIMATION_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_the_last_frame_of_a_block_needs_four_data_chunks(e, 0),
1=>prepare_the_last_frame_of_a_block_needs_four_data_chunks(e, 1),
2=>prepare_the_last_frame_of_a_block_needs_four_data_chunks(e, 2),
3=>prepare_the_last_frame_of_a_block_needs_four_data_chunks(e, 3),
4=>prepare_the_last_frame_of_a_block_needs_four_data_chunks(e, 4),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_local_transform() {
    Diff::new(entry!(0x00cd_9fb0, animation_tracks::local_transform(Ptr) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_the_local_transform_getter_marks_every_model_transform_stale(e))
        .run()
        .assert_same();
}

#[test]
fn animation_transform_pose() {
    Diff::new(entry!(
        0x00cd_df20,
        animation_tracks::transform_pose(i32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_transform_pose_composes_one_transform_with_each_pose(e, 0),
        1 => prepare_transform_pose_composes_one_transform_with_each_pose(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_skeleton_utils_transform_world_pose_to_local_pose() {
    Diff::new(entry!(
        0x00cd_dd20,
        animation_tracks::hka_skeleton_utils_transform_world_pose_to_local_pose(
            i32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_world_pose_to_local_pose_removes_the_parent(e, 0),
        1 => prepare_world_pose_to_local_pose_removes_the_parent(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_pose_access_bone_local_space() {
    Diff::new(
        entry!(0x00cd_a8e0, animation_tracks::hka_pose_access_bone_local_space(Ptr, i32) -> u32),
    )
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_parent_translation_w_lane_takes_the_raw_rotation_dot_term(e, 1),
        1 => prepare_the_parent_translation_w_lane_takes_the_raw_rotation_dot_term(e, 2),
        2 => prepare_a_first_half_that_sums_to_zero_keeps_the_raw_rotation_signs(e, 1),
        3 => prepare_a_first_half_that_sums_to_zero_keeps_the_raw_rotation_signs(e, 2),
        4 => prepare_accessing_a_bone_local_transform_marks_its_descendants(e, 0),
        5 => prepare_accessing_a_bone_local_transform_marks_its_descendants(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_pose_sync_local_space() {
    Diff::new(entry!(
        0x00cd_a690,
        animation_tracks::hka_pose_sync_local_space(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_parent_translation_w_lane_takes_the_raw_rotation_dot_term(e, 0),
        1 => prepare_a_first_half_that_sums_to_zero_keeps_the_raw_rotation_signs(e, 0),
        2 => prepare_syncing_the_local_space_inverts_the_parent(e, 0),
        3 => prepare_syncing_the_local_space_inverts_the_parent(e, 1),
        4 => prepare_syncing_the_local_space_inverts_the_parent(e, 2),
        5 => prepare_syncing_the_local_space_turns_the_parent_translation_back(e, 0),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_find_outlying_lanes() {
    Diff::new(
        entry!(0x00e3_11f0, animation_tracks::find_outlying_lanes(u32, u32, u32, f32, u32) -> u8),
    )
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_find_outlying_lanes_flags_the_lanes_outside_the_bounds_or_the_reference(e)
    })
    .run()
    .assert_same();
}

#[test]
fn animation_set_local_pose() {
    Diff::new(entry!(
        0x00cd_9f10,
        animation_tracks::set_local_pose(Ptr, Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copying_transforms_in_marks_the_other_space_stale(e, 0))
    .run()
    .assert_same();
}

#[test]
fn animation_vector_minimum() {
    Diff::new(entry!(0x00e3_1470, animation_tracks::vector_minimum(u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_vector_minimum_takes_the_lane_wise_minimum(e, 0),
            1 => prepare_vector_minimum_takes_the_lane_wise_minimum(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_set_model_pose() {
    Diff::new(entry!(
        0x00cd_9f60,
        animation_tracks::set_model_pose(Ptr, Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copying_transforms_in_marks_the_other_space_stale(e, 1))
    .run()
    .assert_same();
}

#[test]
fn animation_vector_maximum() {
    Diff::new(entry!(0x00e3_14c0, animation_tracks::vector_maximum(u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_vector_maximum_takes_the_lane_wise_maximum(e, 0),
            1 => prepare_vector_maximum_takes_the_lane_wise_maximum(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_release_block() {
    Diff::new(entry!(0x00e3_4ab0, animation_tracks::release_block(Ptr, u32, u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .inputs(&[Input::Of(&[0])])
        .max_calls(4096)
        .setup(|e, _| prepare_handing_a_block_back_asks_for_the_key_and_unlocks(e))
        .run()
        .assert_same();
}

#[test]
fn animation_vector_mean() {
    Diff::new(entry!(0x00e3_1410, animation_tracks::vector_mean(u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_vector_mean_averages_the_vectors(e, 0),
            1 => prepare_vector_mean_averages_the_vectors(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_fill_default_lanes() {
    Diff::new(entry!(
        0x00e3_46a0,
        animation_tracks::fill_default_lanes(u8, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fill_default_lanes_copies_static_lanes_then_default_lanes(e, 0),
        1 => prepare_fill_default_lanes_copies_static_lanes_then_default_lanes(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_accumulated_scale() {
    Diff::new(entry!(
        0x00cd_d600,
        animation_tracks::accumulated_scale(Ptr, u32, i32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_accumulated_scale_multiplies_the_scales_up_the_parents(e, 0),
        1 => prepare_accumulated_scale_multiplies_the_scales_up_the_parents(e, 1),
        2 => prepare_accumulated_scale_multiplies_the_scales_up_the_parents(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_skeleton_utils_transform_local_pose_to_world_pose() {
    Diff::new(entry!(
        0x00cd_dad0,
        animation_tracks::hka_skeleton_utils_transform_local_pose_to_world_pose(
            i32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_local_pose_to_world_pose_composes_with_the_parent_or_the_root(e, 0),
        1 => prepare_local_pose_to_world_pose_composes_with_the_parent_or_the_root(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_copy_float_track() {
    Diff::new(entry!(
        0x00e3_1180,
        animation_tracks::copy_float_track(u32, i32, i32, i32, i32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_copy_float_track_copies_the_values_of_a_float_track(e))
    .run()
    .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_get_max_size_of_combined_data_chunks() {
    Diff::new(entry!(0x00e3_3400, animation_tracks::hka_spline_compressed_animation_get_max_size_of_combined_data_chunks(Ptr) -> u32))
       .goes_by_address(ANIMATION_CALLS)


       .inputs(&[Input::Of(&[0,1])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_get_max_size_of_combined_data_chunks_finds_the_largest_block(e, 0),
1=>prepare_get_max_size_of_combined_data_chunks_finds_the_largest_block(e, 1),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_find_knot_span() {
    Diff::new(entry!(0x00e3_2d90, animation_tracks::find_knot_span(u32, u32, u32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_find_knot_span_bisects_the_knot_bytes(e, 0),
            1 => prepare_find_knot_span_bisects_the_knot_bytes(e, 1),
            2 => prepare_find_knot_span_bisects_the_knot_bytes(e, 2),
            3 => prepare_find_knot_span_bisects_the_knot_bytes(e, 3),
            4 => prepare_find_knot_span_bisects_the_knot_bytes(e, 4),
            5 => prepare_find_knot_span_bisects_the_knot_bytes(e, 5),
            6 => prepare_find_knot_span_bisects_the_knot_bytes(e, 6),
            7 => prepare_find_knot_span_bisects_the_knot_bytes(e, 7),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_flag_descendants() {
    Diff::new(entry!(
        0x00cd_d410,
        animation_tracks::flag_descendants(Ptr, i32, u32, u8)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_flag_descendants_marks_the_bones_below_a_bone(e, 0),
        1 => prepare_flag_descendants_marks_the_bones_below_a_bone(e, 1),
        2 => prepare_flag_descendants_marks_the_bones_below_a_bone(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_clear_all_cache_keys() {
    Diff::new(entry!(
        0x00e3_4b50,
        animation_tracks::clear_all_cache_keys(Ptr, Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clearing_the_cache_keys_visits_every_block(e, 0),
        1 => prepare_clearing_the_cache_keys_visits_every_block(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_pose_sync_model_space() {
    Diff::new(entry!(
        0x00cd_a340,
        animation_tracks::hka_pose_sync_model_space(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_syncing_the_model_space_composes_the_stale_bones_once(e, 0),
        1 => prepare_syncing_the_model_space_composes_the_stale_bones_once(e, 1),
        2 => prepare_syncing_the_model_space_composes_the_stale_bones_once(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_skeleton_utils_find_bone_with_name() {
    Diff::new(entry!(0x00cd_d390, animation_tracks::hka_skeleton_utils_find_bone_with_name(Ptr, u32, u32) -> u32))
       .goes_by_address(ANIMATION_CALLS)


       .inputs(&[Input::Of(&[0,1,2,3,4])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_find_bone_with_name_compares_the_names_without_their_low_bit(e, 0),
1=>prepare_find_bone_with_name_compares_the_names_without_their_low_bit(e, 1),
2=>prepare_find_bone_with_name_compares_the_names_without_their_low_bit(e, 2),
3=>prepare_find_bone_with_name_compares_the_names_without_their_low_bit(e, 3),
4=>prepare_find_bone_with_name_defaults_to_the_case_insensitive_compare(e),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_compose_ancestors() {
    Diff::new(entry!(
        0x00cd_dbf0,
        animation_tracks::compose_ancestors(i32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_compose_ancestors_composes_a_bone_with_all_its_ancestors(e, 0),
        1 => prepare_compose_ancestors_composes_a_bone_with_all_its_ancestors(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_write_quantized_track() {
    Diff::new(entry!(
        0x00e3_1ca0,
        animation_tracks::write_quantized_track(Ptr, u32, u32, u32)
    ))
    .goes_by_address(&[0x00e3_17c0, PUSH_WORD])
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_write_quantized_track_writes_the_header_and_the_quantised_knots(e, 0),
        1 => prepare_write_quantized_track_writes_the_header_and_the_quantised_knots(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_animation_get_frame_and_delta() {
    Diff::new(entry!(
        0x00e2_f7c0,
        animation_tracks::hka_animation_get_frame_and_delta(Ptr, f32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_frame_and_delta_split_the_scaled_time(e, 0),
        1 => prepare_the_frame_and_delta_split_the_scaled_time(e, 1),
        2 => prepare_the_frame_and_delta_split_the_scaled_time(e, 2),
        3 => prepare_a_time_beyond_the_last_frame_clamps_to_the_frame_before_it(e, 0),
        4 => prepare_a_time_beyond_the_last_frame_clamps_to_the_frame_before_it(e, 1),
        5 => prepare_a_nan_time_gives_frame_zero_and_a_nan_delta(e),
        6 => prepare_an_unsigned_frame_count_below_two_wraps_the_clamp_limit(e, 0),
        7 => prepare_an_unsigned_frame_count_below_two_wraps_the_clamp_limit(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_wavelet_compressed_animation_clear_all_cache_keys() {
    Diff::new(entry!(
        0x00e2_fa00,
        animation_tracks::hka_wavelet_compressed_animation_clear_all_cache_keys(Ptr, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_clearing_the_cache_keys_visits_each_block_once(e, 0),
        1 => prepare_clearing_the_cache_keys_visits_each_block_once(e, 1),
        2 => prepare_clearing_the_cache_keys_visits_each_block_once(e, 2),
        3 => prepare_clearing_the_cache_keys_visits_each_block_once(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_wavelet_compressed_animation_get_data_chunks() {
    Diff::new(entry!(
        0x00e2_fac0,
        animation_tracks::hka_wavelet_compressed_animation_get_data_chunks(Ptr, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_data_chunks_describe_the_animation_the_data_and_one_or_two_blocks(e, 0),
        1 => prepare_the_data_chunks_describe_the_animation_the_data_and_one_or_two_blocks(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_pose_set_to_reference_pose() {
    Diff::new(entry!(
        0x00cd_a110,
        animation_tracks::hka_pose_set_to_reference_pose(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_reference_pose_replaces_the_local_transforms_and_zeroes_the_slots(e, 0),
        1 => prepare_the_reference_pose_replaces_the_local_transforms_and_zeroes_the_slots(e, 1),
        2 => prepare_the_reference_pose_replaces_the_local_transforms_and_zeroes_the_slots(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_decode_control_points() {
    Diff::new(entry!(
        0x00e3_3030,
        animation_tracks::decode_control_points(u32, u32, u32, i32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_decode_control_points_decodes_the_control_points_around_the_span(e, 0),
        1 => prepare_decode_control_points_decodes_the_control_points_around_the_span(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_synchronize_local_pose() {
    Diff::new(entry!(0x00cd_ad80, animation_tracks::synchronize_local_pose(Ptr, i32, u32) -> u32))
        .goes_by_address(ANIMATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_parent_translation_w_lane_takes_the_raw_rotation_dot_term(e, 3),
            1 => prepare_a_first_half_that_sums_to_zero_keeps_the_raw_rotation_signs(e, 3),
            2 => prepare_syncing_the_local_space_turns_the_parent_translation_back(e, 1),
            3 => prepare_accessing_a_bone_model_transform_marks_its_children_or_descendants(e, 0),
            4 => prepare_accessing_a_bone_model_transform_marks_its_children_or_descendants(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_hka_pose_calculate_bone_model_space() {
    Diff::new(
        entry!(0x00cd_a180, animation_tracks::hka_pose_calculate_bone_model_space(Ptr, i32) -> u32),
    )
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_bone_model_transform_walks_up_to_the_first_bone_that_is_current(e, 0),
        1 => prepare_a_bone_model_transform_walks_up_to_the_first_bone_that_is_current(e, 1),
        2 => prepare_a_bone_model_transform_walks_up_to_the_first_bone_that_is_current(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_pose_bounds() {
    Diff::new(entry!(0x00cd_a610, animation_tracks::pose_bounds(Ptr, Ptr)))
        .goes_by_address(ANIMATION_CALLS)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .max_calls(4096)
        .setup(|e, c: &Case| match c.word(0) {
            0 => prepare_the_bounding_box_folds_in_every_model_translation(e, 0),
            1 => prepare_the_bounding_box_folds_in_every_model_translation(e, 1),
            _ => unreachable!(),
        })
        .run()
        .assert_same();
}

#[test]
fn animation_get_data_chunks() {
    Diff::new(entry!(
        0x00e3_4c10,
        animation_tracks::get_data_chunks(Ptr, u32, u32, Ptr, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_data_chunks_describe_the_object_the_static_data_and_the_blocks(e, 0),
        1 => prepare_data_chunks_describe_the_object_the_static_data_and_the_blocks(e, 1),
        2 => prepare_data_chunks_describe_the_object_the_static_data_and_the_blocks(e, 2),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_decompress_block_to_cache() {
    Diff::new(entry!(
        0x00e3_06d0,
        animation_tracks::decompress_block_to_cache(u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_a_block_is_decompressed_from_its_table_entry_with_the_animations_bytes(e))
    .run()
    .assert_same();
}

#[test]
fn animation_write_flagged_bones() {
    Diff::new(entry!(
        0x00cd_e2d0,
        animation_tracks::write_flagged_bones(Ptr, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_write_flagged_bones_writes_the_flagged_bones_to_another_pose(e))
    .run()
    .assert_same();
}

#[test]
fn animation_copy_transform_track() {
    Diff::new(entry!(
        0x00e3_10c0,
        animation_tracks::copy_transform_track(u32, i32, i32, i32, i32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_copy_transform_track_copies_the_transforms_of_a_track_into_three_vector_arrays(
                e, 0,
            )
        }
        1 => {
            prepare_copy_transform_track_copies_the_transforms_of_a_track_into_three_vector_arrays(
                e, 1,
            )
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_blend_cubic_points() {
    Diff::new(entry!(
        0x00e3_3760,
        animation_tracks::blend_cubic_points(f32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_blend_cubic_points_weights_four_points_with_the_cubic_basis(e))
    .run()
    .assert_same();
}

#[test]
fn animation_get_max_size_of_combined_data_chunks() {
    Diff::new(
        entry!(0x00e3_4c90, animation_tracks::get_max_size_of_combined_data_chunks(Ptr) -> i32),
    )
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_largest_combined_chunks_are_found_per_block(e, 0),
        1 => prepare_the_largest_combined_chunks_are_found_per_block(e, 1),
        2 => prepare_the_largest_combined_chunks_are_found_per_block(e, 2),
        3 => prepare_the_combined_chunk_record_sits_at_0x18_of_the_exe_frame(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_get_block_and_time() {
    Diff::new(entry!(0x00e3_4720, animation_tracks::hka_spline_compressed_animation_get_block_and_time(Ptr, u32, f32, u32, u32, u32) -> u32))
       .goes_by_address(ANIMATION_CALLS)

       .control_words(ROUNDING_BY_THREAD)
       .inputs(&[Input::Of(&[0,1,2,3])])
       .max_calls(4096)
       .setup(|e,c:&Case|match c.word(0){0=>prepare_get_block_and_time_splits_the_frame_into_block_fraction_and_key(e, 0),
1=>prepare_get_block_and_time_splits_the_frame_into_block_fraction_and_key(e, 1),
2=>prepare_get_block_and_time_splits_the_frame_into_block_fraction_and_key(e, 2),
3=>prepare_get_block_and_time_splits_the_frame_into_block_fraction_and_key(e, 3),
_=>unreachable!(),
})
       .run().assert_same();
}

#[test]
fn animation_place_flagged_bones() {
    Diff::new(entry!(
        0x00cd_e1d0,
        animation_tracks::place_flagged_bones(Ptr, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| {
        prepare_place_flagged_bones_places_the_flagged_bones_by_their_reference_translation(e)
    })
    .run()
    .assert_same();
}

#[test]
fn animation_decompress_ov2() {
    Diff::new(entry!(
        0x00e3_49c0,
        animation_tracks::decompress_ov2(Ptr, u32, u32, u32, u32, Ptr, Ptr, Ptr, Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_decompress_expands_every_track_into_its_own_stride(e, 0),
        1 => prepare_decompress_expands_every_track_into_its_own_stride(e, 1),
        2 => prepare_decompress_expands_every_track_into_its_own_stride(e, 2),
        3 => prepare_the_decompression_record_sits_at_0x10_of_the_exe_frame(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e5_1660, 0x00e5_92a0])
    .run()
    .assert_same();
}

#[test]
fn animation_write_normalized_vectors() {
    Diff::new(entry!(
        0x00e3_19e0,
        animation_tracks::write_normalized_vectors(Ptr, u8, u32, u32, i32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .goes_by_address(&[0x00e3_18a0, 0x00e3_1800, 0x00e3_0f50])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_write_normalized_vectors_normalises_and_writes_the_vectors_for_the_mask(e, 0),
        1 => prepare_write_normalized_vectors_normalises_and_writes_the_vectors_for_the_mask(e, 1),
        2 => prepare_write_normalized_vectors_normalises_and_writes_the_vectors_for_the_mask(e, 2),
        3 => prepare_write_normalized_vectors_normalises_and_writes_the_vectors_for_the_mask(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_write_quantized_bounds() {
    Diff::new(entry!(
        0x00e3_1b20,
        animation_tracks::write_quantized_bounds(Ptr, u8, u32, u32, u32, u32, i32, u32)
    ))
    .goes_by_address(&[0x00e3_17c0])
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[
        0x00e3_1850,
        0x00e3_1b00,
        0x00e3_0f70,
        0x00e3_0fb0,
        0x00e3_1ad0,
    ])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_write_quantized_bounds_writes_the_bounds_and_the_quantised_samples(e, 0),
        1 => prepare_write_quantized_bounds_writes_the_bounds_and_the_quantised_samples(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_decompress_block_to_cache_ov2() {
    Diff::new(entry!(
        0x00e3_4d80,
        animation_tracks::decompress_block_to_cache_ov2(Ptr, u32, Ptr, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_block_is_decompressed_with_the_frames_it_holds(e, 0),
        1 => prepare_a_block_is_decompressed_with_the_frames_it_holds(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_resize_pose() {
    Diff::new(entry!(
        0x00cd_b150,
        animation_tracks::resize_pose(Ptr, u32, u32, Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots(e, 0),
        1 => prepare_sizing_a_pose_grows_the_arrays_and_zero_fills_the_slots(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_restore_reference_translations() {
    Diff::new(entry!(
        0x00cd_a4c0,
        animation_tracks::restore_reference_translations(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_reference_translations_follow_the_parents_and_mark_the_bones(e, 0),
        1 => prepare_reference_translations_follow_the_parents_and_mark_the_bones(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_interpolate_transform() {
    Diff::new(entry!(
        0x00cd_e740,
        animation_tracks::interpolate_transform(u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_interpolate_transform_interpolates_two_transforms(e),
        1 => {
            prepare_interpolate_transform_negates_the_target_rotation_when_the_dot_is_negative(e, 0)
        }
        2 => {
            prepare_interpolate_transform_negates_the_target_rotation_when_the_dot_is_negative(e, 1)
        }
        3 => prepare_interpolate_transform_sets_the_identity_for_a_short_rotation(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_normalize_rotations() {
    Diff::new(entry!(
        0x00cd_d660,
        animation_tracks::normalize_rotations(u32, i32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => {
            prepare_normalize_rotations_normalises_the_rotations_in_groups_of_four_and_a_tail(e, 0)
        }
        1 => {
            prepare_normalize_rotations_normalises_the_rotations_in_groups_of_four_and_a_tail(e, 1)
        }
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_evaluate_basis() {
    Diff::new(entry!(
        0x00e3_3440,
        animation_tracks::evaluate_basis(f32, i32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_evaluate_basis_builds_the_basis_functions_and_blends_the_points(e, 0),
        1 => prepare_evaluate_basis_builds_the_basis_functions_and_blends_the_points(e, 1),
        2 => prepare_evaluate_basis_builds_the_basis_functions_and_blends_the_points(e, 2),
        3 => prepare_evaluate_basis_builds_the_basis_functions_and_blends_the_points(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_sample_individual_transform_tracks() {
    Diff::new(entry!(
        0x00e3_4310,
        animation_tracks::hka_spline_compressed_animation_sample_individual_transform_tracks(
            Ptr, f32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .goes_by_address(&[0x00e5_2fa0])
    .setup(|e, _| {
        prepare_sample_individual_transform_tracks_samples_the_requested_tracks_and_zeroes_the_rest(
            e,
        )
    })
    .run()
    .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_constructor() {
    Diff::new(entry!(0x00e3_2af0, animation_tracks::hka_spline_compressed_animation_constructor(Ptr, u32, u32, u32) -> u32))
       .goes_by_address(&[0x00e3_2cf0])
       .goes_by_address(ANIMATION_CALLS)


       .inputs(&[Input::Of(&[0])])
       .max_calls(4096)
       .setup(|e,_| prepare_constructor_builds_the_params_runs_initialize_and_destroys_them(e))
       .goes_by_address(&[0x00e2_f500])
       .run().assert_same();
}

#[test]
fn animation_sample_block_tracks() {
    Diff::new(entry!(
        0x00e3_3f90,
        animation_tracks::sample_block_tracks(u32, f32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0])])
    .max_calls(4096)
    .setup(|e, _| prepare_sample_block_tracks_samples_the_transform_and_float_tracks_of_a_chunk(e))
    .run()
    .assert_same();
}

#[test]
fn animation_retrieve_from_cache_ov2() {
    Diff::new(
        entry!(0x00e3_4e80, animation_tracks::retrieve_from_cache_ov2(u32, Ptr, u32, u32) -> u32),
    )
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_cache_answers_a_pending_an_existing_or_a_new_block(e, 0),
        1 => prepare_the_cache_answers_a_pending_an_existing_or_a_new_block(e, 1),
        2 => prepare_the_cache_answers_a_pending_an_existing_or_a_new_block(e, 2),
        3 => prepare_the_cache_answers_a_pending_an_existing_or_a_new_block(e, 3),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_decompress() {
    Diff::new(entry!(
        0x00e3_00b0,
        animation_tracks::decompress(u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .goes_by_address(&[0x00e5_1140])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_decompress_quantises_each_row_with_the_default_width(e),
        1 => prepare_decompress_takes_each_rows_width_from_the_width_array(e),
        2 => prepare_decompress_of_a_nan_range_quantises_to_zero_and_zero_rows_decode_nothing(e, 0),
        3 => prepare_decompress_of_a_nan_range_quantises_to_zero_and_zero_rows_decode_nothing(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e5_1a60, 0x00e5_1660])
    .run()
    .assert_same();
}

#[test]
fn animation_retrieve_from_cache() {
    Diff::new(
        entry!(0x00e3_07b0, animation_tracks::retrieve_from_cache(u32, u32, u32, u32) -> u32),
    )
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_cache_entry_that_is_not_ready_answers_zero(e),
        1 => prepare_a_cached_block_is_answered_after_its_slot_is_read(e),
        2 => prepare_a_missing_block_with_no_room_answers_zero(e),
        3 => prepare_a_missing_block_is_decompressed_into_the_entry_the_cache_gave(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_swap_spline_endian() {
    Diff::new(entry!(
        0x00e2_fc10,
        animation_tracks::swap_spline_endian(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_endian_pass_reverses_halfwords_and_the_counted_dwords(e),
        1 => prepare_the_endian_pass_swaps_nothing_for_other_types_or_empty_data(e, 0),
        2 => prepare_the_endian_pass_swaps_nothing_for_other_types_or_empty_data(e, 1),
        3 => prepare_a_non_positive_first_count_swaps_no_dwords_and_zero_halfwords_none(e),
        4 => prepare_the_endian_pass_keeps_its_statistics_at_0x24_of_the_exe_frame(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_ebb0])
    .run()
    .assert_same();
}

#[test]
fn animation_hka_spline_compressed_animation_sample_partial_tracks() {
    Diff::new(entry!(
        0x00e3_40e0,
        animation_tracks::hka_spline_compressed_animation_sample_partial_tracks(
            Ptr, f32, u32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .goes_by_address(&[0x00e5_2fa0])
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_sample_partial_tracks_samples_the_tracks_between_two_profile_records(e),
        1 => prepare_sample_partial_tracks_stops_when_the_headers_are_missing(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_swap_animation_endian() {
    Diff::new(entry!(
        0x00e3_5050,
        animation_tracks::swap_animation_endian(Ptr)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_the_animation_data_is_byte_swapped_in_place(e, 0),
        1 => prepare_the_animation_data_is_byte_swapped_in_place(e, 1),
        2 => prepare_the_animation_data_is_byte_swapped_in_place(e, 2),
        3 => prepare_the_swap_statistics_sit_at_0x20_of_the_exe_frame(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_ebb0])
    .run()
    .assert_same();
}

#[test]
fn animation_hka_skeleton_utils_get_descendants() {
    Diff::new(entry!(
        0x00cd_e450,
        animation_tracks::hka_skeleton_utils_get_descendants(Ptr, u32, u32, bool)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_get_descendants_marks_and_pushes_the_bones_below(e, 0),
        1 => prepare_get_descendants_marks_and_pushes_the_bones_below(e, 1),
        2 => prepare_get_descendants_marks_and_pushes_the_bones_below(e, 2),
        3 => prepare_get_descendants_marks_and_pushes_the_bones_below(e, 3),
        4 => prepare_get_descendants_grows_a_full_output_array_and_frees_a_moved_stack_array(e, 0),
        5 => prepare_get_descendants_grows_a_full_output_array_and_frees_a_moved_stack_array(e, 1),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_fill_static_lanes() {
    Diff::new(entry!(
        0x00e3_3a30,
        animation_tracks::fill_static_lanes(u32, u32, f32, f32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_fill_static_lanes_fills_static_lanes_without_animated_bits(e),
        1 => prepare_fill_static_lanes_dequantises_bytes_between_the_minimum_and_the_maximum(e),
        2 => prepare_fill_static_lanes_dequantises_words_for_the_other_kinds(e),
        _ => unreachable!(),
    })
    .run()
    .assert_same();
}

#[test]
fn animation_sample_wavelet_chunks() {
    Diff::new(entry!(
        0x00e3_0200,
        animation_tracks::sample_wavelet_chunks(u32, f32, u32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_three_chunks_blend_two_neighbouring_columns(e),
        1 => prepare_four_chunks_add_the_second_block_and_other_counts_use_the_stats(e),
        2 => prepare_sampling_from_chunks_keeps_its_blocks_at_the_exe_frame_offsets(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_f640])
    .run()
    .assert_same();
}

#[test]
fn animation_sample_partial_tracks() {
    Diff::new(entry!(
        0x00e3_59f0,
        animation_tracks::sample_partial_tracks(Ptr, f32, u32, u32, u32, u32, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_track_sampling_blends_frames_and_reads_the_next_block_after_a_block_end(e, 0),
        1 => prepare_track_sampling_blends_frames_and_reads_the_next_block_after_a_block_end(e, 1),
        2 => prepare_track_sampling_reads_cached_blocks_and_hands_them_back(e),
        3 => prepare_track_counts_that_differ_are_recounted(e, 0),
        4 => prepare_track_counts_that_differ_are_recounted(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_f640])
    .run()
    .assert_same();
}

#[test]
fn animation_sample_delta_chunks() {
    Diff::new(entry!(
        0x00e3_54b0,
        animation_tracks::sample_delta_chunks(u32, f32, u32, u32, u32, u32, Ptr, u32)
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_chunk_sampling_blends_inside_a_block_or_adds_the_next_block(e, 0),
        1 => prepare_chunk_sampling_blends_inside_a_block_or_adds_the_next_block(e, 1),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_f640])
    .run()
    .assert_same();
}

#[test]
fn animation_hka_wavelet_compressed_animation_sample_partial_tracks() {
    Diff::new(entry!(
        0x00e3_0980,
        animation_tracks::hka_wavelet_compressed_animation_sample_partial_tracks(
            Ptr, f32, u32, u32, u32, u32, u32
        )
    ))
    .goes_by_address(ANIMATION_CALLS)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .max_calls(4096)
    .setup(|e, c: &Case| match c.word(0) {
        0 => prepare_a_frame_inside_a_block_interpolates_between_two_columns(e),
        1 => prepare_the_last_column_of_a_block_blends_in_column_zero_of_the_next_block(e),
        2 => prepare_a_block_from_the_cache_is_used_in_place_and_given_back(e),
        3 => prepare_other_track_counts_ask_for_the_dynamic_statistics(e, 0),
        4 => prepare_other_track_counts_ask_for_the_dynamic_statistics(e, 1),
        5 => prepare_sampling_tracks_keeps_its_slots_at_the_exe_frame_offsets(e),
        _ => unreachable!(),
    })
    .goes_by_address(&[0x00e4_f640])
    .run()
    .assert_same();
}
