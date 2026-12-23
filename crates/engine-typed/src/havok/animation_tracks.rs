//! Skeleton pose operations, compressed animation samples and spline tracks.
// The executable narrows registers to byte/word lanes and x87 values at float stores.
// Entry arguments retain the executable's ABI.
#![allow(clippy::too_many_arguments)]

use super::agents::profile_record;
use super::bv_tree_agent3::zip_with;
use super::capsule_triangle_agent::copy_vec;
use super::contacts::shufps;
use super::convex_vertices_shape::init_empty_array as init_array;
use super::height_field_bv_tree::allocator as memory_allocator;
use super::sdk::{add4, load4, mul4, store4, sub4, Lanes as Vec4};
use engine_core::estimate::rcp;
use engine_core::prelude::*;
use engine_core::time_stamp::time_stamp_low;
use engine_core::x87::x87_step;
use engine_core::x87::{rsqrt_estimate, x87_quiet, x87_quiet_bits};

struct TrackContext {
    frame: u32,
    this: u32,
    entry: u32,
    kind: u32,
    frames_in_block: i32,
}
struct RecomposeInput {
    transforms: u32,
    floats: u32,
    track_data: u32,
    own_transforms: u32,
    static_floats: u32,
    static_range: u32,
    dynamic: u32,
    dynamic_range: u32,
}
const ALIGNMENTS: u32 = 0x010e_b3b8;
const AVERAGE_SLOT: u32 = 0x90;
const BLOCK_BYTES: u32 = 0x64;
const BLOCK_SIZE: u32 = 0x2c;
const BOX_MAXIMUM_START: u32 = 0x0104_e148;
const BOX_MINIMUM_START: u32 = 0x0104_da48;
const BYTES_PER_COMPONENT: u32 = 0x010e_b4d4;
const BYTE_ARRAY: u32 = 0x40;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const COMPONENT_COUNTS: u32 = 0x010e_b73c;
const COMPRESSION_CAPACITY_MASK: u32 = 0x3fff_ffff;
const COMPRESSION_ELEMENT_SIZES: u32 = 0x010e_b3d0;
const COMPRESSION_HALF_F32: u32 = 0x0101_6248;
const COMPRESSION_THREE_F32: u32 = 0x0101_7718;
const COMPRESSION_VTABLE: u32 = 0x010d_e0ec;
const COMPRESSION_ZERO_F32: u32 = 0x0101_1d78;
const CONJUGATE_MASK: u32 = 0x010c_4c00;
const DATA: u32 = 0x6c;
const DECODERS: u32 = 0x011b_e4b8;
const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;
const DELTA_CAPACITY_MASK: u32 = 0x3fff_ffff;
const DELTA_PROFILE_SLOT: u32 = 0x0126_835c;
const DELTA_TLS_GET_VALUE: u32 = 0x00fd_f044;
const ELEMENT_SIZES: u32 = 0x010e_b3d0;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const ENDIAN_FRAME_SIZE: u32 = 0x5c;
const FIRST_FLOAT_ARRAY: u32 = 0x38;
const FITTED_KNOTS: u32 = 0x40;
const FITTED_POINTS: u32 = 0x20;
const FLOATS_PER_FRAME: u32 = 0x34;
const FRAME_SIZE: u32 = 0x400;
const HALF_F32: u32 = 0x0101_6248;
const HALF_F64: u32 = 0x0101_1588;
const HALF_VECTOR: u32 = 0x010c_71d0;
const HIGHEST_COPY: u32 = 0x180;
const HIGHEST_SLOT: u32 = 0xb0;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const IDENTITY_SCALE: u32 = 0x0126_8720;
const KNOT_ARRAYS: u32 = 0xe8;
const KNOT_COUNT_SLOT: u32 = 0x74;
const KNOT_READ: u32 = 0x00e3_2f10;
const LABEL_CACHE: u32 = 0x010e_b794;
const LABEL_DECOMPRESS: u32 = 0x010e_b804;
const LABEL_DECOMPRESS_BLOCK: u32 = 0x010e_b358;
const LABEL_DECOMPRESS_BLOCK_CACHE: u32 = 0x010e_b77c;
const LABEL_DECOMPRESS_CHUNK: u32 = 0x010e_b7b4;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_INTERPOLATE: u32 = 0x010e_b7f8;
const LABEL_RECOMPOSE: u32 = 0x010e_b7e8;
const LABEL_RECOMPOSE_CHUNK: u32 = 0x010e_b7a0;
const LABEL_SAMPLE: u32 = 0x010e_b814;
const LABEL_SAMPLE_CHUNK: u32 = 0x010e_b7d4;
const LABEL_SAMPLE_END: u32 = 0x0107_6f38;
const LABEL_STATIC: u32 = 0x010e_b7c8;
const LENGTH_EPSILON: u32 = 0x0104_da4c;
const LOGGER: u32 = 0x0126_8360;
const LOG_CATEGORY_ID: u32 = 0x3611_8e94;
const LOWEST_COPY: u32 = 0x170;
const LOWEST_SLOT: u32 = 0xa0;
const MASK_XYZ: u32 = 0x010c_4c10;
const MESSAGE_BUFFER: u32 = 0x190;
const MESSAGE_SIZE: u32 = 0x200;
const MINUS_ONE: u32 = 0x0101_2054;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const NOT_OWNED: u32 = 0x8000_0000;
const NUM_FLOAT_TRACKS: u32 = 0x14;
const NUM_FRAMES: u32 = 0x28;
const NUM_TRANSFORM_TRACKS: u32 = 0x10;
const ONES: u32 = 0x010c_7170;
const ONES_INTERPOLATE: u32 = 0x010e_c7f0;
const ONE_F32: u32 = 0x0101_2068;
const ONE_LANES: u32 = 0x010c_7170;
const POINT_ARRAYS: u32 = 0xc0;
const POINT_COUNT_SLOT: u32 = 0x78;
const PROFILE_END: u32 = 0x010c_41f8;
const PROFILE_LABEL: u32 = 0x010e_b75c;
const QUANTISATION_BYTE_0: u32 = 0x30;
const QUANTISATION_BYTE_1: u32 = 0x31;
const RECOMPOSE_DYNAMIC_RANGE: u32 = 0x60;
const RECOMPOSE_STATIC_RANGE: u32 = 0x5c;
const REFERENCES: u32 = 0x140;
const ROTATION_BIAS: u32 = 0x010c_71e0;
const SAMPLE_CHUNKS_FRAME_SIZE: u32 = 0x7c;
const SAMPLE_TRACKS_FRAME_SIZE: u32 = 0x84;
const SECOND_FLOAT_ARRAY: u32 = 0x3c;
const SIGN_BITS: u32 = 0x010c_44d0;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
const SIGN_MASK: u32 = 0x010c_44d0;
const SIZE_SLOT: u32 = 0x54;
const SKELETON_BONES: u32 = 0x18;
const SKELETON_BONE_COUNT: u32 = 0x1c;
const SKELETON_PARENTS: u32 = 0xc;
const SKELETON_REFERENCE_POSE: u32 = 0x24;
const SLOT_FULL_CACHE_KEY: u32 = 0x40;
const SLOT_LARGEST_BLOCK: u32 = 0x2c;
const SLOT_NUM_FRAMES: u32 = 0x20;
const SPLINE_IDENTITY_TRANSFORM: u32 = 0x0126_8700;
const STATIC_DATA_SIZE: u32 = 0x44;
const STATIC_FLOATS: u32 = 0x54;
const STREAM: u32 = 0x5c;
const STRING_COMPARE: u32 = 0x00cb_0fe0;
const SWAP_FLAG: u32 = 0x4c;
const TEXT_BLOCKS: u32 = 0x010e_b4b4;
const TEXT_BYTES: u32 = 0x010e_b468;
const TEXT_COMPRESSED: u32 = 0x010e_b428;
const TEXT_COMPRESSION: u32 = 0x010e_b4c8;
const TEXT_LARGEST: u32 = 0x010e_b444;
const TEXT_ORIGINAL: u32 = 0x010e_b418;
const TEXT_RATIO: u32 = 0x010e_b400;
const TEXT_RATIO_END: u32 = 0x010e_b414;
const TEXT_SOURCE_PATH: u32 = 0x010e_b470;
const THREE_F32: u32 = 0x0101_7718;
const THREE_VECTOR: u32 = 0x010c_71c0;
const TRACK_DESCRIPTION: u32 = 0x4c;
const TRANSFORM_SIZE: i32 = 0x30;
const TWO_POW_32_F32: u32 = 0x0109_9378;
const UNSIGNED_BIAS: u32 = 0x0109_9378;
const WAVELET_LABEL_CACHE: u32 = 0x010e_b370;
const WAVELET_LABEL_DECOMPRESS: u32 = 0x010e_b398;
const WAVELET_LABEL_DECOMPRESS_CHUNK: u32 = 0x010e_b324;
const WAVELET_LABEL_END: u32 = 0x0107_6f38;
const WAVELET_LABEL_INTERPOLATE: u32 = 0x010e_b38c;
const WAVELET_LABEL_RECOMPOSE: u32 = 0x010e_b37c;
const WAVELET_LABEL_RECOMPOSE_CHUNK: u32 = 0x010e_b310;
const WAVELET_LABEL_SAMPLE: u32 = 0x010e_b3a8;
const WAVELET_LABEL_SAMPLE_CHUNK: u32 = 0x010e_b344;
const WAVELET_LABEL_STATIC: u32 = 0x010e_b338;
const WAVELET_PROFILE_END: u32 = 0x010c_41f8;
const XYZ_MASK: u32 = 0x010c_4c10;
const ZERO_F32: u32 = 0x0101_1d78;

fn add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn align_four(cursor: u32) -> u32 {
    cursor.wrapping_add(3) & 0xffff_fffc
}

fn allocate_chunk_array(e: &mut Engine, slot: u32, array: u32, count: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    if count == 0 {
        return;
    }
    e.mem.set_u32(slot, count.wrapping_mul(element_size));
    let data = e.vcall(allocator, 0xc, &args![slot]).u32();
    let given = e.mem.u32(slot) as i32;
    let capacity = given / element_size as i32;
    e.mem.set_u32(array, data);
    e.mem.set_u32(array + 4, capacity as u32);
    e.mem.set_u32(
        array + 8,
        if capacity == 0 {
            NOT_OWNED
        } else {
            capacity as u32
        },
    );
}

pub(in crate::havok) fn and_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() & mask[lane]))
}

#[allow(clippy::cast_possible_truncation)]
fn blend(first: f32, second: f32, first_weight: f32, second_weight: f32) -> f32 {
    (x87_step(f64::from(second)) * f64::from(second_weight)
        + x87_step(f64::from(first)) * f64::from(first_weight))
    .single()
}

fn bone_count(e: &Engine, pose: u32) -> i32 {
    e.mem.u32(e.mem.u32(pose) + 0x1c) as i32
}

fn cache_call(e: &mut Engine, holder: u32, slot: u32, args: &[u32]) -> Ret {
    let object = e.mem.u32(holder);
    e.vcall(object, slot, args)
}

fn cell(table: u32, row: u32, block_size: u32, column: u32) -> u32 {
    table.wrapping_add(
        row.wrapping_mul(block_size)
            .wrapping_add(column)
            .wrapping_mul(4),
    )
}

fn clear_entries(e: &mut Engine, array: u32, count_at: u32) {
    if (e.mem.u32(count_at) as i32) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let data = e.mem.u32(array);
        e.mem.set_u32(data.wrapping_add(index.wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
        if (index as i32) >= (e.mem.u32(count_at) as i32) {
            break;
        }
    }
}

fn clear_flags(e: &mut Engine, pose: u32, index: i32, mask: u32) {
    let at = flag_address(e, pose, index);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word & mask);
}

fn compose_model(e: &mut Engine, pose: u32, index: i32, parent: i32) {
    let local = element(e.mem.u32(pose + 4), index);
    let model = e.mem.u32(pose + 0x10);
    let parent_block = element(model, parent);
    let moved = rotate_and_move(
        e,
        load4(e, parent_block + 0x10),
        load4(e, local),
        load4(e, parent_block),
    );
    let own = element(model, index);
    store4(e, own, moved);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            crate::word_as(own + 0x10),
            crate::word_as(parent_block + 0x10),
            crate::word_as(local + 0x10)
        )
    );
    let scale = mul4(load4(e, parent_block + 0x20), load4(e, local + 0x20));
    store4(e, own + 0x20, scale);
}

fn compose_translation_and_rotation(e: &mut Engine, parent: u32, local: u32, out: u32) {
    let bias = load4(e, ROTATION_BIAS);
    let rotation = load4(e, parent + 0x10);
    let translation = load4(e, local);
    let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
    let parent_translation = load4(e, parent);
    store4(e, out, add(moved, parent_translation));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            crate::word_as(out + 0x10),
            crate::word_as(parent + 0x10),
            crate::word_as(local + 0x10)
        )
    );
}

#[allow(clippy::cast_possible_truncation)]
fn compress_lane(
    e: &mut Engine,
    ctx: &TrackContext,
    lane: u32,
    degrees: &[u32; 3],
    tolerances: &[u32; 3],
    cursor: &mut u32,
) {
    let frame = ctx.frame;
    let this = ctx.this;
    let entry = ctx.entry;
    let lane_points = frame + POINT_ARRAYS + 12 * lane;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1410,
        crate::havok::animation_tracks::vector_mean(
            e,
            crate::word_as(frame + AVERAGE_SLOT),
            crate::word_as(lane_points)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1470,
        crate::havok::animation_tracks::vector_minimum(
            e,
            crate::word_as(frame + LOWEST_SLOT),
            crate::word_as(lane_points)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_14c0,
        crate::havok::animation_tracks::vector_maximum(
            e,
            crate::word_as(frame + HIGHEST_SLOT),
            crate::word_as(lane_points)
        )
    );
    let zero_word = e.mem.u32(COMPRESSION_ZERO_F32);
    let one_word = e.mem.u32(ONE_F32);
    if lane == 1 {
        let average = load4(e, frame + AVERAGE_SLOT);
        let squares = compression_mul(average, average);
        let sum = (squares[3] + squares[1]) + (squares[2] + squares[0]);
        let zero: f32 = e.global(COMPRESSION_ZERO_F32);
        let half: f32 = e.global(COMPRESSION_HALF_F32);
        let three: f32 = e.global(COMPRESSION_THREE_F32);
        let scale = normalising_scale(sum, zero, half, three);
        store4(
            e,
            frame + AVERAGE_SLOT,
            compression_mul([scale; 4], average),
        );
    }

    let references = frame + REFERENCES;
    store_bits(e, references, [zero_word; 4]);
    store_bits(
        e,
        references + 0x10,
        [zero_word, zero_word, zero_word, one_word],
    );
    store_bits(
        e,
        references + 0x20,
        [one_word, one_word, one_word, zero_word],
    );
    let tolerance = tolerances[lane as usize];
    let mut descriptor = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_11f0,
        crate::havok::animation_tracks::find_outlying_lanes(
            e,
            crate::word_as(frame + AVERAGE_SLOT),
            crate::word_as(frame + LOWEST_SLOT),
            crate::word_as(frame + HIGHEST_SLOT),
            crate::word_as(tolerance),
            crate::word_as(references + 16 * lane)
        )
    ))
    .u32() as u8;

    if ctx.kind == 1 && descriptor == 0 {
        descriptor = 1;
    }
    if ctx.kind == 0 && lane == 0 {
        let a = u32::from(e.mem.u8(entry + 0x19));
        let b = u32::from(e.mem.u8(entry + 0x18));
        let c = u32::from(e.mem.u8(entry + 0x1a));
        let packed = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_0f20,
            crate::havok::methods::hkasplinecompressedanimationctor_get_shift(
                e,
                crate::word_as(a),
                crate::word_as(b),
                crate::word_as(c)
            )
        );
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), packed as u8);
        *cursor = cursor.wrapping_add(1);
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), descriptor);
    } else if ctx.kind == 0 {
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), descriptor);
    } else {
        let flags = u32::from(e.mem.u8(entry + 0x1b));
        let packed = engine_core::typed_call!(
            super::FAMILY,
            0x00e3_0f40,
            super::vehicle_meshes::hkasplinecompressedanimationctor_get_stride(
                e,
                descriptor,
                flags as u8
            )
        );
        let data = e.mem.u32(this + 0x74);
        e.mem.set_u8(data.wrapping_add(*cursor), packed as u8);
    }
    *cursor = cursor.wrapping_add(1);

    let total = ctx.frames_in_block.wrapping_mul(3) as u32;
    let points = frame + FITTED_POINTS;
    init_array(e, points);
    allocate_chunk_array(e, frame + SIZE_SLOT, points, total, 16);
    let knots = frame + FITTED_KNOTS;
    init_array(e, knots);
    allocate_chunk_array(e, frame + SIZE_SLOT, knots, total.wrapping_add(2), 4);

    let animated = descriptor & 0xf0;
    if animated != 0 {
        fit_curve(e, ctx, lane, degrees[lane as usize], tolerance);
        let mut point_count = take_fit_counts(e, frame);
        if point_count > ctx.frames_in_block {
            fit_curve(e, ctx, lane, 1, tolerance);
            point_count = take_fit_counts(e, frame);
        }
        let knot_count = e.mem.u32(knots + 4) as i32;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_1ca0,
            crate::havok::animation_tracks::write_quantized_track(
                e,
                crate::word_as(this),
                point_count.wrapping_sub(1) as u32,
                knot_count.wrapping_sub(point_count).wrapping_sub(1) as u32,
                crate::word_as(knots)
            )
        );
    }
    let point_count = e.mem.u32(points + 4);
    if lane == 1 {
        let kind_byte = u32::from(e.mem.u8(entry + 0x18));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_19e0, crate::havok::animation_tracks::write_normalized_vectors(e, crate::word_as(this), crate::word_as(u32::from(descriptor)), crate::word_as(kind_byte), crate::word_as(frame + AVERAGE_SLOT), crate::word_as(point_count.wrapping_sub(1)), crate::word_as(points)); words this, u32::from(descriptor), kind_byte, frame + AVERAGE_SLOT, point_count.wrapping_sub(1), points);
    } else {
        if animated != 0 {
            let lowest = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1470,
                crate::havok::animation_tracks::vector_minimum(
                    e,
                    crate::word_as(frame + LOWEST_COPY),
                    crate::word_as(points)
                )
            );
            let words = load_bits(e, lowest);
            store_bits(e, frame + LOWEST_SLOT, words);
            let highest = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_14c0,
                crate::havok::animation_tracks::vector_maximum(
                    e,
                    crate::word_as(frame + HIGHEST_COPY),
                    crate::word_as(points)
                )
            );
            let words = load_bits(e, highest);
            store_bits(e, frame + HIGHEST_SLOT, words);
        }
        let wide = if ctx.kind == 0 {
            if lane == 0 {
                e.mem.u8(entry + 0x19)
            } else {
                e.mem.u8(entry + 0x1a)
            }
        } else {
            e.mem.u8(entry + 0x1b)
        };
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_1b20, crate::havok::animation_tracks::write_quantized_bounds(e, crate::word_as(this), crate::word_as(u32::from(descriptor)), u32::from(wide), crate::word_as(frame + AVERAGE_SLOT), crate::word_as(frame + LOWEST_SLOT), crate::word_as(frame + HIGHEST_SLOT), crate::word_as(point_count.wrapping_sub(1)), crate::word_as(points)); words this, u32::from(descriptor), u32::from(wide), frame + AVERAGE_SLOT, frame + LOWEST_SLOT, frame + HIGHEST_SLOT, point_count.wrapping_sub(1), points);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1850,
        crate::havok::mesh_support::padding::pads_to_the_alignment(
            e,
            crate::word_as(4u32),
            crate::word_as(this + 0x74)
        )
    );
    release_array(e, knots, 4);
    release_array(e, points, 16);
}

fn compression_add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn compression_mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

fn compression_push_back_word(e: &mut Engine, array: u32, value: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & COMPRESSION_CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn copy_transform(e: &mut Engine, from: u32, to: u32) {
    for offset in [0, 0x10, 0x20] {
        copy_vec(e, from + offset, to + offset);
    }
}

pub(in crate::havok) fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let bits = load_bits(e, from);
    store_bits(e, to, bits);
}

pub(in crate::havok) fn cross(r: Vec4, v: Vec4) -> Vec4 {
    let minus = mul(shufps(v, v, 0xc9), shufps(r, r, 0xd2));
    let plus = mul(shufps(v, v, 0xd2), shufps(r, r, 0xc9));
    sub(plus, minus)
}

fn decompress_block(e: &mut Engine, table: u32, anim: u32, data: u32, count: u32, stream: u32) {
    let block_size = e.mem.u32(anim + 0x2c);
    let word = (u32::from(e.mem.u8(anim + 0x30)) << 8) | u32::from(e.mem.u8(anim + 0x31));
    let minimums = e.mem.u32(anim + 0x38).wrapping_add(data);
    let ranges = e.mem.u32(anim + 0x3c).wrapping_add(data);
    let widths = e.mem.u32(anim + 0x40).wrapping_add(data);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_00b0,
        crate::havok::animation_tracks::decompress(
            e,
            crate::word_as(table),
            crate::word_as(count),
            crate::word_as(block_size),
            crate::word_as(word),
            crate::word_as(minimums),
            crate::word_as(ranges),
            crate::word_as(widths),
            crate::word_as(stream)
        )
    );
}

pub(crate) fn profile_record_stamp(e: &mut Engine, label: u32) -> Option<u32> {
    let slot: u32 = e.global(DELTA_PROFILE_SLOT);
    let stream = e.call(DELTA_TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return None;
    }
    let stamp = time_stamp_low();
    e.mem.set_u32(cursor, label);
    e.mem.set_u32(cursor + 4, stamp);
    e.mem.set_u32(stream + 4, cursor + 12);
    Some(stamp)
}

#[allow(clippy::cast_possible_truncation)]
fn distance(a: f32, b: f32) -> f32 {
    ((f64::from(a) - f64::from(b)) as f32).abs()
}

fn dot3(a: Vec4, b: Vec4) -> f32 {
    pose_sum3(zip_with(a, b, |x, y| x * y))
}

pub(in crate::havok) fn element(base: u32, index: i32) -> u32 {
    base.wrapping_add((index as u32).wrapping_mul(0x30))
}

fn fetch_block(
    e: &mut Engine,
    anim: Ptr,
    holder: u32,
    frame: u32,
    floats: u32,
    count: u32,
    buffer: u32,
) -> u32 {
    if e.mem.u32(holder) != 0 {
        let cached = typed_call!(crate::havok::FAMILY, 0x00e3_4e80, crate::havok::animation_tracks::retrieve_from_cache_ov2(e, holder, anim, frame, floats); inline);
        if cached != 0 {
            return cached;
        }
    }
    typed_call!(crate::havok::FAMILY, 0x00e3_4d80, crate::havok::animation_tracks::decompress_block_to_cache_ov2(e, anim, frame, Ptr::new(buffer), count); inline);
    buffer
}

fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let mut result = f64::from(value as i32);
    if (value as i32) < 0 {
        result += f64::from(e.global::<f32>(UNSIGNED_BIAS));
    }
    result
}

fn fistp_truncate_low(value: f64) -> u32 {
    let [a, b, c, d, ..] = engine_core::x87::fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

fn fit_curve(e: &mut Engine, ctx: &TrackContext, lane: u32, degree: u32, tolerance: u32) {
    let frame = ctx.frame;
    let knots = e.mem.u32(frame + KNOT_ARRAYS + 12 * lane);
    let points = e.mem.u32(frame + POINT_ARRAYS + 12 * lane);
    let fitted_knots = e.mem.u32(frame + FITTED_KNOTS);
    let fitted_points = e.mem.u32(frame + FITTED_POINTS);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e5_8740,
        crate::havok::spline_fitting::spline_input::fit_points(
            e,
            crate::word_as(ctx.frames_in_block as u32),
            crate::word_as(knots),
            crate::word_as(points),
            crate::word_as(degree),
            crate::word_as(tolerance),
            crate::word_as(frame + KNOT_COUNT_SLOT),
            crate::word_as(fitted_knots),
            crate::word_as(frame + POINT_COUNT_SLOT),
            crate::word_as(fitted_points)
        )
    );
}

fn flag_address(e: &Engine, pose: u32, index: i32) -> u32 {
    e.mem
        .u32(pose + 0x1c)
        .wrapping_add((index as u32).wrapping_mul(4))
}

pub(crate) fn grow_array(e: &mut Engine, array: u32, wanted: i32, element: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let reserve = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(reserve),
                crate::word_as(element)
            )
        );
    }
}

fn header_bytes(e: &Engine, at: u32) -> [u8; 4] {
    [
        e.mem.u8(at),
        e.mem.u8(at.wrapping_add(1)),
        e.mem.u8(at.wrapping_add(2)),
        e.mem.u8(at.wrapping_add(3)),
    ]
}

#[allow(clippy::cast_possible_truncation)]
fn initialize_in_frame(
    e: &mut Engine,
    frame: u32,
    this: u32,
    source: u32,
    params: u32,
    settings: u32,
) {
    e.mem.set_u32(this + 8, 5);
    e.mem.set_u32(this + 0x80, 0);
    let block_frames = u32::from(e.mem.u16(settings));
    e.mem.set_u32(this + 0x30, block_frames);
    let record_offsets = e.mem.u8(settings + 2) != 0;
    let frames = e.vcall(source, 0x20, &args![]).u32() as i32;
    let steps = (block_frames as i32).wrapping_sub(1);
    let numerator = (block_frames as i32).wrapping_add(frames).wrapping_sub(3);
    if steps == 0 || (numerator == i32::MIN && steps == -1) {
        panic!("integer divide fault at 0x00e31d9b");
    }
    let mut blocks = numerator / steps;
    e.mem.set_u32(this + 0x28, frames as u32);
    if blocks < 1 {
        blocks = 1;
    }
    let duration = f64::from(e.mem.f32(this + 0xc));
    let frame_time = (x87_step(duration) / f64::from(frames.wrapping_sub(1))).value();
    let tracks = e.mem.u32(this + 0x10);
    let float_tracks = e.mem.u32(this + 0x14);
    e.mem.set_u32(this + 0x2c, blocks as u32);
    e.mem.set_u32(
        this + 0x34,
        float_tracks
            .wrapping_add(tracks.wrapping_mul(4))
            .wrapping_add(3)
            & 0xffff_fffc,
    );
    let block_time = (x87_step(f64::from(steps)) * frame_time).single();
    e.mem.set_f32(this + 0x38, block_time);
    e.mem
        .set_f32(this + 0x3c, (1.0f64 / f64::from(block_time)) as f32);
    e.mem.set_f32(this + 0x40, frame_time as f32);

    let mut frame_offset = 0i32;
    let mut block = 0i32;
    if blocks > 0 {
        loop {
            let used = e.mem.u32(this + 0x78);
            compression_push_back_word(e, this + 0x44, used);
            let remaining = (e.mem.u32(this + 0x28) as i32).wrapping_sub(frame_offset);
            let block_size = e.mem.u32(this + 0x30) as i32;
            let frames_in_block = if block_size < remaining {
                block_size
            } else {
                remaining
            };
            let last_frame = frames_in_block.wrapping_sub(1);
            let mut cursor = e.mem.u32(this + 0x78);
            let frame_count = e.mem.u32(this + 0x28).wrapping_sub(1) as i32;
            let step =
                (x87_step(f64::from(e.mem.f32(this + 0xc))) / f64::from(frame_count)).value();
            let header = e.mem.u32(this + 0x34);
            let ramp_end = (x87_step(step) * f64::from(last_frame)).single();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1800,
                crate::havok::mesh_support::padding::appends_zero_bytes(
                    e,
                    crate::word_as(header),
                    crate::word_as(this + 0x74)
                )
            );

            for kind in 0..2u32 {
                let count = e.mem.u32(this + if kind == 0 { 0x10 } else { 0x14 }) as i32;
                let lanes = if kind == 0 { 3u32 } else { 1 };
                if kind == 1 {
                    let offsets = e.mem.u32(this + 0x44);
                    let start = e
                        .mem
                        .u32(offsets.wrapping_add((block as u32).wrapping_mul(4)));
                    let value = e.mem.u32(this + 0x78).wrapping_sub(start);
                    compression_push_back_word(e, this + 0x50, value);
                }
                let mut track = 0i32;
                if count > 0 {
                    loop {
                        if record_offsets {
                            let offsets = e.mem.u32(this + 0x44);
                            let start = e
                                .mem
                                .u32(offsets.wrapping_add((block as u32).wrapping_mul(4)));
                            let value = e.mem.u32(this + 0x78).wrapping_sub(start);
                            compression_push_back_word(
                                e,
                                this + if kind == 0 { 0x5c } else { 0x68 },
                                value,
                            );
                        }
                        let indices = e.mem.u32(params + if kind == 0 { 0xc } else { 0x18 });
                        let index = e
                            .mem
                            .u32(indices.wrapping_add((track as u32).wrapping_mul(4)));
                        let entry = e
                            .mem
                            .u32(params)
                            .wrapping_add(index.wrapping_mul(7).wrapping_mul(4));
                        for lane in 0..3 {
                            init_array(e, frame + POINT_ARRAYS + 12 * lane);
                            init_array(e, frame + KNOT_ARRAYS + 12 * lane);
                        }
                        for lane in 0..lanes {
                            let points = frame + POINT_ARRAYS + 12 * lane;
                            reserve_for(e, points, frames_in_block, 16);
                            e.mem.set_u32(points + 4, frames_in_block as u32);
                            let knots = frame + KNOT_ARRAYS + 12 * lane;
                            reserve_for(e, knots, frames_in_block, 4);
                            e.mem.set_u32(knots + 4, frames_in_block as u32);
                            engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_1650, crate::havok::spline_and_track_analysis::hkasplinecompressedanimationctor_sdk::fills_the_ramp_between_start_and_end(e,crate::word_as(last_frame as u32),crate::word_as(knots),crate::word_as(0.0f32),crate::word_as(ramp_end)));
                        }
                        let mut degrees = [0u32; 3];
                        let mut tolerances = [0u32; 3];
                        if kind == 0 {
                            degrees[0] = u32::from(e.mem.u16(entry + 0x12));
                            tolerances[0] = quiet_word(e, entry + 4);
                            degrees[1] = u32::from(e.mem.u16(entry + 0x10));
                            tolerances[1] = quiet_word(e, entry);
                            tolerances[2] = quiet_word(e, entry + 8);
                            degrees[2] = u32::from(e.mem.u16(entry + 0x14));
                            let transforms = e.mem.u32(source + 0x28);
                            let track_count = e.mem.u32(this + 0x10);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00e3_10c0,
                                crate::havok::animation_tracks::copy_transform_track(
                                    e,
                                    crate::word_as(transforms),
                                    crate::word_as(track_count),
                                    crate::word_as(frames_in_block as u32),
                                    crate::word_as(frame_offset as u32),
                                    crate::word_as(track as u32),
                                    crate::word_as(frame + POINT_ARRAYS),
                                    crate::word_as(frame + POINT_ARRAYS + 12),
                                    crate::word_as(frame + POINT_ARRAYS + 24)
                                )
                            );
                        } else {
                            degrees[0] = u32::from(e.mem.u16(entry + 0x16));
                            tolerances[0] = quiet_word(e, entry + 0xc);
                            let values = e.mem.u32(source + 0x34);
                            let track_count = e.mem.u32(this + 0x14);
                            engine_core::typed_call!(
                                crate::havok::FAMILY,
                                0x00e3_1180,
                                crate::havok::animation_tracks::copy_float_track(
                                    e,
                                    crate::word_as(values),
                                    crate::word_as(track_count),
                                    crate::word_as(frames_in_block as u32),
                                    crate::word_as(frame_offset as u32),
                                    crate::word_as(track as u32),
                                    crate::word_as(frame + POINT_ARRAYS)
                                )
                            );
                        }
                        let ctx = TrackContext {
                            frame,
                            this,
                            entry,
                            kind,
                            frames_in_block,
                        };
                        for lane in 0..lanes {
                            compress_lane(e, &ctx, lane, &degrees, &tolerances, &mut cursor);
                        }
                        for lane in (0..3).rev() {
                            release_array(e, frame + KNOT_ARRAYS + 12 * lane, 4);
                        }
                        for lane in (0..3).rev() {
                            release_array(e, frame + POINT_ARRAYS + 12 * lane, 16);
                        }
                        track = track.wrapping_add(1);
                        if track >= count {
                            break;
                        }
                    }
                }
            }
            frame_offset = frame_offset.wrapping_add(frames_in_block).wrapping_sub(1);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1850,
                crate::havok::mesh_support::padding::pads_to_the_alignment(
                    e,
                    crate::word_as(0x10u32),
                    crate::word_as(this + 0x74)
                )
            );
            block = block.wrapping_add(1);
            if block >= e.mem.u32(this + 0x2c) as i32 {
                break;
            }
        }
    }
    report_compression(e, frame, this, source);
}

fn inverse_compose(e: &mut Engine, a: u32, b: u32, out: u32) {
    let bias = load4(e, ROTATION_BIAS);
    let translation = load4(e, a);
    let rotation = load4(e, a + 0x10);
    let scale = load4(e, a + 0x20);
    let forward = sub(
        mul(
            shufps(translation, translation, 0xc9),
            shufps(rotation, rotation, 0xd2),
        ),
        mul(
            shufps(translation, translation, 0xd2),
            shufps(rotation, rotation, 0xc9),
        ),
    );
    let moved = rotate_twice(forward, translation, rotation, bias);
    let negated = xor_bits(moved, load_bits(e, SIGN_MASK));
    let conjugate = xor_bits(load4(e, a + 0x10), load_bits(e, CONJUGATE_MASK));
    let ones = load4(e, ONES);
    let reciprocal_input = shufps(scale, unpckhps(scale, ones), 0xc4);
    let inverse_scale = and_bits(
        reciprocal_input.map(pose_refined_reciprocal),
        load_bits(e, XYZ_MASK),
    );
    let b_translation = load4(e, b);
    let backward = rotate_twice(
        cross(conjugate, b_translation),
        b_translation,
        conjugate,
        bias,
    );
    store4(e, out, add(backward, negated));
    e.with_stack(0x10, |e, copy| {
        store4(e, copy.addr(), conjugate);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                crate::word_as(out + 0x10),
                crate::word_as(copy.addr()),
                crate::word_as(b + 0x10)
            )
        );
    });
    let b_scale = load4(e, b + 0x20);
    store4(e, out + 0x20, mul(b_scale, inverse_scale));
}

#[allow(clippy::cast_possible_truncation)]
fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| e.mem.u32(addr + 4 * lane as u32))
}

fn local_array_init(e: &mut Engine, array: u32, count: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let cursor = e.mem.u32(router);
    let block = count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, block.wrapping_add(cursor));
    e.mem.set_u32(array, cursor);
    e.mem.set_u32(array + 8, count | EMPTY_CAPACITY);
    e.mem.set_u32(array + 0xc, cursor);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8) & DELTA_CAPACITY_MASK;
    if (capacity as i32) < (count as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if (count as i32) < (doubled as i32) {
            doubled
        } else {
            count
        };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(wanted),
                crate::word_as(4u32)
            )
        );
    }
    e.mem.set_u32(array + 4, count);
}

fn local_array_release(e: &mut Engine, array: u32, reset_after: bool) {
    let local = e.mem.u32(array + 0xc);
    if local == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, local);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & DELTA_CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if reset_after {
        e.mem.set_u32(array, 0);
        e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    }
}

fn locate_block(e: &mut Engine, this: u32, time: f32, slots: u32) {
    let (block_at, fraction_at, key_at, delta_at) = (slots, slots + 4, slots + 8, slots + 12);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_f7c0,
        crate::havok::animation_tracks::hka_animation_get_frame_and_delta(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet(time)),
            crate::word_as(block_at),
            crate::word_as(delta_at)
        )
    );
    let frame = e.mem.u32(block_at);
    let delta = x87_quiet(e.mem.f32(delta_at));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_4720,
        crate::havok::animation_tracks::hka_spline_compressed_animation_get_block_and_time(
            e,
            crate::word_as(this),
            crate::word_as(frame),
            crate::word_as(delta),
            crate::word_as(block_at),
            crate::word_as(fraction_at),
            crate::word_as(key_at)
        )
    );
}

pub(in crate::havok) fn log_message(e: &mut Engine, buffer: u32, source: u32, line: u32) {
    let logger = e.mem.u32(LOGGER);
    e.vcall(
        logger,
        0xc,
        &args![0u32, 0xffff_ffffu32, buffer, source, line],
    );
}

fn mark_later_bones(e: &mut Engine, pose: u32, bone: i32) {
    let count = bone_count(e, pose);
    set_flags(e, pose, bone, 4);
    let mut index = bone.wrapping_add(1);
    while index < count {
        let parent = pose_parent_word(e, pose, index);
        if parent != 0xffff && e.mem.u8(flag_address(e, pose, i32::from(parent as i16))) & 4 != 0 {
            if e.mem.u8(flag_address(e, pose, index)) & 1 != 0 {
                update_local(e, pose, index, parent);
            }
            set_flags(e, pose, index, 4);
            e.mem.set_u8(pose + 0x28, 0);
        }
        index += 1;
    }
    let mut index = bone.wrapping_add(1);
    while index < count {
        let at = flag_address(e, pose, index);
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        index += 1;
    }
}

fn maxps(dst: f32, src: f32) -> f32 {
    if dst > src {
        dst
    } else {
        src
    }
}

fn minps(dst: f32, src: f32) -> f32 {
    if dst < src {
        dst
    } else {
        src
    }
}

fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

pub(in crate::havok) fn normalising_scale(sum: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}

fn parent_word(e: &Engine, skeleton: u32, index: i32) -> u16 {
    let parents = e.mem.u32(skeleton + SKELETON_PARENTS);
    e.mem
        .u16(parents.wrapping_add((index as u32).wrapping_mul(2)))
}

fn pose_parent_word(e: &Engine, pose: u32, index: i32) -> u16 {
    let parents = e.mem.u32(e.mem.u32(pose) + 0xc);
    e.mem
        .u16(parents.wrapping_add((index as u32).wrapping_mul(2)))
}

fn pose_refined_reciprocal(x: f32) -> f32 {
    let r = rcp(x);
    (r + r) - (r * x) * r
}

fn pose_splat(x: f32) -> Vec4 {
    [x; 4]
}

fn pose_sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn pose_unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

fn profile_record_pair(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(DELTA_PROFILE_SLOT);
    let stream = e.call(DELTA_TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor >= e.mem.u32(stream + 0xc) {
        return;
    }
    e.mem.set_u32(cursor, first);
    e.mem.set_u32(cursor + 0xc, second);
    e.mem.set_u32(cursor + 4, time_stamp_low());
    e.mem.set_u32(stream + 4, cursor + 0x10);
}

fn push_back_byte(e: &mut Engine, array: u32, value: u8) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & COMPRESSION_CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(1u32)
            )
        );
    }
    let at = e.mem.u32(array + 4).wrapping_add(e.mem.u32(array));
    e.mem.set_u8(at, value);
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn push_back_word(e: &mut Engine, array: u32, value: u16) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(2u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u16(data.wrapping_add(size.wrapping_mul(2)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn quiet_word(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

#[allow(clippy::cast_possible_truncation)]
fn read_vector_track(
    e: &mut Engine,
    this: u32,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
    defaults_at: u32,
) {
    if mask as u8 == 0 {
        copy_vector(e, defaults_at, out);
    } else {
        let scale = x87_quiet(e.mem.f32(this + 0x40));
        e.with_stack(0x10, |e, copy| {
            let copy = copy.addr();
            copy_vector(e, defaults_at, copy);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_3a30,
                crate::havok::animation_tracks::fill_static_lanes(
                    e,
                    crate::word_as(cursor),
                    crate::word_as(key),
                    crate::word_as(scale),
                    crate::word_as(x87_quiet(time)),
                    crate::word_as(mask),
                    crate::word_as(kind),
                    crate::word_as(copy),
                    crate::word_as(out)
                )
            );
        });
    }
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, align_four(at));
}

#[allow(clippy::cast_possible_truncation)]
fn recompose_description(e: &mut Engine, input: &RecomposeInput) -> u32 {
    let description = e.mem.alloc(0x20);
    let words = [
        input.transforms,
        input.floats,
        input.track_data,
        input
            .track_data
            .wrapping_add(input.own_transforms.wrapping_mul(2)),
        input.static_floats,
        input
            .static_floats
            .wrapping_add(input.static_range.wrapping_mul(4)),
        input.dynamic,
        input
            .dynamic
            .wrapping_add(input.dynamic_range.wrapping_mul(4)),
    ];
    for (index, word) in words.into_iter().enumerate() {
        e.mem.set_u32(description + 4 * index as u32, word);
    }
    description
}

fn recount_floats(
    e: &mut Engine,
    track_data: u32,
    own_transforms: u32,
    transforms: u32,
    floats: u32,
) -> u32 {
    let stats = e.mem.alloc(0x38);
    let end = track_data.wrapping_add(own_transforms.wrapping_mul(2));
    let total = if floats == 0 {
        engine_core::typed_call!(
            super::FAMILY,
            0x00e4_e610,
            super::vehicle_meshes::calc_dynamic_stats(e, track_data, end, transforms, 0, stats)
        );
        e.mem
            .u32(stats + 0x24)
            .wrapping_add(e.mem.u32(stats + 0x20))
            .wrapping_add(e.mem.u32(stats + 0x1c))
    } else {
        engine_core::typed_call!(
            super::FAMILY,
            0x00e4_e610,
            super::vehicle_meshes::calc_dynamic_stats(
                e,
                track_data,
                end,
                own_transforms,
                floats,
                stats
            )
        );
        e.mem
            .u32(stats + 0x28)
            .wrapping_add(e.mem.u32(stats + 0x24))
            .wrapping_add(e.mem.u32(stats + 0x20))
            .wrapping_add(e.mem.u32(stats + 0x1c))
    };
    e.mem.free(stats);
    total
}

fn release(e: &mut Engine, start: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, start);
}

fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & COMPRESSION_CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}

#[allow(clippy::cast_possible_truncation)]
fn report_compression(e: &mut Engine, frame: u32, this: u32, source: u32) {
    let stream = frame + STREAM;
    let buffer = frame + MESSAGE_BUFFER;
    let logger = e.mem.u32(LOGGER);
    e.vcall(logger, 0x1c, &args![LOG_CATEGORY_ID, TEXT_COMPRESSION]);

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            crate::word_as(MESSAGE_SIZE)
        )
    );
    let blocks = e.mem.u32(this + 0x2c);
    let text = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(stream),
            crate::word_as(TEXT_BLOCKS)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0280,
        crate::havok::display_streams::insert_signed_word(
            e,
            crate::word_as(text),
            crate::word_as(blocks)
        )
    );
    log_message(e, buffer, TEXT_SOURCE_PATH, 0x16e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            crate::word_as(MESSAGE_SIZE)
        )
    );
    let largest = e.vcall(this, SLOT_LARGEST_BLOCK, &args![]).u32();
    let text = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(stream),
            crate::word_as(TEXT_LARGEST)
        )
    )
    .addr();
    let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0280,
        crate::havok::display_streams::insert_signed_word(
            e,
            crate::word_as(text),
            crate::word_as(largest)
        )
    ))
    .u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(text),
            crate::word_as(TEXT_BYTES)
        )
    );
    log_message(e, buffer, TEXT_SOURCE_PATH, 0x16f);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );

    let original = e
        .mem
        .u32(source + 0x2c)
        .wrapping_mul(16)
        .wrapping_add(e.mem.u32(source + 0x38))
        .wrapping_mul(4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            crate::word_as(MESSAGE_SIZE)
        )
    );
    let compressed = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3330,
        crate::havok::methods::hkasplinecompressedanimation_get_offset(e, crate::word_as(this))
    );
    let text = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(stream),
            crate::word_as(TEXT_ORIGINAL)
        )
    )
    .addr();
    let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_02d0,
        crate::havok::display_streams::insert_unsigned_word(
            e,
            crate::word_as(text),
            crate::word_as(original)
        )
    ))
    .u32();
    let text = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(text),
            crate::word_as(TEXT_COMPRESSED)
        )
    )
    .addr();
    let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0280,
        crate::havok::display_streams::insert_signed_word(
            e,
            crate::word_as(text),
            crate::word_as(compressed)
        )
    ))
    .u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(text),
            crate::word_as(TEXT_BYTES)
        )
    );
    log_message(e, buffer, TEXT_SOURCE_PATH, 0x174);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );

    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1600,
        crate::havok::methods::hk_err_stream_construct(
            e,
            crate::word_as(stream),
            crate::word_as(buffer),
            crate::word_as(MESSAGE_SIZE)
        )
    );
    let mut numerator = f64::from(original as i32);
    if (original as i32) < 0 {
        numerator += f64::from(e.mem.f32(TWO_POW_32_F32));
    }
    let numerator = numerator as f32;
    let compressed = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3330,
        crate::havok::methods::hkasplinecompressedanimation_get_offset(e, crate::word_as(this))
    );
    let ratio = (f64::from(numerator) / f64::from(compressed as i32)) as f32;
    let text = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(stream),
            crate::word_as(TEXT_RATIO)
        )
    )
    .addr();
    let text = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_0320,
        crate::havok::display_streams::insert_float(
            e,
            crate::word_as(text),
            crate::word_as(x87_quiet(ratio))
        )
    ))
    .u32();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_01c0,
        crate::havok::operations::hkostream_query_offset(
            e,
            crate::word_as(text),
            crate::word_as(TEXT_RATIO_END)
        )
    );
    log_message(e, buffer, TEXT_SOURCE_PATH, 0x175);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
    );

    let logger = e.mem.u32(LOGGER);
    e.vcall(logger, 0x20, &args![]);
}

fn reserve(e: &mut Engine, bytes: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let start = e.mem.u32(router);
    e.mem.set_u32(
        router,
        start.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    start
}

fn reserve_for(e: &mut Engine, array: u32, wanted: i32, element_size: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & COMPRESSION_CAPACITY_MASK) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_add(capacity);
        let target = if wanted < doubled { doubled } else { wanted };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(target as u32),
                crate::word_as(element_size)
            )
        );
    }
}

pub(in crate::havok) fn rotate_and_move(e: &Engine, q: Vec4, v: Vec4, t: Vec4) -> Vec4 {
    let half = rotate_half(e, q, v);
    add4(add4(half, half), t)
}

fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = pose_splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load4(e, NEG_HALF_LANES)), v);
    let along = mul4(pose_splat(dot), q);
    add4(scaled, add4(half, along))
}

fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}

fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}

fn rotate_twice(cross_term: Vec4, v: Vec4, q: Vec4, bias: Vec4) -> Vec4 {
    let dot = sum3(mul(q, v));
    let w = splat(q, 3);
    let weighted = add(mul(w, w), bias);
    let r = add(mul(cross_term, w), add(mul(weighted, v), mul([dot; 4], q)));
    add(r, r)
}

fn sample_float_track(
    e: &mut Engine,
    this: u32,
    fraction: f32,
    key: u32,
    byte: u8,
    cursor_at: u32,
    out: u32,
) {
    engine_core::typed_call!(
        super::FAMILY,
        0x00e3_3f10,
        super::vehicle_meshes::hkasplinecompressedanimation_update_static_or_animated(
            e,
            Ptr::new(this),
            fraction,
            key,
            u32::from(byte & 0xf9),
            u32::from((byte >> 1) & 3),
            cursor_at,
            out
        )
    );
}

fn sample_transform_track(
    e: &mut Engine,
    this: u32,
    fraction: f32,
    key: u32,
    header: [u8; 4],
    cursor_at: u32,
    out: u32,
) {
    let [kinds, translation_mask, rotation_mask, scale_mask] = header;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3e10,
        crate::havok::animation_tracks::sample_translation(
            e,
            crate::word_as(this),
            crate::word_as(fraction),
            crate::word_as(key),
            u32::from(translation_mask),
            u32::from(kinds & 3),
            crate::word_as(cursor_at),
            crate::word_as(out)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3dc0,
        crate::havok::components::hka_spline_compressed_animation_read_nurbs_quaternion(
            e,
            crate::word_as(this),
            crate::word_as(fraction),
            crate::word_as(key),
            u32::from(rotation_mask),
            u32::from((kinds >> 2) & 0xf),
            crate::word_as(cursor_at),
            crate::word_as(out + 0x10)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_3e90,
        crate::havok::animation_tracks::hka_spline_compressed_animation_sample_scale(
            e,
            crate::word_as(this),
            crate::word_as(fraction),
            crate::word_as(key),
            u32::from(scale_mask),
            u32::from(kinds >> 6),
            crate::word_as(cursor_at),
            crate::word_as(out + 0x20)
        )
    );
}

fn set_flags(e: &mut Engine, pose: u32, index: i32, bits: u32) {
    let at = flag_address(e, pose, index);
    let word = e.mem.u32(at);
    e.mem.set_u32(at, word | bits);
}

fn sign_extend(value: u16) -> i32 {
    i32::from(value as i16)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}

fn spline_add(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn spline_mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}

#[allow(clippy::cast_possible_truncation)]
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(addr + 4 * lane as u32, value);
    }
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}

use crate::havok::maths::sum3;

fn sum4(v: Vec4) -> f32 {
    (v[3] + v[1]) + (v[2] + v[0])
}

fn swap_dword_through_x87(e: &mut Engine, at: u32) {
    let loaded = x87_quiet_bits(e.mem.u32(at));
    e.mem.set_u32(at, x87_quiet_bits(loaded.swap_bytes()));
}

fn swap_float_word(e: &mut Engine, address: u32) {
    let word = x87_quiet_bits(e.mem.u32(address));
    e.mem.set_u32(address, x87_quiet_bits(word.swap_bytes()));
}

pub(in crate::havok) fn table_word(e: &Engine, table: u32, index: u32) -> u32 {
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

fn take_fit_counts(e: &mut Engine, frame: u32) -> i32 {
    let knot_count = e.mem.u32(frame + KNOT_COUNT_SLOT) as i32;
    reserve_for(e, frame + FITTED_KNOTS, knot_count, 4);
    e.mem.set_u32(frame + FITTED_KNOTS + 4, knot_count as u32);
    let point_count = e.mem.u32(frame + POINT_COUNT_SLOT) as i32;
    reserve_for(e, frame + FITTED_POINTS, point_count, 16);
    e.mem.set_u32(frame + FITTED_POINTS + 4, point_count as u32);
    point_count
}

fn transform_at(base: u32, index: i32) -> u32 {
    base.wrapping_add(index.wrapping_mul(TRANSFORM_SIZE) as u32)
}

fn truncate_to_int(value: f64) -> u32 {
    u32::from_le_bytes(engine_core::x87::fistp_chop(value).to_le_bytes())
}

fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}

fn update_local(e: &mut Engine, pose: u32, index: i32, parent: u16) {
    let model = e.mem.u32(pose + 0x10);
    if parent == 0xffff {
        let local = element(e.mem.u32(pose + 4), index);
        copy_transform(e, element(model, index), local);
    } else {
        let parent = i32::from(parent as i16);
        let parent_block = if e.mem.u8(flag_address(e, pose, parent)) & 2 == 0 {
            element(model, parent)
        } else {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_a180,
                crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                    e,
                    crate::word_as(pose),
                    crate::word_as(parent)
                )
            )
        };
        let parent_translation = load4(e, parent_block);
        let raw_rotation = load4(e, parent_block + 0x10);

        let w = [raw_rotation[3]; 4];
        let cross = sub4(
            mul4(
                shufps(parent_translation, parent_translation, 0xc9),
                shufps(raw_rotation, raw_rotation, 0xd2),
            ),
            mul4(
                shufps(parent_translation, parent_translation, 0xd2),
                shufps(raw_rotation, raw_rotation, 0xc9),
            ),
        );
        let dot = dot3(parent_translation, raw_rotation);
        let half = add4(
            mul4(cross, w),
            add4(
                mul4(
                    add4(mul4(w, w), load4(e, NEG_HALF_LANES)),
                    parent_translation,
                ),
                mul4([dot; 4], raw_rotation),
            ),
        );
        let negated = xor_bits(add4(half, half), load_bits(e, SIGN_BITS));
        let inverse_rotation = xor_bits(raw_rotation, load_bits(e, SIGN_BITS_XYZ));
        let scale = load4(e, parent_block + 0x20);
        let ones = load4(e, ONE_LANES);
        let lanes = shufps(scale, pose_unpckhps(scale, ones), 0xc4);
        let mask = load_bits(e, MASK_XYZ);
        let inverse_scale: Vec4 = std::array::from_fn(|lane| {
            f32::from_bits(pose_refined_reciprocal(lanes[lane]).to_bits() & mask[lane])
        });
        let own = element(model, index);
        let local = element(e.mem.u32(pose + 4), index);
        let half = rotate_half(e, inverse_rotation, load4(e, own));
        e.with_stack(0x10, |e, spill| {
            store4(e, spill.addr(), inverse_rotation);
            store4(e, local, add4(add4(half, half), negated));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c6_6320,
                crate::havok::maths::quaternion_set_mul(
                    e,
                    crate::word_as(local + 0x10),
                    crate::word_as(spill.addr()),
                    crate::word_as(own + 0x10)
                )
            );
        });
        let scaled = mul4(load4(e, own + 0x20), inverse_scale);
        store4(e, local + 0x20, scaled);
    }
    clear_flags(e, pose, index, 0xffff_fffe);
}

pub(in crate::havok) fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}

// Typed from 00cd9f10
pub fn set_local_pose(e: &mut Engine, this: Ptr, source: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let from = e.mem.u32(source.addr());
    let local = e.mem.u32(pose + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(local),
            crate::word_as(from),
            crate::word_as((count as u32).wrapping_mul(0x30))
        )
    );
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 1);
    e.mem.set_u8(pose + 0x28, 0);
}

// Typed from 00cd9f60
pub fn set_model_pose(e: &mut Engine, this: Ptr, source: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let from = e.mem.u32(source.addr());
    let model = e.mem.u32(pose + 0x10);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(model),
            crate::word_as(from),
            crate::word_as((count as u32).wrapping_mul(0x30))
        )
    );
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 1);
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u8(pose + 0x28, 1);
}

// Typed from 00cd9fb0
pub fn local_transform(e: &mut Engine, this: Ptr) -> u32 {
    let pose = this.addr();
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 1);
    pose + 4
}

// Typed from 00cda110
pub fn hka_pose_set_to_reference_pose(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    let skeleton = e.mem.u32(pose);
    let count = e.mem.u32(skeleton + 0x1c);
    let reference = e.mem.u32(skeleton + 0x24);
    let local = e.mem.u32(pose + 4);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(local),
            crate::word_as(reference),
            crate::word_as(count.wrapping_mul(0x30))
        )
    );
    let mut index = 0;
    while index < bone_count(e, pose) {
        let at = flag_address(e, pose, index);
        e.mem.set_u32(at, 2);
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 1);
    let slots = e.mem.u32(skeleton + 0x34) as i32;
    if slots > 0 {
        let floats = e.mem.u32(pose + 0x2c);
        let mut index = 0;
        while index < e.mem.u32(skeleton + 0x34) as i32 {
            e.mem.set_f32(floats.wrapping_add(4 * index as u32), 0.0);
            index += 1;
        }
    }
}

// Typed from 00cda180
pub fn hka_pose_calculate_bone_model_space(e: &mut Engine, this: Ptr, bone: i32) -> u32 {
    let pose = this.addr();
    let mut index = bone;
    while e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
        let parent = pose_parent_word(e, pose, index);
        if parent == 0xffff {
            let local = element(e.mem.u32(pose + 4), index);
            let model = element(e.mem.u32(pose + 0x10), index);
            copy_transform(e, local, model);
            clear_flags(e, pose, index, 0xffff_fffd);
            break;
        }
        set_flags(e, pose, index, 8);
        index = i32::from(parent as i16);
    }
    index = index.wrapping_add(1);
    while index <= bone {
        if e.mem.u8(flag_address(e, pose, index)) & 8 != 0 {
            let parent = i32::from(pose_parent_word(e, pose, index) as i16);
            compose_model(e, pose, index, parent);
            clear_flags(e, pose, index, 0xffff_fff5);
        }
        index += 1;
    }
    element(e.mem.u32(pose + 0x10), bone)
}

// Typed from 00cda340
pub fn hka_pose_sync_model_space(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    if e.mem.u8(pose + 0x28) != 0 {
        return;
    }
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        if e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
            let parent = pose_parent_word(e, pose, index);
            if parent == 0xffff {
                let local = element(e.mem.u32(pose + 4), index);
                let model = element(e.mem.u32(pose + 0x10), index);
                copy_transform(e, local, model);
            } else {
                compose_model(e, pose, index, i32::from(parent as i16));
            }
            clear_flags(e, pose, index, 0xffff_fffd);
        }
        index += 1;
    }
    e.mem.set_u8(pose + 0x28, 1);
}

// Typed from 00cda4c0
pub fn restore_reference_translations(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_a340,
        crate::havok::animation_tracks::hka_pose_sync_model_space(e, crate::word_as(this))
    );
    let mut index = 0;
    while index < count {
        let skeleton = e.mem.u32(pose);
        let records = e.mem.u32(skeleton + 0x18);
        let marked = e
            .mem
            .u8(records.wrapping_add((index as u32).wrapping_mul(8)) + 4)
            != 0;
        let parent = pose_parent_word(e, pose, index);
        if marked {
            let reference = element(e.mem.u32(skeleton + 0x24), index);
            let model = e.mem.u32(pose + 0x10);
            let own = element(model, index);
            if parent == 0xffff {
                copy_vec(e, reference, own);
            } else {
                let parent_block = element(model, i32::from(parent as i16));
                let half = rotate_half(e, load4(e, parent_block + 0x10), load4(e, reference));
                store4(e, own, add4(half, half));
                let moved = add4(load4(e, parent_block), load4(e, own));
                store4(e, own, moved);
            }
            set_flags(e, pose, index, 1);
            set_flags(e, pose, index, 4);
        } else if parent != 0xffff
            && e.mem.u8(flag_address(e, pose, i32::from(parent as i16))) & 4 != 0
        {
            set_flags(e, pose, index, 1);
        }
        index += 1;
    }
    let flag_count = e.mem.u32(pose + 0x20) as i32;
    let mut index = 0;
    while index < flag_count {
        clear_flags(e, pose, index, 0xffff_ffe3);
        index += 1;
    }
}

// Typed from 00cda610
pub fn pose_bounds(e: &mut Engine, this: Ptr, out: Ptr) {
    let pose = this.addr();
    let out = out.addr();
    let minimum = e.mem.f32(BOX_MINIMUM_START);
    store4(e, out, [minimum; 4]);
    let maximum = e.mem.f32(BOX_MAXIMUM_START);
    store4(e, out + 0x10, [maximum; 4]);
    let count = bone_count(e, pose);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_a340,
        crate::havok::animation_tracks::hka_pose_sync_model_space(e, crate::word_as(this))
    );
    let mut index = 0;
    while index < count {
        let translation = load4(e, element(e.mem.u32(pose + 0x10), index));
        let lowest = load4(e, out);
        let folded: Vec4 = std::array::from_fn(|lane| minps(lowest[lane], translation[lane]));
        store4(e, out, folded);
        let highest = load4(e, out + 0x10);
        let translation = load4(e, element(e.mem.u32(pose + 0x10), index));
        let folded: Vec4 = std::array::from_fn(|lane| maxps(highest[lane], translation[lane]));
        store4(e, out + 0x10, folded);
        index += 1;
    }
}

// Typed from 00cda690
pub fn hka_pose_sync_local_space(e: &mut Engine, this: Ptr) {
    let pose = this.addr();
    if e.mem.u8(pose + 0x29) != 0 {
        return;
    }
    let count = bone_count(e, pose);
    let mut index = 0;
    while index < count {
        if e.mem.u8(flag_address(e, pose, index)) & 1 != 0 {
            let parent = pose_parent_word(e, pose, index);
            update_local(e, pose, index, parent);
        }
        index += 1;
    }
    e.mem.set_u8(pose + 0x29, 1);
}

// Typed from 00cda8e0
pub fn hka_pose_access_bone_local_space(e: &mut Engine, this: Ptr, bone: i32) -> u32 {
    let pose = this.addr();
    mark_later_bones(e, pose, bone);
    if e.mem.u8(flag_address(e, pose, bone)) & 1 != 0 {
        let parent = pose_parent_word(e, pose, bone);
        update_local(e, pose, bone, parent);
    }
    let at = flag_address(e, pose, bone);
    e.mem.set_u32(at, 2);
    e.mem.set_u8(pose + 0x28, 0);
    element(e.mem.u32(pose + 4), bone)
}

// Typed from 00cdad80
pub fn synchronize_local_pose(e: &mut Engine, this: Ptr, bone: i32, keep_children: u32) -> u32 {
    let pose = this.addr();
    if keep_children == 0 {
        let count = bone_count(e, pose);
        let mut index = bone.wrapping_add(1);
        while index < count {
            if i32::from(pose_parent_word(e, pose, index) as i16) == bone {
                if e.mem.u8(flag_address(e, pose, index)) & 2 != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cd_a180,
                        crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                            e,
                            crate::word_as(this),
                            crate::word_as(index)
                        )
                    );
                }
                let at = flag_address(e, pose, index);
                e.mem.set_u32(at, 1);
                e.mem.set_u8(pose + 0x29, 0);
            }
            index += 1;
        }
    } else {
        mark_later_bones(e, pose, bone);
    }
    if e.mem.u8(flag_address(e, pose, bone)) & 2 != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_a180,
            crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(
                e,
                crate::word_as(this),
                crate::word_as(bone)
            )
        );
    }
    let at = flag_address(e, pose, bone);
    e.mem.set_u32(at, 1);
    e.mem.set_u8(pose + 0x29, 0);
    element(e.mem.u32(pose + 0x10), bone)
}

// Typed from 00cdb150
pub fn resize_pose(e: &mut Engine, this: Ptr, mode: u32, _unused_2: u32, source: Ptr) {
    let pose = this.addr();
    let count = bone_count(e, pose);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count as u32);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count as u32);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count as u32);
    if mode == 1 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_9f10,
            crate::havok::animation_tracks::set_local_pose(
                e,
                crate::word_as(this),
                crate::word_as(source)
            )
        );
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_9f60,
            crate::havok::animation_tracks::set_model_pose(
                e,
                crate::word_as(this),
                crate::word_as(source)
            )
        );
    }
    let slots = pose + 0x2c;
    let rounded = (e.mem.u32(e.mem.u32(pose) + 0x34) as i32).wrapping_add(3) & !3;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    if ((e.mem.u32(slots + 8) & CAPACITY_MASK) as i32) < rounded {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(slots),
                crate::word_as(rounded),
                crate::word_as(4u32)
            )
        );
    }
    let wanted = e.mem.u32(e.mem.u32(pose) + 0x34) as i32;
    grow_array(e, slots, wanted, 4);
    let size = e.mem.u32(slots + 4) as i32;
    let data = e.mem.u32(slots);
    let mut at = data.wrapping_add((size as u32).wrapping_mul(4));
    if wanted.wrapping_sub(size) > 0 {
        for _ in 0..wanted.wrapping_sub(size) {
            e.mem.set_u32(at, 0);
            at = at.wrapping_add(4);
        }
    }
    e.mem.set_u32(slots + 4, wanted as u32);
}

// Typed from 00cdd390
pub fn hka_skeleton_utils_find_bone_with_name(
    e: &mut Engine,
    skeleton: Ptr,
    name: u32,
    compare: u32,
) -> u32 {
    let skeleton = skeleton.addr();
    let compare = if compare == 0 {
        STRING_COMPARE
    } else {
        compare
    };
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    let mut index: u16 = 0;
    if count <= 0 {
        return u32::MAX;
    }
    loop {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let bone_name = e
            .mem
            .u32(bones.wrapping_add((sign_extend(index) as u32).wrapping_mul(8)))
            & 0xffff_fffe;
        if e.call(compare, &args![name, bone_name]).u32() == 0 {
            return u32::from(index);
        }
        index = index.wrapping_add(1);
        if sign_extend(index) >= count {
            return u32::MAX;
        }
    }
}

// Typed from 00cdd410
pub fn flag_descendants(e: &mut Engine, skeleton: Ptr, count: i32, buffer: u32, last: u8) {
    let skeleton = skeleton.addr();
    if count > 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(buffer), 0u32, crate::word_as(count))
        );
    }
    let first = count.wrapping_add(1);
    let marker = buffer.wrapping_add(count as u32);
    e.mem.set_u8(marker, 1);
    let mut bone = first;
    while bone < e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
        let parent = parent_word(e, skeleton, bone);
        let marked =
            parent as i16 >= 0 && e.mem.u8(buffer.wrapping_add(sign_extend(parent) as u32)) != 0;
        e.mem
            .set_u8(buffer.wrapping_add(bone as u32), u8::from(marked));
        bone += 1;
    }
    e.mem.set_u8(marker, last);
}

// Typed from 00cdd600
pub fn accumulated_scale(e: &mut Engine, skeleton: Ptr, transforms: u32, index: i32, out: u32) {
    let skeleton = skeleton.addr();
    let mut product = load4(e, ONES);
    let mut index = index;
    if index != -1 {
        let parents = e.mem.u32(skeleton + SKELETON_PARENTS);
        loop {
            let scale = load4(e, transform_at(transforms, index).wrapping_add(0x20));
            product = mul(scale, product);
            index = sign_extend(
                e.mem
                    .u16(parents.wrapping_add((index as u32).wrapping_mul(2))),
            );
            if index == -1 {
                break;
            }
        }
    }
    store4(e, out, product);
}

// Typed from 00cdd660
#[allow(clippy::cast_possible_truncation)]
pub fn normalize_rotations(e: &mut Engine, transforms: u32, count: i32) {
    let groups = (count.wrapping_add((count >> 31) & 3) >> 2) as u32;
    let mut cursor = transforms;
    for _ in 0..groups {
        let quaternions: [Vec4; 4] =
            std::array::from_fn(|k| load4(e, cursor.wrapping_add(0x10 + 0x30 * k as u32)));
        let squares = quaternions.map(|q| sum4(mul(q, q)));
        let estimates = squares.map(rsqrt_estimate);
        let three = load4(e, THREE_VECTOR);
        let half = load4(e, HALF_VECTOR);
        let scales: Vec4 = std::array::from_fn(|k| {
            let r = estimates[k];
            (three[k] - (r * squares[k]) * r) * (half[k] * r)
        });
        for (k, quaternion) in quaternions.into_iter().enumerate() {
            let at = cursor.wrapping_add(0x10 + 0x30 * k as u32);
            store4(e, at, mul([scales[k]; 4], quaternion));
        }
        cursor = cursor.wrapping_add(0xc0);
    }
    let mut tail = (count as u32 & 0x8000_0003) as i32;
    if tail < 0 {
        tail = (tail.wrapping_sub(1) | -4).wrapping_add(1);
    }
    if tail != 0 {
        let zero = e.mem.f32(ZERO_F32);
        let three = e.mem.f32(THREE_F32);
        let half = e.mem.f32(HALF_F32);
        let mut at = cursor.wrapping_add(0x10);
        for _ in 0..tail as u32 {
            let quaternion = load4(e, at);
            let scale = normalising_scale(sum4(mul(quaternion, quaternion)), zero, half, three);
            store4(e, at, mul([scale; 4], quaternion));
            at = at.wrapping_add(0x30);
        }
    }
}

// Typed from 00cddad0
pub fn hka_skeleton_utils_transform_local_pose_to_world_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    root: u32,
    local: u32,
    out: u32,
) {
    for i in 0..count {
        let parent_index = sign_extend(e.mem.u16(parents.wrapping_add((i as u32).wrapping_mul(2))));
        let parent = if parent_index == -1 {
            root
        } else {
            transform_at(out, parent_index)
        };
        let local_i = transform_at(local, i);
        let out_i = transform_at(out, i);
        compose_translation_and_rotation(e, parent, local_i, out_i);
        let scale = mul(load4(e, local_i + 0x20), load4(e, parent + 0x20));
        store4(e, out_i + 0x20, scale);
    }
}

// Typed from 00cddbf0
pub fn compose_ancestors(e: &mut Engine, index: i32, parents: u32, transforms: u32, out: u32) {
    let source = transform_at(transforms, index);
    for offset in [0, 0x10, 0x20] {
        let word = load_bits(e, source + offset);
        store_bits(e, out + offset, word);
    }
    let mut ancestor = sign_extend(
        e.mem
            .u16(parents.wrapping_add((index as u32).wrapping_mul(2))),
    );
    while ancestor >= 0 {
        let parent = transform_at(transforms, ancestor);
        compose_translation_and_rotation(e, parent, out, out);
        let scale = mul(load4(e, parent + 0x20), load4(e, out + 0x20));
        store4(e, out + 0x20, scale);
        ancestor = sign_extend(
            e.mem
                .u16(parents.wrapping_add((ancestor as u32).wrapping_mul(2))),
        );
    }
}

// Typed from 00cddd20
pub fn hka_skeleton_utils_transform_world_pose_to_local_pose(
    e: &mut Engine,
    count: i32,
    parents: u32,
    root: u32,
    world: u32,
    out: u32,
) {
    for i in 0..count {
        let parent_index = sign_extend(e.mem.u16(parents.wrapping_add((i as u32).wrapping_mul(2))));
        let parent = if parent_index == -1 {
            root
        } else {
            transform_at(world, parent_index)
        };
        inverse_compose(e, parent, transform_at(world, i), transform_at(out, i));
    }
}

// Typed from 00cddf20
pub fn transform_pose(e: &mut Engine, count: i32, base: u32, poses: u32, out: u32) {
    for i in 0..count {
        let pose = transform_at(poses, i);
        let out_i = transform_at(out, i);
        compose_translation_and_rotation(e, base, pose, out_i);
        let scale = mul(load4(e, pose + 0x20), load4(e, base + 0x20));
        store4(e, out_i + 0x20, scale);
    }
}

// Typed from 00cde010
pub fn untransform_pose(e: &mut Engine, count: i32, base: u32, poses: u32, out: u32) {
    for i in 0..count {
        inverse_compose(e, base, transform_at(poses, i), transform_at(out, i));
    }
}

// Typed from 00cde1d0
pub fn place_flagged_bones(e: &mut Engine, skeleton: Ptr, poses: u32) {
    let skeleton = skeleton.addr();
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    for i in 0..count {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let flag = e.mem.u8(bones
            .wrapping_add((i as u32).wrapping_mul(8))
            .wrapping_add(4));
        let parent = parent_word(e, skeleton, i);
        if flag == 0 {
            continue;
        }
        let reference = e.mem.u32(skeleton + SKELETON_REFERENCE_POSE);
        let reference = transform_at(reference, i);
        let out_i = transform_at(poses, i);
        if parent == 0xffff {
            let translation = load_bits(e, reference);
            store_bits(e, out_i, translation);
        } else {
            let parent_pose = transform_at(poses, sign_extend(parent));
            let bias = load4(e, ROTATION_BIAS);
            let translation = load4(e, reference);
            let rotation = load4(e, parent_pose + 0x10);
            let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
            store4(e, out_i, moved);
            let sum = add(load4(e, out_i), load4(e, parent_pose));
            store4(e, out_i, sum);
        }
    }
}

// Typed from 00cde2d0
pub fn write_flagged_bones(e: &mut Engine, skeleton: Ptr, poses: u32, out: u32) {
    let skeleton = skeleton.addr();
    let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
    for i in 0..count {
        let bones = e.mem.u32(skeleton + SKELETON_BONES);
        let flag = e.mem.u8(bones
            .wrapping_add((i as u32).wrapping_mul(8))
            .wrapping_add(4));
        let parent = parent_word(e, skeleton, i);
        if flag == 0 {
            continue;
        }
        let pose = transform_at(poses, i);
        let out_i = transform_at(out, i);
        if parent == 0xffff {
            let translation = load_bits(e, pose);
            store_bits(e, out_i, translation);
        } else {
            let parent_out = transform_at(out, sign_extend(parent));
            let bias = load4(e, ROTATION_BIAS);
            let translation = load4(e, pose);
            let rotation = load4(e, parent_out + 0x10);
            let moved = rotate_twice(cross(rotation, translation), translation, rotation, bias);
            let parent_translation = load4(e, parent_out);
            store4(e, out_i, add(moved, parent_translation));
        }
    }
}

// Typed from 00cde450
#[allow(clippy::cast_possible_truncation)]
pub fn hka_skeleton_utils_get_descendants(
    e: &mut Engine,
    skeleton: Ptr,
    bone: u32,
    out: u32,
    include_bone: bool,
) {
    let skeleton = skeleton.addr();
    e.with_stack(0x10, |e, local| {
        let local = local.addr();
        let (data_at, size_at, flags_at, saved_at) = (local, local + 4, local + 8, local + 12);
        e.mem.set_u32(data_at, 0);
        e.mem.set_u32(size_at, 0);
        e.mem.set_u32(flags_at, 0x8000_0000);
        let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let saved = e.mem.u32(router);
        let reserved = (count as u32).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, saved.wrapping_add(reserved));
        e.mem.set_u32(flags_at, count as u32 | 0x8000_0000);
        let count = e.mem.i32(skeleton + SKELETON_BONE_COUNT);
        e.mem.set_u32(data_at, saved);
        e.mem.set_u32(saved_at, saved);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(flags_at) & 0x3fff_ffff) as i32;
        if capacity < count {
            let doubled = capacity.wrapping_add(capacity);
            let wanted = if count < doubled { doubled } else { count };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(local),
                    crate::word_as(wanted),
                    crate::word_as(1u32)
                )
            );
        }
        let size = e.mem.i32(size_at);
        let data = e.mem.u32(data_at);
        let missing = count.wrapping_sub(size);
        if missing > 0 {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(
                    e,
                    crate::word_as(data.wrapping_add(size as u32)),
                    0u32,
                    crate::word_as(missing)
                )
            );
        }
        e.mem.set_u32(size_at, count as u32);
        let mut index = bone;
        if include_bone {
            push_back_word(e, out, index as u16);
        }
        let marks = e.mem.u32(data_at);
        e.mem
            .set_u8(marks.wrapping_add(sign_extend(index as u16) as u32), 1);
        index = u32::from((index as u16).wrapping_add(1));
        let mut current = sign_extend(index as u16);
        let mut marks = e.mem.u32(data_at);
        if current < e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
            loop {
                let parent = parent_word(e, skeleton, current);
                if parent != 0xffff && e.mem.u8(marks.wrapping_add(sign_extend(parent) as u32)) != 0
                {
                    e.mem.set_u8(marks.wrapping_add(current as u32), 1);
                    push_back_word(e, out, index as u16);
                    marks = e.mem.u32(data_at);
                }
                index = index.wrapping_add(1);
                current = sign_extend(index as u16);
                if current >= e.mem.i32(skeleton + SKELETON_BONE_COUNT) {
                    break;
                }
            }
        }
        if saved == marks {
            e.mem.set_u32(size_at, 0);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, saved);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(flags_at);
        e.mem.set_u32(size_at, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(data_at);
            e.vcall(allocator, 0x10, &args![data, flags & 0x3fff_ffff]);
        }
    });
}

// Typed from 00cde740
pub fn interpolate_transform(e: &mut Engine, from: u32, to: u32, weight: u32, out: u32) {
    let t = splat(load4(e, weight), 0);
    let ones = load4(e, ONES_INTERPOLATE);
    let from_translation = load4(e, from);
    let to_translation = load4(e, to);
    let translation = add(mul(sub(ones, t), from_translation), mul(to_translation, t));
    store4(e, out, translation);
    let from_rotation = load4(e, from + 0x10);
    let to_rotation = load4(e, to + 0x10);
    let dot = sum4(mul(from_rotation, to_rotation));
    let minus_one = e.mem.f32(MINUS_ONE);
    let to_rotation = if 0.0 > dot {
        mul([minus_one; 4], to_rotation)
    } else {
        to_rotation
    };
    let t = splat(load4(e, weight), 0);
    let ones = load4(e, ONES_INTERPOLATE);
    let rotation = add(mul(sub(ones, t), from_rotation), mul(t, to_rotation));
    store4(e, out + 0x10, rotation);
    let t = splat(load4(e, weight), 0);
    let ones = load4(e, ONES_INTERPOLATE);
    let scale = add(
        mul(sub(ones, t), load4(e, from + 0x20)),
        mul(load4(e, to + 0x20), t),
    );
    store4(e, out + 0x20, scale);
    let result = load4(e, out + 0x10);
    let epsilon = e.mem.f32(LENGTH_EPSILON);
    if epsilon > sum4(mul(result, result)) {
        let identity = load_bits(e, IDENTITY_QUATERNION);
        store_bits(e, out + 0x10, identity);
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0056_11c0,
            crate::havok::maths::normalize(e, crate::word_as(out + 0x10))
        );
    }
}

// Typed from 00e2f7c0
#[allow(clippy::cast_possible_truncation)]
pub fn hka_animation_get_frame_and_delta(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    frame_out: u32,
    delta_out: u32,
) {
    let frames = e.vcall(this.addr(), 0x20, &args![]).u32();
    let duration = e.mem.f32(this.addr() + 0xc);
    let quotient = (x87_step(f64::from(x87_quiet(time))) / f64::from(x87_quiet(duration))).value();
    let last = frames.wrapping_sub(1);
    let scaled = (x87_step(fild_unsigned(e, last)) * quotient).value();
    let position = f64::from(scaled as f32);
    let frame = fistp_truncate_low(position);
    e.mem.set_u32(frame_out, frame);
    let limit = frames.wrapping_sub(2);
    if frame > limit {
        e.mem.set_u32(frame_out, limit);
        e.mem.set_f32(delta_out, 1.0);
    } else {
        let delta = (x87_step(position) - fild_unsigned(e, frame)).single();
        e.mem.set_f32(delta_out, delta);
    }
}

// Typed from 00e2f8c0
pub fn hka_wavelet_compressed_animation_get_num_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
) -> u32 {
    let block_size = e.mem.u32(this.addr() + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2f8c9");
    }
    let remainder = frame % block_size;
    if remainder.wrapping_add(1).wrapping_sub(block_size) != 0 {
        3
    } else {
        4
    }
}

// Typed from 00e2f9f0
pub fn hka_wavelet_compressed_animation_get_full_cache_key(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
) -> u32 {
    let block_size = e.mem.u32(this.addr() + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2f9f6");
    }
    (frame / block_size).wrapping_add(e.mem.u32(this.addr() + 0x64))
}

// Typed from 00e2fa00
pub fn hka_wavelet_compressed_animation_clear_all_cache_keys(
    e: &mut Engine,
    this: Ptr,
    cache: u32,
) {
    let t = this.addr();
    let block_size = e.mem.u32(t + 0x2c);
    let frames = e.vcall(t, 0x20, &args![]).u32();
    let last = frames.wrapping_sub(1) as i32;
    let divisor = block_size as i32;
    if divisor == 0 || (last == i32::MIN && divisor == -1) {
        panic!("integer divide fault at 0x00e2fa13");
    }
    let bytes = e.mem.u32(t + 0x34).wrapping_mul(block_size).wrapping_mul(4);
    let blocks = (last / divisor).wrapping_add(1);
    if blocks > 0 {
        e.with_stack(4, |e, slot| {
            let mut index: i32 = 0;
            loop {
                let key = e.mem.u32(t + 0x64).wrapping_add(index as u32);
                e.vcall(cache, 0x14, &args![slot.addr() + 3, key, bytes]);
                index = index.wrapping_add(1);
                if index >= blocks {
                    break;
                }
            }
        });
    }
}

// Typed from 00e2fac0
#[allow(clippy::cast_possible_truncation)]
pub fn hka_wavelet_compressed_animation_get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
    out: u32,
    count: u32,
) {
    let t = this.addr();
    e.mem.set_u8(out + 8, (t as u8) & 0xf);
    e.mem.set_u32(out, t);
    e.mem.set_u32(out + 4, 0x70);
    let data = e.mem.u32(t + 0x64);
    e.mem.set_u32(out + 0xc, data);
    let size = e.mem.u32(t + 0x5c).wrapping_add(0xf) & 0xffff_fff0;
    e.mem.set_u32(out + 0x10, size);
    e.mem.set_u8(out + 0x14, (data as u8) & 0xf);
    let block_size = e.mem.u32(t + 0x2c);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e2fafa");
    }
    let block = frame / block_size;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_fa60,
        crate::havok::components::hkawaveletcompressedanimation_initialize_offset(
            e,
            crate::word_as(this),
            crate::word_as(block),
            crate::word_as(out + 0x18)
        )
    );
    if count == 4 {
        let blocks = e.mem.u32(t + 0x58);
        if blocks == 0 {
            panic!("integer divide fault at 0x00e2fb17");
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e2_fa60,
            crate::havok::components::hkawaveletcompressedanimation_initialize_offset(
                e,
                crate::word_as(this),
                crate::word_as(block.wrapping_add(1) % blocks),
                crate::word_as(out + 0x24)
            )
        );
    }
}

// Typed from 00e2fc10
pub fn swap_spline_endian(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t + 0x44) != 4 {
        return;
    }
    let data = e.mem.u32(t + 0x64);
    if e.mem.u8(data) == 0 {
        return;
    }
    let halfwords = data.wrapping_add(4);
    let count = e.mem.i32(t + 0x10).wrapping_add(e.mem.i32(t + 0x14));
    if count > 0 {
        let mut index: i32 = 0;
        let mut at = halfwords;
        loop {
            let value = e.mem.u16(at);
            e.mem.set_u16(at, value.swap_bytes());
            index += 1;
            at = at.wrapping_add(2);
            let count = e.mem.i32(t + 0x10).wrapping_add(e.mem.i32(t + 0x14));
            if index >= count {
                break;
            }
        }
    }
    let transforms = e.mem.u32(t + 0x10);
    let floats = e.mem.u32(t + 0x14);

    e.with_stack(ENDIAN_FRAME_SIZE, |e, frame| {
        let stats = frame.addr() + 0x24;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_ebb0, crate::havok::spline_and_track_analysis::hkatrackanalysis_link::statistics_with_float_tracks(e,crate::word_as(halfwords),crate::word_as(halfwords.wrapping_add(transforms.wrapping_mul(2))),crate::word_as(transforms),crate::word_as(floats),crate::word_as(stats)));
        let stat = |e: &Engine, index: u32| e.mem.i32(stats + 4 * index);
        let first_count = stat(e, 2)
            .wrapping_add(stat(e, 3))
            .wrapping_add(stat(e, 1))
            .wrapping_add(stat(e, 0));
        let first = e.mem.u32(t + 0x48).wrapping_add(e.mem.u32(t + 0x64));
        if first_count > 0 {
            for index in 0..first_count as u32 {
                swap_dword_through_x87(e, first.wrapping_add(index.wrapping_mul(4)));
            }
        }
        let pair_count = stat(e, 9)
            .wrapping_add(stat(e, 10))
            .wrapping_add(stat(e, 8))
            .wrapping_add(stat(e, 7));
        let data = e.mem.u32(t + 0x64);
        let second = e.mem.u32(t + 0x38).wrapping_add(data);
        let third = e.mem.u32(t + 0x3c).wrapping_add(data);
        for index in 0..pair_count as u32 {
            swap_dword_through_x87(e, second.wrapping_add(index.wrapping_mul(4)));
            swap_dword_through_x87(e, third.wrapping_add(index.wrapping_mul(4)));
        }
        let table = e.mem.u32(t + 0x54).wrapping_add(e.mem.u32(t + 0x64));
        let mut index: u32 = 0;
        while index < e.mem.u32(t + 0x58) {
            let at = table.wrapping_add(index.wrapping_mul(4));
            let value = e.mem.u32(at);
            e.mem.set_u32(at, value.swap_bytes());
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00e300b0
#[allow(clippy::cast_possible_truncation)]
pub fn decompress(
    e: &mut Engine,
    dest: u32,
    count: u32,
    block_size: u32,
    word: u32,
    minimums: u32,
    ranges: u32,
    widths: u32,
    stream: u32,
) {
    e.with_stack(0x30, |e, frame| {
        let f = frame.addr();
        let bytes = f + 0x18;
        let minimum_slot = f + 0x20;
        let range_slot = f + 0x1c;
        let parameters = f + 0x24;
        e.mem.set_u8(bytes, (word >> 8) as u8);
        e.mem.set_u8(bytes + 1, word as u8);
        let size = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e5_1da0,
            crate::havok::methods::hk_calc_quantized_size(
                e,
                crate::word_as(block_size),
                crate::word_as(bytes)
            )
        ))
        .u32();
        let scratch = reserve(e, size);
        let mut stream = stream;
        let mut row_at = dest;
        let mut row: u32 = 0;
        while row < count {
            let minimum = x87_quiet_bits(e.mem.u32(minimums.wrapping_add(row.wrapping_mul(4))));
            e.mem.set_u32(minimum_slot, minimum);
            let range = x87_quiet_bits(e.mem.u32(ranges.wrapping_add(row.wrapping_mul(4))));
            e.mem.set_u32(range_slot, range);
            if widths != 0 {
                let width = e.mem.u8(widths.wrapping_add(row));
                e.mem.set_u8(bytes, width);
            } else {
                e.mem.set_u8(bytes, (word >> 8) as u8);
            }
            let step = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e5_1da0,
                crate::havok::methods::hk_calc_quantized_size(
                    e,
                    crate::word_as(block_size),
                    crate::word_as(bytes)
                )
            ))
            .u32();
            let width = u32::from(e.mem.u8(bytes));
            let unit = 1u32 << (width & 31);
            e.mem.set_u32(parameters, width);
            let negated = -f64::from(f32::from_bits(minimum));
            let value = ((x87_step(negated) * f64::from(unit as i32)) / f64::from(f32::from_bits(range))).value();
            let mut quantised = fistp_truncate_low(value);
            e.mem.set_u32(parameters + 4, quantised);
            if quantised == unit {
                quantised = quantised.wrapping_sub(1);
                e.mem.set_u32(parameters + 4, quantised);
            }
            let used = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_1a60, crate::havok::animation_and_bounds::hkablockdecode_packed_samples::hk_block_decode(e,crate::word_as(stream),crate::word_as(parameters),crate::word_as(scratch),crate::word_as(step)); registers stream, parameters, scratch, step)
                .u32();
            stream = stream.wrapping_add(used);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_1660, crate::havok::animation_and_bounds::hkaexpandreal_packed_samples::hk_expand_real(e,crate::word_as(scratch),crate::word_as(bytes),crate::word_as(row_at),crate::word_as(block_size)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_1140, crate::havok::geometry_support::wavelet_analysis::forward_transform_of_eight_sums_the_rows(e,crate::word_as(row_at),crate::word_as(block_size)));
            row = row.wrapping_add(1);
            row_at = row_at.wrapping_add(block_size.wrapping_mul(4));
        }
        release(e, scratch);
    });
}

// Typed from 00e30200
#[allow(clippy::cast_possible_truncation)]
pub fn sample_wavelet_chunks(
    e: &mut Engine,
    frame: u32,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    chunks: u32,
    chunk_count: u32,
) {
    e.with_stack(SAMPLE_CHUNKS_FRAME_SIZE, |e, locals| {
        let locals = locals.addr();
        let anim = e
            .mem
            .u32(chunks)
            .wrapping_add(u32::from(e.mem.u8(chunks + 8)));
        profile_record_pair(e, WAVELET_LABEL_SAMPLE_CHUNK, WAVELET_LABEL_STATIC);
        let data = e
            .mem
            .u32(chunks + 0xc)
            .wrapping_add(u32::from(e.mem.u8(chunks + 0x14)));
        let mut count = e.mem.u32(anim + 0x34);
        let static_values = e.mem.u32(anim + 0x48).wrapping_add(data);
        let anim_tracks = e.mem.u32(anim + 0x10);
        let words = e.mem.u32(anim + 0x44).wrapping_add(data);
        if transform_count != anim_tracks || float_count != e.mem.u32(anim + 0x14) {
            let float_words = words.wrapping_add(anim_tracks.wrapping_mul(2));
            let stats = locals + 0x24;
            let sum = if float_count == 0 {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x00e4_e610,
                    super::vehicle_meshes::calc_dynamic_stats(
                        e,
                        words,
                        float_words,
                        transform_count,
                        0,
                        stats
                    )
                );
                e.mem
                    .u32(stats + 0x20)
                    .wrapping_add(e.mem.u32(stats + 0x24))
            } else {
                engine_core::typed_call!(
                    super::FAMILY,
                    0x00e4_e610,
                    super::vehicle_meshes::calc_dynamic_stats(
                        e,
                        words,
                        float_words,
                        anim_tracks,
                        float_count,
                        stats
                    )
                );
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x28))
                    .wrapping_add(e.mem.u32(stats + 0x20))
            };
            count = sum.wrapping_add(e.mem.u32(stats + 0x1c));
        }
        profile_record(e, WAVELET_LABEL_DECOMPRESS_CHUNK);
        let block_size = e.mem.u32(anim + 0x2c);
        let rest = (1.0 - f64::from(time)) as f32;
        let table = reserve(e, block_size.wrapping_mul(count).wrapping_mul(4));
        let result = reserve(e, count.wrapping_mul(4));
        let first_stream =
            u32::from(e.mem.u8(chunks + 0x20)).wrapping_add(e.mem.u32(chunks + 0x18));
        decompress_block(e, table, anim, data, count, first_stream);
        let block_size = e.mem.u32(anim + 0x2c);
        if block_size == 0 {
            panic!("integer divide fault at 0x00e30404");
        }
        let column = frame % block_size;
        if chunk_count == 3 {
            for row in 0..count {
                let low = f64::from(e.mem.f32(cell(table, row, block_size, column)));
                let high = f64::from(e.mem.f32(cell(table, row, block_size, column) + 4));
                let value = (x87_step(high) * f64::from(time) + x87_step(low) * f64::from(rest)).single();
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
            }
        } else {
            for row in 0..count {
                let low = f64::from(e.mem.f32(cell(table, row, block_size, column)));
                let value = (low * f64::from(rest)) as f32;
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
            }
            let second_stream =
                u32::from(e.mem.u8(chunks + 0x2c)).wrapping_add(e.mem.u32(chunks + 0x24));
            decompress_block(e, table, anim, data, count, second_stream);
            let block_size = e.mem.u32(anim + 0x2c);
            for row in 0..count {
                let high = f64::from(e.mem.f32(cell(table, row, block_size, 0)));
                let at = result.wrapping_add(row.wrapping_mul(4));
                let value = (x87_step(high) * f64::from(time) + f64::from(e.mem.f32(at))).single();
                e.mem.set_f32(at, value);
            }
        }
        profile_record(e, WAVELET_LABEL_RECOMPOSE_CHUNK);
        let analysis = locals + 0x5c;
        e.mem.set_u32(analysis, transform_count);
        e.mem.set_u32(analysis + 4, float_count);
        e.mem.set_u32(analysis + 8, words);
        let tracks = e.mem.u32(anim + 0x10);
        e.mem
            .set_u32(analysis + 0xc, words.wrapping_add(tracks.wrapping_mul(2)));
        e.mem.set_u32(analysis + 0x10, static_values);
        let static_count = e.mem.u32(anim + 0x4c);
        e.mem.set_u32(
            analysis + 0x14,
            static_values.wrapping_add(static_count.wrapping_mul(4)),
        );
        e.mem.set_u32(analysis + 0x18, result);
        let float_static = e.mem.u32(anim + 0x50);
        e.mem.set_u32(
            analysis + 0x1c,
            result.wrapping_add(float_static.wrapping_mul(4)),
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_f640, crate::havok::spline_and_track_analysis::hkatrackanalysis_dispatch::track_analysis_recompose(e,crate::word_as(analysis),crate::word_as(transforms),crate::word_as(floats)));
        release(e, result);
        release(e, table);
        profile_record(e, WAVELET_LABEL_END);
    })
}

// Typed from 00e306d0
pub fn decompress_block_to_cache(
    e: &mut Engine,
    animation: u32,
    frame: u32,
    dest: u32,
    count: u32,
) {
    profile_record(e, LABEL_DECOMPRESS_BLOCK);
    let data = e.mem.u32(animation + 0x64);
    let low = u32::from(e.mem.u8(animation + 0x31));
    let high = u32::from(e.mem.u8(animation + 0x30));
    let block_size = e.mem.u32(animation + 0x2c);
    let minimums = e.mem.u32(animation + 0x38).wrapping_add(data);
    let ranges = e.mem.u32(animation + 0x3c).wrapping_add(data);
    let widths = e.mem.u32(animation + 0x40).wrapping_add(data);
    if block_size == 0 {
        panic!("integer divide fault at 0x00e30746");
    }
    let block = frame / block_size;
    let table = e.mem.u32(animation + 0x54);
    let entry = e
        .mem
        .u32(table.wrapping_add(block.wrapping_mul(4)).wrapping_add(data));
    let stream = entry
        .wrapping_add(e.mem.u32(animation + 0x5c))
        .wrapping_add(data);
    typed_call!(crate::havok::FAMILY, 0x00e3_00b0, crate::havok::animation_tracks::decompress(e,
        dest,
        count,
        block_size,
        (high << 8) | low,
        minimums,
        ranges,
        widths,
        stream); inline);
    profile_record(e, WAVELET_PROFILE_END);
}

// Typed from 00e307b0
pub fn retrieve_from_cache(
    e: &mut Engine,
    holder: u32,
    animation: u32,
    frame: u32,
    count: u32,
) -> u32 {
    e.with_stack(12, |e, slots| {
        let slot_a = slots.addr();
        let slot_b = slot_a + 4;
        let slot_c = slot_a + 8;
        e.mem.set_u32(slot_a, animation);
        e.mem.set_u32(slot_b, frame);
        e.mem.set_u32(slot_c, count);

        if let Some(stamp) = profile_record_stamp(e, WAVELET_LABEL_CACHE) {
            e.mem.set_u32(slot_a, stamp);
        }
        let key = e.vcall(animation, 0x40, &args![e.mem.u32(slot_b)]).u32();
        let bytes = e
            .mem
            .u32(animation + 0x2c)
            .wrapping_mul(e.mem.u32(slot_c))
            .wrapping_mul(4);
        let cache = e.mem.u32(holder);
        e.vcall(cache, 0x2c, &args![]);
        let cache = e.mem.u32(holder);
        let answer = e.vcall(cache, 0x28, &args![slot_a, key, bytes]).u32();
        let cache = e.mem.u32(holder);
        if e.mem.u8(answer) != 0 {
            e.vcall(cache, 0x30, &args![]);
            profile_record(e, WAVELET_PROFILE_END);
            return 0;
        }
        let cached = e.vcall(cache, 0xc, &args![key, bytes]).u32();
        let cache = e.mem.u32(holder);
        let result = if cached == 0 {
            let fresh = e.vcall(cache, 0x10, &args![key, bytes]).u32();
            let cache = e.mem.u32(holder);
            if fresh == 0 {
                e.vcall(cache, 0x30, &args![]);
                profile_record(e, WAVELET_PROFILE_END);
                return 0;
            }
            e.vcall(cache, 0x18, &args![slot_a, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x20, &args![slot_a, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            let frame = e.mem.u32(slot_b);
            let count = e.mem.u32(slot_c);
            typed_call!(crate::havok::FAMILY, 0x00e3_06d0, crate::havok::animation_tracks::decompress_block_to_cache(e, animation, frame, fresh, count); inline);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x2c, &args![]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x24, &args![slot_c, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            fresh
        } else {
            e.vcall(cache, 0x18, &args![slot_c, key, bytes]);
            let cache = e.mem.u32(holder);
            e.vcall(cache, 0x30, &args![]);
            cached
        };
        profile_record(e, WAVELET_PROFILE_END);
        result
    })
}

// Typed from 00e30980
#[allow(clippy::cast_possible_truncation)]
pub fn hka_wavelet_compressed_animation_sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    cache: u32,
) {
    e.with_stack(SAMPLE_TRACKS_FRAME_SIZE, |e, locals| {
        let locals = locals.addr();
        for (slot, word) in [
            time.to_bits(),
            transform_count,
            transforms,
            float_count,
            floats,
            cache,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(locals + 0x6c + 4 * slot as u32, word);
        }
        let t = this.addr();
        profile_record_pair(e, WAVELET_LABEL_SAMPLE, WAVELET_LABEL_STATIC);
        let words = e.mem.u32(t + 0x44).wrapping_add(e.mem.u32(t + 0x64));
        let tracks = e.mem.u32(t + 0x10);
        let default_count = e.mem.u32(t + 0x34);
        let mut count = default_count;
        if transform_count != tracks || float_count != e.mem.u32(t + 0x14) {
            let float_words = words.wrapping_add(tracks.wrapping_mul(2));
            let stats = locals + 0x30;
            let sum = if float_count == 0 {
                engine_core::typed_call!(super::FAMILY, 0x00e4_e610,
                    super::vehicle_meshes::calc_dynamic_stats(e, words, float_words, transform_count, 0, stats)
                );
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x20))
            } else {
                engine_core::typed_call!(super::FAMILY, 0x00e4_e610,
                    super::vehicle_meshes::calc_dynamic_stats(e, words, float_words, tracks, float_count, stats)
                );
                e.mem
                    .u32(stats + 0x24)
                    .wrapping_add(e.mem.u32(stats + 0x28))
                    .wrapping_add(e.mem.u32(stats + 0x20))
            };
            count = sum.wrapping_add(e.mem.u32(stats + 0x1c));
        }
        profile_record(e, WAVELET_LABEL_DECOMPRESS);

        let (frame_slot, delta_slot, holder) = (locals + 0x6c, locals + 0x18, locals + 0x80);
        typed_call!(crate::havok::FAMILY, 0x00e2_f7c0, crate::havok::animation_tracks::hka_animation_get_frame_and_delta(e, this, x87_quiet(time), frame_slot, delta_slot); inline);
        let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
        let rest_value = (1.0 - delta) as f32;
        let block_size = e.mem.u32(t + 0x2c);
        let table = reserve(e, block_size.wrapping_mul(count).wrapping_mul(4));
        let result = reserve(e, count.wrapping_mul(4));
        let first_frame = e.mem.u32(frame_slot);
        let mut source = table;
        let mut cached = 0;
        if e.mem.u32(holder) != 0 {
            cached = typed_call!(crate::havok::FAMILY, 0x00e3_07b0, crate::havok::animation_tracks::retrieve_from_cache(e, holder, t, first_frame, default_count); inline);
        }
        if cached != 0 {
            source = cached;
        } else {
            typed_call!(crate::havok::FAMILY, 0x00e3_06d0, crate::havok::animation_tracks::decompress_block_to_cache(e, t, first_frame, table, count); inline);
        }
        profile_record(e, WAVELET_LABEL_INTERPOLATE);
        let block_size = e.mem.u32(t + 0x2c);
        let rest = f64::from(x87_quiet(rest_value));
        let frame = e.mem.u32(frame_slot);
        if block_size == 0 {
            panic!("integer divide fault at 0x00e30b7c");
        }
        let column = frame % block_size;
        if column.wrapping_add(1) != block_size {
            let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
            let mut index = column;
            for row in 0..count {
                let next = f64::from(x87_quiet(
                    e.mem
                        .f32(source.wrapping_add(index.wrapping_mul(4)).wrapping_add(4)),
                ));
                let this_value = f64::from(x87_quiet(
                    e.mem.f32(source.wrapping_add(index.wrapping_mul(4))),
                ));
                let value = (x87_step(next) * delta + x87_step(this_value) * rest).single();
                e.mem
                    .set_f32(result.wrapping_add(row.wrapping_mul(4)), value);
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if source != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(super::FAMILY, 0x00e2_f910, super::vehicle_meshes::hkawaveletcompressedanimation_get_slot(e, t, frame, holder, default_count));
            }
        } else {
            let mut index = column;
            for row in 0..count {
                let value = f64::from(x87_quiet(
                    e.mem.f32(source.wrapping_add(index.wrapping_mul(4))),
                ));
                e.mem.set_f32(
                    result.wrapping_add(row.wrapping_mul(4)),
                    (value * rest) as f32,
                );
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if source != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(super::FAMILY, 0x00e2_f910, super::vehicle_meshes::hkawaveletcompressedanimation_get_slot(e, t, frame, holder, default_count));
            }
            profile_record(e, WAVELET_LABEL_DECOMPRESS);
            let next_frame = e.mem.u32(frame_slot).wrapping_add(1);
            e.mem.set_u32(frame_slot, next_frame);
            let mut second = table;
            let mut cached = 0;
            if e.mem.u32(holder) != 0 {
                cached = typed_call!(crate::havok::FAMILY, 0x00e3_07b0, crate::havok::animation_tracks::retrieve_from_cache(e, holder, t, next_frame, default_count); inline);
            }
            if cached != 0 {
                second = cached;
            } else {
                typed_call!(crate::havok::FAMILY, 0x00e3_06d0, crate::havok::animation_tracks::decompress_block_to_cache(e, t, next_frame, table, count); inline);
            }
            profile_record(e, WAVELET_LABEL_INTERPOLATE);
            let delta = f64::from(x87_quiet(e.mem.f32(delta_slot)));
            let mut index: u32 = 0;
            for row in 0..count {
                let value = f64::from(x87_quiet(
                    e.mem.f32(second.wrapping_add(index.wrapping_mul(4))),
                ));
                let at = result.wrapping_add(row.wrapping_mul(4));
                let sum = f64::from(x87_quiet(e.mem.f32(at)));
                e.mem.set_f32(at, (x87_step(value) * delta + sum).single());
                index = index.wrapping_add(e.mem.u32(t + 0x2c));
            }
            if second != table {
                let frame = e.mem.u32(frame_slot);
                typed_call!(super::FAMILY, 0x00e2_f910, super::vehicle_meshes::hkawaveletcompressedanimation_get_slot(e, t, frame, holder, default_count));
            }
        }
        profile_record(e, WAVELET_LABEL_RECOMPOSE);
        let static_values = e.mem.u32(t + 0x48).wrapping_add(e.mem.u32(t + 0x64));
        let analysis = locals + 0x30;
        e.mem.set_u32(analysis, transform_count);
        e.mem.set_u32(analysis + 4, float_count);
        e.mem.set_u32(analysis + 8, words);
        let float_words = words.wrapping_add(e.mem.u32(t + 0x10).wrapping_mul(2));
        e.mem.set_u32(analysis + 0xc, float_words);
        e.mem.set_u32(analysis + 0x10, static_values);
        e.mem.set_u32(
            analysis + 0x14,
            static_values.wrapping_add(e.mem.u32(t + 0x4c).wrapping_mul(4)),
        );
        e.mem.set_u32(analysis + 0x18, result);
        e.mem.set_u32(
            analysis + 0x1c,
            result.wrapping_add(e.mem.u32(t + 0x50).wrapping_mul(4)),
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_f640, crate::havok::spline_and_track_analysis::hkatrackanalysis_dispatch::track_analysis_recompose(e,crate::word_as(analysis),crate::word_as(transforms),crate::word_as(floats)));
        profile_record(e, WAVELET_LABEL_END);
        release(e, result);
        release(e, table);
    })
}

// Typed from 00e310c0
pub fn copy_transform_track(
    e: &mut Engine,
    transforms: u32,
    tracks: i32,
    frames: i32,
    first_frame: i32,
    track: i32,
    translations: u32,
    rotations: u32,
    scales: u32,
) {
    if frames <= 0 {
        return;
    }
    let zero = e.mem.u32(COMPRESSION_ZERO_F32);
    let stride = (tracks as u32).wrapping_mul(0x30);
    let first = (tracks.wrapping_mul(first_frame).wrapping_add(track) as u32).wrapping_mul(0x30);
    let mut element = transforms.wrapping_add(first);
    for frame in 0..frames as u32 {
        let at = frame.wrapping_mul(16);
        let translation = [
            e.mem.u32(element),
            e.mem.u32(element.wrapping_add(4)),
            e.mem.u32(element.wrapping_add(8)),
            zero,
        ];
        let out = e.mem.u32(translations);
        store_bits(e, out.wrapping_add(at), translation);
        let rotation = load_bits(e, element.wrapping_add(0x10));
        let out = e.mem.u32(rotations);
        store_bits(e, out.wrapping_add(at), rotation);
        let scale = [
            e.mem.u32(element.wrapping_add(0x20)),
            e.mem.u32(element.wrapping_add(0x24)),
            e.mem.u32(element.wrapping_add(0x28)),
            zero,
        ];
        let out = e.mem.u32(scales);
        store_bits(e, out.wrapping_add(at), scale);
        element = element.wrapping_add(stride);
    }
}

// Typed from 00e31180
pub fn copy_float_track(
    e: &mut Engine,
    values: u32,
    tracks: i32,
    frames: i32,
    first_frame: i32,
    track: i32,
    out: u32,
) {
    if frames <= 0 {
        return;
    }
    let zero = e.mem.u32(COMPRESSION_ZERO_F32);
    let stride = (tracks as u32).wrapping_mul(4);
    let first = (tracks.wrapping_mul(first_frame).wrapping_add(track) as u32).wrapping_mul(4);
    let mut at = values.wrapping_add(first);
    for frame in 0..frames as u32 {
        let value = e.mem.u32(at);
        let data = e.mem.u32(out);
        store_bits(
            e,
            data.wrapping_add(frame.wrapping_mul(16)),
            [value, zero, zero, zero],
        );
        at = at.wrapping_add(stride);
    }
}

// Typed from 00e311f0
// The x87 status-word branches also flag unordered comparisons.
#[allow(clippy::neg_cmp_op_on_partial_ord)]
pub fn find_outlying_lanes(
    e: &mut Engine,
    value: u32,
    low: u32,
    high: u32,
    tolerance: f32,
    reference: u32,
) -> u8 {
    let mut found = 0u8;
    for lane in 0..4u32 {
        let at = 4 * lane;
        let v = e.mem.f32(value + at);
        let outside = !(distance(v, e.mem.f32(low + at)) <= tolerance)
            || !(distance(v, e.mem.f32(high + at)) <= tolerance);
        if outside {
            found |= 0x10 << lane;
        } else if !(distance(v, e.mem.f32(reference + at)) <= tolerance) {
            found |= 1 << lane;
        }
    }
    found
}

// Typed from 00e31410
#[allow(clippy::cast_possible_truncation)]
pub fn vector_mean(e: &mut Engine, out: u32, array: u32) -> u32 {
    let size = e.mem.u32(array + 4) as i32;
    store4(e, out, [0.0; 4]);
    if size > 0 {
        let data = e.mem.u32(array);
        let mut sum = [0.0f32; 4];
        for i in 0..size as u32 {
            sum = compression_add(load4(e, data.wrapping_add(i.wrapping_mul(16))), sum);
        }
        store4(e, out, sum);
    }
    let reciprocal = (1.0f64 / f64::from(size)) as f32;
    let sum = load4(e, out);
    store4(e, out, compression_mul([reciprocal; 4], sum));
    out
}

// Typed from 00e31470
pub fn vector_minimum(e: &mut Engine, out: u32, array: u32) -> u32 {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4) as i32;
    for lane in 0..4u32 {
        let word = e.mem.u32(data.wrapping_add(4 * lane));
        e.mem.set_u32(out + 4 * lane, word);
    }
    if size > 1 {
        let mut lowest = load4(e, out);
        for i in 1..size as u32 {
            lowest = zip_with(
                lowest,
                load4(e, data.wrapping_add(i.wrapping_mul(16))),
                minps,
            );
        }
        store4(e, out, lowest);
    }
    out
}

// Typed from 00e314c0
pub fn vector_maximum(e: &mut Engine, out: u32, array: u32) -> u32 {
    let data = e.mem.u32(array);
    let size = e.mem.u32(array + 4) as i32;
    for lane in 0..4u32 {
        let word = e.mem.u32(data.wrapping_add(4 * lane));
        e.mem.set_u32(out + 4 * lane, word);
    }
    if size > 1 {
        let mut highest = load4(e, out);
        for i in 1..size as u32 {
            highest = zip_with(
                highest,
                load4(e, data.wrapping_add(i.wrapping_mul(16))),
                maxps,
            );
        }
        store4(e, out, highest);
    }
    out
}

// Typed from 00e319e0
pub fn write_normalized_vectors(
    e: &mut Engine,
    this: Ptr,
    mask: u8,
    kind: u32,
    single: u32,
    last: i32,
    vectors: u32,
) {
    let this = this.addr();
    let array = this + 0x74;
    e.with_stack(0x10, |e, local| {
        let local = local.addr();
        if mask & 0xf0 != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_18a0,
                crate::havok::mesh_support::padding::pads_with_the_table_mask(
                    e,
                    crate::word_as(kind),
                    crate::word_as(array)
                )
            );
            let size = e.mem.u32(COMPRESSION_ELEMENT_SIZES + 4 * kind);
            if last >= 0 {
                for index in 0..=last as u32 {
                    let data = e.mem.u32(vectors);
                    let words = load_bits(e, data.wrapping_add(index.wrapping_mul(16)));
                    store_bits(e, local, words);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0056_11c0,
                        crate::havok::maths::normalize(e, crate::word_as(local))
                    );
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1800,
                        crate::havok::mesh_support::padding::appends_zero_bytes(
                            e,
                            crate::word_as(size),
                            crate::word_as(array)
                        )
                    );
                    let destination = e
                        .mem
                        .u32(this + 0x78)
                        .wrapping_sub(size)
                        .wrapping_add(e.mem.u32(array));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_0f50,
                        crate::havok::mesh_support::pack_table::calls_the_table_entry(
                            e,
                            crate::word_as(kind),
                            crate::word_as(local),
                            crate::word_as(destination)
                        )
                    );
                }
            }
        } else if mask & 0xf != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_18a0,
                crate::havok::mesh_support::padding::pads_with_the_table_mask(
                    e,
                    crate::word_as(kind),
                    crate::word_as(array)
                )
            );
            let words = load_bits(e, single);
            let size = e.mem.u32(COMPRESSION_ELEMENT_SIZES + 4 * kind);
            store_bits(e, local, words);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0056_11c0,
                crate::havok::maths::normalize(e, crate::word_as(local))
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1800,
                crate::havok::mesh_support::padding::appends_zero_bytes(
                    e,
                    crate::word_as(size),
                    crate::word_as(array)
                )
            );
            let destination = e
                .mem
                .u32(this + 0x78)
                .wrapping_sub(size)
                .wrapping_add(e.mem.u32(array));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_0f50,
                crate::havok::mesh_support::pack_table::calls_the_table_entry(
                    e,
                    crate::word_as(kind),
                    crate::word_as(local),
                    crate::word_as(destination)
                )
            );
        }
    });
}

// Typed from 00e31b20
pub fn write_quantized_bounds(
    e: &mut Engine,
    this: Ptr,
    mask: u8,
    wide: u32,
    mean: u32,
    low: u32,
    high: u32,
    last: i32,
    samples: u32,
) {
    let array = this.addr() + 0x74;
    let bits = u32::from(mask);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1850,
        crate::havok::mesh_support::padding::pads_to_the_alignment(
            e,
            crate::word_as(4u32),
            crate::word_as(array)
        )
    );
    for lane in 0..3u32 {
        let bit = 1u32 << lane;
        if bits & (bit << 4) != 0 {
            let value = quiet_word(e, low + 4 * lane);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1b00,
                crate::havok::mesh_support::append_values::stores_the_float_in_the_new_bytes(
                    e,
                    crate::word_as(value),
                    crate::word_as(array)
                )
            );
            let value = quiet_word(e, high + 4 * lane);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1b00,
                crate::havok::mesh_support::append_values::stores_the_float_in_the_new_bytes(
                    e,
                    crate::word_as(value),
                    crate::word_as(array)
                )
            );
        } else if bits & bit != 0 {
            let value = quiet_word(e, mean + 4 * lane);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e3_1b00,
                crate::havok::mesh_support::append_values::stores_the_float_in_the_new_bytes(
                    e,
                    crate::word_as(value),
                    crate::word_as(array)
                )
            );
        }
    }
    if mask & 0xf0 != 0 && last >= 0 {
        for sample in 0..=last as u32 {
            for lane in 0..3u32 {
                if bits & ((1 << lane) << 4) == 0 {
                    continue;
                }
                let low_word = quiet_word(e, low + 4 * lane);
                let high_word = quiet_word(e, high + 4 * lane);
                let data = e.mem.u32(samples);
                let value = quiet_word(e, data.wrapping_add((lane + 4 * sample).wrapping_mul(4)));
                if wide == 0 {
                    let byte = engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_0f70, crate::havok::mesh_support::pack_table::packs_a_byte(e,crate::word_as(low_word),crate::word_as(high_word),crate::word_as(value)); registers low_word, high_word, value)
                        .u32()
                        & 0xff;
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_17c0,
                        crate::havok::allocator_tables::hk_array_update_in_order(
                            e,
                            crate::word_as(byte),
                            crate::word_as(array)
                        )
                    ; words byte, array);
                } else {
                    let word = engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_0fb0, crate::havok::mesh_support::pack_table::packs_a_word(e,crate::word_as(low_word),crate::word_as(high_word),crate::word_as(value)); registers low_word, high_word, value)
                        .u32()
                        & 0xffff;
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00e3_1ad0,
                        crate::havok::mesh_support::append_values::stores_the_word_in_the_new_bytes(
                            e,
                            crate::word_as(word),
                            crate::word_as(array)
                        )
                    );
                }
            }
        }
    }
}

// Typed from 00e31ca0
pub fn write_quantized_track(e: &mut Engine, this: Ptr, first: u32, second: u32, values: u32) {
    let this = this.addr();
    let array = this + 0x74;
    let last = first.wrapping_add(second).wrapping_add(1) as i32;
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_1ad0,
        crate::havok::mesh_support::append_values::stores_the_word_in_the_new_bytes(
            e,
            crate::word_as(first),
            crate::word_as(array)
        )
    ; words first, array);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e3_17c0,
        crate::havok::allocator_tables::hk_array_update_in_order(
            e,
            crate::word_as(second),
            crate::word_as(array)
        )
    ; words second, array);
    if last < 0 {
        return;
    }
    for i in 0..=last as u32 {
        let data = e.mem.u32(values);
        let value = f64::from(e.mem.f32(data.wrapping_add(i.wrapping_mul(4))));
        let scale = f64::from(e.mem.f32(this + 0xc));
        let frames = e.mem.u32(this + 0x28).wrapping_sub(1) as i32;
        let half = e.mem.f64(HALF_F64);
        let key = truncate_to_int(((x87_step(value) / scale) * f64::from(frames) + half).value());
        push_back_byte(e, array, key.to_le_bytes()[0]);
    }
}

// Typed from 00e31d50
pub fn hka_spline_compressed_animation_initialize(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    params: u32,
    settings: u32,
) {
    let this = this.addr();
    e.with_stack(FRAME_SIZE, |e, frame| {
        initialize_in_frame(e, frame.addr(), this, source, params, settings);
    });
}

// Typed from 00e32af0
pub fn hka_spline_compressed_animation_constructor(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    record: u32,
    settings: u32,
) -> u32 {
    let this = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_f500,
        crate::havok::animation_and_bounds::hkaanimation_movement::hka_animation_hka_animation(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    );
    e.mem.set_u32(this, COMPRESSION_VTABLE);
    for at in [0x44, 0x50, 0x5c, 0x68, 0x74] {
        init_array(e, this + at);
    }
    e.with_stack(0x24, |e, local| {
        let params = local.addr();
        for at in [0, 0xc, 0x18] {
            init_array(e, params + at);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let capacity = e.mem.u32(params + 8) & COMPRESSION_CAPACITY_MASK;
        if e.mem.u32(params + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_0940,
                crate::havok::world::reserve_more(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(params),
                    crate::word_as(0x1cu32)
                )
            );
        }
        let size = e.mem.u32(params + 4);
        let slot = e.mem.u32(params).wrapping_add(size.wrapping_mul(0x1c));
        if slot != 0 {
            for word in 0..7u32 {
                let value = e.mem.u32(record + 4 * word);
                e.mem.set_u32(slot + 4 * word, value);
            }
        }
        let size = e.mem.u32(params + 4);
        e.mem.set_u32(params + 4, size.wrapping_add(1));

        let transform_tracks = e.mem.u32(source + 0x10) as i32;
        reserve_for(e, params + 0xc, transform_tracks, 4);
        e.mem.set_u32(params + 0x10, transform_tracks as u32);
        let float_tracks = e.mem.u32(source + 0x14) as i32;
        reserve_for(e, params + 0x18, float_tracks, 4);
        e.mem.set_u32(params + 0x1c, float_tracks as u32);
        clear_entries(e, params + 0xc, source + 0x10);
        clear_entries(e, params + 0x18, source + 0x14);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_1d50,
            crate::havok::animation_tracks::hka_spline_compressed_animation_initialize(
                e,
                crate::word_as(this),
                crate::word_as(source),
                crate::word_as(params),
                crate::word_as(settings)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_2cf0,
            crate::havok::geometry_vectors::per_track_compression_params_destructor(
                e,
                crate::word_as(params)
            )
        );
    });
    this
}

// Typed from 00e32d90
#[allow(clippy::cast_possible_truncation)]
pub fn find_knot_span(
    e: &mut Engine,
    last_index: u32,
    first_index: u32,
    key: u32,
    knots: u32,
) -> u32 {
    let key = key as u8;
    let knot = |e: &Engine, index: u32| e.mem.u8(knots.wrapping_add(index));
    if key >= knot(e, last_index.wrapping_add(1)) {
        return last_index;
    }
    if key <= knot(e, 0) {
        return first_index;
    }
    let mut low = first_index;
    let mut high = last_index.wrapping_add(1);
    loop {
        let sum = high.wrapping_add(low) as i32;
        let middle = (sum.wrapping_sub(sum >> 31) >> 1) as u32;
        if key < knot(e, middle) {
            high = middle;
        } else if key < knot(e, middle.wrapping_add(1)) {
            return middle;
        } else {
            low = middle;
        }
    }
}

// Typed from 00e33030
pub fn decode_control_points(
    e: &mut Engine,
    cursor: u32,
    kind: u32,
    count: u32,
    degree: i32,
    span: u32,
    out: u32,
) {
    let alignment = table_word(e, ALIGNMENTS, kind);
    let at = e.mem.u32(cursor);
    e.mem.set_u32(
        cursor,
        at.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1),
    );
    let size = table_word(e, ELEMENT_SIZES, kind);
    if degree >= 0 {
        let mut offset = span.wrapping_sub(degree as u32).wrapping_mul(size);
        let mut target = out;
        for _ in 0..=degree {
            let source = e.mem.u32(cursor).wrapping_add(offset);
            let decoder = table_word(e, DECODERS, kind);
            e.call(decoder, &args![source, target]);
            offset = offset.wrapping_add(size);
            target = target.wrapping_add(16);
        }
    }
    let advance = count.wrapping_add(1).wrapping_mul(size);
    let at = e.mem.u32(cursor);
    e.mem.set_u32(cursor, at.wrapping_add(advance));
}

// Typed from 00e33400
pub fn hka_spline_compressed_animation_get_max_size_of_combined_data_chunks(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let this = this.addr();
    let mut index = (e.mem.u32(this + 0x48) as i32).wrapping_sub(1);
    let mut previous = e.mem.u32(this + 0x78);
    let offsets = e.mem.u32(this + 0x44);
    let mut largest = 0i32;
    while index >= 0 {
        let current = e
            .mem
            .u32(offsets.wrapping_add((index as u32).wrapping_mul(4)));
        let size = previous.wrapping_sub(current) as i32;
        largest = largest.max(size);
        previous = current;
        index -= 1;
    }
    ((largest as u32).wrapping_add(0xf) & 0xffff_fff0).wrapping_add(0xa0)
}

// Typed from 00e33440
#[allow(clippy::cast_possible_truncation)]
pub fn evaluate_basis(e: &mut Engine, time: f32, degree: i32, knots: u32, points: u32, out: u32) {
    const SAVED: usize = 6;
    const TEMPORARY: usize = 7;
    const BASIS: usize = 8;
    const RIGHT: usize = 12;
    const LEFT: usize = 16;
    let mut frame = vec![0.0f32; LEFT + degree.max(0) as usize + 2];
    frame[BASIS] = 1.0;
    if degree >= 1 {
        let time = f64::from(x87_quiet(time));
        let knot = |e: &Engine, index: i32| {
            f64::from(
                e.mem
                    .f32(knots.wrapping_add((index as u32).wrapping_mul(4))),
            )
        };
        for j in 1..=degree {
            let step = j as usize;
            frame[LEFT + step] = (time - knot(e, degree - j)) as f32;
            frame[RIGHT + step] = (knot(e, degree - 1 + j) - time) as f32;
            frame[SAVED] = 0.0;
            for r in 0..step {
                let sum = (x87_step(f64::from(frame[RIGHT + r + 1]))
                    + f64::from(frame[LEFT + step - r]))
                .value();
                frame[TEMPORARY] = (x87_step(f64::from(frame[BASIS + r])) / sum).single();
                let temporary = f64::from(frame[TEMPORARY]);
                frame[BASIS + r] = (x87_step(f64::from(frame[RIGHT + r + 1])) * temporary
                    + f64::from(frame[SAVED]))
                .single();
                frame[SAVED] = (temporary * f64::from(frame[LEFT + step - r])) as f32;
            }
            frame[BASIS + step] = frame[SAVED];
        }
    }
    let mut sum: Vec4 = [0.0; 4];
    if degree >= 0 {
        for r in 0..=degree as u32 {
            let weight = [frame[BASIS + r as usize]; 4];
            let point = load4(e, points.wrapping_add(r.wrapping_mul(16)));
            sum = spline_add(spline_mul(weight, point), sum);
        }
    }
    store4(e, out, sum);
}

// Typed from 00e33760
#[allow(clippy::cast_possible_truncation)]
pub fn blend_cubic_points(
    e: &mut Engine,
    time: f32,
    _unused_1: u32,
    knots: u32,
    points: u32,
    out: u32,
) {
    let time = f64::from(x87_quiet(time));
    let knot = |e: &Engine, index: u32| f64::from(e.mem.f32(knots + 4 * index));
    let a0 = (time - knot(e, 2)) as f32;
    let r3 = (knot(e, 3) - time) as f32;
    let d = 1.0f32 / (r3 + a0);
    let a1 = (time - knot(e, 1)) as f32;
    let r4 = (knot(e, 4) - time) as f32;
    let f1 = (0.0f32 + r3 * d) / (r3 + a1);
    let a2 = (time - knot(e, 0)) as f32;
    let f2 = (a0 * d) / (r4 + a0);
    let r5 = (knot(e, 5) - time) as f32;
    let f3 = (0.0f32 + r3 * f1) / (r3 + a2);
    let b0 = 0.0f32 + r3 * f3;
    let f4 = (a1 * f1 + r4 * f2) / (r4 + a1);
    let b1 = a2 * f3 + r4 * f4;
    let f5 = (a0 * f2) / (r5 + a0);
    let b2 = a1 * f4 + r5 * f5;
    let b3 = a0 * f5;
    let p0 = load4(e, points);
    let p1 = load4(e, points + 0x10);
    let p2 = load4(e, points + 0x20);
    let p3 = load4(e, points + 0x30);
    let sum = spline_add(spline_mul([b1; 4], p1), spline_mul([b0; 4], p0));
    let sum = spline_add(sum, spline_mul([b2; 4], p2));
    store4(e, out, spline_add(sum, spline_mul([b3; 4], p3)));
}

// Typed from 00e33a30
#[allow(clippy::cast_possible_truncation)]
pub fn fill_static_lanes(
    e: &mut Engine,
    cursor: u32,
    key: u32,
    scale: f32,
    time: f32,
    mask: u32,
    kind: u32,
    defaults: u32,
    out: u32,
) {
    let flags = mask as u8;

    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let (degree_at, count_at, statics_at) = (frame, frame + 4, frame + 0x10);
        let (knots_at, points_at) = (frame + 0x20, frame + 0x40);
        let mut span = 0;
        if flags & 0xf0 != 0 {
            span = e
                .call(
                    KNOT_READ,
                    &args![cursor, count_at, degree_at, key, x87_quiet(scale), knots_at],
                )
                .u32();
        }
        let degree = e.mem.i32(degree_at);
        let count = e.mem.u32(count_at);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, align_four(at));
        let mut bounds = [[0.0f32; 2]; 3];
        for lane in 0..3u32 {
            let at = e.mem.u32(cursor);
            if flags & (1 << lane) != 0 {
                let value = x87_quiet_bits(e.mem.u32(at));
                e.mem.set_u32(statics_at + 4 * lane, value);
                e.mem.set_u32(cursor, at.wrapping_add(4));
            } else if flags & (0x10 << lane) != 0 {
                let minimum = x87_quiet(e.mem.f32(at));
                let maximum = x87_quiet(e.mem.f32(at.wrapping_add(4)));
                bounds[lane as usize] = [minimum, maximum];
                e.mem.set_u32(cursor, at.wrapping_add(8));
            }
        }
        if flags & 0xf0 == 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e3_46a0, crate::havok::animation_tracks::fill_default_lanes(e, crate::word_as(mask), crate::word_as(statics_at), crate::word_as(defaults), crate::word_as(out)); words mask, statics_at, defaults, out);
            return;
        }
        let width = table_word(e, BYTES_PER_COMPONENT, kind);
        let aligned = e.mem.u32(cursor).wrapping_add(1) & 0xffff_fffe;
        e.mem.set_u32(cursor, aligned);
        let components = table_word(e, COMPONENT_COUNTS, u32::from((flags >> 4) & 7));
        let mut data = span
            .wrapping_sub(degree as u32)
            .wrapping_mul(width)
            .wrapping_mul(components)
            .wrapping_add(aligned);
        if degree >= 0 {
            let inverted = !u32::from(flags);
            let default_lanes = ((inverted as i32 >> 4) as u32) & inverted & 0xf;
            let static_lanes = u32::from(flags & 0xf);
            for point in 0..=degree as u32 {
                let target = points_at + 16 * point;
                for lane in 0..3u32 {
                    if flags & (0x10 << lane) == 0 {
                        continue;
                    }
                    let fraction = if kind == 0 {
                        let step = f64::from(e.mem.u8(data));
                        data = data.wrapping_add(1);
                        (x87_step(step) / 255.0).value()
                    } else {
                        let step = f64::from(e.mem.u16(data));
                        data = data.wrapping_add(2);
                        (x87_step(step) / 65535.0).value()
                    };
                    let [minimum, maximum] = bounds[lane as usize];
                    let value = ((x87_step(f64::from(maximum)) - f64::from(minimum)) * fraction + f64::from(minimum)).single();
                    e.mem.set_f32(target + 4 * lane, value);
                }
                for lane in 0..4u32 {
                    if static_lanes & (1 << lane) != 0 {
                        let value = x87_quiet_bits(e.mem.u32(statics_at + 4 * lane));
                        e.mem.set_u32(target + 4 * lane, value);
                    } else if default_lanes & (1 << lane) != 0 {
                        let value = x87_quiet_bits(e.mem.u32(defaults.wrapping_add(4 * lane)));
                        e.mem.set_u32(target + 4 * lane, value);
                    }
                }
            }
        }
        let function = table_word(e, DEGREE_FUNCTIONS, degree as u32);
        e.call(
            function,
            &args![x87_quiet(time), degree, knots_at, points_at, out],
        );
        let advance = count
            .wrapping_add(1)
            .wrapping_mul(width)
            .wrapping_mul(components);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, at.wrapping_add(advance));
    });
}

// Typed from 00e33e10
pub fn sample_translation(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    read_vector_track(
        e,
        this.addr(),
        time,
        key,
        mask,
        kind,
        cursor,
        out,
        SPLINE_IDENTITY_TRANSFORM,
    );
}

// Typed from 00e33e90
pub fn hka_spline_compressed_animation_sample_scale(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    key: u32,
    mask: u32,
    kind: u32,
    cursor: u32,
    out: u32,
) {
    read_vector_track(
        e,
        this.addr(),
        time,
        key,
        mask,
        kind,
        cursor,
        out,
        IDENTITY_SCALE,
    );
}

// Typed from 00e33f90
pub fn sample_block_tracks(
    e: &mut Engine,
    frame: u32,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    chunk: u32,
) {
    let this = e.mem.u32(chunk);

    e.with_stack(0x10, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots, slots + 4, slots + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_4720,
            crate::havok::animation_tracks::hka_spline_compressed_animation_get_block_and_time(
                e,
                crate::word_as(this),
                crate::word_as(frame),
                crate::word_as(x87_quiet(time)),
                crate::word_as(cursor_at),
                crate::word_as(fraction_at),
                crate::word_as(key_at)
            )
        );
        let data = e.mem.u32(chunk + 0xc);
        let remainder = u32::from(e.mem.u8(chunk + 0x14));
        let headers = remainder.wrapping_add(data);
        let cursor = e.mem.u32(this + 0x34).wrapping_add(headers);
        e.mem.set_u32(cursor_at, cursor);
        let mut header_at = headers;
        let mut out = transforms;
        for _ in 0..transform_count {
            let header = header_bytes(e, header_at);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            header_at = header_at.wrapping_add(4);
            out = out.wrapping_add(0x30);
        }
        let float_offsets = e
            .mem
            .u32(chunk + 0x18)
            .wrapping_add(u32::from(e.mem.u8(chunk + 0x20)));
        let float_cursor = e
            .mem
            .u32(float_offsets)
            .wrapping_add(data)
            .wrapping_add(remainder);
        e.mem.set_u32(cursor_at, float_cursor);
        let transform_tracks = e.mem.u32(this + 0x10);
        let mut mask_at = data
            .wrapping_add(transform_tracks.wrapping_mul(4))
            .wrapping_add(remainder);
        let mut out = floats;
        for _ in 0..float_count {
            let byte = e.mem.u8(mask_at);
            mask_at = mask_at.wrapping_add(1);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            out = out.wrapping_add(4);
        }
    });
}

// Typed from 00e340e0
pub fn hka_spline_compressed_animation_sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    transform_count: u32,
    transforms: u32,
    float_count: u32,
    floats: u32,
    _unused_5: u32,
) {
    let this = this.addr();
    profile_record(e, PROFILE_LABEL);

    e.with_stack(0x10, |e, slots| {
        let slots = slots.addr();
        let (key_at, cursor_at, fraction_at, block_at) = (slots, slots + 4, slots + 8, slots + 12);
        e.mem.set_u32(key_at, time.to_bits());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e2_f7c0,
            crate::havok::animation_tracks::hka_animation_get_frame_and_delta(
                e,
                crate::word_as(this),
                crate::word_as(x87_quiet(time)),
                crate::word_as(block_at),
                crate::word_as(key_at)
            )
        );
        let frame = e.mem.u32(block_at);
        let delta = x87_quiet(e.mem.f32(key_at));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e3_4720,
            crate::havok::animation_tracks::hka_spline_compressed_animation_get_block_and_time(
                e,
                crate::word_as(this),
                crate::word_as(frame),
                crate::word_as(delta),
                crate::word_as(block_at),
                crate::word_as(fraction_at),
                crate::word_as(key_at)
            )
        );
        let block = e.mem.u32(block_at);
        let data = e.mem.u32(this + 0x74);
        let offsets = e.mem.u32(this + 0x44);
        let transform_offset = e.mem.u32(this + 0x34);
        let cursor = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(transform_offset)); registers data, offsets, block, transform_offset)
            .u32();
        e.mem.set_u32(cursor_at, cursor);
        let headers = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(0x8000_0000u32)); registers data, offsets, block, 0x8000_0000u32)
            .u32();
        if cursor == 0 || headers == 0 {
            profile_record(e, PROFILE_END);
            return;
        }
        let mut header_at = headers;
        let mut out = transforms;
        for _ in 0..transform_count {
            let header = header_bytes(e, header_at);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            header_at = header_at.wrapping_add(4);
            out = out.wrapping_add(0x30);
        }
        let block = e.mem.u32(block_at);
        let block_start = e.mem.u32(offsets.wrapping_add(block.wrapping_mul(4)));
        let float_offset = e
            .mem
            .u32(e.mem.u32(this + 0x50).wrapping_add(block.wrapping_mul(4)));
        let float_cursor = float_offset.wrapping_add(data).wrapping_add(block_start);
        e.mem.set_u32(cursor_at, float_cursor);
        let transform_tracks = e.mem.u32(this + 0x10);
        let mut mask_at = data
            .wrapping_add(transform_tracks.wrapping_mul(4))
            .wrapping_add(block_start);
        let mut out = floats;
        for _ in 0..float_count {
            let byte = e.mem.u8(mask_at);
            mask_at = mask_at.wrapping_add(1);
            let fraction = x87_quiet(e.mem.f32(fraction_at));
            let key = e.mem.u32(key_at);
            sample_float_track(e, this, fraction, key, byte, cursor_at, out);
            out = out.wrapping_add(4);
        }
        profile_record(e, PROFILE_END);
    });
}

// Typed from 00e34310
pub fn hka_spline_compressed_animation_sample_individual_transform_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    indices: u32,
    count: u32,
    transforms: u32,
) {
    let this = this.addr();

    e.with_stack(0x14, |e, slots| {
        let slots = slots.addr();
        let (fraction_at, key_at, cursor_at) = (slots + 4, slots + 8, slots + 0x10);
        locate_block(e, this, time, slots);
        let mut out = transforms;
        for i in 0..count {
            let number = e.mem.u16(indices.wrapping_add(i.wrapping_mul(2))) as i16;
            let tracks = e.mem.i32(this + 0x10);
            if number < 0 || i32::from(number) >= tracks {
                for lane in 0..3 {
                    store4(e, out + 16 * lane, [0.0; 4]);
                }
            } else {
                let block = e.mem.u32(slots);
                let data = e.mem.u32(this + 0x74);
                let offsets = e.mem.u32(this + 0x44);
                let entry = (tracks as u32)
                    .wrapping_mul(block)
                    .wrapping_add(i32::from(number) as u32);
                let table = e.mem.u32(this + 0x5c);
                let value = e.mem.u32(table.wrapping_add(entry.wrapping_mul(4)));
                let cursor = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(value)); registers data, offsets, block, value)
                    .u32();
                e.mem.set_u32(cursor_at, cursor);
                let header_value = (i32::from(number) as u32).wrapping_mul(4);
                let header_at = engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_2fa0, crate::havok::mopp_queries::quaternion_dispatch::compute_packed_nurbs_offsets(e,crate::word_as(data),crate::word_as(offsets),crate::word_as(block),crate::word_as(header_value)); registers data, offsets, block, header_value)
                    .u32();
                let header = header_bytes(e, header_at);
                let fraction = x87_quiet(e.mem.f32(fraction_at));
                let key = e.mem.u32(key_at);
                sample_transform_track(e, this, fraction, key, header, cursor_at, out);
            }
            out = out.wrapping_add(0x30);
        }
    });
}

// Typed from 00e346a0
pub fn fill_default_lanes(e: &mut Engine, mask: u8, statics: u32, defaults: u32, out: u32) {
    let inverted = !u32::from(mask);
    let default_lanes = ((inverted as i32 >> 4) as u32) & inverted & 0xf;
    let static_lanes = u32::from(mask & 0xf);
    for lane in 0..4u32 {
        let source = if static_lanes & (1 << lane) != 0 {
            statics
        } else if default_lanes & (1 << lane) != 0 {
            defaults
        } else {
            continue;
        };
        let value = x87_quiet_bits(e.mem.u32(source.wrapping_add(4 * lane)));
        e.mem.set_u32(out.wrapping_add(4 * lane), value);
    }
}

// Typed from 00e34720
#[allow(clippy::cast_possible_truncation)]
pub fn hka_spline_compressed_animation_get_block_and_time(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    time: f32,
    block_out: u32,
    fraction_out: u32,
    byte_out: u32,
) -> u32 {
    let this = this.addr();
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    if frames == 0 {
        panic!("00e34720: division by zero (DIV by the frame count of a block)");
    }
    let quotient = frame / frames;
    let block = if (quotient as i32) <= 0 { 0 } else { quotient };
    e.mem.set_u32(block_out, block);
    let last = e.mem.u32(this + 0x2c).wrapping_sub(1);
    let block = if (block as i32) < (last as i32) {
        block
    } else {
        last
    };
    e.mem.set_u32(block_out, block);
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    let inside = frame.wrapping_sub(frames.wrapping_mul(block)) as i32;
    let mut sum = f64::from(inside);
    if inside < 0 {
        sum += 4_294_967_296.0;
    }
    let sum = (sum + f64::from(time)) as f32;
    let fraction = (f64::from(sum) * f64::from(e.mem.f32(this + 0x40))) as f32;
    e.mem.set_f32(fraction_out, fraction);
    let frames = e.mem.u32(this + 0x30).wrapping_sub(1);
    let scaled = (x87_step(f64::from(fraction))
        * f64::from(e.mem.f32(this + 0x3c))
        * f64::from(frames as i32))
    .value();
    e.mem.set_u8(
        byte_out,
        engine_core::x87::fistp_chop(scaled).to_le_bytes()[0],
    );
    byte_out
}

// Typed from 00e349a0
pub fn get_num_data_chunks(e: &mut Engine, this: Ptr, frame: u32, _unused_2: u32) -> u32 {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    let position = frame % block_size;
    if position + 1 != block_size {
        3
    } else {
        4
    }
}

// Typed from 00e349c0
#[allow(clippy::cast_possible_truncation)]
pub fn decompress_ov2(
    e: &mut Engine,
    dest: Ptr,
    count: u32,
    stride: u32,
    frames: u32,
    flags: u32,
    first: Ptr,
    second: Ptr,
    widths: Ptr,
    data: Ptr,
) {
    let default_byte = (flags >> 8) as u8;
    let second_byte = flags as u8;
    let mut dest = dest.addr();
    let mut offset = 0u32;
    let mut track = 0u32;
    if count == 0 {
        return;
    }
    loop {
        let from_first = x87_quiet_bits(e.mem.u32(first.addr() + 4 * track));
        let from_second = x87_quiet_bits(e.mem.u32(second.addr() + 4 * track));
        let first_byte = if widths.is_null() {
            default_byte
        } else {
            e.mem.u8(widths.addr() + track)
        };

        let size = e.with_stack(0x1c, |e, frame| {
            let record = frame.addr() + 0x10;
            e.mem.set_u8(record, first_byte);
            e.mem.set_u8(record + 1, second_byte);
            e.mem.set_u32(record + 4, from_second);
            e.mem.set_u32(record + 8, from_first);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_1660, crate::havok::animation_and_bounds::hkaexpandreal_packed_samples::hk_expand_real(e,crate::word_as(data.addr().wrapping_add(offset)),crate::word_as(record),crate::word_as(dest),crate::word_as(frames)));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00e5_92a0, crate::havok::animation_and_bounds::hkadelta_packed_samples::hk_inverse_delta_transform(e,crate::word_as(dest),crate::word_as(frames)));
            dest = dest.wrapping_add(stride.wrapping_mul(4));
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e5_1da0,
                crate::havok::methods::hk_calc_quantized_size(
                    e,
                    crate::word_as(frames),
                    crate::word_as(record)
                )
            ))
            .u32()
        });
        track += 1;
        offset = offset.wrapping_add(size);
        if track >= count {
            break;
        }
    }
}

// Typed from 00e34ab0
pub fn release_block(e: &mut Engine, anim: Ptr, frame: u32, holder: u32, floats: u32) -> u32 {
    let key = e
        .vcall(anim.addr(), SLOT_FULL_CACHE_KEY, &args![frame])
        .u32();
    let size = e
        .mem
        .u32(anim.addr() + BLOCK_SIZE)
        .wrapping_mul(floats)
        .wrapping_mul(4);
    cache_call(e, holder, 0x2c, &args![]);
    e.with_stack(0x20, |e, handle| {
        e.mem.set_u32(handle.addr(), floats);
        cache_call(e, holder, 0x1c, &args![handle.addr(), key, size]);
    });
    cache_call(e, holder, 0x30, &args![]).u32()
}

// Typed from 00e34b40
pub fn get_full_cache_key(e: &mut Engine, this: Ptr, frame: u32) -> u32 {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    (frame / block_size).wrapping_add(e.mem.u32(this.addr() + DATA))
}

// Typed from 00e34b50
pub fn clear_all_cache_keys(e: &mut Engine, this: Ptr, cache: Ptr) {
    let block_size = e.mem.u32(this.addr() + BLOCK_SIZE);
    let frames = e.vcall(this.addr(), SLOT_NUM_FRAMES, &args![]).u32();
    let size = e
        .mem
        .u32(this.addr() + FLOATS_PER_FRAME)
        .wrapping_mul(block_size)
        .wrapping_mul(4);
    let blocks = ((frames.wrapping_sub(1) as i32) / (block_size as i32)).wrapping_add(1);
    let mut block = 0i32;

    e.with_stack(8, |e, scratch| {
        while block < blocks {
            let key = e.mem.u32(this.addr() + DATA).wrapping_add(block as u32);
            e.vcall(cache.addr(), 0x14, &args![scratch.addr() + 3, key, size]);
            block += 1;
        }
    });
}

// Typed from 00e34c10
pub fn get_data_chunks(
    e: &mut Engine,
    this: Ptr,
    frame: u32,
    _unused_2: u32,
    out: Ptr,
    count: u32,
) {
    let a = this.addr();
    let o = out.addr();
    e.mem.set_u8(o + 8, (a & 0xf) as u8);
    e.mem.set_u32(o, a);
    e.mem.set_u32(o + 4, 0x80);
    let data = e.mem.u32(a + DATA);
    e.mem.set_u32(o + 0xc, data);
    let static_size = e.mem.u32(a + STATIC_DATA_SIZE).wrapping_add(0xf) & 0xffff_fff0;
    e.mem.set_u8(o + 0x14, (data & 0xf) as u8);
    e.mem.set_u32(o + 0x10, static_size);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let block = frame / block_size;
    let frames = e.mem.u32(a + NUM_FRAMES);
    let blocks = (frames.wrapping_add(block_size).wrapping_sub(1) as i32) / (block_size as i32);
    let blocks = blocks as u32;
    typed_call!(
        super::FAMILY,
        0x00e3_4bb0,
        super::vehicle_meshes::delta_animation_block_range(
            e,
            this,
            block,
            blocks,
            Ptr::new(o + 0x18)
        )
    );
    if count == 4 {
        typed_call!(
            super::FAMILY,
            0x00e3_4bb0,
            super::vehicle_meshes::delta_animation_block_range(
                e,
                this,
                block.wrapping_add(1) % blocks,
                blocks,
                Ptr::new(o + 0x24)
            )
        );
    }
}

// Typed from 00e34c90
pub fn get_max_size_of_combined_data_chunks(e: &mut Engine, this: Ptr) -> i32 {
    let a = this.addr();
    let frames = e.mem.u32(a + NUM_FRAMES);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let blocks = (frames.wrapping_add(block_size).wrapping_sub(1) as i32) / (block_size as i32);
    let blocks = blocks as u32;
    let mut maximum = 0i32;
    if blocks == 0 {
        return 0;
    }
    let static_size = e.mem.u32(a + STATIC_DATA_SIZE).wrapping_add(0xf) & 0xffff_fff0;

    e.with_stack(0x24, |e, frame| {
        let chunk = frame.addr() + 0x18;
        let mut block = 0u32;
        loop {
            e.mem.set_u32(chunk, 0);
            e.mem.set_u32(chunk + 4, 0);
            e.mem.set_u8(chunk + 8, 0);
            typed_call!(
                super::FAMILY,
                0x00e3_4bb0,
                super::vehicle_meshes::delta_animation_block_range(
                    e,
                    this,
                    block,
                    blocks,
                    Ptr::new(chunk)
                )
            );
            let mut total = e
                .mem
                .u32(chunk + 4)
                .wrapping_add(static_size)
                .wrapping_add(0x80);
            if block < blocks.wrapping_sub(1) {
                typed_call!(
                    super::FAMILY,
                    0x00e3_4bb0,
                    super::vehicle_meshes::delta_animation_block_range(
                        e,
                        this,
                        block + 1,
                        blocks,
                        Ptr::new(chunk)
                    )
                );
                total = total.wrapping_add(e.mem.u32(chunk + 4));
            }
            if total as i32 > maximum {
                maximum = total as i32;
            }
            block += 1;
            if block >= blocks {
                break;
            }
        }
    });
    maximum
}

// Typed from 00e34d80
pub fn decompress_block_to_cache_ov2(e: &mut Engine, anim: Ptr, frame: u32, dest: Ptr, count: u32) {
    let a = anim.addr();
    profile_record_stamp(e, LABEL_DECOMPRESS_BLOCK_CACHE);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let num_frames = e.mem.u32(a + NUM_FRAMES);
    let mut block = frame / block_size;
    let mut in_block = block_size;
    if (block_size as i32) > (num_frames as i32) {
        in_block = num_frames;
        block = 0;
    }
    let first_frame = block_size.wrapping_mul(block);
    if (first_frame.wrapping_add(in_block) as i32) > (num_frames as i32) {
        in_block = num_frames.wrapping_sub(first_frame);
    }
    let data = e.mem.u32(a + DATA);

    let flags = u32::from(e.mem.u8(a + QUANTISATION_BYTE_0)) << 8
        | u32::from(e.mem.u8(a + QUANTISATION_BYTE_1));
    let first = e.mem.u32(a + FIRST_FLOAT_ARRAY).wrapping_add(data);
    let second = e.mem.u32(a + SECOND_FLOAT_ARRAY).wrapping_add(data);
    let widths = e.mem.u32(a + BYTE_ARRAY).wrapping_add(data);
    let block_data = e
        .mem
        .u32(a + BLOCK_BYTES)
        .wrapping_mul(block)
        .wrapping_add(e.mem.u32(a + STATIC_DATA_SIZE))
        .wrapping_add(data);
    typed_call!(crate::havok::FAMILY, 0x00e3_49c0, crate::havok::animation_tracks::decompress_ov2(e,
        dest,
        count,
        block_size,
        in_block,
        flags,
        Ptr::new(first),
        Ptr::new(second),
        Ptr::new(widths),
        Ptr::new(block_data)); inline);
    profile_record_stamp(e, LABEL_END);
}

// Typed from 00e34e80
pub fn retrieve_from_cache_ov2(
    e: &mut Engine,
    holder: u32,
    anim: Ptr,
    frame: u32,
    count: u32,
) -> u32 {
    e.with_stack(0x20, |e, slot| {
        let slot = slot.addr();
        e.mem.set_u32(slot, anim.addr());
        e.mem.set_u32(slot + 4, frame);
        e.mem.set_u32(slot + 8, count);
        if let Some(stamp) = profile_record_stamp(e, LABEL_CACHE) {
            e.mem.set_u32(slot, stamp);
        }
        let key = e
            .vcall(anim.addr(), SLOT_FULL_CACHE_KEY, &args![frame])
            .u32();
        let size = e
            .mem
            .u32(anim.addr() + BLOCK_SIZE)
            .wrapping_mul(count)
            .wrapping_mul(4);
        cache_call(e, holder, 0x2c, &args![]);
        let pending = cache_call(e, holder, 0x28, &args![slot, key, size]).u32();
        if e.mem.u8(pending) != 0 {
            cache_call(e, holder, 0x30, &args![]);
            profile_record_stamp(e, LABEL_END);
            return 0;
        }
        let existing = cache_call(e, holder, 0xc, &args![key, size]).u32();
        if existing != 0 {
            cache_call(e, holder, 0x18, &args![slot + 8, key, size]);
            cache_call(e, holder, 0x30, &args![]);
            profile_record_stamp(e, LABEL_END);
            return existing;
        }
        let fresh = cache_call(e, holder, 0x10, &args![key, size]).u32();
        if fresh == 0 {
            cache_call(e, holder, 0x30, &args![]);
            profile_record_stamp(e, LABEL_END);
            return 0;
        }
        cache_call(e, holder, 0x18, &args![slot, key, size]);
        cache_call(e, holder, 0x20, &args![slot, key, size]);
        cache_call(e, holder, 0x30, &args![]);
        let block_frame = e.mem.u32(slot + 4);
        let block_count = e.mem.u32(slot + 8);
        typed_call!(crate::havok::FAMILY, 0x00e3_4d80, crate::havok::animation_tracks::decompress_block_to_cache_ov2(e, anim, block_frame, Ptr::new(fresh), block_count); inline);
        cache_call(e, holder, 0x2c, &args![]);
        cache_call(e, holder, 0x24, &args![slot + 8, key, size]);
        cache_call(e, holder, 0x30, &args![]);
        profile_record_stamp(e, LABEL_END);
        fresh
    })
}

// Typed from 00e35050
pub fn swap_animation_endian(e: &mut Engine, this: Ptr) {
    let a = this.addr();
    if e.mem.u32(a + SWAP_FLAG) != 4 {
        return;
    }
    let data = e.mem.u32(a + DATA);
    if e.mem.u8(data) == 0 {
        return;
    }
    let tracks = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
    let floats = e.mem.u32(a + NUM_FLOAT_TRACKS);
    let values = data.wrapping_add(4);
    let mut index = 0i32;
    if (tracks.wrapping_add(floats) as i32) > 0 {
        loop {
            let at = values.wrapping_add((index as u32).wrapping_mul(2));
            let word = e.mem.u16(at);
            e.mem.set_u16(at, word.swap_bytes());
            let total = e
                .mem
                .u32(a + NUM_TRANSFORM_TRACKS)
                .wrapping_add(e.mem.u32(a + NUM_FLOAT_TRACKS));
            index += 1;
            if index >= total as i32 {
                break;
            }
        }
    }

    e.with_stack(0x58, |e, frame| {
        let stats = frame.addr() + 0x20;
        for word in 0..14 {
            e.mem.set_u32(stats + 4 * word, 0);
        }
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_ebb0, crate::havok::spline_and_track_analysis::hkatrackanalysis_link::statistics_with_float_tracks(e,crate::word_as(values),crate::word_as(values.wrapping_add(tracks.wrapping_mul(2))),crate::word_as(tracks),crate::word_as(floats),crate::word_as(stats)));
        let stat = |e: &Engine, index: u32| e.mem.u32(stats + 4 * index);
        let static_total = stat(e, 2)
            .wrapping_add(stat(e, 3))
            .wrapping_add(stat(e, 1))
            .wrapping_add(stat(e, 0));
        let mut at = e.mem.u32(a + STATIC_FLOATS).wrapping_add(data);
        let mut done = 0u32;
        if (static_total as i32) >= 4 {
            let groups = (static_total.wrapping_sub(4) >> 2) + 1;
            done = groups * 4;
            for _ in 0..groups {
                for lane in 0..4 {
                    swap_float_word(e, at.wrapping_add(4 * lane));
                }
                at = at.wrapping_add(0x10);
            }
        }
        if (done as i32) < (static_total as i32) {
            for _ in 0..static_total.wrapping_sub(done) {
                swap_float_word(e, at);
                at = at.wrapping_add(4);
            }
        }
        let array_total = stat(e, 10)
            .wrapping_add(stat(e, 9))
            .wrapping_add(stat(e, 8))
            .wrapping_add(stat(e, 7));
        let mut first = e.mem.u32(a + FIRST_FLOAT_ARRAY).wrapping_add(data);
        let mut second = e.mem.u32(a + SECOND_FLOAT_ARRAY).wrapping_add(data);
        let mut done = 0u32;
        if (array_total as i32) >= 4 {
            let groups = (array_total.wrapping_sub(4) >> 2) + 1;
            done = groups * 4;
            for _ in 0..groups {
                for lane in 0..4 {
                    swap_float_word(e, first.wrapping_add(4 * lane));
                    swap_float_word(e, second.wrapping_add(4 * lane));
                }
                first = first.wrapping_add(0x10);
                second = second.wrapping_add(0x10);
            }
        }
        if done < array_total {
            for _ in 0..array_total - done {
                swap_float_word(e, first);
                swap_float_word(e, second);
                first = first.wrapping_add(4);
                second = second.wrapping_add(4);
            }
        }
    });
}

// Typed from 00e354b0
#[allow(clippy::cast_possible_truncation)]
pub fn sample_delta_chunks(
    e: &mut Engine,
    frame: u32,
    delta: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    chunks: Ptr,
    num_chunks: u32,
) {
    let c = chunks.addr();
    let anim = e.mem.u32(c).wrapping_add(u32::from(e.mem.u8(c + 8)));
    profile_record_pair(e, LABEL_SAMPLE_CHUNK, LABEL_STATIC);
    let base = u32::from(e.mem.u8(c + 0x14)).wrapping_add(e.mem.u32(c + 0xc));
    let track_data = e.mem.u32(anim + TRACK_DESCRIPTION).wrapping_add(base);
    let static_floats = e.mem.u32(anim + STATIC_FLOATS).wrapping_add(base);
    let mut float_count = e.mem.u32(anim + FLOATS_PER_FRAME);
    let own_transforms = e.mem.u32(anim + NUM_TRANSFORM_TRACKS);
    if num_transforms != own_transforms || num_floats != e.mem.u32(anim + NUM_FLOAT_TRACKS) {
        float_count = recount_floats(e, track_data, own_transforms, num_transforms, num_floats);
    }
    profile_record_stamp(e, LABEL_DECOMPRESS_CHUNK);
    let block_size = e.mem.u32(anim + BLOCK_SIZE);
    let omt = (1.0 - f64::from(delta)) as f32;
    let block_floats = block_size.wrapping_mul(float_count);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let block_buffer = e.mem.u32(router);
    let rounded = block_floats.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(block_buffer));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let out = e.mem.u32(router);
    let rounded = float_count.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, rounded.wrapping_add(out));
    let num_frames = e.mem.u32(anim + NUM_FRAMES);
    let mut in_block = block_size;
    if (block_size as i32) > (num_frames as i32) {
        in_block = num_frames;
    } else {
        let block = frame / block_size;
        if (block.wrapping_add(1).wrapping_mul(block_size) as i32) > (num_frames as i32) {
            in_block = num_frames.wrapping_sub(block.wrapping_mul(block_size));
        }
    }

    let flags = u32::from(e.mem.u8(anim + QUANTISATION_BYTE_0)) << 8
        | u32::from(e.mem.u8(anim + QUANTISATION_BYTE_1));
    let first = e.mem.u32(anim + FIRST_FLOAT_ARRAY).wrapping_add(base);
    let second = e.mem.u32(anim + SECOND_FLOAT_ARRAY).wrapping_add(base);
    let widths = e.mem.u32(anim + BYTE_ARRAY).wrapping_add(base);

    let chunk_data =
        |e: &Engine, at: u32| u32::from(e.mem.u8(c + at + 8)).wrapping_add(e.mem.u32(c + at));
    let own_block = chunk_data(e, 0x18);
    typed_call!(crate::havok::FAMILY, 0x00e3_49c0, crate::havok::animation_tracks::decompress_ov2(e,
        Ptr::new(block_buffer),
        float_count,
        block_size,
        in_block,
        flags,
        Ptr::new(first),
        Ptr::new(second),
        Ptr::new(widths),
        Ptr::new(own_block)); inline);
    let stride = e.mem.u32(anim + BLOCK_SIZE);
    let position = frame % stride;
    if num_chunks == 3 {
        let mut index = position;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let result = blend(e.mem.f32(at), e.mem.f32(at.wrapping_add(4)), omt, delta);
            e.mem.set_f32(out.wrapping_add(4 * value), result);
            index = index.wrapping_add(stride);
        }
    } else {
        let mut index = position;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let scaled = (f64::from(e.mem.f32(at)) * f64::from(omt)) as f32;
            e.mem.set_f32(out.wrapping_add(4 * value), scaled);
            index = index.wrapping_add(stride);
        }
        let next_block = chunk_data(e, 0x24);
        let next = frame.wrapping_add(1) / stride;
        let own_frames = e.mem.u32(anim + NUM_FRAMES);
        let end = next
            .wrapping_add(1)
            .wrapping_mul(e.mem.u32(anim + BLOCK_SIZE));
        if (end as i32) > (own_frames as i32) {
            in_block = own_frames.wrapping_sub(next.wrapping_mul(stride));
        }
        typed_call!(crate::havok::FAMILY, 0x00e3_49c0, crate::havok::animation_tracks::decompress_ov2(e,
            Ptr::new(block_buffer),
            float_count,
            block_size,
            in_block,
            flags,
            Ptr::new(first),
            Ptr::new(second),
            Ptr::new(widths),
            Ptr::new(next_block)); inline);
        let step = e.mem.u32(anim + BLOCK_SIZE);
        let mut index = 0u32;
        for value in 0..float_count {
            let at = block_buffer.wrapping_add(index.wrapping_mul(4));
            let target = out.wrapping_add(4 * value);
            let added = (x87_step(f64::from(e.mem.f32(at))) * f64::from(delta)
                + f64::from(e.mem.f32(target)))
            .value();
            e.mem.set_f32(target, added as f32);
            index = index.wrapping_add(step);
        }
    }
    profile_record_stamp(e, LABEL_RECOMPOSE_CHUNK);
    let input = RecomposeInput {
        transforms: num_transforms,
        floats: num_floats,
        track_data,
        own_transforms: e.mem.u32(anim + NUM_TRANSFORM_TRACKS),
        static_floats,
        static_range: e.mem.u32(anim + RECOMPOSE_STATIC_RANGE),
        dynamic: out,
        dynamic_range: e.mem.u32(anim + RECOMPOSE_DYNAMIC_RANGE),
    };
    let description = recompose_description(e, &input);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_f640, crate::havok::spline_and_track_analysis::hkatrackanalysis_dispatch::track_analysis_recompose(e,crate::word_as(description),crate::word_as(transforms_out),crate::word_as(floats_out)));
    e.mem.free(description);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, out);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, block_buffer);
    profile_record_stamp(e, LABEL_SAMPLE_END);
}

// Typed from 00e359f0
#[allow(clippy::cast_possible_truncation)]
pub fn sample_partial_tracks(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    num_transforms: u32,
    transforms_out: u32,
    num_floats: u32,
    floats_out: u32,
    cache: u32,
) {
    let a = this.addr();
    profile_record_pair(e, LABEL_SAMPLE, LABEL_STATIC);
    let track_data = e
        .mem
        .u32(a + TRACK_DESCRIPTION)
        .wrapping_add(e.mem.u32(a + DATA));
    let own_transforms = e.mem.u32(a + NUM_TRANSFORM_TRACKS);
    let own_floats = e.mem.u32(a + FLOATS_PER_FRAME);
    let mut float_count = own_floats;
    if num_transforms != own_transforms || num_floats != e.mem.u32(a + NUM_FLOAT_TRACKS) {
        float_count = recount_floats(e, track_data, own_transforms, num_transforms, num_floats);
    }
    profile_record_stamp(e, LABEL_DECOMPRESS);

    let words = e.mem.alloc(0x20);
    let holder = words + 0x14;
    let delta_word = words + 0x18;
    let time_bits = x87_quiet_bits(time.to_bits());
    e.mem.set_u32(words, time_bits);
    e.mem.set_u32(holder, cache);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00e2_f7c0,
        crate::havok::animation_tracks::hka_animation_get_frame_and_delta(
            e,
            crate::word_as(this),
            crate::word_as(time_bits),
            crate::word_as(words),
            crate::word_as(delta_word)
        )
    );
    let delta = e.mem.f32(delta_word);
    let omt = (1.0 - f64::from(delta)) as f32;
    let arrays = e.mem.alloc(0x20);
    let out_array = arrays;
    let block_array = arrays + 0x10;
    local_array_init(e, out_array, float_count);
    let block_floats = e.mem.u32(a + BLOCK_SIZE).wrapping_mul(float_count);
    local_array_init(e, block_array, block_floats);
    let frame = e.mem.u32(words);
    let buffer = e.mem.u32(block_array);
    let block = fetch_block(e, this, holder, frame, own_floats, float_count, buffer);
    profile_record_stamp(e, LABEL_INTERPOLATE);
    let out = e.mem.u32(out_array);
    let block_size = e.mem.u32(a + BLOCK_SIZE);
    let position = frame % block_size;
    if position + 1 != block_size {
        let mut index = position;
        for value in 0..float_count {
            let at = block.wrapping_add(index.wrapping_mul(4));
            let result = blend(e.mem.f32(at), e.mem.f32(at.wrapping_add(4)), omt, delta);
            e.mem.set_f32(out.wrapping_add(4 * value), result);
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if block != e.mem.u32(block_array) {
            typed_call!(crate::havok::FAMILY, 0x00e3_4ab0, crate::havok::animation_tracks::release_block(e, this, frame, holder, own_floats); inline);
        }
    } else {
        let mut index = position;
        for value in 0..float_count {
            let at = block.wrapping_add(index.wrapping_mul(4));
            let scaled = (f64::from(e.mem.f32(at)) * f64::from(omt)) as f32;
            e.mem.set_f32(out.wrapping_add(4 * value), scaled);
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if block != e.mem.u32(block_array) {
            typed_call!(crate::havok::FAMILY, 0x00e3_4ab0, crate::havok::animation_tracks::release_block(e, this, frame, holder, own_floats); inline);
        }
        profile_record_stamp(e, LABEL_DECOMPRESS);
        let next = frame.wrapping_add(1);
        e.mem.set_u32(words, next);
        let buffer = e.mem.u32(block_array);
        let following = fetch_block(e, this, holder, next, own_floats, float_count, buffer);
        profile_record_stamp(e, LABEL_INTERPOLATE);
        let mut index = 0u32;
        for value in 0..float_count {
            let at = following.wrapping_add(index.wrapping_mul(4));
            let target = out.wrapping_add(4 * value);
            let added = (x87_step(f64::from(e.mem.f32(at))) * f64::from(delta)
                + f64::from(e.mem.f32(target)))
            .value();
            e.mem.set_f32(target, added as f32);
            index = index.wrapping_add(e.mem.u32(a + BLOCK_SIZE));
        }
        if following != e.mem.u32(block_array) {
            let held = e.mem.u32(words);
            typed_call!(crate::havok::FAMILY, 0x00e3_4ab0, crate::havok::animation_tracks::release_block(e, this, held, holder, own_floats); inline);
        }
    }

    profile_record_stamp(e, LABEL_RECOMPOSE);
    let input = RecomposeInput {
        transforms: num_transforms,
        floats: num_floats,
        track_data,
        own_transforms: e.mem.u32(a + NUM_TRANSFORM_TRACKS),
        static_floats: e
            .mem
            .u32(a + STATIC_FLOATS)
            .wrapping_add(e.mem.u32(a + DATA)),
        static_range: e.mem.u32(a + RECOMPOSE_STATIC_RANGE),
        dynamic: out,
        dynamic_range: e.mem.u32(a + RECOMPOSE_DYNAMIC_RANGE),
    };
    let description = recompose_description(e, &input);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_f640, crate::havok::spline_and_track_analysis::hkatrackanalysis_dispatch::track_analysis_recompose(e,crate::word_as(description),crate::word_as(transforms_out),crate::word_as(floats_out)));
    e.mem.free(description);
    profile_record_stamp(e, LABEL_SAMPLE_END);
    local_array_release(e, block_array, true);
    local_array_release(e, out_array, false);
    e.mem.free(arrays);
    e.mem.free(words);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00cd_9f10, set_local_pose(Ptr, Ptr)),
        entry!(0x00cd_9f60, set_model_pose(Ptr, Ptr)),
        entry!(0x00cd_9fb0, local_transform(Ptr) -> u32),
        entry!(0x00cd_a110, hka_pose_set_to_reference_pose(Ptr)),
        entry!(0x00cd_a180, hka_pose_calculate_bone_model_space(Ptr, i32) -> u32),
        entry!(0x00cd_a340, hka_pose_sync_model_space(Ptr)),
        entry!(0x00cd_a4c0, restore_reference_translations(Ptr)),
        entry!(0x00cd_a610, pose_bounds(Ptr, Ptr)),
        entry!(0x00cd_a690, hka_pose_sync_local_space(Ptr)),
        entry!(0x00cd_a8e0, hka_pose_access_bone_local_space(Ptr, i32) -> u32),
        entry!(0x00cd_ad80, synchronize_local_pose(Ptr, i32, u32) -> u32),
        entry!(0x00cd_b150, resize_pose(Ptr, u32, u32, Ptr)),
        entry!(0x00cd_d390, hka_skeleton_utils_find_bone_with_name(Ptr, u32, u32) -> u32),
        entry!(0x00cd_d410, flag_descendants(Ptr, i32, u32, u8)),
        entry!(0x00cd_d600, accumulated_scale(Ptr, u32, i32, u32)),
        entry!(0x00cd_d660, normalize_rotations(u32, i32)),
        entry!(
            0x00cd_dad0,
            hka_skeleton_utils_transform_local_pose_to_world_pose(i32, u32, u32, u32, u32)
        ),
        entry!(0x00cd_dbf0, compose_ancestors(i32, u32, u32, u32)),
        entry!(
            0x00cd_dd20,
            hka_skeleton_utils_transform_world_pose_to_local_pose(i32, u32, u32, u32, u32)
        ),
        entry!(0x00cd_df20, transform_pose(i32, u32, u32, u32)),
        entry!(0x00cd_e010, untransform_pose(i32, u32, u32, u32)),
        entry!(0x00cd_e1d0, place_flagged_bones(Ptr, u32)),
        entry!(0x00cd_e2d0, write_flagged_bones(Ptr, u32, u32)),
        entry!(
            0x00cd_e450,
            hka_skeleton_utils_get_descendants(Ptr, u32, u32, bool)
        ),
        entry!(0x00cd_e740, interpolate_transform(u32, u32, u32, u32)),
        entry!(
            0x00e2_f7c0,
            hka_animation_get_frame_and_delta(Ptr, f32, u32, u32)
        ),
        entry!(0x00e2_f8c0, hka_wavelet_compressed_animation_get_num_data_chunks(Ptr, u32, u32) -> u32),
        entry!(0x00e2_f9f0, hka_wavelet_compressed_animation_get_full_cache_key(Ptr, u32) -> u32),
        entry!(
            0x00e2_fa00,
            hka_wavelet_compressed_animation_clear_all_cache_keys(Ptr, u32)
        ),
        entry!(
            0x00e2_fac0,
            hka_wavelet_compressed_animation_get_data_chunks(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00e2_fc10, swap_spline_endian(Ptr)),
        entry!(
            0x00e3_00b0,
            decompress(u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e3_0200,
            sample_wavelet_chunks(u32, f32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x00e3_06d0, decompress_block_to_cache(u32, u32, u32, u32)),
        entry!(0x00e3_07b0, retrieve_from_cache(u32, u32, u32, u32) -> u32),
        entry!(
            0x00e3_0980,
            hka_wavelet_compressed_animation_sample_partial_tracks(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_10c0,
            copy_transform_track(u32, i32, i32, i32, i32, u32, u32, u32)
        ),
        entry!(0x00e3_1180, copy_float_track(u32, i32, i32, i32, i32, u32)),
        entry!(0x00e3_11f0, find_outlying_lanes(u32, u32, u32, f32, u32) -> u8),
        entry!(0x00e3_1410, vector_mean(u32, u32) -> u32),
        entry!(0x00e3_1470, vector_minimum(u32, u32) -> u32),
        entry!(0x00e3_14c0, vector_maximum(u32, u32) -> u32),
        entry!(
            0x00e3_19e0,
            write_normalized_vectors(Ptr, u8, u32, u32, i32, u32)
        ),
        entry!(
            0x00e3_1b20,
            write_quantized_bounds(Ptr, u8, u32, u32, u32, u32, i32, u32)
        ),
        entry!(0x00e3_1ca0, write_quantized_track(Ptr, u32, u32, u32)),
        entry!(
            0x00e3_1d50,
            hka_spline_compressed_animation_initialize(Ptr, u32, u32, u32)
        ),
        entry!(0x00e3_2af0, hka_spline_compressed_animation_constructor(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e3_2d90, find_knot_span(u32, u32, u32, u32) -> u32),
        entry!(
            0x00e3_3030,
            decode_control_points(u32, u32, u32, i32, u32, u32)
        ),
        entry!(0x00e3_3400, hka_spline_compressed_animation_get_max_size_of_combined_data_chunks(Ptr) -> u32),
        entry!(0x00e3_3440, evaluate_basis(f32, i32, u32, u32, u32)),
        entry!(0x00e3_3760, blend_cubic_points(f32, u32, u32, u32, u32)),
        entry!(
            0x00e3_3a30,
            fill_static_lanes(u32, u32, f32, f32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e3_3e10,
            sample_translation(Ptr, f32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e3_3e90,
            hka_spline_compressed_animation_sample_scale(Ptr, f32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e3_3f90,
            sample_block_tracks(u32, f32, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00e3_40e0,
            hka_spline_compressed_animation_sample_partial_tracks(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ),
        entry!(
            0x00e3_4310,
            hka_spline_compressed_animation_sample_individual_transform_tracks(
                Ptr, f32, u32, u32, u32
            )
        ),
        entry!(0x00e3_46a0, fill_default_lanes(u8, u32, u32, u32)),
        entry!(0x00e3_4720, hka_spline_compressed_animation_get_block_and_time(Ptr, u32, f32, u32, u32, u32) -> u32),
        entry!(0x00e3_49a0, get_num_data_chunks(Ptr, u32, u32) -> u32),
        entry!(
            0x00e3_49c0,
            decompress_ov2(Ptr, u32, u32, u32, u32, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00e3_4ab0, release_block(Ptr, u32, u32, u32) -> u32),
        entry!(0x00e3_4b40, get_full_cache_key(Ptr, u32) -> u32),
        entry!(0x00e3_4b50, clear_all_cache_keys(Ptr, Ptr)),
        entry!(0x00e3_4c10, get_data_chunks(Ptr, u32, u32, Ptr, u32)),
        entry!(0x00e3_4c90, get_max_size_of_combined_data_chunks(Ptr) -> i32),
        entry!(
            0x00e3_4d80,
            decompress_block_to_cache_ov2(Ptr, u32, Ptr, u32)
        ),
        entry!(0x00e3_4e80, retrieve_from_cache_ov2(u32, Ptr, u32, u32) -> u32),
        entry!(0x00e3_5050, swap_animation_endian(Ptr)),
        entry!(
            0x00e3_54b0,
            sample_delta_chunks(u32, f32, u32, u32, u32, u32, Ptr, u32)
        ),
        entry!(
            0x00e3_59f0,
            sample_partial_tracks(Ptr, f32, u32, u32, u32, u32, u32)
        ),
    ]
}
