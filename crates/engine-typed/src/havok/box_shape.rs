//! `bhkBoxShape`: its destructor, constructor, heap constructor, member copy, binary load and
//! save, clone, cinfo creation, init, display geometry and viewer strings.
//!
//! **Threads.** Shapes are built and streamed on the thread that owns the world: `Threads::Both`
//! as the family. **Floats.** The half extents are moved through x87 loads and stores
//! ([`x87_quiet_bits`]) and scaled by single-precision multiplies; the display geometry
//! doubles them in `f64` and rounds to `f32` ([`crate::native::to_float`]).

use super::actions::count_up;
use super::actions::enter_scope;
use super::blend::append_viewer_string;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_step;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`, `(size)`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `hkpBoxShape::hkpBoxShape` (Xbox PDB, `this` = the 0x30-byte block, `(half extents,
/// radius)`; answers `this`).
/// `hkReferencedObject` release (`00c905b0`, `this` only).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// Unnamed (`004b4db0`, `this` = the four floats written, `(vector)`): converts the four lanes
/// of the vector at its argument.
/// Interns a string (`00a5b690`, cdecl `(text)`, answers the handle) and `_atexit`.
const INTERN_STRING: u32 = 0x00a5_b690;
/// Unnamed (`00a5b950`, `this` = the geometry, `(pointer to a string handle)`): stores the
/// handle at `+8`.
/// `NiGetViewerString` and the two array helpers of the viewer-string array.
/// The word the class passes to `NiGetViewerString`, the text `GetViewerString` of the half
/// extents gets as its prefix, and the vector (`1267e30`) used when the Havok shape is
/// missing.
const CLASS_NAME_POINTER: u32 = 0x0126_8264;
const HALF_EXTENT_PREFIX: u32 = 0x010c_72dc;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
/// The float at `010c72bc` (the box's radius), and the double 2.0.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const TWO: f64 = 2.0;
/// The name of the display geometry: the text at `010c40a0` (`"bhkBoxShape"`), its interned
/// handle at `0126826c`, the one-time guard at `01268270` (bit 0) and the `_atexit` function.
const NAME_TEXT: u32 = 0x010c_40a0;
const NAME_HANDLE: u32 = 0x0126_826c;
const NAME_GUARD: u32 = 0x0126_8270;
const NAME_CLEANUP: u32 = 0x00fd_e1b0;

/// Class vtable and the three base-class vtables the inlined constructors store before it,
/// each with its object counter.
const VTABLE_CLASS: u32 = 0x0103_093c;
const COUNT_CLASS: u32 = 0x0126_825c;
const BASE_VTABLES: [(u32, u32); 3] = [
    (0x0103_0bf4, 0x0126_80f8),
    (0x0103_0b0c, 0x0126_8274),
    (0x0103_0a24, 0x0126_8250),
];

/// The byte swap of the four cinfo words (`+0x10..+0x1C`) that `LoadBinary` and `SaveBinary`
/// apply when the stream's flag byte is not 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        let word = e.mem.u32(cinfo.wrapping_add(offset));
        e.mem.set_u32(cinfo.wrapping_add(offset), word.swap_bytes());
    }
}

/// The half extents vector of the box: `+0x20` of the Havok shape at `this + 8`, or the
/// default vector when `this` or the shape is missing.
fn half_extents(e: &mut Engine, this: u32) -> u32 {
    let shape = if this == 0 { 0 } else { e.mem.u32(this + 8) };
    if shape == 0 {
        DEFAULT_VECTOR
    } else {
        shape + 0x20
    }
}

// Typed from 00c9fd70
pub fn bhk_box_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb00,
        crate::havok::convex_shape::bhk_convex_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c9fde0
pub fn fn_00c9fde0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in BASE_VTABLES {
        e.mem.set_u32(this.addr(), vtable);
        count_up(e, counter);
    }
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    this
}

// Typed from 00c9fe30
pub fn fn_00c9fe30(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00c9_fde0, fn_00c9fde0(e, Ptr::new(object))).addr()
}

// Typed from 00c9fea0
pub fn bhk_box_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, process: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        let value = x87_quiet(e.mem.f32(cinfo + offset));
        e.mem.set_f32(cinfo + offset, value * scale);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_4df0,
        crate::havok::methods::bhk_shape_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
}

// Typed from 00c9ff00
pub fn bhk_box_shape_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fbc0,
        crate::havok::convex_shape::bhk_convex_shape_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9ff50
pub fn bhk_box_shape_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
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
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9ffd0
pub fn bhk_box_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    let clone = if object == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00c9_fde0, fn_00c9fde0(e, Ptr::new(object))).addr()
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca0090
pub fn bhk_box_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        #[allow(clippy::cast_possible_truncation)] // The exe stores the pad byte.
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
            .u32();
        let pad = 0x10 - (block & 0xf);
        let cinfo = block.wrapping_add(pad);
        e.mem
            .set_u8(cinfo.wrapping_sub(1), crate::crt::low_byte(pad));
        e.mem.set_u32(cinfo, 0);
        let radius = x87_quiet_bits(e.global::<u32>(DEFAULT_RADIUS));
        e.mem.set_u32(cinfo + 4, radius);
        let one = 1.0f32.to_bits();
        for lane in 0..3u32 {
            e.mem.set_u32(cinfo + 0x10 + 4 * lane, one);
        }
        e.mem.set_u32(cinfo + 0x1c, 0);
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            typed_call!(
                crate::havok::FAMILY,
                0x00c9_fb70,
                crate::havok::convex_shape::bhk_convex_shape_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(cinfo)
                )
            );
            let source = half_extents(e, this.addr());
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004b_4db0,
                crate::scene::unplaced_a_004::load_four_lane_floats(
                    e,
                    crate::word_as(cinfo + 0x10),
                    crate::word_as(source)
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00ca0190
pub fn bhk_box_shape_init(e: &mut Engine, this: Ptr, info: Ptr) {
    let (word, saved) = enter_scope(e);
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block + 4, 0x30);
    let radius = x87_quiet_bits(e.global::<u32>(DEFAULT_RADIUS));
    let shape = e.with_stack(0x10, |e, vector| {
        for lane in 0..4u32 {
            let value = e.mem.u32(info.addr() + 0x10 + 4 * lane);
            e.mem.set_u32(vector.addr() + 4 * lane, value);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_ddb0,
            crate::havok::inertia_vectors::hkp_box_shape_construct(
                e,
                crate::word_as(block),
                crate::word_as(vector),
                crate::word_as(radius)
            )
        )
        .addr()
    });
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca02b0
pub fn bhk_box_shape_build_display_geometry(e: &mut Engine, this: Ptr, node: Ptr, _unused_2: u32) {
    let (word, saved) = enter_scope(e);
    let source = half_extents(e, this.addr());
    let geometry = e.with_stack(0x20, |e, buffer| {
        let vector = buffer.addr() + 0x10;
        for lane in 0..4u32 {
            let value = e.mem.u32(source + 4 * lane);
            e.mem.set_u32(vector + 4 * lane, value);
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(buffer),
                crate::word_as(vector)
            )
        );
        for lane in 0..3u32 {
            let value = x87_quiet(e.mem.f32(buffer.addr() + 4 * lane));
            e.mem.set_f32(
                buffer.addr() + 4 * lane,
                (x87_step(f64::from(value)) * TWO).single(),
            );
        }
        engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c5_5920,
            crate::geometry::test_objects::box_shape(e, crate::word_as(buffer), 0)
        )
    });
    if geometry != 0 {
        let guard: u32 = e.global(NAME_GUARD);
        if guard & 1 == 0 {
            e.set_global(NAME_GUARD, guard | 1);
            let handle = e.call(INTERN_STRING, &args![NAME_TEXT]).u32();
            e.set_global(NAME_HANDLE, handle);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_658f,
                crate::crt::runtime::atexit(e, crate::word_as(NAME_CLEANUP))
            );
        }
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(geometry), crate::word_as(NAME_HANDLE)); registers geometry, NAME_HANDLE);
        e.vcall(node.addr(), 0xdc, &args![geometry, 1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca0410
/// `bhkBoxShape::GetViewerStrings` (Xbox PDB), with the allocation scope word set to 0x10:
/// runs `bhkConvexShape::GetViewerStrings` (`00c9fc50`) on `(this, strings)`, appends the
/// string `NiGetViewerString` makes of the word at `01268264`, then converts the half
/// extents vector (the Havok shape's at `+0x20`, or the default at `01267e30`) to three
/// floats (`00458620`) and appends the string `NiPoint3::GetViewerString` (`00a59af0`)
/// makes of them with the prefix text at `010c72dc`.
pub fn bhk_box_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fc50,
        crate::havok::convex_shape::bhk_convex_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    append_viewer_string(e, strings.addr(), text);
    let source = half_extents(e, this.addr());
    let extents_text = e.with_stack(0x18, |e, buffer| {
        let floats = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(
                e,
                crate::word_as(buffer),
                crate::word_as(source)
            )
        )
        .addr();
        let copy = buffer.addr() + 0xc;
        for lane in 0..3u32 {
            let value = e.mem.u32(floats + 4 * lane);
            e.mem.set_u32(copy + 4 * lane, value);
        }
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9af0,
            crate::nimain::point3::get_viewer_string(
                e,
                crate::word_as(copy),
                crate::word_as(HALF_EXTENT_PREFIX)
            )
        )
        .addr()
    });
    append_viewer_string(e, strings.addr(), extents_text);
    e.mem.set_u32(word, saved);
}
