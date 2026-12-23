//! `bhkTransformShape`: the destructor, equality thunk, matrix renormalize, stream endian
//! swap, allocate-and-construct, the member/cinfo copies, the binary stream functions, the
//! link object/link/release, the clone and cinfo creation, the Havok transform shape's init,
//! the display geometry and the viewer strings.
//! A `bhkTransformShape` is a `bhkShape` (0x14 bytes): its Havok shape at `+8`, its
//! construction info at `+0xC` and its material at `+0x10`. The Havok shape keeps the
//! wrapped child at `+0x14` (a `bhk` wrapper whose Havok object is at `+8`) and its 4x4
//! transform at `+0x30` (64 bytes; the translation row at `+0x60`). The construction info is
//! a 0x60-byte block: the child pointer at `+4` and the transform at `+0x10` (translation row
//! at `+0x40`).
//! Runs on the main and AI threads. The x87 multiply rounds to a float at its store; the
//! 16-byte vector moves are plain byte copies.

use super::actions::count_up as increment_count;
use super::bshavok::{add_viewer_string, copy_bytes, enter_scope, leave_scope};
use super::convex_shape::cinfo_of;
use super::convex_vertices_shape::x87_mul_bits;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The pooled allocator object at `011f6238` and its allocate method `(size)` (`00aa3e40`).
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
/// Two unnamed cdecl helpers: `(out, matrix)` writes 36 bytes (nine floats) for the 4x4
/// matrix (`00624b10`), and `(out, source)` writes 12 bytes (three floats, `00458620`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NODE_NAME: u32 = 0x010c_3f4c;
/// Imports: `InterlockedIncrement` and `InterlockedDecrement` (stdcall, one argument).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`00a7d330`, cdecl), `NiPoint3::GetViewerString` (`00a59af0`) and
/// `NiMatrix3::GetViewerString` (`00a598f0`), the last two with `this` the value and the
/// name pushed.
const POINT3_VIEWER_STRING: u32 = 0x00a5_9af0;
const MATRIX3_VIEWER_STRING: u32 = 0x00a5_98f0;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_TRANSFORM_SHAPE: u32 = 0x0106_6d44;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_TRANSFORM_SHAPE: u32 = 0x0126_81b0;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_81b4;
/// The identity transform used when there is no Havok shape (64 bytes).
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
/// The names the position and rotation viewer strings are made under.
const POSITION_NAME: u32 = 0x010c_6050;
const ROTATION_NAME: u32 = 0x010c_604c;

/// The wrapped child's Havok object: `this`, its Havok shape (`+8`), the child wrapper
/// (`+0x14`) and its Havok object (`+8`) in turn; 0 when any link is missing.
fn child_object(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return 0;
    }
    let wrapper = e.mem.u32(shape + 0x14);
    if wrapper == 0 {
        return 0;
    }
    e.mem.u32(wrapper + 8)
}

/// The address of the 64-byte transform of `this`: the Havok shape's `+0x30`, or the
/// default at `01268370` when there is no `this` or no Havok shape.
fn transform_of(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return DEFAULT_TRANSFORM;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        DEFAULT_TRANSFORM
    } else {
        shape + 0x30
    }
}

/// Byte-swaps the four words at `cinfo + 0x40` in place, then hands `cinfo + 0x10` to
/// `bhkStream::Endian`.
fn swap_transform(e: &mut Engine, cinfo: u32) {
    for offset in [0x40, 0x44, 0x48, 0x4c] {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
    typed_call!(super::FAMILY, 0x00c8_c020, endian(e, cinfo + 0x10));
}

/// The constructor `00c8c090` and `00c8c4d0` both have inline: the base constructor, `+0xC`
/// and `+0x10` cleared, then the `bhkShape` and `bhkTransformShape` vtables, each with its
/// live-object count raised.
fn construct(e: &mut Engine, block: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, VTABLE_SHAPE);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(block, VTABLE_TRANSFORM_SHAPE);
    increment_count(e, COUNT_TRANSFORM_SHAPE);
}

// Typed from 00c8bed0
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRANSFORM_SHAPE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.global::<u32>(COUNT_TRANSFORM_SHAPE);
    e.set_global(COUNT_TRANSFORM_SHAPE, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4c50,
        crate::havok::lifecycle::bhk_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c8bf40
/// `bhkTransformShape::IsEqual` (Xbox PDB): a 5-byte jump to `00c84dc0` (engine map:
/// `bhkShape::IsEqual`), passing on `this` and its one argument; returns the target result.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    typed_call!(crate::havok::FAMILY, 0x00c8_4dc0, crate::havok::methods::bhk_shape_is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other).u8()
}

// Typed from 00c8bf50
pub fn matrix3_renormalize(e: &mut Engine, this: Ptr) {
    e.with_stack(0x30, |e, rows| {
        copy_bytes(e, rows.addr(), this.addr(), 0x30);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2fc0,
            crate::havok::entity_simulation::hk_rotation_renormalize(e, crate::word_as(rows))
        );
        for offset in [0, 0x10, 0x20] {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as(this.addr() + offset),
                    crate::word_as(rows.addr() + offset)
                )
            );
        }
    });
}

// Typed from 00c8c020
pub fn endian(e: &mut Engine, transform: u32) {
    for index in 0..12 {
        let word = e.mem.u32(transform + 4 * index);
        e.mem.set_u32(transform + 4 * index, word.swap_bytes());
    }
}

// Typed from 00c8c090
/// `bhkTransformShape` allocate-and-construct (unnamed in the engine map): allocates a
/// 0x14-byte block (`operator new`) and constructs a `bhkTransformShape` in it. Answers the
/// object, or 0 when the allocation fails.
pub fn allocate_and_construct(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block);
    Ptr::new(block)
}

// Typed from 00c8c130
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let wrapper = e.mem.u32(cinfo + 4);
    let child = if wrapper != 0 {
        e.mem.u32(wrapper + 8)
    } else {
        0
    };
    let scale_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(process + 0x10));
    let mut clone_child = true;
    if f32::from_bits(scale_bits) == 1.0 {
        clone_child = child != 0 && !e.vcall(child, 0xd0, &args![process]).bool();
    } else {
        for offset in [0x40, 0x44, 0x48, 0x4c] {
            let lane = e.mem.u32(cinfo + offset);
            e.mem
                .set_u32(cinfo + offset, x87_mul_bits(lane, scale_bits));
        }
    }
    if clone_child {
        let clone = e.vcall(child, 0x48, &args![process]).u32();
        let replacement = if clone != 0 { e.mem.u32(clone + 8) } else { 0 };
        e.mem.set_u32(cinfo + 4, replacement);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(process)
        )
    );
}

// Typed from 00c8c1e0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_45b0,
        crate::nimain::stream::read_link_id(e, Ptr::new(stream))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d00,
        crate::havok::shape_queries_and_streams::bhkshape_geometry::bhk_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e5) != 1 {
        swap_transform(e, cinfo);
    }
    if e.mem.u32(stream + 4) < 0x32 {
        typed_call!(
            super::FAMILY,
            0x00c8_bf50,
            matrix3_renormalize(e, Ptr::new(cinfo + 0x10))
        );
    }
}

// Typed from 00c8c260
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let child = child_object(e, this);
    e.vcall(stream, 0x30, &args![child]);
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4d50,
        crate::havok::shape_queries_and_streams::bhkshape_query::bhk_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
}

// Typed from 00c8c330
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    let linked = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, Ptr::new(stream))
    );
    let object = if linked != 0 {
        e.mem.u32(linked + 8)
    } else {
        0
    };
    e.mem.set_u32(cinfo + 4, object);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_4cc0,
        crate::dispatch::forward::bhk_shape_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c8c390
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let child = child_object(e, this);
    if child != 0 {
        e.vcall(child, 0x54, &args![stream]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0ad0,
        crate::dispatch::forward::forward_31(e, crate::word_as(this), crate::word_as(stream)); registers this, stream).u8()
}

// Typed from 00c8c3d0
pub fn can_share(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    if u8::from(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_4ec0,
        crate::havok::world_shapes::bhk_shape_can_share(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    )) == 0
    {
        return 0;
    }
    let child = child_object(e, this);
    if child == 0 {
        return 1;
    }
    e.vcall(child, 0xd0, &args![other]).u8()
}

// Typed from 00c8c410
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e20,
        crate::havok::components::bhk_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    let shape = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let wrapper = if shape == 0 {
        0
    } else {
        e.mem.u32(shape + 0x14)
    };
    e.mem.set_u32(cinfo + 4, wrapper);
    let source = transform_of(e, this);
    e.with_stack(0x40, |e, rows| {
        copy_bytes(e, rows.addr(), source, 0x40);
        for offset in [0, 0x10, 0x20, 0x30] {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as(cinfo + 0x10 + offset),
                    crate::word_as(rows.addr() + offset)
                )
            );
        }
    });
}

// Typed from 00c8c4d0
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    if block != 0 {
        construct(e, block);
    }
    e.vcall(this.addr(), 0xc4, &args![block, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, saved);
    Ptr::new(block)
}

// Typed from 00c8c5b0
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let block = super::bshavok::havok_allocate(e, 0x70);
    let child = e.mem.u32(cinfo + 4);
    let shape = e.with_stack(0x40, |e, rows| {
        copy_bytes(e, rows.addr(), cinfo + 0x10, 0x40);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_5990,
            crate::havok::operations::hkp_transform_shape_hkp_transform_shape(
                e,
                crate::word_as(block),
                crate::word_as(child),
                crate::word_as(rows)
            )
        )
        .addr()
    });
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    if e.mem.u32(this.addr() + 8) != 0 {
        let object = child_object(e, this);
        if object != 0 {
            let material = e.mem.u32(object + 0x10) & 0x1f;
            e.mem.set_u32(this.addr() + 0x10, material);
        }
    }
    leave_scope(e, saved);
}

// Typed from 00c8c770
pub fn release_child(e: &mut Engine, this: Ptr) {
    let saved = enter_scope(e);
    let child = child_object(e, this);
    if child != 0 {
        let left = e.call(INTERLOCKED_DECREMENT, &args![child + 4]).u32();
        if left == 0 {
            e.vcall(child, 4, &args![]);
        }
    }
    leave_scope(e, saved);
}

// Typed from 00c8c810
pub fn link(e: &mut Engine, this: Ptr, flag: u32) {
    if flag & 0xff != 0 {
        let child = child_object(e, this);
        if child != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![child + 4]);
        }
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_c770, release_child(e, this));
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4e50,
        crate::havok::methods::bhk_shape_link(e, crate::word_as(this), crate::word_as(flag))
    );
}

// Typed from 00c8c860
pub fn build_display_geometry(e: &mut Engine, this: Ptr, parent: u32, extra: u32) {
    let saved = enter_scope(e);
    let source = transform_of(e, this);
    e.with_stack(0x70, |e, local| {
        let matrix = local.addr();
        let rotation = matrix + 0x40;
        let translation = matrix + 0x64;
        copy_bytes(e, matrix, source, 0x40);
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4b10, crate::havok::unplaced_a_006::hk_to_ni_rotation_copy(e, crate::word_as(rotation), crate::word_as(matrix)); registers rotation, matrix);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(translation),
                crate::word_as(matrix + 0x30)
            )
        );
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0xacu32)
        );
        let node = if block != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), 0u32)
            )
            .addr()
        } else {
            0
        };
        let name = e.call(FIXED_STRING_CREATE, &args![NODE_NAME]).u32();
        e.with_stack(4, |e, holder| {
            e.mem.set_u32(holder.addr(), name);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(node), crate::word_as(holder)); registers node, holder);
        });
        if name != e.global::<u32>(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
        e.vcall(parent, 0xdc, &args![node, 1u32]);
        copy_bytes(e, node + 0x58, translation, 0xc);
        copy_bytes(e, node + 0x34, rotation, 0x24);
        let child = child_object(e, this);
        if child != 0 {
            e.vcall(child, 0xd4, &args![node, extra]);
        }
    });
    leave_scope(e, saved);
}

// Typed from 00c8ca60
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let raw = e.call(POOL_ALLOCATE, &args![POOL, 0x60u32]).u32();
        let adjust = 0x10 - (raw & 0xf);
        let aligned = raw.wrapping_add(adjust);
        #[allow(clippy::cast_possible_truncation)] // The alignment is 1 to 16.
        e.mem.set_u8(aligned.wrapping_sub(1), adjust as u8);
        let cinfo = typed_call!(
            crate::scene::FAMILY,
            0x0066_d550,
            crate::scene::tree_collision::construct_transform_info(e, crate::word_as(aligned))
        )
        .addr();
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            typed_call!(super::FAMILY, 0x00c8_c410, copy_cinfo(e, this, cinfo));
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00c8cb20
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_51c0,
        crate::havok::shape_queries_and_streams::bhkshape_object::bhk_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(list)
        )
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_text)); registers class_text).u32();
    add_viewer_string(e, list, text);
    let source = transform_of(e, this);
    e.with_stack(0x30, |e, local| {
        let rotation = local.addr();
        let translation = rotation + 0x24;
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4b10, crate::havok::unplaced_a_006::hk_to_ni_rotation_copy(e, crate::word_as(rotation), crate::word_as(source)); registers rotation, source);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(translation),
                crate::word_as(source + 0x30)
            )
        );
        let text = e
            .call(POINT3_VIEWER_STRING, &args![translation, POSITION_NAME])
            .u32();
        add_viewer_string(e, list, text);
        let text = e
            .call(MATRIX3_VIEWER_STRING, &args![rotation, ROTATION_NAME])
            .u32();
        add_viewer_string(e, list, text);
    });
    let child = child_object(e, this);
    if child != 0 {
        e.vcall(child, 0x60, &args![list]);
    }
    leave_scope(e, saved);
}
