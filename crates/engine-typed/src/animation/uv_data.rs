//! `NiUVData`: UV animation key storage (U/V offset and U/V tiling tracks).
//!
//! No float arithmetic here: initial float constants (`0.0`, `1.0`) are stored directly as bit
//! patterns.

use super::FAMILY;
use crate::anim_keys::key_ops::{stream_read, stream_write};
use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiUVData` vtable, `NiRTTI` record, and object size.
const NI_UV_DATA_VTABLE: u32 = 0x0109_7f84;
const NI_UV_DATA_RTTI: u32 = 0x011f_3f10;
const NI_UV_DATA_SIZE: u32 = 0x4c;
/// Float key function tables indexed by key type, plus key byte-size table.
const FLOAT_KEY_DELETE: u32 = 0x011f_38a0;
const FLOAT_KEY_EQUAL: u32 = 0x011f_3ae0;
const FLOAT_KEY_CREATE: u32 = 0x011f_3db0;
const FLOAT_KEY_FILL: u32 = 0x011f_3780;
const FLOAT_KEY_SAVE: u32 = 0x011f_3a50;
const FLOAT_KEY_SIZE: u32 = 0x011f_3758;
/// Viewer-string builders and array grow helper (`NiGetViewerString`, `NiTPrimitiveArray::SetSize`).
pub(crate) const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
pub(crate) const STRINGS_GROW: u32 = 0x0096_ad30;
/// Viewer-string labels for the four UV key counts.
const NAME_U_OFFSET_KEYS: u32 = 0x0109_804c;
const NAME_U_TILING_KEYS: u32 = 0x0109_8038;
const NAME_V_OFFSET_KEYS: u32 = 0x0109_8024;
const NAME_V_TILING_KEYS: u32 = 0x0109_8010;

image! {
    /// `NiUVData` (Xbox PDB), 0x4c bytes: four float-key tracks (U offset, V offset, U tiling,
    /// V tiling), their last evaluated values, and their key byte strides.
    pub struct NiUVData / NiUVDataImage: 0x4c {
        /// The vtable.
        0x00 m_vtable: u32,
        /// `NiObject::m_uiRefCount` (Xbox PDB).
        0x04 m_uiRefCount: u32,
        /// `m_uiNumUOffsetKeys` (Xbox PDB).
        0x08 m_uiNumUOffsetKeys: u32,
        /// `m_pkUOffsetKeys` (Xbox PDB).
        0x0C m_pkUOffsetKeys: u32,
        /// `m_eUOffsetType` (Xbox PDB).
        0x10 m_eUOffsetType: u32,
        /// `m_uiNumVOffsetKeys` (Xbox PDB).
        0x14 m_uiNumVOffsetKeys: u32,
        /// `m_pkVOffsetKeys` (Xbox PDB).
        0x18 m_pkVOffsetKeys: u32,
        /// `m_eVOffsetType` (Xbox PDB).
        0x1C m_eVOffsetType: u32,
        /// `m_uiNumUTilingKeys` (Xbox PDB).
        0x20 m_uiNumUTilingKeys: u32,
        /// `m_pkUTilingKeys` (Xbox PDB).
        0x24 m_pkUTilingKeys: u32,
        /// `m_eUTilingType` (Xbox PDB).
        0x28 m_eUTilingType: u32,
        /// `m_uiNumVTilingKeys` (Xbox PDB).
        0x2C m_uiNumVTilingKeys: u32,
        /// `m_pkVTilingKeys` (Xbox PDB).
        0x30 m_pkVTilingKeys: u32,
        /// `m_eVTilingType` (Xbox PDB).
        0x34 m_eVTilingType: u32,
        /// `m_fLastUOffset` (Xbox PDB).
        0x38 m_fLastUOffset: f32,
        /// `m_fLastVOffset` (Xbox PDB).
        0x3C m_fLastVOffset: f32,
        /// `m_fLastUTiling` (Xbox PDB).
        0x40 m_fLastUTiling: f32,
        /// `m_fLastVTiling` (Xbox PDB).
        0x44 m_fLastVTiling: f32,
        /// `m_ucUOffsetSize` (Xbox PDB).
        0x48 m_ucUOffsetSize: u8,
        /// `m_ucVOffsetSize` (Xbox PDB).
        0x49 m_ucVOffsetSize: u8,
        /// `m_ucUTilingSize` (Xbox PDB).
        0x4A m_ucUTilingSize: u8,
        /// `m_ucVTilingSize` (Xbox PDB).
        0x4B m_ucVTilingSize: u8,
    }
}

// Typed from 00a44f90
/// `NiUVData::NiUVData`: initializes the `NiObject` base, clears all four key tracks and strides,
/// sets last offsets to `0.0` and last tilings to `1.0`, stores the vtable, and returns `this`.
pub fn construct(e: &mut Engine, this: Ptr<NiUVData>) -> Ptr<NiUVData> {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, this.cast())
    );
    e.set(this, NiUVData::m_fLastUOffset, 0.0);
    e.set(this, NiUVData::m_fLastVOffset, 0.0);
    e.set(this, NiUVData::m_uiNumUOffsetKeys, 0);
    e.set(this, NiUVData::m_pkUOffsetKeys, 0);
    e.set(this, NiUVData::m_fLastUTiling, 1.0);
    e.set(this, NiUVData::m_eUOffsetType, 0);
    e.set(this, NiUVData::m_uiNumVOffsetKeys, 0);
    e.set(this, NiUVData::m_fLastVTiling, 1.0);
    e.set(this, NiUVData::m_pkVOffsetKeys, 0);
    e.set(this, NiUVData::m_eVOffsetType, 0);
    e.set(this, NiUVData::m_uiNumUTilingKeys, 0);
    e.set(this, NiUVData::m_pkUTilingKeys, 0);
    e.set(this, NiUVData::m_eUTilingType, 0);
    e.set(this, NiUVData::m_uiNumVTilingKeys, 0);
    e.set(this, NiUVData::m_pkVTilingKeys, 0);
    e.set(this, NiUVData::m_eVTilingType, 0);
    e.set(this, NiUVData::m_ucUOffsetSize, 0);
    e.set(this, NiUVData::m_ucVOffsetSize, 0);
    e.set(this, NiUVData::m_ucUTilingSize, 0);
    e.set(this, NiUVData::m_ucVTilingSize, 0);
    e.mem.set_u32(this.addr(), NI_UV_DATA_VTABLE);
    this
}

// Typed from 00a44ff0
/// `NiUVData::CreateObject`: allocates `0x4c` bytes and constructs an `NiUVData`, or returns null.
pub fn create_object(e: &mut Engine) -> Ptr<NiUVData> {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, NI_UV_DATA_SIZE)
    );
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00a4_4f90, construct(e, Ptr::new(object)))
}

/// Offsets of key track `channel` in `NiUVData` (0 = U offset, 1 = V offset, 2 = U tiling,
/// 3 = V tiling): `(count, keys, type, size_byte)`.
pub(crate) fn channel_fields(channel: u32) -> (u32, u32, u32, u32) {
    let count = 8 + 0xc * channel;
    (count, count + 4, count + 8, 0x48 + channel)
}

/// Appends `text` to the viewer-string array at `strings` via stack word `slot`, growing the
/// array when `size >= capacity` before storing through `0096ae90`.
pub(crate) fn append_viewer_string_slot(e: &mut Engine, strings: u32, slot: u32, text: u32) {
    e.mem.set_u32(slot, text);
    let size = u32::from(e.mem.u16(strings.wrapping_add(0xa)));
    if size >= u32::from(e.mem.u16(strings.wrapping_add(8))) {
        let step = u32::from(e.mem.u16(strings.wrapping_add(0xe)));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step.wrapping_add(size))
            )
        );
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(e, Ptr::new(strings), size, Ptr::new(slot))
    );
}

fn key_function(e: &Engine, table: u32, kind: u32) -> u32 {
    e.mem.u32(table.wrapping_add(kind.wrapping_mul(4)))
}

fn delete_channel_keys(e: &mut Engine, this: Ptr<NiUVData>, channel: u32) {
    let (_, keys_at, type_at, _) = channel_fields(channel);
    let keys = e.mem.u32(this.addr() + keys_at);
    if keys != 0 {
        let kind = e.mem.u32(this.addr() + type_at);
        let delete = key_function(e, FLOAT_KEY_DELETE, kind);
        e.call(delete, &args![keys]);
    }
}

fn set_channel_keys(
    e: &mut Engine,
    this: Ptr<NiUVData>,
    channel: u32,
    keys: u32,
    count: u32,
    kind: u32,
) {
    delete_channel_keys(e, this, channel);
    let (count_at, keys_at, type_at, size_at) = channel_fields(channel);
    let at = this.addr();
    if keys != 0 && count != 0 {
        e.mem.set_u32(at + count_at, count);
        e.mem.set_u32(at + keys_at, keys);
        e.mem.set_u32(at + type_at, kind);
        let size = e.mem.u8(FLOAT_KEY_SIZE.wrapping_add(kind));
        e.mem.set_u8(at + size_at, size);
    } else {
        e.mem.set_u32(at + count_at, 0);
        e.mem.set_u32(at + keys_at, 0);
        e.mem.set_u32(at + type_at, 0);
        e.mem.set_u8(at + size_at, 0);
    }
}

// Typed from 00a45010
/// `NiUVData::GetRTTI`: returns the address of `NiUVData::ms_RTTI`.
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_UV_DATA_RTTI)
}

// Typed from 00a45020
/// `NiUVData::~NiUVData`: restores the vtable, deletes each populated key track, and tail-calls
/// `NiObject::~NiObject`.
pub fn destruct(e: &mut Engine, this: Ptr<NiUVData>) {
    e.mem.set_u32(this.addr(), NI_UV_DATA_VTABLE);
    for channel in 0..4 {
        delete_channel_keys(e, this, channel);
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, this.cast())
    );
}

// Typed from 00a45090
/// `NiUVData::IsEqual`: compares base object, track counts/types/strides, and every key via its
/// float-key equality callback.
pub fn is_equal(e: &mut Engine, this: Ptr<NiUVData>, other: Ptr<NiUVData>) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d470,
        crate::nimain::object::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    let (a, b) = (this.addr(), other.addr());
    if ![8u32, 0x10, 0x14, 0x1c, 0x20, 0x28, 0x2c, 0x34]
        .iter()
        .all(|&offset| e.mem.u32(a + offset) == e.mem.u32(b + offset))
        || !(0x48..0x4c).all(|offset| e.mem.u8(a + offset) == e.mem.u8(b + offset))
    {
        return false;
    }
    for channel in 0..4 {
        let (count_at, keys_at, type_at, size_at) = channel_fields(channel);
        let equal = key_function(e, FLOAT_KEY_EQUAL, e.mem.u32(a + type_at));
        let mut i = 0u32;
        while i < e.mem.u32(a + count_at) {
            let offset = u32::from(e.mem.u8(a + size_at)).wrapping_mul(i);
            let mine = e.mem.u32(a + keys_at).wrapping_add(offset);
            let theirs = e.mem.u32(b + keys_at).wrapping_add(offset);
            if !e.call(equal, &args![mine, theirs]).bool() {
                return false;
            }
            i += 1;
        }
    }
    true
}

// Typed from 00a45200
/// `NiUVData::_scalar_deleting_destructor_`: destroys `this` and frees `0x4c` bytes if bit 0 of
/// `flags` is set.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiUVData>,
    flags: u32,
) -> Ptr<NiUVData> {
    typed_call!(FAMILY, 0x00a4_5020, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, this.addr(), NI_UV_DATA_SIZE)
        );
    }
    this
}

// Typed from 00a45220
/// `NiUVData::ReplaceUOffsetAnim`: replaces the U offset key track.
pub fn set_u_offset_keys(e: &mut Engine, this: Ptr<NiUVData>, keys: u32, count: u32, kind: u32) {
    set_channel_keys(e, this, 0, keys, count, kind);
}

// Typed from 00a45280
/// `NiUVData::ReplaceVOffsetAnim`: replaces the V offset key track.
pub fn set_v_offset_keys(e: &mut Engine, this: Ptr<NiUVData>, keys: u32, count: u32, kind: u32) {
    set_channel_keys(e, this, 1, keys, count, kind);
}

// Typed from 00a452e0
/// `NiUVData::ReplaceUTilingAnim`: replaces the U tiling key track.
pub fn set_u_tiling_keys(e: &mut Engine, this: Ptr<NiUVData>, keys: u32, count: u32, kind: u32) {
    set_channel_keys(e, this, 2, keys, count, kind);
}

// Typed from 00a45340
/// `NiUVData::ReplaceVTilingAnim`: replaces the V tiling key track.
pub fn set_v_tiling_keys(e: &mut Engine, this: Ptr<NiUVData>, keys: u32, count: u32, kind: u32) {
    set_channel_keys(e, this, 3, keys, count, kind);
}

// Typed from 00a453a0
/// `NiUVData::LoadBinary`: loads base `NiObject`, then each of the four UV float-key tracks in
/// order (count, and when non-zero: type, create, fill, replace).
pub fn load_binary(e: &mut Engine, this: Ptr<NiUVData>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, this.cast(), stream)
    );
    e.with_stack(0xc, |e, words| {
        let lower = words.addr();
        let upper = lower + 4;
        let argument = lower + 8;
        for channel in 0..4u32 {
            let (count_word, type_word) = if channel == 0 {
                (lower, upper)
            } else {
                (upper, lower)
            };
            stream_read(e, stream, argument, 4, count_word);
            if e.mem.u32(argument) == 0 {
                continue;
            }
            stream_read(e, stream, type_word, 4, count_word);
            let kind = e.mem.u32(type_word);
            let (_, _, _, size_at) = channel_fields(channel);
            let size = e.mem.u8(FLOAT_KEY_SIZE.wrapping_add(kind));
            e.mem.set_u8(this.addr() + size_at, size);
            let create = key_function(e, FLOAT_KEY_CREATE, kind);
            let count = e.mem.u32(argument);
            let keys = e.call(create, &args![stream, count]).u32();
            let size = u32::from(e.mem.u8(this.addr() + size_at));
            let fill = key_function(e, FLOAT_KEY_FILL, kind);
            let count = e.mem.u32(argument);
            if channel != 3 {
                e.mem.set_u32(upper, keys);
            }
            e.call(fill, &args![keys, count, size]);
            let count = e.mem.u32(argument);
            match channel {
                0 => typed_call!(
                    FAMILY,
                    0x00a4_5220,
                    set_u_offset_keys(e, this, keys, count, kind)
                ),
                1 => typed_call!(
                    FAMILY,
                    0x00a4_5280,
                    set_v_offset_keys(e, this, keys, count, kind)
                ),
                2 => typed_call!(
                    FAMILY,
                    0x00a4_52e0,
                    set_u_tiling_keys(e, this, keys, count, kind)
                ),
                _ => typed_call!(
                    FAMILY,
                    0x00a4_5340,
                    set_v_tiling_keys(e, this, keys, count, kind)
                ),
            }
        }
    });
}

// Typed from 00a45610
/// `NiUVData::SaveBinary`: runs the base no-op save, then writes each track's count and (when
/// non-zero) type and serialized keys.
pub fn save_binary(e: &mut Engine, this: Ptr<NiUVData>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    e.with_stack(4, |e, word| {
        let at = this.addr();
        for channel in 0..4 {
            let (count_at, keys_at, type_at, _) = channel_fields(channel);
            stream_write(e, stream, at + count_at, 4, word.addr());
            if e.mem.u32(at + count_at) == 0 {
                continue;
            }
            stream_write(e, stream, at + type_at, 4, word.addr());
            let count = e.mem.u32(at + count_at);
            let keys = e.mem.u32(at + keys_at);
            let save = key_function(e, FLOAT_KEY_SAVE, e.mem.u32(at + type_at));
            e.call(save, &args![stream, keys, count]);
        }
    });
}

// Typed from 00a457d0
/// `NiUVData::GetViewerStrings`: appends base viewer strings, the class name, and the four UV key
/// counts (U offset, U tiling, V offset, V tiling).
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiUVData>, strings: u32) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d6e0,
        crate::nimain::object::get_viewer_strings(e, this.cast(), Ptr::new(strings))
    );
    e.with_stack(4, |e, slot| {
        let class_name = e.mem.u32(NI_UV_DATA_RTTI);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
        append_viewer_string_slot(e, strings, slot.addr(), text);
        for (name, count) in [
            (NAME_U_OFFSET_KEYS, NiUVData::m_uiNumUOffsetKeys),
            (NAME_U_TILING_KEYS, NiUVData::m_uiNumUTilingKeys),
            (NAME_V_OFFSET_KEYS, NiUVData::m_uiNumVOffsetKeys),
            (NAME_V_TILING_KEYS, NiUVData::m_uiNumVTilingKeys),
        ] {
            let value = e.get(this, count);
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d510, crate::nimain::viewer_strings::u32_value(e, crate::word_as(name), crate::word_as(value)); registers name, value).u32();
            append_viewer_string_slot(e, strings, slot.addr(), text);
        }
    });
}
