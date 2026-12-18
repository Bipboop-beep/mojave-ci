//! Shared layouts, constants and helpers for the Gamebryo `NiCollision` bounding volumes,
//! distance queries, intersectors and `NiCollisionData`.

use super::body::{fst, ld, spill};
use super::{intersector_ctors, FAMILY};
use crate::image;
use crate::native::{directed_rounding, float_precision, Real};
use crate::{dispatch, process};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// Whether the running thread needs x87 emulation (`Main24`) rather than round-to-nearest `f64`:
/// true on the main thread (24-bit precision) and under any directed x87 rounding mode.
#[inline]
pub(super) fn use_x87() -> bool {
    float_precision() || directed_rounding()
}

image! {
    /// `NiCollisionData` (Xbox PDB), 0x50 bytes: `NiCollisionObject` base (vtable, ref count,
    /// `m_pkSceneObject`) followed by velocities, modes, bounding volumes, OBB root, callbacks
    /// and cached world vertices/normals.
    pub struct NiCollisionData / NiCollisionDataImage: 0x50 {
        0x00 m_vtable: u32,
        0x04 m_uiRefCount: u32,
        0x08 m_pkSceneObject: u32,
        0x0c m_kLocalVelocity_x: u32,
        0x10 m_kLocalVelocity_y: u32,
        0x14 m_kLocalVelocity_z: u32,
        0x18 m_kWorldVelocity_x: u32,
        0x1c m_kWorldVelocity_y: u32,
        0x20 m_kWorldVelocity_z: u32,
        0x24 m_ePropagationMode: u32,
        0x28 m_eCollisionMode: u32,
        0x2c m_pkModelABV: u32,
        0x30 m_pkWorldABV: u32,
        0x34 m_pkOBBRoot: u32,
        0x38 m_pfnCollideCallback: u32,
        0x3c m_pvCollideCallbackData: u32,
        0x40 m_pkWorldVertex: u32,
        0x44 m_pkWorldNormal: u32,
        0x48 m_bWorldVerticesNeedUpdate: u8,
        0x49 m_bWorldNormalsNeedUpdate: u8,
        0x4a m_usNumVertices: u16,
        0x4c m_usNumTriangles: u16,
        0x4e m_bAuxCallbacks: u8,
        0x4f padding_4f: u8,
    }

    /// `NiCapsuleBV` (Xbox PDB), 0x3c bytes: vtable, center, axis, extent, and `m_kCapsule`
    /// (segment origin +0x20, segment direction +0x2c, radius +0x38).
    pub struct NiCapsuleBV / NiCapsuleBVImage: 0x3c {
        0x00 m_vtable: u32,
        0x04 m_kCenter_x: u32,
        0x08 m_kCenter_y: u32,
        0x0c m_kCenter_z: u32,
        0x10 m_kAxis_x: u32,
        0x14 m_kAxis_y: u32,
        0x18 m_kAxis_z: u32,
        0x1c m_fExtent: u32,
        0x20 m_kCapsule_origin_x: u32,
        0x24 m_kCapsule_origin_y: u32,
        0x28 m_kCapsule_origin_z: u32,
        0x2c m_kCapsule_direction_x: u32,
        0x30 m_kCapsule_direction_y: u32,
        0x34 m_kCapsule_direction_z: u32,
        0x38 m_kCapsule_radius: u32,
    }

    /// `NiBoxBV` (Xbox PDB), 0x40 bytes: vtable, then `m_kBox` (center +4, three axes +0x10/+0x1c/+0x28,
    /// three half extents +0x34).
    pub struct NiBoxBV / NiBoxBVImage: 0x40 {
        0x00 m_vtable: u32,
        0x04 m_kBox_center: [u32; 3],
        0x10 m_kBox_axes: [u32; 9],
        0x34 m_kBox_extents: [u32; 3],
    }
}

/// `NiStream::m_pkIstr` / `m_pkOstr` (Xbox PDB) +0x24c / +0x250, and `NiBinaryStream` offsets.
pub(super) const STREAM_INPUT: u32 = 0x24c;
pub(super) const STREAM_OUTPUT: u32 = 0x250;
pub(super) const BINARY_STREAM_POSITION: u32 = 0x4;
pub(super) const BINARY_STREAM_READ: u32 = 0x8;
pub(super) const BINARY_STREAM_WRITE: u32 = 0xc;

/// `NiColor::LoadBinary` / `NiColor::SaveBinary` (`00a59be0` / `00a69780`; `thiscall` on 3 floats, stream).
pub(super) const LOAD_THREE_FLOATS: u32 = 0x00a5_9be0;
pub(super) const SAVE_THREE_FLOATS: u32 = 0x00a6_9780;

/// Memory manager instance and its allocate/deallocate methods.
pub(super) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(super) const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

/// `NiSprintf` (`00a305b0`) and `NiGetViewerString` (`00a7d330`).
pub(super) const NI_SPRINTF: u32 = 0x00a3_05b0;
pub(super) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

/// `NiTArray<char*>::SetSize`-shaped grow (`0096ad30`).
pub(super) const VIEWER_STRINGS_GROW: u32 = 0x0096_ad30;

/// Shared static data constants in the executable image.
pub(super) const ZERO_POINT: u32 = 0x011f_426c;
pub(super) const DEFAULT_AXIS_X: u32 = 0x011a_946c;
pub(super) const DEFAULT_AXIS_Y: u32 = 0x011a_9478;
pub(super) const DEFAULT_AXIS_Z: u32 = 0x011a_9484;
pub(super) const DEFAULT_EXTENTS: u32 = 0x011a_9490;
pub(super) const HALF_DOUBLE: u32 = 0x0101_1588;
pub(super) const TWO_DOUBLE: u32 = 0x0101_1590;
pub(super) const ONE_DOUBLE: u32 = 0x0101_2070;
pub(super) const PSEUDODISTANCE_THRESHOLD: u32 = 0x0101_41cc;
pub(super) const DERIVATIVE_TIME_STEP: u32 = 0x0101_7d00;
pub(super) const PARALLEL_LIMIT: u32 = 0x0109_59f4;

/// `NiIntersector` methods used by bounding volume find/test helpers.
pub(super) const INTERSECTOR_TEST: u32 = 0x00ea_e6e0;
pub(super) const INTERSECTOR_CONTACT_TIME: u32 = 0x00ea_e6f0;
pub(super) const INTERSECTOR_CONTACT_POINT: u32 = 0x00ea_e700;
pub(super) const INTERSECTOR_CONTACT_NORMAL: u32 = 0x00ea_e710;
pub(super) const INTERSECTOR_FIND: u32 = 0x00ea_e7a0;

/// `NiSegment::GetPoint` (`00eb6090`, `thiscall(segment, out, param)`).
pub(super) const NI_SEGMENT_GET_POINT: u32 = 0x00eb_6090;
/// `NiTrigon::GetNormal` (`00eb3830`, `thiscall(triangle, out)`).
pub(super) const NI_TRIGON_GET_NORMAL: u32 = 0x00eb_3830;

/// Sign-bit flip after `FLD`/`FSTP` (`FCHS` quiets a signalling NaN).
#[inline]
pub(super) fn negated_bits(bits: u32) -> u32 {
    x87_quiet_bits(bits) ^ 0x8000_0000
}

/// Copies `count` 32-bit words from `from` to `to`.
pub(super) fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// Copies three 32-bit words (`NiPoint3`) from `from` to `to`.
#[inline]
pub(super) fn copy_point(e: &mut Engine, to: u32, from: u32) {
    copy_words(e, to, from, 3);
}

/// The length of a zero-terminated C string at `text`.
pub(super) fn c_string_length(e: &Engine, text: u32) -> u32 {
    let mut length = 0u32;
    while e.mem.u8(text.wrapping_add(length)) != 0 {
        length = length.wrapping_add(1);
    }
    length
}

/// Appends `string` to an `NiTArray<char*>` viewer-strings array (`+8` capacity, `+0xa` size,
/// `+0xe` grow-by), growing via `0096ad30` if full and storing via `0096ae90`.
pub(super) fn add_viewer_string(e: &mut Engine, strings: Ptr, string: u32) {
    let base = strings.addr();
    let size = u32::from(e.mem.u16(base.wrapping_add(0xa)));
    let capacity = u32::from(e.mem.u16(base.wrapping_add(8)));
    if size >= capacity {
        let grow_by = u32::from(e.mem.u16(base.wrapping_add(0xe)));
        e.call(
            VIEWER_STRINGS_GROW,
            &args![strings, grow_by.wrapping_add(size)],
        );
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), string);
        typed_call!(
            process::FAMILY,
            0x0096_ae90,
            process::array::set_element(e, strings, size, value)
        );
    });
}

/// Allocates `strlen(name) + extra` bytes via `00aa1070`, formats `format` with `name` via
/// `NiSprintf`, and appends the resulting string to `strings`.
pub(super) fn append_formatted_viewer_string(
    e: &mut Engine,
    name: Ptr,
    extra: u32,
    format: u32,
    strings: Ptr,
) {
    let size = c_string_length(e, name.addr()).wrapping_add(extra);
    let line = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, size)
    )
    .addr();
    e.call(NI_SPRINTF, &args![line, size, format, name]);
    add_viewer_string(e, strings, line);
}

/// One inlined `NiBinaryStream` read (`+8`) or write (`+0xc`) of `size` bytes as one item with
/// component size `component_size`, advancing the stream position at `+4`.
pub(super) fn stream_transfer_sized(
    e: &mut Engine,
    stream: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    component_size: u32,
) {
    e.with_stack(4, |e, comp_slot| {
        e.mem.set_u32(comp_slot.addr(), component_size);
        let function = e.mem.u32(stream.wrapping_add(function_offset));
        let done = e
            .call(function, &args![stream, buffer, size, comp_slot, 1u32])
            .u32();
        let position = e.mem.u32(stream.wrapping_add(BINARY_STREAM_POSITION));
        e.mem.set_u32(
            stream.wrapping_add(BINARY_STREAM_POSITION),
            position.wrapping_add(done),
        );
    });
}

/// One inlined `NiBinaryStream` read or write of a single `size`-byte scalar.
#[inline]
pub(super) fn stream_transfer(
    e: &mut Engine,
    stream: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
) {
    stream_transfer_sized(e, stream, function_offset, buffer, size, size);
}

/// Whether `object`'s `GetRTTI` (virtual slot `+8`) or any base RTTI (`+4`) equals `target`.
pub(super) fn class_chain_contains(e: &mut Engine, object: u32, target: u32) -> bool {
    let mut rtti = e.vcall(object, 8, &args![]).u32();
    while rtti != 0 {
        if rtti == target {
            return true;
        }
        rtti = e.mem.u32(rtti.wrapping_add(4));
    }
    false
}

/// `FLD qword [addr]` in precision `R`.
#[inline(always)]
pub(super) fn dbl<R: Real>(e: &Engine, addr: u32) -> R {
    R::narrow(e.mem.f64(addr))
}

/// `FABS` on a register value in precision `R` (without rounding to `f32`).
#[inline(always)]
pub(super) fn abs_r<R: Real>(v: R) -> R {
    R::narrow(v.wide().abs())
}

/// `FSTP dword; FLD dword; FABS; FSTP dword; FLD dword` in precision `R`.
#[inline(always)]
pub(super) fn abs_stored<R: Real>(v: R) -> R {
    R::load(v.store() & 0x7fff_ffff)
}

/// `v.wide().is_nan()`.
#[inline(always)]
pub(super) fn is_nan_r<R: Real>(v: R) -> bool {
    v.wide().is_nan()
}

/// `a - b` componentwise in precision `R`, stored to `out`, returning the stored `u32` words.
pub(super) fn point_diff_store<R: Real>(e: &mut Engine, out: u32, a: u32, b: u32) -> [u32; 3] {
    let mut result = [0u32; 3];
    for (axis, slot) in (0u32..).zip(result.iter_mut()) {
        let offset = 4 * axis;
        let diff = ld::<R>(e, a.wrapping_add(offset)) - ld::<R>(e, b.wrapping_add(offset));
        *slot = diff.store();
        e.mem.set_u32(out.wrapping_add(offset), *slot);
    }
    result
}

/// `velocity * time` as three stored floats (`v.x * t`, `v.y * t`, `t * v.z`).
pub(super) fn motion_r<R: Real>(e: &Engine, velocity: u32, time: R) -> [u32; 3] {
    [
        (ld::<R>(e, velocity) * time).store(),
        (ld::<R>(e, velocity.wrapping_add(4)) * time).store(),
        (time * ld::<R>(e, velocity.wrapping_add(8))).store(),
    ]
}

/// Adds stored `shift` to the point at `point` (`shift[0] + p.x`, `p.y + shift[1]`, `p.z + shift[2]`).
pub(super) fn move_point_r<R: Real>(e: &mut Engine, point: u32, shift: [u32; 3]) {
    let moved = [
        (R::load(shift[0]) + ld::<R>(e, point)).store(),
        (ld::<R>(e, point + 4) + R::load(shift[1])).store(),
        (ld::<R>(e, point + 8) + R::load(shift[2])).store(),
    ];
    for (axis, word) in (0u32..).zip(moved.iter()) {
        e.mem.set_u32(point + 4 * axis, *word);
    }
}

/// Whether all three relative velocity words equal `ZERO_POINT` (`FUCOMPP`, NaN unequal).
pub(super) fn is_still(e: &Engine, relative: [u32; 3]) -> bool {
    (0u32..)
        .zip(relative.iter())
        .all(|(axis, word)| x87_load32(e.mem.u32(ZERO_POINT + 4 * axis)) == x87_load32(*word))
}

/// The executable shares its +0x18 getter with NiD3DShaderProgram::GetCode.
pub(super) fn intersector_hit(e: &mut Engine, intersector: Ptr) -> bool {
    let kind = |e: &mut Engine| {
        typed_call!(
            crate::shader::FAMILY,
            0x00be_0aa0,
            crate::shader::program_creator_hlsl::get_code(e, Ptr::new(intersector.addr()))
        )
    };
    kind(e) == 3 || kind(e) == 2
}

/// Runs `NiIntersector::Find`, extracts contact time/point/normals, and destroys the intersector.
#[allow(clippy::too_many_arguments)]
pub(super) fn run_intersector_find(
    e: &mut Engine,
    intersector: Ptr,
    first_velocity: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
) -> bool {
    engine_core::typed_call!(
        crate::collision::FAMILY,
        0x00ea_e7a0,
        crate::collision::intersector_base::find(
            e,
            crate::word_as(intersector),
            crate::word_as(first_velocity),
            crate::word_as(second_velocity)
        )
    );
    let contact_time = engine_core::typed_call!(crate::collision::FAMILY, 0x00ea_e6f0, crate::collision::intersector_base::contact_time(e, crate::word_as(intersector)); registers intersector).f64();
    e.mem.set_u32(out_time.addr(), x87_store32(contact_time));
    if !intersector_hit(e, intersector) {
        typed_call!(
            FAMILY,
            0x00ea_e6d0,
            intersector_ctors::intersector_destruct(e, intersector)
        );
        return false;
    }
    let point = engine_core::typed_call!(crate::collision::FAMILY, 0x00ea_e700, crate::collision::intersector_base::contact_point(e, crate::word_as(intersector)); registers intersector).u32();
    copy_point(e, out_point.addr(), point);
    if want_normals {
        let normal = e
            .call(INTERSECTOR_CONTACT_NORMAL, &args![intersector])
            .u32();
        copy_point(e, out_normal.addr(), normal);
        for axis in 0..3u32 {
            let word = e.mem.u32(out_normal.addr().wrapping_add(4 * axis));
            e.mem.set_u32(
                out_normal_negated.addr().wrapping_add(4 * axis),
                negated_bits(word),
            );
        }
    }
    typed_call!(
        FAMILY,
        0x00ea_e6d0,
        intersector_ctors::intersector_destruct(e, intersector)
    );
    true
}

/// Shared `Find` driver for two-volume intersectors (`NiCapsuleBV` `00e9f400`, `00e9f510` and
/// `NiBoxBV` `00ea3950`, `00ea3c50`).
#[allow(clippy::too_many_arguments)]
pub(super) fn intersector_find_volume(
    e: &mut Engine,
    size: u32,
    time: f32,
    first_velocity: Ptr,
    second_velocity: Ptr,
    out_time: Ptr,
    out_point: Ptr,
    want_normals: bool,
    out_normal: Ptr,
    out_normal_negated: Ptr,
    build_intersector: impl FnOnce(&mut Engine, Ptr, f32, f32, f32, i32),
) -> bool {
    let threshold = f32::from_bits(x87_quiet_bits(e.mem.u32(PSEUDODISTANCE_THRESHOLD)));
    let step = f32::from_bits(x87_quiet_bits(e.mem.u32(DERIVATIVE_TIME_STEP)));
    let maximum_time = f32::from_bits(x87_quiet_bits(time.to_bits()));
    e.with_stack(size, |e, intersector| {
        build_intersector(e, intersector, maximum_time, step, threshold, 0x20);
        run_intersector_find(
            e,
            intersector,
            first_velocity,
            second_velocity,
            out_time,
            out_point,
            want_normals,
            out_normal,
            out_normal_negated,
        )
    })
}

/// Re-export `fst`/`ld`/`spill` from `body` so submodules import from one place.
pub(super) use super::body::{fst as store_r, ld as load_r, spill as spill_r};

/// Stored float absolute value returned as `f64` (`FSTP dword; FLD dword; FABS; FSTP dword; FLD dword`).
#[inline]
pub(super) fn finish_r<R: Real>(v: R) -> f64 {
    let s = spill(v);
    let a = abs_r(s);
    spill(a).wide()
}

/// `fst` of `1.0` in `R`.
#[inline]
pub(super) fn store_one<R: Real>(e: &mut Engine, addr: u32) {
    fst::<R>(e, addr, R::ONE);
}
