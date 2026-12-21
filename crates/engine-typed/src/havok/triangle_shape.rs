//! `bhkTriangleShape`: the destructor, constructor, deleting destructor and RTTI, the vertex
//! scaling, the cinfo copy/create/free, the clone, the binary stream functions, the member
//! copy, the Havok triangle shape's init and the viewer strings.
//! A `bhkTriangleShape` is a `bhkConvexShape` (0x14 bytes): its Havok shape at `+8`, its
//! construction info at `+0xC`; the Havok shape keeps the radius at `+0x10` and the three
//! vertices at `+0x20`, `+0x30` and `+0x40`, the construction info the radius at `+4` and the
//! vertices at `+0x10`, `+0x20` and `+0x30`. Runs on the main and AI threads. The vertex
//! scaling is an x87 multiply per lane, rounded to a float at each store.

use super::actions::count_up as increment_count;
use super::bshavok::{add_viewer_string, copy_bytes, enter_scope, havok_allocate, leave_scope};
use super::convex_shape::cinfo_of;
use super::convex_vertices_shape::x87_mul_bits;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// The pooled allocator object at `011f6238`: allocate `(size)` (`00aa3e40`) and free
/// `(pointer)` (`00aa4060`).
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_FREE: u32 = 0x00aa_4060;
/// The vector copy (`004b4db0`, `ECX` = destination, one stack word: the source).
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `NiGetViewerString` (`00a7d330`, cdecl).
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_TRIANGLE_SHAPE: u32 = 0x010c_a3f4;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_TRIANGLE_SHAPE: u32 = 0x0126_8660;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_8664;
/// The `hkpTriangleShape` vtable.
const VTABLE_HK_TRIANGLE_SHAPE: u32 = 0x010c_749c;
/// The float the construction info starts with (`+4`), and the one `Init` first puts in the
/// Havok shape's radius (`+0x10`) before the construction info's radius replaces it.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const HK_DEFAULT_RADIUS: u32 = 0x011b_153c;

/// Byte-swaps the twelve words at `cinfo + 0x10` (the three vertices) in place.
fn swap_vertices(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..0x40).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}

// Typed from 00cca8d0
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRIANGLE_SHAPE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.global::<u32>(COUNT_TRIANGLE_SHAPE);
    e.set_global(COUNT_TRIANGLE_SHAPE, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb00,
        crate::havok::convex_shape::bhk_convex_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cca940
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_8664
}

// Typed from 00cca950
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (VTABLE_SHAPE, COUNT_SHAPE),
        (VTABLE_SPHERE_REP_SHAPE, COUNT_SPHERE_REP_SHAPE),
        (VTABLE_CONVEX_SHAPE, COUNT_CONVEX_SHAPE),
        (VTABLE_TRIANGLE_SHAPE, COUNT_TRIANGLE_SHAPE),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        increment_count(e, counter);
    }
    this
}

// Typed from 00cca9a0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00cc_a8d0, destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14u32)
        );
    }
    this
}

// Typed from 00cca9c0
pub fn scale_vertices(e: &mut Engine, this: Ptr, scale: f32) {
    let scale = x87_quiet_bits(scale.to_bits());
    for offset in (0x10..0x40).step_by(4) {
        let lane = e.mem.u32(this.addr() + offset);
        e.mem
            .set_u32(this.addr() + offset, x87_mul_bits(lane, scale));
    }
}

// Typed from 00ccaa30
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb70,
        crate::havok::convex_shape::bhk_convex_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    if this.is_null() {
        return;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return;
    }
    let vertices = shape.wrapping_add(0x20);
    if vertices == 0 {
        return;
    }
    for index in 0..3 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(cinfo + 0x10 + 0x10 * index),
                crate::word_as(vertices + 0x10 * index)
            )
        );
    }
}

// Typed from 00ccaa80
/// `bhkTriangleShape` allocate-and-construct (unnamed in the engine map): allocates a
/// 0x14-byte block (`operator new`) and constructs a `bhkTriangleShape` in it. Answers the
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
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_a950,
        construct(e, Ptr::new(block))
    )
}

// Typed from 00ccaaf0
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let scale = x87_quiet(f32::from_bits(e.mem.u32(process + 0x10)));
    if scale != 1.0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_a9c0,
            scale_vertices(e, Ptr::new(cinfo), scale)
        );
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

// Typed from 00ccab60
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fbc0,
        crate::havok::convex_shape::bhk_convex_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_vertices(e, cinfo);
    }
}

// Typed from 00ccabf0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_vertices(e, cinfo);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fc00,
        crate::havok::convex_shape::bhk_convex_shape_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_vertices(e, cinfo);
    }
}

// Typed from 00ccacf0
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone =
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_aa80, allocate_and_construct(e));
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, saved);
    clone
}

// Typed from 00ccadb0
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let cinfo = e.call(POOL_ALLOCATE, &args![POOL, 0x40u32]).u32();
        if cinfo != 0 {
            e.mem.set_u32(cinfo, 0);
            let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
            e.mem.set_u32(cinfo + 4, radius);
            for offset in (0x10..0x40).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0);
            }
        }
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_aa30,
                copy_cinfo(e, this, cinfo)
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00ccae90
pub fn free_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let saved = enter_scope(e);
    if flag & 0xff != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        e.call(POOL_FREE, &args![POOL, cinfo]);
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00ccaee0
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let shape = havok_allocate(e, 0x60);
    let default_radius = x87_quiet_bits(e.mem.u32(HK_DEFAULT_RADIUS));
    e.mem.set_u32(shape + 0x10, default_radius);
    copy_bytes(e, shape + 0x20, cinfo + 0x10, 0x30);
    e.mem.set_u16(shape + 0x14, 0);
    e.mem.set_u8(shape + 0x17, 0);
    e.mem.set_u16(shape + 6, 1);
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 3);
    e.mem.set_u32(shape, VTABLE_HK_TRIANGLE_SHAPE);
    e.mem.set_u8(shape + 0x16, 6);
    e.mem.write(shape + 0x50, &[0; 16]);
    let radius = x87_quiet_bits(e.mem.u32(cinfo + 4));
    e.mem.set_u32(shape + 0x10, radius);
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, saved);
}

// Typed from 00ccb080
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fc50,
        crate::havok::convex_shape::bhk_convex_shape_get_viewer_strings(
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
