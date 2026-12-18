//! `NiParticlesData`: its creation functions, RTTI, deleting destructor, equality, binary load
//! and save, and viewer strings.

use super::helpers::ni_free;
use super::{color, geometry_data};
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiParticlesData::ms_RTTI` (the class's `NiRTTI` record).
const NI_PARTICLES_DATA_RTTI: u32 = 0x011f_5ef0;

layout! {
    /// `NiParticlesData` (Xbox PDB), 0x70 bytes: the fields this unit reads and writes.
    pub struct NiParticlesData: 0x70 {
        /// `NiGeometryData::m_usVertices` (the particle count, 16 bits).
        0x08 m_usVertices: u16,
        0x20 m_pkVertex: u32,
        0x24 m_pkNormal: u32,
        0x28 m_pkColor: u32,
        0x3c m_bSaveVertexData: u8,
        0x40 m_bIsOldRotatingParticlesObject: u8,
        0x44 m_ausRenderOrder: u32,
        0x48 m_afDepths: u32,
        0x4c m_pfRadii: u32,
        0x50 m_usActive: u16,
        0x54 m_pfSizes: u32,
        0x58 m_pkRotations: u32,
        0x5c m_pfRotationAngles: u32,
        0x60 m_pkRotationAxes: u32,
        0x64 m_pucTextureIndices: u32,
        0x68 m_pkSubTextureOffsets: u32,
        0x6c m_ucSubTextureOffsetCount: u8,
    }
}

/// The memory manager singleton and its `Allocate` (`00aa3e40`, `thiscall`, one word) and
/// `Deallocate` (`00aa4060`, `thiscall`, one word).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `00aa1070` (unnamed in the engine map; `cdecl`, one word): the block allocation
/// `LoadBinary` uses for its float and byte arrays.
const NI_ALLOC: u32 = 0x00aa_1070;
/// The four words a rotation without data starts as (`.data`).
const DEFAULT_ROTATION: u32 = 0x011a_9ea4;
/// The `NiRTTI` record whose objects keep old rotation data.
const ROTATIONS_KEPT_RTTI: u32 = 0x011f_5f0c;
/// The object's `GetRTTI` (virtual slot 2).
const SLOT_GET_RTTI: u32 = 0x08;

/// `NiStream::m_uiNifFileVersion` +0xd8, `m_pkIstr` +0x24c, the file's user version at the
/// stream's +4, and the input stream's position (+4) and read function (+8).
const STREAM_VERSION: u32 = 0xd8;
const STREAM_USER_VERSION: u32 = 0x04;
const STREAM_INPUT: u32 = 0x24c;
const BINARY_STREAM_POSITION: u32 = 0x4;
const BINARY_STREAM_READ: u32 = 0x8;
/// `NiStream::m_pkOstr` +0x250: the output, write function at +0xc.
const STREAM_OUTPUT: u32 = 0x250;
const BINARY_STREAM_WRITE: u32 = 0xc;

/// One read through the stream's read function into `buffer`: the word at `slot` is set to
/// `component` and passed as the component size; the position advances by the bytes read.
fn stream_read(e: &mut Engine, stream: u32, buffer: u32, size: u32, component: u32, slot: u32) {
    let input = e.mem.u32(stream.wrapping_add(STREAM_INPUT));
    let read = e.mem.u32(input.wrapping_add(BINARY_STREAM_READ));
    e.mem.set_u32(slot, component);
    let bytes = e.call(read, &args![input, buffer, size, slot, 1u32]).u32();
    let position = e.mem.u32(input.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        input.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

/// `MemoryManager::Allocate` of `count` elements of `size` bytes, the size all ones when the
/// product overflows.
fn allocate_elements(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.saturating_mul(size);
    e.call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32()
}

/// Copies `words` words from `from` to `to`, one at a time.
fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for i in 0..words {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// Sets `count` floats of the array at `array_field` to 1.0 (`FLD1`/`FST`).
fn fill_ones(e: &mut Engine, this: u32, array_field: u32) {
    let mut i = 0u16;
    if i < e.mem.u16(this.wrapping_add(0x08)) {
        loop {
            let array = e.mem.u32(this.wrapping_add(array_field));
            e.mem.set_f32(array.wrapping_add(u32::from(i) * 4), 1.0);
            i = i.wrapping_add(1);
            if i >= e.mem.u16(this.wrapping_add(0x08)) {
                break;
            }
        }
    }
}

/// Runs `load` (`thiscall` on the element, the stream as the argument) on each of the
/// 16-bit-counted elements of `size` bytes in the array at `array_field`, while the index is
/// below the particle count.
fn load_elements(
    e: &mut Engine,
    this: u32,
    stream: u32,
    array_field: u32,
    size: u32,
    is_color_a: bool,
) {
    let mut i = 0u16;
    if i < e.mem.u16(this.wrapping_add(0x08)) {
        loop {
            let array = e.mem.u32(this.wrapping_add(array_field));
            let element = array.wrapping_add(u32::from(i).wrapping_mul(size));
            if is_color_a {
                typed_call!(
                    super::FAMILY,
                    0x00a6_9800,
                    color::color_a_load_binary(e, Ptr::new(element), Ptr::new(stream))
                );
            } else {
                typed_call!(
                    super::FAMILY,
                    0x00a5_9be0,
                    color::color_load_binary(e, Ptr::new(element), Ptr::new(stream))
                );
            }
            i = i.wrapping_add(1);
            if i >= e.mem.u16(this.wrapping_add(0x08)) {
                break;
            }
        }
    }
}

/// `NiParticlesData`'s vtable (its RTTI names `NiParticlesData`).
const NI_PARTICLES_DATA_VTABLE: u32 = 0x010a_05e4;
/// `0096ad30` (`thiscall`, new capacity) and `0096ae90` (`thiscall`, index, pointer to the
/// element): the viewer-string array's set-size and set-at.
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
/// The field names the viewer strings use.
const NAME_RADII: u32 = 0x010a_0724;
const NAME_ACTIVE: u32 = 0x010a_0718;
const NAME_SIZES: u32 = 0x010a_070c;
const NAME_ROTATIONS: u32 = 0x010a_06fc;
const NAME_ROTATION_ANGLES: u32 = 0x010a_06e8;
const NAME_ROTATION_AXES: u32 = 0x010a_06d4;
const NAME_TEXTURE_INDICES: u32 = 0x010a_06c0;
const NAME_SUB_TEXTURE_OFFSET_COUNT: u32 = 0x010a_06a4;
const NAME_SUB_TEXTURE_OFFSETS: u32 = 0x010a_068c;

/// The creation functions' body: a new particles data (0x70 bytes from `00aa13e0`;
/// `NiGeometryData`'s constructor, the vtable, every particle array and count cleared,
/// `m_bIsOldRotatingParticlesObject` cleared, the consistency set to 0, the byte at +0x3c
/// cleared), or 0 when the allocation fails.
fn new_particles_data(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x70u32)
    );
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        super::FAMILY,
        0x00a6_7c00,
        super::geometry_data::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_PARTICLES_DATA_VTABLE);
    e.mem.set_u32(block + 0x4c, 0);
    e.mem.set_u16(block + 0x50, 0);
    for offset in [0x54u32, 0x58, 0x5c, 0x60, 0x64] {
        e.mem.set_u32(block + offset, 0);
    }
    e.mem.set_u32(block + 0x68, 0);
    e.mem.set_u8(block + 0x6c, 0);
    e.mem.set_u8(block + 0x40, 0);
    engine_core::typed_call!(
        super::FAMILY,
        0x00a6_7050,
        super::geometry_data::set_consistency(e, Ptr::new(block), 0u32)
    );
    e.mem.set_u8(block + 0x3c, 0);
    block
}

// Typed from 00a96600
pub fn create(e: &mut Engine) -> Ptr<NiParticlesData> {
    Ptr::new(new_particles_data(e))
}

// Typed from 00a96660
pub fn create_rotating(e: &mut Engine) -> Ptr<NiParticlesData> {
    let object = new_particles_data(e);
    e.mem.set_u8(object.wrapping_add(0x40), 1);
    Ptr::new(object)
}

// Typed from 00a967d0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_PARTICLES_DATA_RTTI)
}

// Typed from 00a96a10
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiParticlesData>,
    flags: u32,
) -> Ptr<NiParticlesData> {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_6800,
        crate::dispatch::runtime_objects::destruct_2(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x70u32)
        );
    }
    this
}

/// Whether `count` floats at `mine` and `theirs` are all equal (`FUCOMPP` on each pair, a NaN
/// never equal), compared in order.
fn floats_equal(e: &Engine, mine: u32, theirs: u32, count: u32) -> bool {
    (0..count).all(|i| {
        let a = f32::from_bits(e.mem.u32(mine.wrapping_add(4 * i)));
        let b = f32::from_bits(e.mem.u32(theirs.wrapping_add(4 * i)));
        a == b
    })
}

// Typed from 00a96a30
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticlesData>, other: Ptr<NiParticlesData>) -> bool {
    let mine = this.addr();
    let theirs = other.addr();
    if !engine_core::typed_call!(
        super::FAMILY,
        0x00a6_7840,
        super::geometry_data::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let radii = e.mem.u32(mine + 0x4c);
    if (radii != 0) != (e.mem.u32(theirs + 0x4c) != 0) {
        return false;
    }
    if radii != 0 {
        let vertices = u32::from(e.mem.u16(mine + 0x08));
        let other_radii = e.mem.u32(theirs + 0x4c);
        if !floats_equal(e, radii, other_radii, vertices) {
            return false;
        }
    }
    let active = e.mem.u16(mine + 0x50);
    if active != e.mem.u16(theirs + 0x50) {
        return false;
    }
    let active = u32::from(active);
    for (field, floats) in [(0x54u32, 1u32), (0x58, 4)] {
        let array = e.mem.u32(mine + field);
        let other_array = e.mem.u32(theirs + field);
        if (array != 0) != (other_array != 0) {
            return false;
        }
        if array != 0 && !floats_equal(e, array, other_array, active * floats) {
            return false;
        }
    }
    for (field, floats) in [(0x5cu32, 1u32), (0x60, 3)] {
        let array = e.mem.u32(mine + field);
        if array != 0 {
            let other_array = e.mem.u32(theirs + field);
            if !floats_equal(e, array, other_array, active * floats) {
                return false;
            }
        }
    }
    let indices = e.mem.u32(mine + 0x64);
    if indices != 0 {
        let other_indices = e.mem.u32(theirs + 0x64);
        for i in 0..active {
            if e.mem.u8(indices.wrapping_add(i)) != e.mem.u8(other_indices.wrapping_add(i)) {
                return false;
            }
        }
    }
    let offsets = e.mem.u32(mine + 0x68);
    if offsets != 0 {
        let count = u32::from(e.mem.u8(mine + 0x6c));
        let other_offsets = e.mem.u32(theirs + 0x68);
        if !floats_equal(e, offsets, other_offsets, count * 4) {
            return false;
        }
    }
    true
}

/// One write through the stream output's write function: `function(file, from, size, count,
/// 1)` with the word at `count` set to `count_value` first, the answer added to the file's
/// position.
fn stream_write(e: &mut Engine, stream: u32, from: u32, size: u32, count: u32, count_value: u32) {
    let output = e.mem.u32(stream.wrapping_add(STREAM_OUTPUT));
    let write = e.mem.u32(output.wrapping_add(BINARY_STREAM_WRITE));
    e.mem.set_u32(count, count_value);
    let bytes = e.call(write, &args![output, from, size, count, 1u32]).u32();
    let position = e.mem.u32(output.wrapping_add(BINARY_STREAM_POSITION));
    e.mem.set_u32(
        output.wrapping_add(BINARY_STREAM_POSITION),
        position.wrapping_add(bytes),
    );
}

// Typed from 00a97290
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticlesData>, stream: Ptr) {
    let me = this.addr();
    let s = stream.addr();
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a6_8520,
        crate::geometry::lifecycle::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(0x10, |e, frame| {
        // The frame's 0xc bytes of locals (the five flag bytes at +3 .. +7, the byte-count
        // word at +8) and the stream argument's word at +0xc.
        let base = frame.addr();
        let count = base + 8;
        let argument = base + 0xc;
        e.mem.set_u32(argument, s);
        e.mem.set_u8(argument, u8::from(e.mem.u32(me + 0x4c) != 0));
        stream_write(e, s, argument, 1, count, 1);
        stream_write(e, s, me + 0x50, 2, count, 2);
        for (byte, field) in [(3u32, 0x54u32), (4, 0x58), (5, 0x5c), (6, 0x60), (7, 0x64)] {
            let present = u8::from(e.mem.u32(me + field) != 0);
            e.mem.set_u8(base + byte, present);
            stream_write(e, s, base + byte, 1, count, 1);
        }
        stream_write(e, s, me + 0x6c, 1, count, 1);
        let mut i = 0u32;
        if e.mem.u8(me + 0x6c) != 0 {
            e.mem.set_u32(count, 0);
            loop {
                let offset = e.mem.u32(count);
                let entry = e.mem.u32(me + 0x68).wrapping_add(offset);
                typed_call!(
                    super::FAMILY,
                    0x00a6_98a0,
                    color::color_a_save_binary(e, Ptr::new(entry), stream)
                );
                let total = u32::from(e.mem.u8(me + 0x6c));
                e.mem.set_u32(count, offset.wrapping_add(0x10));
                i += 1;
                if i >= total {
                    break;
                }
            }
        }
    });
}

/// Appends the string pointer held in the word at `slot` to the viewer-string array: when
/// the count (`m_usSize`, +0xa) is not below the capacity (`m_usMaxSize`, +8) the array first
/// grows to count + `m_usGrowBy` (+0xe, `0096ad30`); then `0096ae90` stores it at the old
/// count.
pub(super) fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: u32) {
    let count = u32::from(e.mem.u16(strings.addr() + 0xa));
    let capacity = u32::from(e.mem.u16(strings.addr() + 8));
    if count >= capacity {
        let grow_by = u32::from(e.mem.u16(strings.addr() + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow_by + count]);
    }
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(strings),
            crate::word_as(count),
            crate::word_as(slot)
        )
    );
}

// Typed from 00a97420
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticlesData>, strings: Ptr) {
    let me = this.addr();
    engine_core::typed_call!(
        super::FAMILY,
        0x00a6_88b0,
        super::geometry_data::get_viewer_strings(e, this.cast(), strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_PARTICLES_DATA_RTTI);
        let text = super::helpers::viewer_class_name(e, Ptr::new(class_name));
        e.mem.set_u32(slot, text);
        append_viewer_string(e, strings, slot);
        #[derive(Clone, Copy)]
        enum Kind {
            Pointer,
            U16,
            U8,
        }
        let items = [
            (Kind::Pointer, NAME_RADII, 0x4cu32),
            (Kind::U16, NAME_ACTIVE, 0x50),
            (Kind::Pointer, NAME_SIZES, 0x54),
            (Kind::Pointer, NAME_ROTATIONS, 0x58),
            (Kind::Pointer, NAME_ROTATION_ANGLES, 0x5c),
            (Kind::Pointer, NAME_ROTATION_AXES, 0x60),
            (Kind::Pointer, NAME_TEXTURE_INDICES, 0x64),
            (Kind::U8, NAME_SUB_TEXTURE_OFFSET_COUNT, 0x6c),
            (Kind::Pointer, NAME_SUB_TEXTURE_OFFSETS, 0x68),
        ];
        for (kind, name, field) in items {
            let text = match kind {
                Kind::U16 => super::helpers::viewer_u16(e, name, e.mem.u16(me + field)),
                Kind::U8 => super::helpers::viewer_u8(e, name, e.mem.u8(me + field)),
                Kind::Pointer => super::helpers::viewer_ptr(e, name, e.mem.u32(me + field)),
            };
            e.mem.set_u32(slot, text);
            append_viewer_string(e, strings, slot);
        }
    });
}

// Typed from 00a96cf0
/// `NiParticlesData::LoadBinary` (Xbox PDB), after `NiGeometryData`'s load: the radii, the
/// active count, the sizes, the rotations, the rotation angles and axes, and the texture
/// indices and sub-texture offsets, as the file versions decide (see the translation's
/// long note of 2026-12-09 in `niparticlesdata.rs` for each field's version gates).
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticlesData>, stream: Ptr) {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00a6_7ea0,
        crate::geometry::lifecycle::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    let this = this.addr();
    let stream = stream.addr();
    let version = |e: &Engine| e.mem.u32(stream.wrapping_add(STREAM_VERSION));
    let user_version = |e: &Engine| e.mem.u32(stream.wrapping_add(STREAM_USER_VERSION));
    let count = |e: &Engine| e.mem.u16(this.wrapping_add(0x08));
    // Frame: L0 +0, L1 +4, L2 +8, the argument word +0x0c.
    e.with_stack(16, |e, frame| {
        let l0 = frame.addr();
        let flag = l0 + 3;
        let l1 = l0 + 4;
        let l2 = l0 + 8;
        let argument = l0 + 0x0c;
        e.mem.set_u32(argument, stream);
        if version(e) < 0x0401_0007 {
            stream_read(e, stream, l1, 2, 2, l2);
        }
        let radii = e
            .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
            .u32();
        e.mem.set_u32(this.wrapping_add(0x4c), radii);
        if version(e) < 0x0a00_010d {
            stream_read(e, stream, l1, 4, 4, l2);
            let mut i = 0u16;
            if i < count(e) {
                loop {
                    let radii = e.mem.u32(this.wrapping_add(0x4c));
                    let value = engine_core::x87::x87_quiet_bits(e.mem.u32(l1));
                    e.mem.set_u32(radii.wrapping_add(u32::from(i) * 4), value);
                    i = i.wrapping_add(1);
                    if i >= count(e) {
                        break;
                    }
                }
            }
        } else {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 && user_version(e) < 0x13 {
                let radii = e.mem.u32(this.wrapping_add(0x4c));
                engine_core::typed_call!(
                    crate::animation::FAMILY,
                    0x00a4_1770,
                    crate::animation::morph_data::stream_read_floats(
                        e,
                        crate::word_as(stream),
                        crate::word_as(radii),
                        u32::from(count(e))
                    )
                );
            } else {
                fill_ones(e, this, 0x4c);
            }
        }
        stream_read(e, stream, this.wrapping_add(0x50), 2, 2, l2);
        if version(e) < 0x0401_0007 {
            stream_read(e, stream, this.wrapping_add(0x54), 4, 4, l2);
            let has = u8::from(e.mem.u32(this.wrapping_add(0x54)) != 0);
            e.mem.set_u8(argument, has);
        } else {
            stream_read(e, stream, argument, 1, 1, l2);
        }
        let sizes = e
            .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
            .u32();
        e.mem.set_u32(this.wrapping_add(0x54), sizes);
        if e.mem.u8(argument) != 0 && user_version(e) < 0x13 {
            let bytes = u32::from(count(e)).wrapping_mul(4);
            stream_read(e, stream, sizes, bytes, 4, l2);
        } else {
            fill_ones(e, this, 0x54);
        }
        if e.mem.u8(this.wrapping_add(0x40)) != 0 {
            if version(e) < 0x0401_0000 {
                stream_read(e, stream, this.wrapping_add(0x58), 4, 4, l2);
                let has = u8::from(e.mem.u32(this.wrapping_add(0x58)) != 0);
                e.mem.set_u8(flag, has);
            } else {
                stream_read(e, stream, flag, 1, 1, l2);
            }
            let rotations = allocate_elements(e, u32::from(count(e)), 16);
            e.mem.set_u32(this.wrapping_add(0x58), rotations);
            if e.mem.u8(flag) != 0 {
                let mut i = 0u32;
                if count(e) != 0 {
                    loop {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        typed_call!(
                            super::FAMILY,
                            0x00a6_9800,
                            color::color_a_load_binary(
                                e,
                                Ptr::new(rotations.wrapping_add(i * 16)),
                                Ptr::new(stream)
                            )
                        );
                        i += 1;
                        if i >= u32::from(count(e)) {
                            break;
                        }
                    }
                }
            } else {
                let mut i = 0u32;
                if count(e) != 0 {
                    loop {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        let to = rotations.wrapping_add(i * 16);
                        copy_words(e, DEFAULT_ROTATION, to, 4);
                        i += 1;
                        if i >= u32::from(count(e)) {
                            break;
                        }
                    }
                }
            }
        } else if version(e) >= 0x0500_0008 {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 {
                let rotations = allocate_elements(e, u32::from(count(e)), 16);
                e.mem.set_u32(this.wrapping_add(0x58), rotations);
                if user_version(e) < 0x13 {
                    load_elements(e, this, stream, 0x58, 16, true);
                }
                if version(e) <= 0x0a00_0100 {
                    let mut rtti = e.vcall(this, SLOT_GET_RTTI, &args![]).u32();
                    let mut kept = false;
                    while rtti != 0 {
                        if rtti == ROTATIONS_KEPT_RTTI {
                            kept = true;
                            break;
                        }
                        rtti = e.mem.u32(rtti.wrapping_add(4));
                    }
                    if !kept {
                        let rotations = e.mem.u32(this.wrapping_add(0x58));
                        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, rotations]);
                        e.mem.set_u32(this.wrapping_add(0x58), 0);
                    }
                }
            }
        }
        if version(e) >= 0x0a03_0005 {
            stream_read(e, stream, flag, 1, 1, l2);
            if e.mem.u8(flag) != 0 {
                let angles = e
                    .call(NI_ALLOC, &args![u32::from(count(e)).wrapping_mul(4)])
                    .u32();
                e.mem.set_u32(this.wrapping_add(0x5c), angles);
                if user_version(e) < 0x13 {
                    let mut i = 0u16;
                    if i < count(e) {
                        loop {
                            let angles = e.mem.u32(this.wrapping_add(0x5c));
                            let at = angles.wrapping_add(u32::from(i) * 4);
                            stream_read(e, stream, at, 4, 4, l2);
                            i = i.wrapping_add(1);
                            if i >= count(e) {
                                break;
                            }
                        }
                    }
                }
            }
            stream_read(e, stream, l1, 1, 1, l2);
            if e.mem.u8(l1) != 0 {
                let axes = allocate_elements(e, u32::from(count(e)), 12);
                e.mem.set_u32(this.wrapping_add(0x60), axes);
                if user_version(e) < 0x13 {
                    load_elements(e, this, stream, 0x60, 12, false);
                }
            }
        }
        if user_version(e) > 0x11 {
            stream_read(e, stream, l1, 1, 1, l2);
            if e.mem.u8(l1) != 0 {
                let indices = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(count(e)))
                    )
                ))
                .u32();
                e.mem.set_u32(this.wrapping_add(0x64), indices);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, crate::word_as(indices), 0u32, u32::from(count(e)))
                );
            }
            let offset_count = this.wrapping_add(0x6c);
            stream_read(e, stream, offset_count, 1, 1, l2);
            let offsets = e.mem.u8(offset_count);
            if offsets != 0 {
                let array = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_1070,
                    crate::dispatch::runtime_objects::allocate_bytes(
                        e,
                        crate::word_as(u32::from(offsets) << 4)
                    )
                ))
                .u32();
                e.mem.set_u32(this.wrapping_add(0x68), array);
                let mut i = 0u16;
                if e.mem.u8(offset_count) != 0 {
                    loop {
                        let array = e.mem.u32(this.wrapping_add(0x68));
                        typed_call!(
                            super::FAMILY,
                            0x00a6_9800,
                            color::color_a_load_binary(
                                e,
                                Ptr::new(array.wrapping_add(u32::from(i) << 4)),
                                Ptr::new(stream)
                            )
                        );
                        i = i.wrapping_add(1);
                        if i >= u16::from(e.mem.u8(offset_count)) {
                            break;
                        }
                    }
                }
            }
        }
    });
}

fn replace_array(e: &mut Engine, this: Ptr<NiParticlesData>, offset: u32, array: u32) {
    let old = e.mem.u32(this.addr() + offset);
    ni_free(e, old);
    e.mem.set_u32(this.addr() + offset, array);
}

// Typed from 00a963f0
pub fn construct(e: &mut Engine, this: Ptr<NiParticlesData>) -> Ptr<NiParticlesData> {
    typed_call!(
        super::FAMILY,
        0x00a6_7c00,
        geometry_data::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), NI_PARTICLES_DATA_VTABLE);
    e.set(this, NiParticlesData::m_pfRadii, 0);
    e.set(this, NiParticlesData::m_usActive, 0);
    e.set(this, NiParticlesData::m_pfSizes, 0);
    e.set(this, NiParticlesData::m_pkRotations, 0);
    e.set(this, NiParticlesData::m_pfRotationAngles, 0);
    e.set(this, NiParticlesData::m_pkRotationAxes, 0);
    e.set(this, NiParticlesData::m_pucTextureIndices, 0);
    e.set(this, NiParticlesData::m_pkSubTextureOffsets, 0);
    e.set(this, NiParticlesData::m_ucSubTextureOffsetCount, 0);
    e.set(this, NiParticlesData::m_bIsOldRotatingParticlesObject, 0);
    typed_call!(
        super::FAMILY,
        0x00a6_7050,
        geometry_data::set_consistency(e, this.cast(), 0u32)
    );
    e.set(this, NiParticlesData::m_bSaveVertexData, 0);
    this
}

// Typed from 00a96440
pub fn set_radii(e: &mut Engine, this: Ptr<NiParticlesData>, array: u32) {
    replace_array(e, this, NiParticlesData::m_pfRadii.off, array);
}

// Typed from 00a96460
pub fn set_sizes(e: &mut Engine, this: Ptr<NiParticlesData>, array: u32) {
    replace_array(e, this, NiParticlesData::m_pfSizes.off, array);
}

// Typed from 00a96480
pub fn set_rotation_angles(e: &mut Engine, this: Ptr<NiParticlesData>, array: u32) {
    replace_array(e, this, NiParticlesData::m_pfRotationAngles.off, array);
}

// Typed from 00a964a0
pub fn set_texture_indices(e: &mut Engine, this: Ptr<NiParticlesData>, array: u32) {
    replace_array(e, this, NiParticlesData::m_pucTextureIndices.off, array);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a9_63f0,
            construct(Ptr<NiParticlesData>) -> Ptr<NiParticlesData>
        ),
        entry!(0x00a9_6440, set_radii(Ptr<NiParticlesData>, u32)),
        entry!(0x00a9_6460, set_sizes(Ptr<NiParticlesData>, u32)),
        entry!(0x00a9_6480, set_rotation_angles(Ptr<NiParticlesData>, u32)),
        entry!(0x00a9_64a0, set_texture_indices(Ptr<NiParticlesData>, u32)),
        entry!(0x00a9_6600, create() -> Ptr<NiParticlesData>),
        entry!(0x00a9_6660, create_rotating() -> Ptr<NiParticlesData>),
        entry!(
            0x00a9_6a30,
            is_equal(Ptr<NiParticlesData>, Ptr<NiParticlesData>) -> bool
        ),
        entry!(0x00a9_7290, save_binary(Ptr<NiParticlesData>, Ptr)),
        entry!(0x00a9_7420, get_viewer_strings(Ptr<NiParticlesData>, Ptr)),
        entry!(0x00a967d0, get_rtti() -> Ptr),
        entry!(
            0x00a96a10,
            scalar_deleting_destructor(Ptr<NiParticlesData>, u32) -> Ptr<NiParticlesData>
        ),
        entry!(0x00a9_6cf0, load_binary(Ptr<NiParticlesData>, Ptr)),
    ]
}
