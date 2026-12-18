//! `NiPSysData` lifecycle, array setters, cloning, streaming, equality and viewer strings
//! (`gamebryo-044`: 15 functions).

use super::shared::{
    copy_words, push_viewer_class_name, push_viewer_string, stream_read, stream_write,
};
use super::{particle_info, FAMILY};
use crate::nimain::helpers::{ni_alloc, ni_free, ni_new, ni_sized_delete, viewer_ptr, viewer_u16};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_m32, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

/// `NiPSysData` RTTI record, vtable, size and field offsets.
const RTTI: u32 = 0x0120_2558;
const VTABLE: u32 = 0x010b_e254;
const OBJECT_SIZE: u32 = 0x7c;
const VERTICES_COUNT: u32 = 0x08;
const BOUND_CENTER: u32 = 0x10;
const BOUND_RADIUS: u32 = 0x1c;
const VERTEX_PTR: u32 = 0x20;
const NORMAL_PTR: u32 = 0x24;
const COLOR_PTR: u32 = 0x28;
const RADII_PTR: u32 = 0x4c;
const ACTIVE_COUNT: u32 = 0x50;
const SIZES_PTR: u32 = 0x54;
const ROTATIONS_PTR: u32 = 0x58;
const ROTATION_ANGLES_PTR: u32 = 0x5c;
const ROTATION_AXES_PTR: u32 = 0x60;
const TEXTURE_INDICES_PTR: u32 = 0x64;
const SUB_TEXTURE_OFFSETS_PTR: u32 = 0x68;
const SUB_TEXTURE_OFFSET_COUNT: u32 = 0x6c;
const PARTICLE_INFO_PTR: u32 = 0x70;
const ROTATION_SPEEDS_PTR: u32 = 0x74;
const NUM_ADDED_PARTICLES: u32 = 0x78;
const ADDED_PARTICLES_BASE: u32 = 0x7a;

/// `NiParticleInfo` element size and maximum sub-texture offset count.
const PARTICLE_INFO_SIZE: u32 = 0x1c;
const MAX_SUB_TEXTURE_OFFSETS: u8 = 0x10;

/// Stream header version fields and format thresholds.
const STREAM_BS_VERSION: u32 = 0x04;
const STREAM_VERSION: u32 = 0xd8;
const VERSION_ANGLE_AXIS: u32 = 0x0a03_0005;
const VERSION_ROTATION_SPEEDS: u32 = 0x1400_0002;
const BS_VERSION_NO_PARTICLE_INFO: u32 = 0x13;

/// Memory manager singleton and overridable allocate/deallocate seams.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;

/// Element constructors passed to `construct_array` (`00401050`) or invoked directly.
const COLOR_CONSTRUCTOR: u32 = 0x004a_7800;
const PARTICLE_INFO_CONSTRUCTOR: u32 = 0x00c3_1e50;

/// Viewer-string labels for `NiPSysData` fields.
const LABEL_PARTICLE_INFO: u32 = 0x010b_e340;
const LABEL_ROTATION_SPEEDS: u32 = 0x010b_e32c;
const LABEL_NUM_ADDED: u32 = 0x010b_e318;
const LABEL_ADDED_BASE: u32 = 0x010b_e304;

fn memory_allocate(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.checked_mul(size).unwrap_or(u32::MAX);
    e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32()
}

fn memcpy_bytes(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, dst, src, bytes)
    );
}

fn destroy_fields(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let info = e.mem.u32(base + PARTICLE_INFO_PTR);
    e.mem.set_u32(base, VTABLE);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, info]);
    let speeds = e.mem.u32(base + ROTATION_SPEEDS_PTR);
    ni_free(e, speeds);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_6800,
        crate::dispatch::runtime_objects::destruct_2(e, this)
    );
}

// Typed from 00a75f00
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_a9b0,
        crate::nimain::lines_data::register_streamables(e, this, stream)
    )
}

// Typed from 00a7b7d0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_a9a0,
        crate::nimain::lines_data::link_object(e, this, stream)
    );
}

// Typed from 00a967e0
pub fn set_active_vertex_count(e: &mut Engine, this: Ptr, count: u16) {
    let base = this.addr();
    let vertices = e.mem.u16(base + VERTICES_COUNT);
    e.mem.set_u16(base + ACTIVE_COUNT, count.min(vertices));
}

// Typed from 00a968a0
pub fn set_rotations(e: &mut Engine, this: Ptr, rotations: u32) {
    let base = this.addr();
    let old = e.mem.u32(base + ROTATIONS_PTR);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(base + ROTATIONS_PTR, rotations);
}

// Typed from 00a968c0
pub fn set_rotation_axes(e: &mut Engine, this: Ptr, axes: u32) {
    let base = this.addr();
    let old = e.mem.u32(base + ROTATION_AXES_PTR);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(base + ROTATION_AXES_PTR, axes);
}

// Typed from 00a968e0
pub fn set_sub_texture_offsets(e: &mut Engine, this: Ptr, offsets: u32, count: u8) {
    let base = this.addr();
    let clamped = count.min(MAX_SUB_TEXTURE_OFFSETS);
    let old = e.mem.u32(base + SUB_TEXTURE_OFFSETS_PTR);
    ni_free(e, old);
    e.mem.set_u8(base + SUB_TEXTURE_OFFSET_COUNT, clamped);
    e.mem.set_u32(base + SUB_TEXTURE_OFFSETS_PTR, offsets);
}

// Typed from 00c24da0
pub fn factory(e: &mut Engine) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    let data = Ptr::new(block);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_63f0,
        crate::nimain::particles_data::construct(e, data.cast())
    );
    e.mem.set_u16(block + NUM_ADDED_PARTICLES, 0);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block + PARTICLE_INFO_PTR, 0);
    e.mem.set_u32(block + ROTATION_SPEEDS_PTR, 0);
    e.mem.set_u16(block + ADDED_PARTICLES_BASE, 0);
    data
}

// Typed from 00c24de0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6a30,
        crate::nimain::particles_data::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let a = this.addr();
    let b = other.addr();
    let speeds = e.mem.u32(a + ROTATION_SPEEDS_PTR);
    let other_speeds = e.mem.u32(b + ROTATION_SPEEDS_PTR);
    if (speeds != 0) != (other_speeds != 0) {
        return false;
    }
    let mut index: u16 = 0;
    while index < e.mem.u16(a + ACTIVE_COUNT) {
        let offset = u32::from(index) * PARTICLE_INFO_SIZE;
        let theirs = e.mem.u32(b + PARTICLE_INFO_PTR).wrapping_add(offset);
        let ours = e.mem.u32(a + PARTICLE_INFO_PTR).wrapping_add(offset);
        if !typed_call!(
            FAMILY,
            0x00c3_1e90,
            particle_info::is_equal(e, Ptr::new(ours), Ptr::new(theirs))
        ) {
            return false;
        }
        let speeds = e.mem.u32(a + ROTATION_SPEEDS_PTR);
        if speeds != 0 {
            let ours = x87_m32(e.mem.u32(speeds.wrapping_add(u32::from(index) * 4)));
            let other_speeds = e.mem.u32(b + ROTATION_SPEEDS_PTR);
            let theirs = x87_m32(e.mem.u32(other_speeds.wrapping_add(u32::from(index) * 4)));
            if theirs != ours {
                return false;
            }
        }
        index = index.wrapping_add(1);
    }
    e.mem.u16(a + NUM_ADDED_PARTICLES) == e.mem.u16(b + NUM_ADDED_PARTICLES)
        && e.mem.u16(a + ADDED_PARTICLES_BASE) == e.mem.u16(b + ADDED_PARTICLES_BASE)
}

// Typed from 00c24ef0
pub fn destruct(e: &mut Engine, this: Ptr) {
    destroy_fields(e, this);
}

// Typed from 00c24f20
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, process: Ptr) {
    let src = this.addr();
    let dst = dest.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d450,
        crate::nimain::object::copy_members(e, this, dest, process)
    );
    let capacity = |e: &Engine| u32::from(e.mem.u16(src + VERTICES_COUNT));

    let n = capacity(e);
    let vertices = memory_allocate(e, n, 0x0c);
    let point_bytes = capacity(e) * 0x0c;
    let source = e.mem.u32(src + VERTEX_PTR);
    memcpy_bytes(e, vertices, source, point_bytes);

    let mut normals = 0;
    if e.mem.u32(src + NORMAL_PTR) != 0 {
        let n = capacity(e);
        normals = memory_allocate(e, n, 0x0c);
        let source = e.mem.u32(src + NORMAL_PTR);
        memcpy_bytes(e, normals, source, point_bytes);
    }

    let mut colors = 0;
    if e.mem.u32(src + COLOR_PTR) != 0 {
        let count_u16 = e.mem.u16(src + VERTICES_COUNT);
        colors = memory_allocate(e, u32::from(count_u16), 0x10);
        if colors != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    colors,
                    0x10,
                    i32::from(count_u16),
                    COLOR_CONSTRUCTOR
                )
            );
        }
        let bytes = capacity(e) << 4;
        let source = e.mem.u32(src + COLOR_PTR);
        memcpy_bytes(e, colors, source, bytes);
    }

    let n = capacity(e);
    typed_call!(
        crate::geometry::FAMILY,
        0x00a6_70c0,
        crate::geometry::data::replace(e, dest, n, vertices, normals, colors, 0, 0, 0)
    );

    let mut rotations = 0;
    if e.mem.u32(src + ROTATIONS_PTR) != 0 {
        let n = capacity(e);
        rotations = memory_allocate(e, n, 0x10);
        let source = e.mem.u32(src + ROTATIONS_PTR);
        let bytes = capacity(e) << 4;
        memcpy_bytes(e, rotations, source, bytes);
    }
    typed_call!(FAMILY, 0x00a9_68a0, set_rotations(e, dest, rotations));

    let bytes = capacity(e) * 4;
    let sizes = ni_alloc(e, bytes);
    let float_bytes = capacity(e) * 4;
    let source = e.mem.u32(src + SIZES_PTR);
    memcpy_bytes(e, sizes, source, float_bytes);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6460,
        crate::nimain::particles_data::set_sizes(e, dest.cast(), sizes)
    );

    let bytes = capacity(e) * 4;
    let radii = ni_alloc(e, bytes);
    let source = e.mem.u32(src + RADII_PTR);
    memcpy_bytes(e, radii, source, float_bytes);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6440,
        crate::nimain::particles_data::set_radii(e, dest.cast(), radii)
    );

    let active = e.mem.u16(src + ACTIVE_COUNT);
    e.mem.set_u16(dst + ACTIVE_COUNT, active);

    if e.mem.u32(src + ROTATION_ANGLES_PTR) != 0 {
        let bytes = capacity(e) * 4;
        let angles = ni_alloc(e, bytes);
        let source = e.mem.u32(src + ROTATION_ANGLES_PTR);
        memcpy_bytes(e, angles, source, float_bytes);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a9_6480,
            crate::nimain::particles_data::set_rotation_angles(e, dest.cast(), angles)
        );
    }

    if e.mem.u32(src + ROTATION_AXES_PTR) != 0 {
        let n = capacity(e);
        let axes = memory_allocate(e, n, 0x0c);
        let source = e.mem.u32(src + ROTATION_AXES_PTR);
        let bytes = capacity(e) * 0x0c;
        memcpy_bytes(e, axes, source, bytes);
        typed_call!(FAMILY, 0x00a9_68c0, set_rotation_axes(e, dest, axes));
    }

    if e.mem.u32(src + TEXTURE_INDICES_PTR) != 0 {
        let n = capacity(e);
        let indices = ni_alloc(e, n);
        let source = e.mem.u32(src + TEXTURE_INDICES_PTR);
        let bytes = capacity(e);
        memcpy_bytes(e, indices, source, bytes);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a9_64a0,
            crate::nimain::particles_data::set_texture_indices(e, dest.cast(), indices)
        );
    }

    if e.mem.u32(src + SUB_TEXTURE_OFFSETS_PTR) != 0 {
        let bytes = u32::from(e.mem.u8(src + SUB_TEXTURE_OFFSET_COUNT)) << 4;
        let offsets = ni_alloc(e, bytes);
        let source = e.mem.u32(src + SUB_TEXTURE_OFFSETS_PTR);
        let bytes = u32::from(e.mem.u8(src + SUB_TEXTURE_OFFSET_COUNT)) << 4;
        memcpy_bytes(e, offsets, source, bytes);
        let count = e.mem.u8(src + SUB_TEXTURE_OFFSET_COUNT);
        typed_call!(
            FAMILY,
            0x00a9_68e0,
            set_sub_texture_offsets(e, dest, offsets, count)
        );
    }

    let mut info = 0;
    if e.mem.u32(src + PARTICLE_INFO_PTR) != 0 {
        let count_u16 = e.mem.u16(src + VERTICES_COUNT);
        info = memory_allocate(e, u32::from(count_u16), PARTICLE_INFO_SIZE);
        if info != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    info,
                    PARTICLE_INFO_SIZE,
                    i32::from(count_u16),
                    PARTICLE_INFO_CONSTRUCTOR
                )
            );
        }
        let bytes = capacity(e) * PARTICLE_INFO_SIZE;
        let source = e.mem.u32(src + PARTICLE_INFO_PTR);
        memcpy_bytes(e, info, source, bytes);
    }
    let old = e.mem.u32(dst + PARTICLE_INFO_PTR);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(dst + PARTICLE_INFO_PTR, info);

    let mut speeds = 0;
    if e.mem.u32(src + ROTATION_SPEEDS_PTR) != 0 {
        let bytes = capacity(e) * 4;
        speeds = ni_alloc(e, bytes);
        let bytes = capacity(e) * 4;
        let source = e.mem.u32(src + ROTATION_SPEEDS_PTR);
        memcpy_bytes(e, speeds, source, bytes);
    }
    let old = e.mem.u32(dst + ROTATION_SPEEDS_PTR);
    ni_free(e, old);
    e.mem.set_u32(dst + ROTATION_SPEEDS_PTR, speeds);

    let added = e.mem.u16(src + NUM_ADDED_PARTICLES);
    e.mem.set_u16(dst + NUM_ADDED_PARTICLES, added);
    let added_base = e.mem.u16(src + ADDED_PARTICLES_BASE);
    e.mem.set_u16(dst + ADDED_PARTICLES_BASE, added_base);
    let radius = x87_quiet_bits(e.mem.u32(src + BOUND_RADIUS));
    copy_words(e, dst + BOUND_CENTER, src + BOUND_CENTER, 3);
    e.mem.set_u32(dst + BOUND_RADIUS, radius);
}

// Typed from 00c25280
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destroy_fields(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c252d0
pub fn create_clone(e: &mut Engine, this: Ptr, process: Ptr) -> Ptr {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = Ptr::new(block);
    if block == 0 {
        typed_call!(
            FAMILY,
            0x00c2_4f20,
            copy_members(e, this, Ptr::NULL, process)
        );
        return Ptr::NULL;
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_63f0,
        crate::nimain::particles_data::construct(e, clone.cast())
    );
    e.mem.set_u16(block + ADDED_PARTICLES_BASE, 0);
    e.mem.set_u32(block, VTABLE);
    e.mem.set_u32(block + PARTICLE_INFO_PTR, 0);
    e.mem.set_u32(block + ROTATION_SPEEDS_PTR, 0);
    e.mem.set_u16(block + NUM_ADDED_PARTICLES, 0);
    typed_call!(FAMILY, 0x00c2_4f20, copy_members(e, this, clone, process));
    clone
}

// Typed from 00c25340
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_6cf0,
        crate::nimain::particles_data::load_binary(e, this.cast(), stream)
    );
    let version = e.mem.u32(stream_addr + STREAM_VERSION);
    if version < VERSION_ANGLE_AXIS && e.mem.u32(base + ROTATIONS_PTR) != 0 {
        let bytes = u32::from(e.mem.u16(base + VERTICES_COUNT)) * 4;
        let angles = ni_alloc(e, bytes);
        e.mem.set_u32(base + ROTATION_ANGLES_PTR, angles);
        let n = u32::from(e.mem.u16(base + VERTICES_COUNT));
        let axes = memory_allocate(e, n, 0x0c);
        e.mem.set_u32(base + ROTATION_AXES_PTR, axes);
        let mut i: u16 = 0;
        while i < e.mem.u16(base + VERTICES_COUNT) {
            let k = u32::from(i);
            let axis = e.mem.u32(base + ROTATION_AXES_PTR) + k * 0x0c;
            let angle = e.mem.u32(base + ROTATION_ANGLES_PTR) + k * 4;
            let quaternion = e.mem.u32(base + ROTATIONS_PTR) + (k << 4);
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_de50,
                crate::nimain::quaternion::to_angle_axis(
                    e,
                    Ptr::new(quaternion),
                    Ptr::new(angle),
                    Ptr::new(axis)
                )
            );
            i = i.wrapping_add(1);
        }
        typed_call!(FAMILY, 0x00a9_68a0, set_rotations(e, this, 0));
    }

    let count_u16 = e.mem.u16(base + VERTICES_COUNT);
    let block = memory_allocate(e, u32::from(count_u16), PARTICLE_INFO_SIZE);
    e.with_stack(8, |e, frame| {
        let size_slot = frame.addr();
        let argument_slot = frame.addr() + 4;
        e.mem.set_u32(argument_slot, block);
        let info = if block == 0 {
            0
        } else {
            let mut left = i32::from(count_u16) - 1;
            let mut element = block;
            while left >= 0 {
                typed_call!(
                    FAMILY,
                    0x00c3_1e50,
                    particle_info::construct(e, Ptr::new(element))
                );
                element += PARTICLE_INFO_SIZE;
                left -= 1;
            }
            e.mem.u32(argument_slot)
        };
        e.mem.set_u32(base + PARTICLE_INFO_PTR, info);

        if e.mem.u32(stream_addr + STREAM_BS_VERSION) < BS_VERSION_NO_PARTICLE_INFO {
            let mut i: u16 = 0;
            while i < e.mem.u16(base + VERTICES_COUNT) {
                let element =
                    e.mem.u32(base + PARTICLE_INFO_PTR) + u32::from(i) * PARTICLE_INFO_SIZE;
                typed_call!(
                    FAMILY,
                    0x00c3_1f10,
                    particle_info::load_binary(e, Ptr::new(element), stream)
                );
                i = i.wrapping_add(1);
            }
        }

        if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_ROTATION_SPEEDS {
            stream_read(e, stream_addr, argument_slot, 1, 1, size_slot);
            if e.mem.u8(argument_slot) != 0 {
                let bytes = u32::from(e.mem.u16(base + VERTICES_COUNT)) * 4;
                let speeds = ni_alloc(e, bytes);
                e.mem.set_u32(base + ROTATION_SPEEDS_PTR, speeds);
                if e.mem.u32(stream_addr + STREAM_BS_VERSION) >= BS_VERSION_NO_PARTICLE_INFO {
                    return;
                }
                let bytes = u32::from(e.mem.u16(base + VERTICES_COUNT)) * 4;
                stream_read(e, stream_addr, speeds, bytes, 4, size_slot);
            }
        } else if e.mem.u32(base + ROTATION_ANGLES_PTR) != 0 {
            let bytes = u32::from(e.mem.u16(base + VERTICES_COUNT)) * 4;
            let speeds = ni_alloc(e, bytes);
            let bytes = u32::from(e.mem.u16(base + VERTICES_COUNT)) * 4;
            e.mem.set_u32(base + ROTATION_SPEEDS_PTR, speeds);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, speeds, 0, bytes)
            );
        }

        if e.mem.u32(stream_addr + STREAM_BS_VERSION) < BS_VERSION_NO_PARTICLE_INFO {
            stream_read(
                e,
                stream_addr,
                base + NUM_ADDED_PARTICLES,
                2,
                2,
                argument_slot,
            );
            stream_read(
                e,
                stream_addr,
                base + ADDED_PARTICLES_BASE,
                2,
                2,
                argument_slot,
            );
        }
    });
}

// Typed from 00c25560
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_7290,
        crate::nimain::particles_data::save_binary(e, this.cast(), stream)
    );
    let has_speeds = u8::from(e.mem.u32(this.addr() + ROTATION_SPEEDS_PTR) != 0);
    e.with_stack(8, |e, locals| {
        let flag = locals.addr();
        let size_slot = flag + 4;
        e.mem.set_u8(flag, has_speeds);
        stream_write(e, stream.addr(), flag, 1, size_slot);
    });
}

// Typed from 00c255b0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_7420,
        crate::nimain::particles_data::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let info = e.mem.u32(base + PARTICLE_INFO_PTR);
    let text = viewer_ptr(e, LABEL_PARTICLE_INFO, info);
    push_viewer_string(e, strings, text);
    let speeds = e.mem.u32(base + ROTATION_SPEEDS_PTR);
    let text = viewer_ptr(e, LABEL_ROTATION_SPEEDS, speeds);
    push_viewer_string(e, strings, text);
    let added = e.mem.u16(base + NUM_ADDED_PARTICLES);
    let text = viewer_u16(e, LABEL_NUM_ADDED, added);
    push_viewer_string(e, strings, text);
    let added_base = e.mem.u16(base + ADDED_PARTICLES_BASE);
    let text = viewer_u16(e, LABEL_ADDED_BASE, added_base);
    push_viewer_string(e, strings, text);
}
