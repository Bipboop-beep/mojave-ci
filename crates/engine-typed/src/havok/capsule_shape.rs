//! `bhkCapsuleShape` (`bhkcapsuleshape.obj`): the destructor, the copy of three vector lanes,
//! the in-place constructor, the Cinfo copy, the object and clone creators, `CopyMembers`,
//! `CreateCinfo`, the two `Init` overloads, the display geometry, the closest points against a
//! sphere, the point constructor, the viewer strings and the binary load.
//!
//! `bhkCapsuleShape` (0x14 bytes) wraps the Havok `hkpCapsuleShape` (0x40 bytes) at `+8`: its two
//! end points sit at `+0x20` and `+0x30` and its radius at `+0x10`. The creation info
//! (`hkCapsuleShapeCinfo`, 0x30 bytes) keeps the radius at `+4` and the end points at `+0x10` and
//! `+0x20`.
//!
//! **Threads.** Shapes are built, cloned and queried on the main thread and on the Havok
//! threads: [`Threads::Both`] as the family. **Floats.** x87 `FLD`/`FSTP` copies go through
//! [`engine_core::x87::x87_quiet`]; the x87 arithmetic is done in `f64` and rounded to `f32`
//! where the exe stores to memory; the SSE code runs in `f32`; `RSQRTSS` is the host CPU's
//! estimate ([`engine_core::x87::rsqrt_estimate`]).

use super::blend_controller::enter_scope;
use super::blend_controller::leave_scope;
use super::breakable_constraint::store_text;
use engine_core::ptr::Ptr;
use engine_core::x87::{rsqrt_estimate, x87_quiet, x87_quiet_bits};
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// The memory manager (`011f6238`), allocating through `00aa3e40` (thiscall, size).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
/// Constructor of the capsule's display geometry (`00d22dc0`, thiscall on the new block, five
/// stack words: the two end points, the radius, 6 and 1; the engine map does not name it).
/// Reference count decrement of a Havok object (`00c905b0`; the engine map does not name it).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The vector copy (`004b4db0`, thiscall on the destination, one stack word: the source) the
/// Cinfo copy uses for the end points.
/// The shared zero vector the Cinfo copy takes when there is no Havok capsule.
const ZERO_VECTOR: u32 = 0x0126_7e30;
/// `NiGetViewerString` (`00a7d330`, cdecl: name) and the string array's resize (`0096ad30`)
/// and store (`0096ae90`).
/// Vtables of the chain of base classes the constructor steps through, ending in
/// `bhkCapsuleShape`'s, and the object counters it raises.
const BASE_VTABLE_A: u32 = 0x0103_0bf4;
const BASE_VTABLE_B: u32 = 0x0103_0b0c;
const BASE_VTABLE_C: u32 = 0x0103_0a24;
const CAPSULE_SHAPE_VTABLE: u32 = 0x0106_6e2c;
const BASE_COUNT_A: u32 = 0x0126_80f8;
const BASE_COUNT_B: u32 = 0x0126_8274;
const BASE_COUNT_C: u32 = 0x0126_8250;
const CAPSULE_SHAPE_COUNT: u32 = 0x0126_8324;
/// `bhkCapsuleShape::ms_RTTI` (its first word is the class name).
const CAPSULE_SHAPE_RTTI: u32 = 0x0126_832c;
/// The Havok scale (`float`, `01268328`) the point constructor multiplies its inputs by.
const HAVOK_SCALE: u32 = 0x0126_8328;
/// `float` default radius of a Cinfo (`010c72bc`), and the constants 0.0, 3.0 and 0.5 (the
/// `RSQRTSS` refinement).
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const ZERO: u32 = 0x0101_1d78;
const THREE: u32 = 0x0101_7718;
const HALF: u32 = 0x0101_6248;
/// The name the display geometry is built under (`"bhkCapsuleShape"`).
const DISPLAY_NAME: u32 = 0x010c_3f3c;
// `hkpCapsuleShape` (Xbox PDB) offsets used here: `m_radius`, `m_vertexA`, `m_vertexB`.
const HAVOK_RADIUS: u32 = 0x10;
const HAVOK_VERTEX_A: u32 = 0x20;
const HAVOK_VERTEX_B: u32 = 0x30;
// `hkCapsuleShapeCinfo` (Xbox PDB) offsets: `m_vertexA`, `m_vertexB`.
const CINFO_VERTEX_A: u32 = 0x10;
const CINFO_VERTEX_B: u32 = 0x20;

layout! {
    /// `bhkCapsuleShape` (Xbox PDB, 0x14 bytes): a `bhkShape`.
    pub struct BhkCapsuleShape: 0x14 {
        /// `phkObject` (Xbox PDB): the `hkpCapsuleShape`.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB): the Cinfo, as `CreateCinfo` (virtual `+0xb4`) answers it.
        0x0C pInfo: Ptr,
        /// `eMaterial` (Xbox PDB).
        0x10 eMaterial: u32,
    }

    /// `hkCapsuleShapeCinfo` (Xbox PDB, 0x30 bytes) as far as the unit reads it; the two end
    /// points are 16-byte vectors at `+0x10` and `+0x20`.
    pub struct HkCapsuleShapeCinfo: 0x30 {
        /// `m_userData` (Xbox PDB).
        0x00 m_userData: i32,
        /// `m_radius` (Xbox PDB).
        0x04 m_radius: f32,
    }
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| e.mem.f32(address + 4 * crate::crt::small(lane)))
}

fn store_vec(e: &mut Engine, address: u32, lanes: Vec4) {
    for (lane, value) in lanes.into_iter().enumerate() {
        e.mem.set_f32(address + 4 * crate::crt::small(lane), value);
    }
}

/// A bit-for-bit copy of `words` dwords.
pub(in crate::havok) fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

/// An x87 `FLD dword` of the float at `address`.
fn load_quiet(e: &Engine, address: u32) -> f32 {
    x87_quiet(e.mem.f32(address))
}

use crate::havok::maths::sum3;

/// The `RSQRTSS` estimate refined once, with the `CMPEQSS`/`ANDNPS` zero guard:
/// `(half * r) * (three - (sum * r) * r)`, `+0.0` when `sum == zero`.
pub(in crate::havok) fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO);
    let three: f32 = e.global(THREE);
    let half: f32 = e.global(HALF);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}

/// The vector scaled by the inverse of its length (all four lanes).
fn normalized(e: &Engine, vector: Vec4) -> Vec4 {
    let squares = vector.map(|lane| lane * lane);
    let inverse = inverse_length(e, sum3(squares));
    vector.map(|lane| inverse * lane)
}

/// Calls `CreateCinfo` (virtual `+0xb4`, with the address of a scratch bool) and answers the
/// Cinfo.
fn create_cinfo(e: &mut Engine, this: u32) -> u32 {
    e.with_stack(4, |e, created| e.vcall(this, 0xb4, &args![created]).u32())
}

/// The end point of the Havok capsule at `offset` for the Cinfo copy: the point itself, or the
/// shared zero vector when there is no shape or no Havok capsule.
fn end_point_source(e: &Engine, this: u32, offset: u32) -> u32 {
    if this != 0 {
        let capsule = e.mem.u32(this + 8);
        if capsule != 0 {
            return capsule + offset;
        }
    }
    ZERO_VECTOR
}

/// The base constructors' steps, common to the two constructors: the base constructor
/// (`00c87c30`), then each class's vtable stored and its object counter raised; `+0xc` and
/// `+0x10` are cleared.
fn construct(e: &mut Engine, this: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 0x10, 0);
    for (vtable, counter) in [
        (BASE_VTABLE_A, BASE_COUNT_A),
        (BASE_VTABLE_B, BASE_COUNT_B),
        (BASE_VTABLE_C, BASE_COUNT_C),
        (CAPSULE_SHAPE_VTABLE, CAPSULE_SHAPE_COUNT),
    ] {
        e.mem.set_u32(this, vtable);
        let count = e.mem.u32(counter);
        e.mem.set_u32(counter, count.wrapping_add(1));
    }
}

// Typed from 00caacf0
/// `bhkCapsuleShape::~bhkCapsuleShape` (Xbox PDB): sets the vtable, runs `Kill` (`00c876a0`),
/// lowers the object counter (`01268324`) and runs `~bhkConvexShape` (`00c9fb00`). The exe's
/// `FS:[0]` exception-unwinding frame is not modeled.
pub fn bhk_capsule_shape_destructor(e: &mut Engine, this: Ptr<BhkCapsuleShape>) {
    e.mem.set_u32(this.addr(), CAPSULE_SHAPE_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(CAPSULE_SHAPE_COUNT);
    e.mem.set_u32(CAPSULE_SHAPE_COUNT, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb00,
        crate::havok::convex_shape::bhk_convex_shape_destructor(e, crate::word_as(this))
    );
}

// Typed from 00caad60
pub fn fn_00caad60(e: &mut Engine, this: Ptr, vector: Ptr) {
    copy_words(e, vector.addr(), this.addr() + 0x10, 3);
}

// Typed from 00caad90
pub fn bhk_capsule_shape_constructor(e: &mut Engine, this: Ptr<BhkCapsuleShape>) -> Ptr {
    construct(e, this.addr());
    this.cast()
}

// Typed from 00caade0
pub fn bhk_capsule_shape_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    cinfo: Ptr<HkCapsuleShapeCinfo>,
) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fb70,
        crate::havok::convex_shape::bhk_convex_shape_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(cinfo)
        )
    );
    let source = end_point_source(e, this.addr(), HAVOK_VERTEX_A);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(cinfo.addr() + CINFO_VERTEX_A),
            crate::word_as(source)
        )
    );
    let source = end_point_source(e, this.addr(), HAVOK_VERTEX_B);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4db0,
        crate::scene::unplaced_a_004::load_four_lane_floats(
            e,
            crate::word_as(cinfo.addr() + CINFO_VERTEX_B),
            crate::word_as(source)
        )
    );
}

// Typed from 00caae30
/// `bhkCapsuleShape::CreateObject` (Xbox PDB): allocates (0x14 bytes, `operator new`) and
/// constructs a `bhkCapsuleShape`. Answers the object, or 0 when the allocation failed. The
/// exe's `FS:[0]` exception-unwinding frame is not modeled.
pub fn bhk_capsule_shape_create_object(e: &mut Engine) -> Ptr {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    if block == 0 {
        return Ptr::new(0);
    }
    construct(e, block);
    Ptr::new(block)
}

// Typed from 00caaea0
pub fn bhk_capsule_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    clone: Ptr,
    process: Ptr,
) {
    let cinfo = create_cinfo(e, this.addr());
    let scale = load_quiet(e, process.addr() + 0x10);
    if scale != 1.0 {
        let offsets = [0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28, 0x2c, 0x4];
        for offset in offsets {
            let value = load_quiet(e, cinfo + offset);
            e.mem.set_f32(
                cinfo + offset,
                crate::native::to_float(f64::from(value) * f64::from(scale)),
            );
        }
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

// Typed from 00caaf40
/// `bhkCapsuleShape::CreateClone` (Xbox PDB), `(process)`: inside the `TLS + 0x2b4 = 0x10`
/// scope and the clone lock (`00c876f0`, `00c87700`), constructs a new shape (0 when the
/// allocation fails) and runs `CopyMembers` (virtual `+0xc4`, with the clone and the process)
/// on `this`. Answers the clone. The exe's `FS:[0]` exception-unwinding frame is not modeled.
pub fn bhk_capsule_shape_create_clone(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    process: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = typed_call!(FAMILY, 0x00ca_ae30, bhk_capsule_shape_create_object(e));
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, scope);
    clone
}

// Typed from 00cab000
/// `bhkCapsuleShape::CreateCinfo` (Xbox PDB), `(created)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, writes whether there was no Cinfo yet to the byte at `created`; if so, allocates a
/// 0x30-byte Cinfo block from the memory manager (`00aa3e40`) holding the default radius
/// (`010c72bc`), the end points (0, 0, 0, 0) and (1, 0, 0, 0) and zero user data, stores it at
/// `+0xc`, and, when the shape has its Havok capsule (`+8`), runs `CopyCinfo` (`00caade0`) on
/// it. Answers the stored Cinfo. The exe's `FS:[0]` exception-unwinding frame is not modeled.
pub fn bhk_capsule_shape_create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    created: Ptr,
) -> Ptr {
    let scope = enter_scope(e);
    let is_new = e.get(this, BhkCapsuleShape::pInfo).addr() == 0;
    e.mem.set_u8(created.addr(), is_new as u8);
    if is_new {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
            .u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
            let radius = load_quiet(e, DEFAULT_RADIUS);
            e.mem.set_f32(block + 4, radius);
            store_vec(e, block + CINFO_VERTEX_A, [0.0; 4]);
            // cab09b..cab0a6: the zero stays on the x87 stack under the `FLD1`.
            store_vec(e, block + CINFO_VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        }
        e.set(this, BhkCapsuleShape::pInfo, Ptr::new(block));
        if e.get(this, BhkCapsuleShape::phkObject).addr() != 0 {
            typed_call!(
                FAMILY,
                0x00ca_ade0,
                bhk_capsule_shape_copy_cinfo(e, this, Ptr::new(block))
            );
        }
    }
    let cinfo = e.get(this, BhkCapsuleShape::pInfo);
    leave_scope(e, scope);
    cinfo
}

// Typed from 00cab0e0
/// `bhkCapsuleShape::Init` (Xbox PDB, the overload taking the two end point vectors and the
/// radius): inside the `TLS + 0x2b4 = 0x10` scope, allocates the 0x40-byte Havok capsule from
/// the memory router's allocator (virtual slot 4) with its 16-bit size stored at `+4`,
/// constructs it with `00d22590` on `(vertex_a, vertex_b, radius)`, hands it to `SethkObject`
/// (virtual `+0x8c`) and drops the construction's reference (`00c905b0`). The exe's `FS:[0]`
/// exception-unwinding frame is not modeled.
pub fn bhk_capsule_shape_init(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    vertex_a: Ptr,
    vertex_b: Ptr,
    radius: f32,
) {
    let scope = enter_scope(e);
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let radius = x87_quiet_bits(radius.to_bits());
    let capsule = typed_call!(
        FAMILY,
        0x00d2_2590,
        super::hkp_capsule_shape::construct(
            e,
            Ptr::new(block),
            vertex_a,
            vertex_b,
            f32::from_bits(radius)
        )
    );
    e.vcall(this.addr(), 0x8c, &args![capsule]);
    e.call(REMOVE_REFERENCE, &args![capsule]);
    leave_scope(e, scope);
}

// Typed from 00cab1b0
/// `bhkCapsuleShape::BuildDisplayGeometry` (Xbox PDB), `(node, color)`: inside the
/// `TLS + 0x2b4 = 0x10` scope, fills a local Cinfo (the default radius `010c72bc`, end points
/// (0, 0, 0, 0) and (1, 0, 0, 0)) with `CopyCinfo` (`00c9fb70`) and the capsule's end points
/// (`004b4db0`), allocates 0x90 bytes from the memory router's allocator (size stored at
/// `+4`), constructs the display capsule with `00d22dc0` on `(vertex A, vertex B, radius, 6,
/// 1)` and runs its virtual `+0x10` (unconfirmed). When its geometry (`+8`) exists, builds the
/// display from it with `BuildDisplayFromhkGeometry` (virtual `+0xdc`: node, geometry, color,
/// `"bhkCapsuleShape"`). The exe's `FS:[0]` frame and /GS check are not modeled.
pub fn bhk_capsule_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    node: Ptr,
    color: Ptr,
) {
    let scope = enter_scope(e);
    // The local Cinfo (0x30 bytes) and the two end point copies passed to the constructor.
    let geometry = e.with_stack(0x50, |e, cinfo| {
        let base = cinfo.addr();
        let radius = load_quiet(e, DEFAULT_RADIUS);
        e.mem.set_u32(base, 0);
        e.mem.set_f32(base + 4, radius);
        store_vec(e, base + CINFO_VERTEX_A, [0.0; 4]);
        store_vec(e, base + CINFO_VERTEX_B, [1.0, 0.0, 0.0, 0.0]);
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_fb70,
            crate::havok::convex_shape::bhk_convex_shape_copy_cinfo(
                e,
                crate::word_as(this),
                crate::word_as(cinfo)
            )
        );
        let source = end_point_source(e, this.addr(), HAVOK_VERTEX_A);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(base + CINFO_VERTEX_A),
                crate::word_as(source)
            )
        );
        let source = end_point_source(e, this.addr(), HAVOK_VERTEX_B);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x004b_4db0,
            crate::scene::unplaced_a_004::load_four_lane_floats(
                e,
                crate::word_as(base + CINFO_VERTEX_B),
                crate::word_as(source)
            )
        );
        let router = typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let block = e.vcall(allocator, 4, &args![0x90u32]).u32();
        e.mem.set_u16(block + 4, 0x90);
        let radius = x87_quiet_bits(e.mem.u32(base + 4));
        let copy_a = base + 0x30;
        let copy_b = base + 0x40;
        copy_words(e, base + CINFO_VERTEX_A, copy_a, 4);
        copy_words(e, base + CINFO_VERTEX_B, copy_b, 4);
        let display = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_2dc0, crate::havok::command_and_memory_ops::hkdisplaycapsule_sdk::hk_display_capsule_construct(e,crate::word_as(block),crate::word_as(copy_a),crate::word_as(copy_b),crate::word_as(radius),crate::word_as(6u32),crate::word_as(1u32)); registers block, copy_a, copy_b, radius, 6u32, 1u32)
            .u32();
        e.vcall(display, 0x10, &args![]);
        e.mem.u32(display + 8)
    });
    if geometry != 0 {
        e.vcall(
            this.addr(),
            0xdc,
            &args![node, geometry, color, DISPLAY_NAME],
        );
    }
    leave_scope(e, scope);
}

// Typed from 00cab3c0
/// `bhkCapsuleShape::GetClosestPoints` (Xbox PDB), `(sphere, transform, contact)`: takes the
/// capsule's end points into the transform's space (the SSE code of the exe: the transform's
/// four rows are rows 0 to 2 and the translation), finds the closest point of that segment to
/// the sphere's centre (`00d230e0`) and compares the squared distance with the squared sum of
/// the sphere's radius (`sphere + 0xc`) and the capsule's. Answers false when the squared
/// radius is not above the squared distance (a NaN counts as a hit). Otherwise the contact is
/// written: the normal (the centre minus the closest point, normalised; for a centre on the
/// segment the unit vector perpendicular to the segment built from its two smallest
/// components) at `contact + 0x10` with its fourth lane kept, the position
/// `centre + normal * (radius - distance)` at `contact`, and the penetration
/// `distance - radius sum` in the fourth lane of the normal. The square root is the CRT's
/// `00ec6040`. The /GS check is not modeled; `RSQRTSS` is the host estimate.
pub fn bhk_capsule_shape_get_closest_points(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    sphere: Ptr,
    transform: Ptr,
    contact: Ptr,
) -> bool {
    let shape = if this.addr() != 0 {
        e.get(this, BhkCapsuleShape::phkObject).addr()
    } else {
        0
    };
    let columns: [Vec4; 4] = std::array::from_fn(|column| {
        load_vec(e, transform.addr() + 16 * crate::crt::small(column))
    });
    let into_space = |vertex: Vec4| -> Vec4 {
        std::array::from_fn(|lane| {
            let first = vertex[1] * columns[1][lane] + vertex[0] * columns[0][lane];
            let second = vertex[2] * columns[2][lane] + columns[3][lane];
            first + second
        })
    };
    let vertex_b = into_space(load_vec(e, shape + HAVOK_VERTEX_B));
    let vertex_a = into_space(load_vec(e, shape + HAVOK_VERTEX_A));
    let closest = e.with_stack(0x30, |e, scratch| {
        let base = scratch.addr();
        store_vec(e, base, vertex_a);
        store_vec(e, base + 0x10, vertex_b);
        typed_call!(
            crate::havok::FAMILY,
            0x00d2_30e0,
            crate::havok::vector_geometry::line_segment_closest_point(
                e,
                crate::word_as(sphere),
                crate::word_as(base),
                crate::word_as(base + 0x10),
                crate::word_as(base + 0x20)
            )
        );
        load_vec(e, base + 0x20)
    });
    let radius = load_quiet(e, shape + HAVOK_RADIUS);
    let sphere_radius = load_quiet(e, sphere.addr() + 0xc);
    let radius_sum = crate::native::to_float(f64::from(sphere_radius) + f64::from(radius));
    let centre = load_vec(e, sphere.addr());
    let difference: Vec4 = std::array::from_fn(|lane| centre[lane] - closest[lane]);
    let distance_squared = sum3(difference.map(|lane| lane * lane));
    let radius_squared = crate::native::to_float(f64::from(radius_sum) * f64::from(radius_sum));
    if radius_squared <= distance_squared {
        return false;
    }
    let (normal, distance) = if distance_squared > 0.0 {
        let root = crate::native::to_float(typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, f64::from(distance_squared))
        ));
        (normalized(e, difference), root)
    } else {
        // The centre is on the segment: the normal is perpendicular to the segment, built
        // from the two smallest of its components.
        let axis: Vec4 = std::array::from_fn(|lane| vertex_b[lane] - vertex_a[lane]);
        let magnitude = |lane: usize| x87_quiet(axis[lane]).abs();
        let (x, y, z) = (magnitude(0), magnitude(1), magnitude(2));
        let (mut kept, mut other, mut smallest) = (0usize, 1usize, 2usize);
        let mut least = x;
        if x > y {
            least = y;
            other = 0;
            kept = 1;
        }
        if least > z {
            smallest = kept;
        }
        let mut perpendicular = [0.0f32; 4];
        perpendicular[other] = x87_quiet(axis[smallest]);
        perpendicular[smallest] = -x87_quiet(axis[other]);
        (normalized(e, perpendicular), 0.0)
    };
    // The normal replaces the first three lanes at `contact + 0x10`.
    for (lane, value) in normal.into_iter().take(3).enumerate() {
        e.mem
            .set_f32(contact.addr() + 0x10 + 4 * crate::crt::small(lane), value);
    }
    let depth = crate::native::to_float(f64::from(radius) - f64::from(distance));
    let stored_normal = load_vec(e, contact.addr() + 0x10);
    let centre = load_vec(e, sphere.addr());
    let position: Vec4 = std::array::from_fn(|lane| depth * stored_normal[lane] + centre[lane]);
    store_vec(e, contact.addr(), position);
    let penetration = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));
    e.mem.set_f32(contact.addr() + 0x1c, penetration);
    true
}

// Typed from 00cab710
/// `bhkCapsuleShape::bhkCapsuleShape(NiPoint3 const&, NiPoint3 const&, float)` (Xbox PDB):
/// constructs the shape as `00caad90` does, scales the two points and the radius by the Havok
/// scale (`01268328`; the points become vectors with a fourth lane of 0) and runs `Init`
/// (`00cab0e0`) on them. Answers `this`. The exe's `FS:[0]` frame and /GS check are not
/// modeled.
pub fn bhk_capsule_shape_constructor_with_points(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    point_a: Ptr,
    point_b: Ptr,
    radius: f32,
) -> Ptr {
    construct(e, this.addr());
    let scale = load_quiet(e, HAVOK_SCALE);
    let scaled =
        |value: f32| crate::native::to_float(f64::from(x87_quiet(value)) * f64::from(scale));
    let vertex_a: Vec4 = [
        scaled(e.mem.f32(point_a.addr())),
        scaled(e.mem.f32(point_a.addr() + 4)),
        scaled(e.mem.f32(point_a.addr() + 8)),
        0.0,
    ];
    let vertex_b: Vec4 = [
        scaled(e.mem.f32(point_b.addr())),
        scaled(e.mem.f32(point_b.addr() + 4)),
        scaled(e.mem.f32(point_b.addr() + 8)),
        0.0,
    ];
    let scaled_radius = x87_quiet(crate::native::to_float(
        f64::from(scale) * f64::from(x87_quiet(radius)),
    ));
    e.with_stack(0x20, |e, vertices| {
        store_vec(e, vertices.addr(), vertex_a);
        store_vec(e, vertices.addr() + 0x10, vertex_b);
        typed_call!(
            FAMILY,
            0x00ca_b0e0,
            bhk_capsule_shape_init(
                e,
                this,
                Ptr::new(vertices.addr()),
                Ptr::new(vertices.addr() + 0x10),
                scaled_radius,
            )
        );
    });
    this.cast()
}

// Typed from 00cab820
/// `bhkCapsuleShape::Init` (Xbox PDB, the overload taking the Cinfo), `(cinfo)`: copies the
/// Cinfo's two end point vectors (bit for bit) and its radius (`+4`) and runs the other `Init`
/// (`00cab0e0`) on them, then `PostInit` (virtual `+0xbc`) with the Cinfo. The /GS check is not
/// modeled.
pub fn bhk_capsule_shape_init_from_cinfo(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    cinfo: Ptr<HkCapsuleShapeCinfo>,
) {
    let radius = x87_quiet(e.mem.f32(cinfo.addr() + 4));
    e.with_stack(0x20, |e, vertices| {
        copy_words(e, cinfo.addr() + CINFO_VERTEX_A, vertices.addr(), 4);
        copy_words(e, cinfo.addr() + CINFO_VERTEX_B, vertices.addr() + 0x10, 4);
        typed_call!(
            FAMILY,
            0x00ca_b0e0,
            bhk_capsule_shape_init(
                e,
                this,
                Ptr::new(vertices.addr()),
                Ptr::new(vertices.addr() + 0x10),
                radius,
            )
        );
    });
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
}

// Typed from 00cab8c0
/// `bhkCapsuleShape::GetViewerStrings` (Xbox PDB), `(strings)`: inside the `TLS + 0x2b4 = 0x10`
/// scope, the base strings (`00c9fc50`) and the class name (`NiGetViewerString` of the first
/// word of the RTTI at `0126832c`) stored in the string array. The exe's `FS:[0]` frame is not
/// modeled.
pub fn bhk_capsule_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkCapsuleShape>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_fc50,
        crate::havok::convex_shape::bhk_convex_shape_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(CAPSULE_SHAPE_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}

// Typed from 00ccd330
pub fn bhk_capsule_shape_load_binary(e: &mut Engine, this: Ptr<BhkCapsuleShape>, stream: Ptr) {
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
        let cinfo = create_cinfo(e, this.addr());
        for offset in (0x10..=0x2c).step_by(4) {
            let word = e.mem.u32(cinfo + offset);
            e.mem.set_u32(cinfo + offset, word.swap_bytes());
        }
    }
}
