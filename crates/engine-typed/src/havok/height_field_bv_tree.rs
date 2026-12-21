//! `bhkTriSampledHeightFieldBvTreeShape`: the destructor, member/cinfo copies, stream functions,
//! clone and cinfo creation/free, the init of its three Havok objects, the viewer strings, and
//! `hkBSHeightFieldShape::collideSpheres`, the height field's sphere collision.
//! A `bhkTriSampledHeightFieldBvTreeShape` is a `bhkBvTreeShape` and a `bhkShape` (0x14
//! bytes): its Havok shape at `+8`, its construction info at `+0xC`.
//! Runs on the main and AI threads. `collideSpheres` is SSE lane maths, plus x87 steps for the
//! grid fractions, the plane height and the distance, each rounded to a float at its store.

use super::actions::count_up as increment_count;
use super::bshavok::{add_viewer_string, enter_scope, havok_allocate, leave_scope};
use super::convex_shape::cinfo_of;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_step;
use engine_core::x87::{
    rsqrt_estimate, x87_add, x87_load32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The base constructor the object constructor starts with (`00c87c30`).
/// The Havok constructors `Init` uses, all with `ECX` = the block: the height field
/// `(source, 2)` (`00d248a0`), the sampled collection `(height field, float)` (`00d26700`)
/// and the bounding-volume tree shape `(collection, flag)` (`00d26b50`).
const HK_COLLECTION_CONSTRUCT: u32 = 0x00d2_6700;
const HK_TREE_CONSTRUCT: u32 = 0x00d2_6b50;
/// `NiGetViewerString` (`00a7d330`, cdecl).
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_BV_TREE_SHAPE: u32 = 0x0104_dbac;
const VTABLE_TRI_SAMPLED_HEIGHT_FIELD: u32 = 0x0104_dac4;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_BV_TREE_SHAPE: u32 = 0x0126_82cc;
const COUNT_TRI_SAMPLED_HEIGHT_FIELD: u32 = 0x0126_834c;
/// The `hkBSHeightFieldShape` vtable.
const VTABLE_HK_HEIGHT_FIELD: u32 = 0x010c_853c;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_8350;
/// Constants of `Init` and `collideSpheres`: the float the collection is built with, the
/// double `1.0`, the zero, one and large floats of the default result, the float magic bias
/// (a vector of four) the sample coordinates are packed with, and the `3.0` and `0.5` of the
/// reciprocal square root refinement.
const COLLECTION_FLOAT: u32 = 0x0101_6248;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ZERO: u32 = 0x0101_1d78;
const ONE: u32 = 0x0101_2068;
const LARGE: u32 = 0x0104_da48;
const BIAS: u32 = 0x011b_1bd0;
const THREE: u32 = 0x0101_7718;
const HALF: u32 = 0x0101_6248;

type Vec4 = [u32; 4];

/// Byte-swaps the eight words at `cinfo + 0x10` in place and clears `cinfo + 0x40`.
fn swap_words(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..0x30).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
    e.mem.set_u32(cinfo + 0x40, 0);
}

/// The constructor `00cb05d0` has inline: the base constructor, `+0xC` and `+0x10` cleared,
/// then the `bhkShape`, `bhkBvTreeShape` and `bhkTriSampledHeightFieldBvTreeShape` vtables,
/// each with its live-object count raised.
fn construct(e: &mut Engine, block: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, VTABLE_SHAPE);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(block, VTABLE_BV_TREE_SHAPE);
    increment_count(e, COUNT_BV_TREE_SHAPE);
    e.mem.set_u32(block, VTABLE_TRI_SAMPLED_HEIGHT_FIELD);
    increment_count(e, COUNT_TRI_SAMPLED_HEIGHT_FIELD);
}

/// A value stored to a float slot and loaded back.
fn x87_round32(value: f64) -> f64 {
    x87_load32(x87_store32(value))
}

/// One lane of an SSE arithmetic instruction: a NaN in the destination operand wins
/// (quieted), then a NaN in the source operand, otherwise `op`.
pub(super) fn sse(dest: u32, source: u32, op: impl Fn(f32, f32) -> f32) -> u32 {
    let quiet = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet
    } else if f32::from_bits(source).is_nan() {
        source | quiet
    } else {
        op(f32::from_bits(dest), f32::from_bits(source)).to_bits()
    }
}

fn sse_add(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a + b)
}

fn sse_sub(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a - b)
}

fn sse_mul(dest: u32, source: u32) -> u32 {
    sse(dest, source, |a, b| a * b)
}

/// A packed instruction on every lane.
fn lanes(dest: Vec4, source: Vec4, op: fn(u32, u32) -> u32) -> Vec4 {
    [
        op(dest[0], source[0]),
        op(dest[1], source[1]),
        op(dest[2], source[2]),
        op(dest[3], source[3]),
    ]
}

fn read_vec4(e: &Engine, address: u32) -> Vec4 {
    [
        e.mem.u32(address),
        e.mem.u32(address + 4),
        e.mem.u32(address + 8),
        e.mem.u32(address + 12),
    ]
}

fn write_vec4(e: &mut Engine, mut address: u32, value: Vec4) {
    for lane in value {
        e.mem.set_u32(address, lane);
        address += 4;
    }
}

/// The height at the grid point `(x, z)`: virtual slot `0x34`, answering in `ST0`, stored
/// as a float by the caller. Answered as the stored bits.
fn corner(e: &mut Engine, shape: u32, x: i32, z: i32) -> u32 {
    x87_store32(e.vcall(shape, 0x34, &args![x as u32, z as u32]).f64())
}

/// The memory router's allocator (`00c85750`, `+0x10`).
pub(crate) fn allocator(e: &mut Engine) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.u32(router + 0x10)
}

// Typed from 00caff80
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRI_SAMPLED_HEIGHT_FIELD);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.global::<u32>(COUNT_TRI_SAMPLED_HEIGHT_FIELD);
    e.set_global(COUNT_TRI_SAMPLED_HEIGHT_FIELD, count.wrapping_sub(1));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4da0,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cafff0
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    cinfo_of(e, this);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4e50,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(process)
        )
    );
}

// Typed from 00cb0030
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4e10,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return;
    }
    let child = e.mem.u32(shape + 0x18);
    if child == 0 {
        return;
    }
    let source = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_6450,
        crate::havok::height_field::height_field_of(e, crate::word_as(child))
    )
    .addr();
    if source == 0 {
        return;
    }
    let upper = x87_load32(e.mem.u32(source + 0x58));
    let lower = x87_load32(e.mem.u32(source + 0x18));
    e.mem
        .set_u32(cinfo + 0x2c, x87_store32(x87_add(upper, lower)));
    let lower = x87_load32(e.mem.u32(source + 0x18));
    let upper = x87_load32(e.mem.u32(source + 0x58));
    e.mem
        .set_u32(cinfo + 0x28, x87_store32(x87_sub(lower, upper)));
    let row = e.mem.bytes(source + 0x20, 16);
    e.mem.write(cinfo + 0x10, &row);
    let word = e.mem.u32(source + 0x10);
    e.mem.set_u32(cinfo + 0x20, word);
    let word = e.mem.u32(source + 0x14);
    e.mem.set_u32(cinfo + 0x24, word);
    let word = e.mem.u32(source + 0x60);
    e.mem.set_u32(cinfo + 0x40, word);
}

// Typed from 00cb00a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4ec0,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_words(e, cinfo);
    }
}

// Typed from 00cb0120
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_words(e, cinfo);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_4f80,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_words(e, cinfo);
    }
}

// Typed from 00cb01f0
pub fn collide_spheres(e: &mut Engine, this: Ptr, input: u32, output: u32) {
    let shape = this.addr();
    let zero = e.mem.u32(ZERO);
    let default = [zero, e.mem.u32(ONE), zero, e.mem.u32(LARGE)];
    let mut sphere = e.mem.u32(input);
    let mut remaining = (e.mem.u32(input + 4) as i32).wrapping_sub(1);
    let mut result = output;
    while remaining >= 0 {
        write_vec4(e, result, default);
        let scale = read_vec4(e, shape + 0x30);
        let position = read_vec4(e, sphere);
        let scaled = lanes(position, scale, sse_mul);
        let offset = read_vec4(e, shape + 0x40);
        let shifted = lanes(lanes(position, offset, sse_add), scale, sse_mul);
        let bias = read_vec4(e, BIAS);
        let packed = lanes(shifted, bias, sse_add);
        let x_index = ((packed[0] >> 6) & 0xffff) as i32;
        let z_index = ((packed[2] >> 6) & 0xffff) as i32;
        let width = (e.mem.u32(shape + 0x10) as i32).wrapping_sub(1);
        let depth = (e.mem.u32(shape + 0x14) as i32).wrapping_sub(1);
        if x_index < width && z_index < depth {
            let fraction_x = x87_store32(x87_sub(x87_load32(scaled[0]), f64::from(x_index)));
            let fraction_z = x87_store32(x87_sub(x87_load32(scaled[2]), f64::from(z_index)));
            let flag = e.with_stack(4, |e, byte| {
                e.vcall(shape, 0x38, &args![byte]);
                e.mem.u8(byte.addr())
            });
            let fx = x87_load32(fraction_x);
            let fz = x87_load32(fraction_z);
            // The slopes along x and z, the plane height, the grid x the plane is taken
            // from and the height word it is taken at.
            let (slope_x, slope_z, height, plane_x, plane_y) = if flag != 0 {
                let h00 = corner(e, shape, x_index, z_index);
                let h11 = corner(e, shape, x_index + 1, z_index + 1);
                let (low, high) = (x87_load32(h00), x87_load32(h11));
                if fz < fx {
                    let h10 = x87_load32(corner(e, shape, x_index + 1, z_index));
                    let slope_x = x87_round32(x87_sub(h10, low));
                    let slope_z = x87_round32(x87_sub(high, h10));
                    let base = x87_add(low, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index,
                        h00,
                    )
                } else {
                    let h01 = x87_load32(corner(e, shape, x_index, z_index + 1));
                    let slope_x = x87_round32(x87_sub(high, h01));
                    let slope_z = x87_round32(x87_sub(h01, low));
                    let base = x87_add(low, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index,
                        h00,
                    )
                }
            } else {
                let h10_bits = corner(e, shape, x_index + 1, z_index);
                let h10 = x87_load32(h10_bits);
                let h01 = x87_load32(corner(e, shape, x_index, z_index + 1));
                let one = e.global::<f64>(ONE_DOUBLE);
                if x87_add(fz, fx) > one {
                    let h11 = x87_load32(corner(e, shape, x_index + 1, z_index + 1));
                    let slope_x = x87_round32(x87_sub(h11, h01));
                    let slope_z = x87_round32(x87_sub(h11, h10));
                    let base = x87_add(h10, x87_mul(slope_z, fz));
                    let along = x87_mul(x87_sub(fx, one), slope_x);
                    (
                        slope_x,
                        slope_z,
                        x87_add(along, base),
                        x_index + 1,
                        h10_bits,
                    )
                } else {
                    let h00 = x87_load32(corner(e, shape, x_index, z_index));
                    let slope_x = x87_round32(x87_sub(h10, h00));
                    let slope_z = x87_round32(x87_sub(h01, h00));
                    let base = x87_add(h00, x87_mul(slope_z, fz));
                    (
                        slope_x,
                        slope_z,
                        x87_add(base, x87_mul(slope_x, fx)),
                        x_index + 1,
                        h10_bits,
                    )
                }
            };
            let height_bits = x87_store32(height);
            e.mem
                .set_u32(result, crate::native::to_float(-slope_x).to_bits());
            e.mem
                .set_u32(result + 8, crate::native::to_float(-slope_z).to_bits());
            let slope = read_vec4(e, result);
            let weighted = lanes(scale, slope, sse_mul);
            let squares = lanes(weighted, weighted, sse_mul);
            let length = sse_add(squares[2], sse_add(squares[1], squares[0]));
            let estimate = rsqrt_estimate(f32::from_bits(length)).to_bits();
            let refined = sse_sub(
                e.mem.u32(THREE),
                sse_mul(sse_mul(length, estimate), estimate),
            );
            let inverse = sse_mul(sse_mul(e.mem.u32(HALF), estimate), refined);
            let factor = if f32::from_bits(length) == f32::from_bits(zero) {
                0
            } else {
                inverse
            };
            let normal = lanes([factor; 4], weighted, sse_mul);
            write_vec4(e, result, normal);
            let distance = if e.mem.u8(shape + 0x1c) == 0 {
                let above = x87_sub(x87_load32(scaled[1]), x87_load32(height_bits));
                let along = x87_mul(above, x87_load32(e.mem.u32(shape + 0x24)));
                x87_sub(along, x87_load32(e.mem.u32(sphere + 0xc)))
            } else {
                let point = [
                    (plane_x as f32).to_bits(),
                    plane_y,
                    (z_index as f32).to_bits(),
                    zero,
                ];
                let relative = lanes(scaled, point, sse_sub);
                let weights = read_vec4(e, shape + 0x20);
                let along = lanes(lanes(relative, weights, sse_mul), normal, sse_mul);
                let sum = sse_add(along[2], sse_add(along[1], along[0]));
                x87_sub(x87_load32(sum), x87_load32(e.mem.u32(sphere + 0xc)))
            };
            e.mem.set_u32(result + 0xc, x87_store32(distance));
        }
        sphere = sphere.wrapping_add(0x10);
        result = result.wrapping_add(0x10);
        remaining = remaining.wrapping_sub(1);
    }
}

// Typed from 00cb05d0
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    if block != 0 {
        construct(e, block);
    }
    e.vcall(this.addr(), 0xc4, &args![block, process]);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, saved);
    Ptr::new(block)
}

// Typed from 00cb06c0
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let heap = allocator(e);
        let block = e.vcall(heap, 4, &args![0x50u32]).u32();
        let cinfo = if block != 0 {
            engine_core::typed_call!(
                super::FAMILY,
                0x0062_2490,
                super::cell_mopp::construct_shape_info(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0030,
                copy_cinfo(e, this, cinfo)
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00cb0780
pub fn kill_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let saved = enter_scope(e);
    if flag & 0xff != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 {
            let heap = allocator(e);
            e.vcall(heap, 8, &args![cinfo, 0x30u32]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00cb0820
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let field = havok_allocate(e, 0x70);
    let source = if cinfo != 0 { cinfo + 0x10 } else { 0 };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_48a0, crate::havok::pair_sorting_helpers::support_92_builds_the_height_field_constants_query::builds_the_height_field_constants(e,crate::word_as(field),crate::word_as(source),crate::word_as(2u32)));
    let rows = f64::from(e.mem.i32(field + 0x14));
    e.mem.set_u32(field, VTABLE_HK_HEIGHT_FIELD);
    let word = e.mem.u32(source + 0x30);
    let rows_less_one = (x87_step(rows) - e.global::<f64>(ONE_DOUBLE)).value();
    e.mem.set_u32(field + 0x60, word);
    let truncated = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, rows_less_one)
    ))
    .u32();
    e.mem.set_u32(field + 0x64, truncated);
    let extent = x87_quiet_bits(e.mem.u32(source + 0x34));
    e.mem.set_u32(field + 0x68, extent);
    let collection_block = havok_allocate(e, 0x40);
    let collection_float = x87_quiet_bits(e.mem.u32(COLLECTION_FLOAT));
    let collection = e
        .call(
            HK_COLLECTION_CONSTRUCT,
            &args![collection_block, field, collection_float],
        )
        .u32();
    let tree_block = havok_allocate(e, 0x30);
    let tree = e
        .call(HK_TREE_CONSTRUCT, &args![tree_block, collection, 0u32])
        .u32();
    e.vcall(this.addr(), 0x8c, &args![tree]);
    e.call(REMOVE_REFERENCE, &args![tree]);
    e.call(REMOVE_REFERENCE, &args![collection]);
    e.call(REMOVE_REFERENCE, &args![field]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, saved);
}

// Typed from 00cb09b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_5190,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(list)
        )
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_text)); registers class_text).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, saved);
}
