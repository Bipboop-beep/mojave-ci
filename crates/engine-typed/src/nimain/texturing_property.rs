//! `NiTexturingProperty`: RTTI, SDM lifecycle, constructors, destructors, cloning, map
//! helpers, binary stream IO, equality and viewer strings (`gamebryo-036`, 42 functions).

use super::helpers::{
    add_ref, append_slot_viewer_text, assign_ref_counted, format_viewer_string, low_u16, low_u8,
    name_release, ni_alloc, ni_free, ni_new, ni_sized_delete, release_and_clear, release_ref,
    store_viewer_string_inline, stream_io_one, viewer_class_name, viewer_f32_bits, viewer_i32_word,
    viewer_ptr, viewer_u32, NI_SPRINTF,
};
use super::palette::{memory_allocate, memory_deallocate};
use super::{object, object_net, old_screen_space, property, source_texture};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTexturingProperty` RTTI, default singleton slot, vtables, size and field offsets.
const TEXTURING_PROPERTY_RTTI: u32 = 0x011f_49a4;
const DEFAULT_PROPERTY_SLOT: u32 = 0x011f_49ac;
const TEXTURING_PROPERTY_VTABLE: u32 = 0x0109_c514;
const TEXTURING_PROPERTY_SIZE: u32 = 0x30;
const MAP_ARRAY_BASE_VTABLE: u32 = 0x0109_c394;
const MAP_ARRAY_VTABLE: u32 = 0x0109_c5ac;
const SHADER_MAP_ARRAY_BASE_VTABLE: u32 = 0x0109_c39c;
const SHADER_MAP_ARRAY_VTABLE: u32 = 0x0109_c5b4;
const MAP_VTABLE: u32 = 0x0109_c4c4;
const SLOT_5_MAP_VTABLE: u32 = 0x0109_c4d8;
const SHADER_MAP_VTABLE: u32 = 0x0109_c4ec;
const SLOT_7_MAP_VTABLE: u32 = 0x0109_c500;

const FIELD_CONTROLLERS: u32 = 0x0c;
const FIELD_FLAGS: u32 = 0x18;
const FIELD_MAPS: u32 = 0x1c;
const FIELD_MAP_ELEMENTS: u32 = 0x20;
const FIELD_MAP_CAPACITY: u32 = 0x24;
const FIELD_MAP_COUNT: u32 = 0x26;
const FIELD_SHADER_MAPS: u32 = 0x2c;

const MAP_FIELD_FLAGS: u32 = 0x04;
const MAP_FIELD_TEXTURE: u32 = 0x08;
const MAP_FIELD_TRANSFORM: u32 = 0x0c;
const MAP_FIELD_EXTRA: u32 = 0x10;

const MAP_SIZE: u32 = 0x10;
const SHADER_MAP_SIZE: u32 = 0x14;
const PARALLAX_MAP_SIZE: u32 = 0x14;
const BUMP_MAP_SIZE: u32 = 0x28;
const TEXTURE_TRANSFORM_SIZE: u32 = 0x48;
const DEFAULT_MAP_SLOTS: u32 = 9;
const DEFAULT_MAP_FLAGS: u16 = 0x3100;

/// Global transform defaults (`011f4980` zero point, `01016248` 0.5f centre).
const ZERO_POINT_2: u32 = 0x011f_4980;
const TRANSFORM_CENTRE: u32 = 0x0101_6248;

/// Static fixed-string globals and `.rdata` literals for the 10 texture map slot names.
const TEXTURE_SLOT_NAMES: [(u32, u32); 10] = [
    (0x011f_49b0, 0x0108_03dc),
    (0x011f_49b4, 0x0103_c800),
    (0x011f_49b8, 0x0109_c5e4),
    (0x011f_49bc, 0x0109_c5dc),
    (0x011f_49c0, 0x0109_c5d4),
    (0x011f_49c4, 0x0109_c5cc),
    (0x011f_49c8, 0x0101_c29c),
    (0x011f_49cc, 0x0109_c5c0),
    (0x011f_49d0, 0x0101_e47c),
    (0x011f_49d4, 0x0109_c5b8),
];

/// Non-native `NiFixedString` and `NiStream` callees.
const GET_FIXED_STRING: u32 = 0x00a5_b690;

/// `NiStream` version offset and thresholds.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_3_3_0_13: u32 = 0x0303_000d;
const VERSION_4_1_0_0: u32 = 0x0401_0000;
const VERSION_4_1_0_16: u32 = 0x0401_0010;
const VERSION_5_0_0_17: u32 = 0x0500_0011;
const VERSION_10_0_1_10: u32 = 0x0a00_010a;
const VERSION_10_3_0_4: u32 = 0x0a03_0004;
const VERSION_20_1_0_2: u32 = 0x1401_0002;
const VERSION_20_2_0_5: u32 = 0x1402_0005;

/// Virtual table slots.
const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_MAP_LOAD_BINARY: u32 = 0x04;
const SLOT_MAP_SAVE_BINARY: u32 = 0x08;
const SLOT_STREAM_SAVE_LINK_ID: u32 = 0x30;
const SLOT_TEXTURE_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_TEXTURE_IS_EQUAL: u32 = 0x5c;

/// Viewer-string format tables and labels.
const CLAMP_FORMATS: [u32; 4] = [0x0109_c3dc, 0x0109_c3c8, 0x0109_c3b4, 0x0109_c3a0];
const FILTER_FORMATS: [u32; 8] = [
    0x0109_c4ac,
    0x0109_c498,
    0x0109_c484,
    0x0109_c464,
    0x0109_c448,
    0x0109_c428,
    0x0109_c414,
    0x0109_c3f4,
];
const FORMAT_UNKNOWN: u32 = 0x0109_b2ec;
const TEXT_APPLY_MODE: u32 = 0x0109_c794;
const TEXT_MAP_NAMES: [u32; 8] = [
    0x0109_c77c,
    0x0109_c764,
    0x0109_c74c,
    0x0109_c734,
    0x0109_c71c,
    0x0109_c704,
    0x0109_c68c,
    0x0109_c670,
];
const TEXT_BUMP_FLOATS: [u32; 6] = [
    0x0109_c6f4,
    0x0109_c6e4,
    0x0109_c6d4,
    0x0109_c6c4,
    0x0109_c6b4,
    0x0109_c6a4,
];
const TEXT_PARALLAX_OFFSET: u32 = 0x0109_c65c;
const TEXT_DECAL_MAP: u32 = 0x0109_c640;
const TEXT_TEXTURE: u32 = 0x0109_c630;
const TEXT_CLAMP_MODE: u32 = 0x0109_c624;
const TEXT_FILTER_MODE: u32 = 0x0109_c618;
const TEXT_COORD_INDEX: u32 = 0x0109_c600;
const TEXT_SHADER_MAP: u32 = 0x0109_c5f4;
const TEXT_ID: u32 = 0x0109_c5ec;

fn array_set_element(e: &mut Engine, array: Ptr, index: u32, slot: Ptr) {
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(e, array, index, slot)
    );
}

fn array_set_size(e: &mut Engine, array: Ptr, new_size: u32) {
    typed_call!(
        super::FAMILY,
        0x00a9_0180,
        old_screen_space::element_array_set_size(e, array, new_size)
    );
}

fn array_reserve(e: &mut Engine, array: u32, index: u32) {
    if index >= u32::from(e.mem.u16(array + 8)) {
        let step = u32::from(e.mem.u16(array + 0x0e));
        array_set_size(e, Ptr::new(array), step.wrapping_add(index));
    }
}

fn array_set_counted(e: &mut Engine, array: u32, index: u32, value: u32) {
    let size = u32::from(e.mem.u16(array + 0x0a));
    let used = e.mem.u16(array + 0x0c);
    if index >= size {
        e.mem.set_u16(array + 0x0a, low_u16(index.wrapping_add(1)));
        if value != 0 {
            e.mem.set_u16(array + 0x0c, used.wrapping_add(1));
        }
    } else {
        let current = e.mem.u32(e.mem.u32(array + 4) + 4 * index);
        if value != 0 {
            if current == 0 {
                e.mem.set_u16(array + 0x0c, used.wrapping_add(1));
            }
        } else if current != 0 {
            e.mem.set_u16(array + 0x0c, used.wrapping_add(0xffff));
        }
    }
    let base = e.mem.u32(array + 4);
    e.mem.set_u32(base + 4 * index, value);
}

fn count_one_more_map(e: &mut Engine, this: u32) {
    let flags = u32::from(e.mem.u16(this + FIELD_FLAGS));
    let count = ((flags >> 4) & 0xff) + 1;
    e.mem
        .set_u16(this + FIELD_FLAGS, low_u16((count << 4) | (flags & 0xf00f)));
}

fn count_one_less_map(e: &mut Engine, this: u32) {
    let flags = u32::from(e.mem.u16(this + FIELD_FLAGS));
    let count = ((flags >> 4) & 0xff).wrapping_sub(1);
    e.mem
        .set_u16(this + FIELD_FLAGS, low_u16((count << 4) | (flags & 0xf00f)));
}

fn init_property_maps_base(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, TEXTURING_PROPERTY_VTABLE);
    let part = object + FIELD_MAPS;
    e.mem.set_u16(object + FIELD_FLAGS, 0);
    e.mem.set_u16(part + 8, 9);
    e.mem.set_u32(part, MAP_ARRAY_BASE_VTABLE);
    e.mem.set_u16(part + 0x0e, 1);
    e.mem.set_u16(part + 0x0a, 0);
    e.mem.set_u16(part + 0x0c, 0);
    let buffer = ni_alloc(e, DEFAULT_MAP_SLOTS * 4);
    e.mem.set_u32(part + 4, buffer);
    e.mem.set_u32(part, MAP_ARRAY_VTABLE);
    e.mem.set_u32(object + FIELD_SHADER_MAPS, 0);
    part
}

fn finish_property_flags(e: &mut Engine, object: u32) {
    let count = u32::from(e.mem.u16(object + FIELD_MAP_COUNT));
    let masked = e.mem.u16(object + FIELD_FLAGS) & 0xf00f;
    e.mem.set_u16(object + FIELD_FLAGS, masked);
    let mut flags = e.mem.u16(object + FIELD_FLAGS);
    let mut found = false;
    if count > 1 {
        let mut slot = e.mem.u32(object + FIELD_MAP_ELEMENTS).wrapping_add(4);
        let mut index = 1u32;
        loop {
            if e.mem.u32(slot) != 0 {
                found = true;
                break;
            }
            index += 1;
            slot = slot.wrapping_add(4);
            if index >= count {
                break;
            }
        }
    }
    if found {
        flags |= 1;
    } else {
        flags &= 0xfffe;
    }
    let word = (flags & 0xfff5) | 4;
    e.mem.set_u16(object + FIELD_FLAGS, flags);
    e.mem.set_u16(object + FIELD_FLAGS, word);
}

fn delete_map_array(e: &mut Engine, this: Ptr, flags: u32, vtable: u32) -> Ptr {
    let elements = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(this.addr(), vtable);
    ni_free(e, elements);
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

fn map_strings(
    e: &mut Engine,
    map: u32,
    buffer: u32,
    append_text: &mut dyn FnMut(&mut Engine, u32),
) {
    e.call(NI_SPRINTF, &args![buffer, 0x40u32, TEXT_TEXTURE]);
    let texture = e.mem.u32(map + MAP_FIELD_TEXTURE);
    let text = viewer_ptr(e, buffer, texture);
    append_text(e, text);
    e.call(NI_SPRINTF, &args![buffer, 0x40u32, TEXT_CLAMP_MODE]);
    let clamp = (u32::from(e.mem.u16(map + MAP_FIELD_FLAGS)) >> 12) & 3;
    let text = typed_call!(
        super::FAMILY,
        0x00a6_9b90,
        viewer_string_clamp_mode(e, buffer, clamp)
    );
    append_text(e, text);
    e.call(NI_SPRINTF, &args![buffer, 0x40u32, TEXT_FILTER_MODE]);
    let filter = u32::from(e.mem.u8(map + MAP_FIELD_FLAGS + 1)) & 0x0f;
    let text = typed_call!(
        super::FAMILY,
        0x00a6_9c50,
        viewer_string_filter_mode(e, buffer, filter)
    );
    append_text(e, text);
    e.call(NI_SPRINTF, &args![buffer, 0x40u32, TEXT_COORD_INDEX]);
    let coordinates = u32::from(e.mem.u16(map + MAP_FIELD_FLAGS)) & 0xff;
    let text = viewer_u32(e, buffer, coordinates);
    append_text(e, text);
}

// Typed from 00a69b00
pub fn texture_transform_default(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    let x = e.mem.u32(ZERO_POINT_2);
    e.mem.set_u32(at, x);
    let y = e.mem.u32(ZERO_POINT_2 + 4);
    e.mem.set_u32(at + 8, x87_store32(0.0));
    e.mem.set_u32(at + 4, y);
    e.mem.set_u32(at + 0x0c, x87_store32(1.0));
    e.mem.set_u32(at + 0x10, x87_store32(1.0));
    let centre = x87_quiet_bits(e.mem.u32(TRANSFORM_CENTRE));
    e.mem.set_u32(at + 0x14, centre);
    e.mem.set_u32(at + 0x18, centre);
    e.mem.set_u8(at + 0x1c, 1);
    e.mem.set_u32(at + 0x44, 2);
    this
}

// Typed from 00a69b40
pub fn update_multitexture_flag(e: &mut Engine, this: Ptr, map: u32) {
    let at = this.addr();
    let mut any = map != 0;
    if !any {
        let count = u32::from(e.mem.u16(at + FIELD_MAP_COUNT));
        let elements = e.mem.u32(at + FIELD_MAP_ELEMENTS);
        any = (1..count).any(|i| e.mem.u32(elements + 4 * i) != 0);
    }
    let flags = e.mem.u16(at + FIELD_FLAGS);
    e.mem.set_u16(
        at + FIELD_FLAGS,
        if any { flags | 1 } else { flags & 0xfffe },
    );
}

// Typed from 00a69b90
pub fn viewer_string_clamp_mode(e: &mut Engine, name: u32, mode: u32) -> u32 {
    let format = CLAMP_FORMATS
        .get(usize::try_from(mode).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or(FORMAT_UNKNOWN);
    format_viewer_string(e, Ptr::new(name), 0x14, Some(format)).addr()
}

// Typed from 00a69c50
pub fn viewer_string_filter_mode(e: &mut Engine, name: u32, mode: u32) -> u32 {
    let format = FILTER_FORMATS
        .get(usize::try_from(mode).unwrap_or(usize::MAX))
        .copied()
        .unwrap_or(FORMAT_UNKNOWN);
    format_viewer_string(e, Ptr::new(name), 0x1e, Some(format)).addr()
}

// Typed from 00a69d80
pub fn find_map_index_from_name(e: &mut Engine, text: u32, index: u32) -> bool {
    for (i, (slot, _)) in TEXTURE_SLOT_NAMES.iter().enumerate() {
        let wanted = e.mem.u32(text);
        let known = e.mem.u32(*slot);
        let found = known == wanted
            || (wanted != 0
                && known != 0
                && typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, known, wanted)
                ) == 0);
        if found {
            e.mem.set_u32(index, u32::try_from(i).unwrap_or(0));
            return true;
        }
    }
    false
}

// Typed from 00a69dd0
pub fn map_construct_default(e: &mut Engine, this: Ptr) -> Ptr {
    let map = this.addr();
    e.mem.set_u16(map + MAP_FIELD_FLAGS, 0);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map + MAP_FIELD_TEXTURE, 0);
    let flags = e.mem.u16(map + MAP_FIELD_FLAGS);
    e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
    e.mem
        .set_u16(map + MAP_FIELD_FLAGS, (flags & 0xf100) | DEFAULT_MAP_FLAGS);
    this
}

// Typed from 00a69e00
pub fn map_construct(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    clamp: u32,
    filter: u32,
    uv_set: u32,
    transform: u32,
) -> Ptr {
    let map = this.addr();
    e.mem.set_u16(map + MAP_FIELD_FLAGS, 0);
    e.mem.set_u32(map, MAP_VTABLE);
    e.mem.set_u32(map + MAP_FIELD_TEXTURE, texture);
    if texture != 0 {
        add_ref(e, texture);
    }
    let high = ((filter << 4) | uv_set) << 8;
    let old = e.mem.u16(map + MAP_FIELD_FLAGS);
    e.mem.set_u32(map + MAP_FIELD_TRANSFORM, transform);
    let flags = ((low_u16(high) | (old & 0xc0ff)) & 0xff00) | low_u16(clamp);
    e.mem.set_u16(map + MAP_FIELD_FLAGS, flags);
    this
}

// Typed from 00a69e60
pub fn map_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (map, theirs) = (this.addr(), other.addr());
    let texture = e.mem.u32(map + MAP_FIELD_TEXTURE);
    if texture == 0 {
        if e.mem.u32(theirs + MAP_FIELD_TEXTURE) != 0 {
            return false;
        }
    } else {
        let other_texture = e.mem.u32(theirs + MAP_FIELD_TEXTURE);
        if !e
            .vcall(texture, SLOT_TEXTURE_IS_EQUAL, &args![other_texture])
            .bool()
        {
            return false;
        }
    }
    if e.mem.u16(map + MAP_FIELD_FLAGS) != e.mem.u16(theirs + MAP_FIELD_FLAGS) {
        return false;
    }
    let transform = e.mem.u32(map + MAP_FIELD_TRANSFORM);
    let other_transform = e.mem.u32(theirs + MAP_FIELD_TRANSFORM);
    if transform == 0 || other_transform == 0 {
        return transform == 0 && other_transform == 0;
    }
    let diff = typed_call!(
        crate::geometry::FAMILY,
        0x00a8_8c60,
        crate::geometry::nimain_transform::transform_differs(
            e,
            Ptr::new(transform),
            Ptr::new(other_transform)
        )
    );
    low_u8(diff) == 0
}

// Typed from 00a69ed0
pub fn bump_map_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a6_9e60, map_is_equal(e, this, other)) {
        return false;
    }
    (0..6).all(|i| {
        let offset = MAP_FIELD_EXTRA + 4 * i;
        let mine = x87_load32(e.mem.u32(this.addr() + offset));
        let theirs = x87_load32(e.mem.u32(other.addr() + offset));
        mine == theirs
    })
}

// Typed from 00a69f50
pub fn shader_map_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a6_9e60, map_is_equal(e, this, other)) {
        return false;
    }
    e.mem.u32(this.addr() + MAP_FIELD_EXTRA) == e.mem.u32(other.addr() + MAP_FIELD_EXTRA)
}

// Typed from 00a69f80
pub fn parallax_map_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(super::FAMILY, 0x00a6_9e60, map_is_equal(e, this, other))
        && x87_load32(e.mem.u32(this.addr() + MAP_FIELD_EXTRA))
            == x87_load32(e.mem.u32(other.addr() + MAP_FIELD_EXTRA))
}

// Typed from 00a69fb0
pub fn bump_map_construct_default(e: &mut Engine, this: Ptr) -> Ptr {
    let map = this.addr();
    e.mem.set_u16(map + MAP_FIELD_FLAGS, 0);
    e.mem.set_u32(map + MAP_FIELD_TEXTURE, 0);
    e.mem.set_u32(map + 0x10, x87_store32(1.0));
    let zero = x87_store32(0.0);
    let flags = e.mem.u16(map + MAP_FIELD_FLAGS);
    e.mem.set_u32(map + 0x14, zero);
    e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
    let half = x87_quiet_bits(e.mem.u32(TRANSFORM_CENTRE));
    e.mem.set_u32(map + 0x18, half);
    e.mem.set_u32(map + 0x24, half);
    e.mem
        .set_u16(map + MAP_FIELD_FLAGS, (flags & 0xf100) | DEFAULT_MAP_FLAGS);
    e.mem.set_u32(map + 0x1c, zero);
    e.mem.set_u32(map, SLOT_5_MAP_VTABLE);
    e.mem.set_u32(map + 0x20, zero);
    this
}

// Typed from 00a6a000
pub fn property_type(_e: &mut Engine, _this: Ptr) -> u32 {
    3
}

// Typed from 00a6a010
pub fn parallax_map_construct_default(e: &mut Engine, this: Ptr) -> Ptr {
    let map = this.addr();
    let half = x87_quiet_bits(e.mem.u32(TRANSFORM_CENTRE));
    e.mem.set_u16(map + MAP_FIELD_FLAGS, 0);
    e.mem.set_u32(map + MAP_FIELD_TEXTURE, 0);
    e.mem.set_u32(map + 0x10, half);
    let flags = e.mem.u16(map + MAP_FIELD_FLAGS);
    e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
    e.mem
        .set_u16(map + MAP_FIELD_FLAGS, (flags & 0xf100) | DEFAULT_MAP_FLAGS);
    e.mem.set_u32(map, SLOT_7_MAP_VTABLE);
    this
}

// Typed from 00a6a050
pub fn map_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map_array(e, this, flags, MAP_ARRAY_BASE_VTABLE)
}

// Typed from 00a6a080
pub fn shader_map_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    delete_map_array(e, this, flags, SHADER_MAP_ARRAY_BASE_VTABLE)
}

// Typed from 00a6a0b0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, TEXTURING_PROPERTY_VTABLE);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(at + FIELD_MAP_COUNT)) {
        let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * index);
        if map != 0 {
            e.vcall(map, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        }
        index += 1;
    }
    if e.mem.u32(at + FIELD_SHADER_MAPS) != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(e.mem.u32(at + FIELD_SHADER_MAPS) + 0x0a)) {
            let base = e.mem.u32(e.mem.u32(at + FIELD_SHADER_MAPS) + 4);
            let map = e.mem.u32(base + 4 * index);
            if map != 0 {
                e.vcall(map, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            }
            index += 1;
        }
        let array = e.mem.u32(at + FIELD_SHADER_MAPS);
        if array != 0 {
            e.vcall(array, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        }
    }
    let elements = e.mem.u32(at + FIELD_MAP_ELEMENTS);
    e.mem.set_u32(at + FIELD_MAPS, MAP_ARRAY_BASE_VTABLE);
    ni_free(e, elements);
    typed_call!(
        super::FAMILY,
        0x00a5_c240,
        object_net::destruct(e, Ptr::new(at))
    );
}

// Typed from 00a6a140
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(TEXTURING_PROPERTY_RTTI)
}

// Typed from 00a6a150
pub fn set_decal_map(e: &mut Engine, this: Ptr, index: u32, map: u32) {
    let at = this.addr();
    let slot_index = index.wrapping_add(8);
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), map);
        let maps = at + FIELD_MAPS;
        if slot_index < u32::from(e.mem.u16(at + FIELD_MAP_COUNT)) {
            let old = e
                .mem
                .u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * slot_index);
            if map != 0 {
                if old == 0 {
                    count_one_more_map(e, at);
                }
            } else if old != 0 {
                count_one_less_map(e, at);
            }
            array_set_element(e, Ptr::new(maps), slot_index, argument);
            if old != 0 {
                e.vcall(old, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            }
            typed_call!(
                super::FAMILY,
                0x00a6_9b40,
                update_multitexture_flag(e, this, map)
            );
            return;
        }
        if slot_index >= u32::from(e.mem.u16(at + FIELD_MAP_CAPACITY)) {
            let grow = u32::from(e.mem.u16(maps + 0x0e));
            array_set_size(e, Ptr::new(maps), grow.wrapping_add(slot_index));
        }
        array_set_element(e, Ptr::new(maps), slot_index, argument);
        let map = e.mem.u32(argument.addr());
        if map != 0 {
            count_one_more_map(e, at);
        }
        typed_call!(
            super::FAMILY,
            0x00a6_9b40,
            update_multitexture_flag(e, this, map)
        );
    });
}

// Typed from 00a6a240
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    let at = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7360,
        crate::animation::forwarding::ni_sequence_stream_helper_link_object(e, this, stream)
    );
    let links = typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    );
    let masked = e.mem.u16(at + FIELD_FLAGS) & 0xf00f;
    e.mem.set_u16(at + FIELD_FLAGS, masked);
    for index in 0..links {
        if typed_call!(
            super::FAMILY,
            0x00a6_3460,
            super::stream::get_number_of_link_ids(e, stream.cast())
        ) == 0
        {
            continue;
        }
        let slot = e.mem.u32(at + FIELD_MAP_ELEMENTS).wrapping_add(4 * index);
        let object = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        let map = e.mem.u32(slot);
        assign_ref_counted(e, map + MAP_FIELD_TEXTURE, object);
        if index >= 8 {
            count_one_more_map(e, at);
        }
    }
    if e.mem.u32(stream.addr() + STREAM_VERSION) < VERSION_20_2_0_5 {
        e.with_stack(0x0c, |e, frame| {
            let (sixth, seventh, cleared) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
            let size = e.mem.u16(at + FIELD_MAP_COUNT);
            e.mem.set_u32(sixth, 0);
            e.mem.set_u32(seventh, 0);
            if size > 6 {
                let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 0x18);
                e.mem.set_u32(sixth, map);
            }
            if size > 7 {
                let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 0x1c);
                e.mem.set_u32(seventh, map);
            }
            let (has_sixth, has_seventh) = (e.mem.u32(sixth) != 0, e.mem.u32(seventh) != 0);
            if !has_sixth && !has_seventh {
                return;
            }
            let present = u32::from(has_sixth) + u32::from(has_seventh);
            let array = at + FIELD_MAPS;
            if e.mem.u16(at + FIELD_FLAGS) & 0x0ff0 != 0 && present != 0 {
                let mut from = u32::from(size).wrapping_sub(1);
                if from >= 8 {
                    let mut to = from.wrapping_add(present);
                    loop {
                        let element = e.mem.u32(at + FIELD_MAP_ELEMENTS).wrapping_add(4 * from);
                        array_reserve(e, array, to);
                        array_set_element(e, Ptr::new(array), to, Ptr::new(element));
                        from = from.wrapping_sub(1);
                        to = to.wrapping_sub(1);
                        if from < 8 {
                            break;
                        }
                    }
                }
            }
            if has_sixth {
                array_reserve(e, array, 8);
                array_set_element(e, Ptr::new(array), 8, Ptr::new(sixth));
                e.mem.set_u32(cleared, 0);
                array_set_element(e, Ptr::new(array), 6, Ptr::new(cleared));
                count_one_more_map(e, at);
            } else {
                e.mem.set_u32(cleared, 0);
                array_set_element(e, Ptr::new(array), 8, Ptr::new(cleared));
            }
            if has_seventh {
                array_reserve(e, array, 9);
                array_set_element(e, Ptr::new(array), 9, Ptr::new(seventh));
                e.mem.set_u32(cleared, 0);
                array_set_element(e, Ptr::new(array), 7, Ptr::new(cleared));
                count_one_more_map(e, at);
            } else if present == 2 {
                e.mem.set_u32(cleared, 0);
                array_set_element(e, Ptr::new(array), 9, Ptr::new(cleared));
            }
        });
    }
    if e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_5_0_0_17 {
        let links = typed_call!(
            super::FAMILY,
            0x00a6_3460,
            super::stream::get_number_of_link_ids(e, stream.cast())
        );
        for index in 0..links {
            if typed_call!(
                super::FAMILY,
                0x00a6_3460,
                super::stream::get_number_of_link_ids(e, stream.cast())
            ) == 0
            {
                continue;
            }
            let base = e.mem.u32(e.mem.u32(at + FIELD_SHADER_MAPS) + 4);
            let slot = base.wrapping_add(4 * index);
            let object = typed_call!(
                super::FAMILY,
                0x00a6_3430,
                super::stream::get_object_from_link_id(e, stream.cast())
            );
            let map = e.mem.u32(slot);
            assign_ref_counted(e, map + MAP_FIELD_TEXTURE, object);
        }
    }
}

// Typed from 00a6a560
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2130,
        crate::animation::forwarding::ni_sequence_stream_helper_register_streamables(
            e, this, stream
        )
    ) {
        return false;
    }
    let at = this.addr();
    let register = |e: &mut Engine, map: u32| {
        if map != 0 {
            let texture = e.mem.u32(map + MAP_FIELD_TEXTURE);
            if texture != 0 {
                e.vcall(texture, SLOT_TEXTURE_REGISTER_STREAMABLES, &args![stream]);
            }
        }
    };
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(at + FIELD_MAP_COUNT)) {
        let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * i);
        register(e, map);
        i += 1;
    }
    if e.mem.u32(at + FIELD_SHADER_MAPS) != 0 {
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(e.mem.u32(at + FIELD_SHADER_MAPS) + 0x0a)) {
            let map = e
                .mem
                .u32(e.mem.u32(e.mem.u32(at + FIELD_SHADER_MAPS) + 4) + 4 * i);
            register(e, map);
            i += 1;
        }
    }
    true
}

// Typed from 00a6a5f0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    let (mine, theirs) = (this.addr(), other.addr());
    if e.mem.u16(mine + FIELD_FLAGS) != e.mem.u16(theirs + FIELD_FLAGS) {
        return false;
    }
    let count = u32::from(e.mem.u16(mine + FIELD_MAP_COUNT));
    if count != u32::from(e.mem.u16(theirs + FIELD_MAP_COUNT)) {
        return false;
    }
    for i in 0..count {
        let a = e.mem.u32(e.mem.u32(mine + FIELD_MAP_ELEMENTS) + 4 * i);
        let b = e.mem.u32(e.mem.u32(theirs + FIELD_MAP_ELEMENTS) + 4 * i);
        if a == 0 {
            if b != 0 {
                return false;
            }
            continue;
        }
        if b == 0 {
            return false;
        }
        let equal = match i {
            5 => typed_call!(
                super::FAMILY,
                0x00a6_9ed0,
                bump_map_is_equal(e, Ptr::new(a), Ptr::new(b))
            ),
            7 => typed_call!(
                super::FAMILY,
                0x00a6_9f80,
                parallax_map_is_equal(e, Ptr::new(a), Ptr::new(b))
            ),
            _ => typed_call!(
                super::FAMILY,
                0x00a6_9e60,
                map_is_equal(e, Ptr::new(a), Ptr::new(b))
            ),
        };
        if !equal {
            return false;
        }
    }
    let shader = e.mem.u32(mine + FIELD_SHADER_MAPS);
    if shader == 0 {
        return e.mem.u32(theirs + FIELD_SHADER_MAPS) == 0;
    }
    let other_shader = e.mem.u32(theirs + FIELD_SHADER_MAPS);
    if other_shader == 0 {
        return false;
    }
    let count = u32::from(e.mem.u16(shader + 0x0a));
    if count != u32::from(e.mem.u16(other_shader + 0x0a)) {
        return false;
    }
    for i in 0..count {
        let a = e
            .mem
            .u32(e.mem.u32(e.mem.u32(mine + FIELD_SHADER_MAPS) + 4) + 4 * i);
        let b = e
            .mem
            .u32(e.mem.u32(e.mem.u32(theirs + FIELD_SHADER_MAPS) + 4) + 4 * i);
        if a == 0 {
            if b != 0 {
                return false;
            }
            continue;
        }
        if b == 0
            || !typed_call!(
                super::FAMILY,
                0x00a6_9f50,
                shader_map_is_equal(e, Ptr::new(a), Ptr::new(b))
            )
        {
            return false;
        }
    }
    true
}

// Typed from 00a6a6f0
pub fn sdm_shutdown(e: &mut Engine) {
    release_and_clear(e, DEFAULT_PROPERTY_SLOT);
    for (slot, _) in TEXTURE_SLOT_NAMES {
        let old = e.mem.u32(slot);
        if old != 0 {
            let handle = e.call(GET_FIXED_STRING, &args![0u32]).u32();
            e.mem.set_u32(slot, handle);
            name_release(e, old);
        }
    }
}

// Typed from 00a6a8b0
pub fn map_copy_construct(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    let (map, source) = (this.addr(), other.addr());
    e.mem.set_u32(map, MAP_VTABLE);
    let flags = e.mem.u16(source + MAP_FIELD_FLAGS);
    e.mem.set_u16(map + MAP_FIELD_FLAGS, flags);
    let texture = e.mem.u32(source + MAP_FIELD_TEXTURE);
    e.mem.set_u32(map + MAP_FIELD_TEXTURE, texture);
    if texture != 0 {
        add_ref(e, texture);
    }
    if e.mem.u32(source + MAP_FIELD_TRANSFORM) == 0 {
        e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
        return this;
    }
    let block = memory_allocate(e, TEXTURE_TRANSFORM_SIZE);
    if block == 0 {
        e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
        return this;
    }
    let transform = e.mem.u32(source + MAP_FIELD_TRANSFORM);
    let made = e.with_stack(0x18, |e, locals| {
        let (centre, scale, translate) = (locals.addr(), locals.addr() + 8, locals.addr() + 0x10);
        for (to, from) in [(centre, 0x14), (scale, 0x0c), (translate, 0)] {
            let first = e.mem.u32(transform + from);
            let second = e.mem.u32(transform + from + 4);
            e.mem.set_u32(to, first);
            e.mem.set_u32(to + 4, second);
        }
        let method = e.mem.u32(transform + 0x44);
        let rotation = x87_quiet_bits(e.mem.u32(transform + 8));
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_8eb0,
            crate::geometry::nimain_transform::transform_construct(
                e,
                Ptr::new(block),
                Ptr::new(translate),
                f32::from_bits(rotation),
                Ptr::new(scale),
                Ptr::new(centre),
                method
            )
        )
        .addr()
    });
    e.mem.set_u32(map + MAP_FIELD_TRANSFORM, made);
    this
}

// Typed from 00a6a990
pub fn shader_map_array_construct(e: &mut Engine, this: Ptr, capacity: u32, grow: u32) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 0x0e, low_u16(grow));
    e.mem.set_u32(base, SHADER_MAP_ARRAY_BASE_VTABLE);
    let cap = low_u16(capacity);
    e.mem.set_u16(base + 8, cap);
    e.mem.set_u16(base + 0x0a, 0);
    e.mem.set_u16(base + 0x0c, 0);
    let elements = if cap != 0 {
        ni_alloc(e, u32::from(cap) * 4)
    } else {
        0
    };
    e.mem.set_u32(base + 4, elements);
    e.mem.set_u32(base, SHADER_MAP_ARRAY_VTABLE);
    this
}

// Typed from 00a6a9f0
pub fn map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let map = this.addr();
    let transform = e.mem.u32(map + MAP_FIELD_TRANSFORM);
    e.mem.set_u32(map, MAP_VTABLE);
    memory_deallocate(e, transform);
    let texture = e.mem.u32(map + MAP_FIELD_TEXTURE);
    if texture != 0 {
        release_ref(e, texture);
    }
    if flags & 1 != 0 {
        memory_deallocate(e, map);
    }
    this
}

// Typed from 00a6aa40
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let object = this.addr();
    let part = init_property_maps_base(e, object);
    for index in 0..DEFAULT_MAP_SLOTS {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), 0);
            array_set_element(e, Ptr::new(part), index, local);
        });
    }
    finish_property_flags(e, object);
    this
}

// Typed from 00a6ab90
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a6_a0b0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), TEXTURING_PROPERTY_SIZE);
    }
    this
}

// Typed from 00a6abb0
pub fn construct_from_file(e: &mut Engine, this: Ptr, a1: u32, a2: Ptr, a3: u32) -> Ptr {
    let object = this.addr();
    let part = init_property_maps_base(e, object);
    let name = e.mem.u32(a2.addr());
    let texture = typed_call!(
        super::FAMILY,
        0x00a5_ff10,
        source_texture::create_from_pixel_data(e, Ptr::new(a1), Ptr::new(name), Ptr::new(a3))
    )
    .addr();
    let block = memory_allocate(e, MAP_SIZE);
    let map = if block == 0 {
        0
    } else {
        typed_call!(
            super::FAMILY,
            0x00a6_9e00,
            map_construct(e, Ptr::new(block), texture, 0, 3, 1, 0)
        )
        .addr()
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), map);
        array_set_element(e, Ptr::new(part), 0, slot);
        for index in 1..DEFAULT_MAP_SLOTS {
            e.mem.set_u32(slot.addr(), 0);
            array_set_element(e, Ptr::new(part), index, slot);
        }
    });
    finish_property_flags(e, object);
    this
}

// Typed from 00a6ad40
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, TEXTURING_PROPERTY_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a6_aa40, construct(e, Ptr::new(block)))
}

// Typed from 00a6ad60
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (at, source) = (this.addr(), stream.addr());
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    let version = |e: &Engine| e.mem.u32(source + STREAM_VERSION);
    let flags_at = at + FIELD_FLAGS;
    let array = at + FIELD_MAPS;
    e.with_stack(0x14, |e, frame| {
        let made = frame.addr();
        let count_word = frame.addr() + 4;
        let scratch = frame.addr() + 8;
        let count_slot = frame.addr() + 0x0c;
        let argument = frame.addr() + 0x10;
        e.mem.set_u32(argument, source);
        if version(e) < VERSION_20_1_0_2 {
            stream_io_one(e, stream, false, scratch, 4, argument, 4);
            let value = e.mem.u32(scratch);
            let flags = (e.mem.u16(flags_at) & 0xfff1) | low_u16(value.wrapping_add(value));
            e.mem.set_u16(flags_at, flags);
        } else {
            stream_io_one(e, stream, false, flags_at, 2, argument, 2);
            let flags = e.mem.u16(flags_at) & 0xf00f;
            e.mem.set_u16(flags_at, flags);
        }
        stream_io_one(e, stream, false, count_word, 4, argument, 4);
        let count = e.mem.u32(count_word);
        let capacity = if version(e) < VERSION_20_2_0_5 && count > 6 {
            count.wrapping_add(2)
        } else {
            count
        };
        array_set_size(e, Ptr::new(array), capacity);
        let links = if version(e) < VERSION_3_3_0_13 {
            e.mem.u32(count_word).wrapping_add(1)
        } else {
            e.mem.u32(count_word)
        };
        typed_call!(
            super::FAMILY,
            0x00a6_4700,
            super::stream::set_number_of_link_ids(e, stream.cast(), links)
        );
        let mut index = 0u32;
        while index < e.mem.u32(count_word) {
            let mut slot = index;
            e.mem.set_u32(made, 0);
            let present = if version(e) < VERSION_4_1_0_0 {
                stream_io_one(e, stream, false, made, 4, count_slot, 4);
                let present = u8::from(e.mem.u32(made) != 0);
                e.mem.set_u8(argument, present);
                present
            } else {
                stream_io_one(e, stream, false, argument, 1, count_slot, 1);
                e.mem.u8(argument)
            };
            let current = version(e);
            let mut plain = true;
            if current < VERSION_3_3_0_13 {
                if index >= 5 {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4700,
                        super::stream::set_number_of_link_ids(e, stream.cast(), 0u32)
                    );
                    slot = index + 1;
                }
            } else if index == 5 || (index == 7 && current >= VERSION_20_2_0_5) {
                plain = false;
                typed_call!(
                    super::FAMILY,
                    0x00a6_4700,
                    super::stream::set_number_of_link_ids(e, stream.cast(), u32::from(present))
                );
                if e.mem.u8(argument) != 0 {
                    let map = if index == 5 {
                        let block = memory_allocate(e, BUMP_MAP_SIZE);
                        if block == 0 {
                            0
                        } else {
                            typed_call!(
                                super::FAMILY,
                                0x00a6_9fb0,
                                bump_map_construct_default(e, Ptr::new(block))
                            )
                            .addr()
                        }
                    } else {
                        let block = memory_allocate(e, PARALLAX_MAP_SIZE);
                        if block == 0 {
                            0
                        } else {
                            typed_call!(
                                super::FAMILY,
                                0x00a6_a010,
                                parallax_map_construct_default(e, Ptr::new(block))
                            )
                            .addr()
                        }
                    };
                    e.mem.set_u32(made, map);
                    e.vcall(map, SLOT_MAP_LOAD_BINARY, &args![stream]);
                }
                array_set_element(e, Ptr::new(array), index, Ptr::new(made));
            }
            if plain {
                typed_call!(
                    super::FAMILY,
                    0x00a6_4700,
                    super::stream::set_number_of_link_ids(e, stream.cast(), u32::from(present))
                );
                if e.mem.u8(argument) != 0 {
                    let block = memory_allocate(e, MAP_SIZE);
                    if block != 0 {
                        e.mem.set_u16(block + MAP_FIELD_FLAGS, 0);
                        e.mem.set_u32(block, MAP_VTABLE);
                        e.mem.set_u32(block + MAP_FIELD_TEXTURE, 0);
                        e.mem.set_u32(block + MAP_FIELD_TRANSFORM, 0);
                        let flags =
                            (e.mem.u16(block + MAP_FIELD_FLAGS) & 0xf100) | DEFAULT_MAP_FLAGS;
                        e.mem.set_u16(block + MAP_FIELD_FLAGS, flags);
                    }
                    e.mem.set_u32(made, block);
                    e.vcall(block, SLOT_MAP_LOAD_BINARY, &args![stream]);
                }
                array_reserve(e, array, slot);
                let map = e.mem.u32(made);
                array_set_counted(e, array, slot, map);
            }
            index += 1;
        }
        if version(e) >= VERSION_5_0_0_17 {
            stream_io_one(e, stream, false, count_word, 4, argument, 4);
            let count = e.mem.u32(count_word);
            typed_call!(
                super::FAMILY,
                0x00a6_4700,
                super::stream::set_number_of_link_ids(e, stream.cast(), count)
            );
            if count != 0 {
                let block = memory_allocate(e, MAP_SIZE);
                let shader_maps = if block == 0 {
                    0
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_a990,
                        shader_map_array_construct(e, Ptr::new(block), count, 1)
                    )
                    .addr()
                };
                e.mem.set_u32(at + FIELD_SHADER_MAPS, shader_maps);
                let mut index = 0u32;
                while index < e.mem.u32(count_word) {
                    stream_io_one(e, stream, false, argument, 1, count_slot, 1);
                    let present = u32::from(e.mem.u8(argument));
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4700,
                        super::stream::set_number_of_link_ids(e, stream.cast(), present)
                    );
                    let mut map = 0u32;
                    if e.mem.u8(argument) != 0 {
                        let block = memory_allocate(e, SHADER_MAP_SIZE);
                        if block != 0 {
                            e.mem.set_u16(block + MAP_FIELD_FLAGS, 0);
                            e.mem.set_u32(block + MAP_FIELD_TEXTURE, 0);
                            let flags =
                                (e.mem.u16(block + MAP_FIELD_FLAGS) & 0xf100) | DEFAULT_MAP_FLAGS;
                            e.mem.set_u32(block + MAP_FIELD_TRANSFORM, 0);
                            e.mem.set_u16(block + MAP_FIELD_FLAGS, flags);
                            e.mem.set_u32(block, SHADER_MAP_VTABLE);
                            e.mem.set_u32(block + MAP_FIELD_EXTRA, 0);
                        }
                        map = block;
                        e.vcall(map, SLOT_MAP_LOAD_BINARY, &args![stream]);
                    }
                    let target = e.mem.u32(at + FIELD_SHADER_MAPS);
                    array_set_counted(e, target, index, map);
                    index += 1;
                }
            }
        }
    });
    let count = u32::from(e.mem.u16(at + FIELD_MAP_COUNT));
    let mut index = 1u32;
    while index < count {
        if e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * index) != 0 {
            let flags = e.mem.u16(flags_at) | 1;
            e.mem.set_u16(flags_at, flags);
            return;
        }
        index += 1;
    }
    let flags = e.mem.u16(flags_at) & 0xfffe;
    e.mem.set_u16(flags_at, flags);
}

// Typed from 00a6b250
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let at = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    e.with_stack(0x10, |e, frame| {
        let (count, sizes, argument) = (frame.addr(), frame.addr() + 8, frame.addr() + 0x0c);
        e.mem.set_u32(argument, stream.addr());
        stream_io_one(e, stream, true, at + FIELD_FLAGS, 2, argument, 2);
        let maps = u32::from(e.mem.u16(at + FIELD_MAP_COUNT));
        e.mem.set_u32(count, maps);
        stream_io_one(e, stream, true, count, 4, argument, 4);
        let save_each = |e: &mut Engine, map: u32| {
            e.mem.set_u8(argument, u8::from(map != 0));
            stream_io_one(e, stream, true, argument, 1, sizes, 1);
            if e.mem.u8(argument) != 0 {
                e.vcall(map, SLOT_MAP_SAVE_BINARY, &args![stream]);
            }
        };
        for i in 0..e.mem.u32(count) {
            let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * i);
            save_each(e, map);
        }
        e.mem.set_u32(argument, 4);
        let shader = e.mem.u32(at + FIELD_SHADER_MAPS);
        if shader == 0 {
            e.mem.set_u32(count, 0);
            stream_io_one(e, stream, true, count, 4, argument, 4);
            return;
        }
        e.mem.set_u32(count, u32::from(e.mem.u16(shader + 0x0a)));
        stream_io_one(e, stream, true, count, 4, argument, 4);
        for i in 0..e.mem.u32(count) {
            let map = e
                .mem
                .u32(e.mem.u32(e.mem.u32(at + FIELD_SHADER_MAPS) + 4) + 4 * i);
            save_each(e, map);
        }
    });
}

// Typed from 00a6b410
pub fn sdm_init(e: &mut Engine) {
    let block = ni_new(e, TEXTURING_PROPERTY_SIZE);
    let object = if block == 0 {
        0
    } else {
        typed_call!(super::FAMILY, 0x00a6_aa40, construct(e, Ptr::new(block))).addr()
    };
    assign_ref_counted(e, DEFAULT_PROPERTY_SLOT, object);
    for (slot, literal) in TEXTURE_SLOT_NAMES {
        let old = e.mem.u32(slot);
        if old != literal {
            let handle = e.call(GET_FIXED_STRING, &args![literal]).u32();
            e.mem.set_u32(slot, handle);
            name_release(e, old);
        }
    }
}

// Typed from 00a6b640
pub fn map_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (map, source) = (this.addr(), stream.addr());
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    let version = |e: &Engine| e.mem.u32(source + STREAM_VERSION);
    e.with_stack(0x0c, |e, frame| {
        let (first, second, argument) = (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        e.mem.set_u32(argument, source);
        if version(e) < VERSION_20_1_0_2 {
            stream_io_one(e, stream, false, first, 4, argument, 4);
            let value = e.mem.u32(first);
            let flags = (e.mem.u16(map + MAP_FIELD_FLAGS) & 0xcfff) | low_u16(value << 12);
            e.mem.set_u16(map + MAP_FIELD_FLAGS, flags);
            stream_io_one(e, stream, false, first, 4, argument, 4);
            let value = e.mem.u32(first);
            let flags = (e.mem.u16(map + MAP_FIELD_FLAGS) & 0xf0ff) | low_u16(value << 8);
            e.mem.set_u16(map + MAP_FIELD_FLAGS, flags);
            stream_io_one(e, stream, false, second, 4, argument, 4);
            let flags = (e.mem.u16(map + MAP_FIELD_FLAGS) & 0xff00) | e.mem.u16(second);
            e.mem.set_u16(map + MAP_FIELD_FLAGS, flags);
        } else {
            stream_io_one(e, stream, false, map + MAP_FIELD_FLAGS, 2, argument, 2);
        }
        if version(e) < VERSION_10_3_0_4 {
            stream_io_one(e, stream, false, argument, 2, second, 2);
            stream_io_one(e, stream, false, argument, 2, second, 2);
        }
        if version(e) < VERSION_4_1_0_16 {
            stream_io_one(e, stream, false, argument, 2, second, 2);
        }
        if version(e) >= VERSION_10_0_1_10 {
            e.mem.set_u32(map + MAP_FIELD_TRANSFORM, 0);
            stream_io_one(e, stream, false, argument, 1, second, 1);
            if e.mem.u8(argument) == 1 {
                let block = memory_allocate(e, TEXTURE_TRANSFORM_SIZE);
                let transform = if block == 0 {
                    0
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_9b00,
                        texture_transform_default(e, Ptr::new(block))
                    )
                    .addr()
                };
                e.mem.set_u32(map + MAP_FIELD_TRANSFORM, transform);
                typed_call!(
                    crate::geometry::FAMILY,
                    0x00a8_8f00,
                    crate::geometry::nimain_transform::transform_load(
                        e,
                        Ptr::new(transform),
                        stream
                    )
                );
            }
        }
    });
}

// Typed from 00a6b830
pub fn map_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (map, out) = (this.addr(), stream.addr());
    let texture = e.mem.u32(map + MAP_FIELD_TEXTURE);
    e.vcall(out, SLOT_STREAM_SAVE_LINK_ID, &args![texture]);
    e.with_stack(8, |e, frame| {
        let (local, argument) = (frame.addr(), frame.addr() + 4);
        e.mem.set_u32(argument, out);
        stream_io_one(e, stream, true, map + MAP_FIELD_FLAGS, 2, local, 2);
        let has_transform = e.mem.u32(map + MAP_FIELD_TRANSFORM) != 0;
        e.mem.set_u8(argument, u8::from(has_transform));
        stream_io_one(e, stream, true, argument, 1, local, 1);
    });
    let transform = e.mem.u32(map + MAP_FIELD_TRANSFORM);
    if transform != 0 {
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_8f80,
            crate::geometry::nimain_transform::transform_save(e, Ptr::new(transform), stream)
        );
    }
}

// Typed from 00a6b8c0
pub fn bump_map_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a6_b640, map_load_binary(e, this, stream));
    e.with_stack(4, |e, argument| {
        for i in 0..6 {
            let field = this.addr() + MAP_FIELD_EXTRA + 4 * i;
            stream_io_one(e, stream, false, field, 4, argument.addr(), 4);
        }
    });
}

// Typed from 00a6b9a0
pub fn bump_map_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a6_b830, map_save_binary(e, this, stream));
    e.with_stack(4, |e, argument| {
        for i in 0..6 {
            let field = this.addr() + MAP_FIELD_EXTRA + 4 * i;
            stream_io_one(e, stream, true, field, 4, argument.addr(), 4);
        }
    });
}

// Typed from 00a6ba80
pub fn extra_map_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a6_b640, map_load_binary(e, this, stream));
    e.with_stack(4, |e, argument| {
        stream_io_one(
            e,
            stream,
            false,
            this.addr() + MAP_FIELD_EXTRA,
            4,
            argument.addr(),
            4,
        );
    });
}

// Typed from 00a6bac0
pub fn extra_map_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(super::FAMILY, 0x00a6_b830, map_save_binary(e, this, stream));
    e.with_stack(4, |e, argument| {
        stream_io_one(
            e,
            stream,
            true,
            this.addr() + MAP_FIELD_EXTRA,
            4,
            argument.addr(),
            4,
        );
    });
}

// Typed from 00a6bb00
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    let (from, to) = (this.addr(), dest.addr());
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, dest, Ptr::new(cloning))
    );
    let flags = e.mem.u16(from + FIELD_FLAGS);
    e.mem.set_u16(to.wrapping_add(FIELD_FLAGS), flags);
    let count = u32::from(e.mem.u16(from + FIELD_MAP_COUNT));
    let array = to.wrapping_add(FIELD_MAPS);
    array_set_size(e, Ptr::new(array), count);
    e.with_stack(8, |e, slots| {
        let (local, index_slot) = (slots.addr(), slots.addr() + 4);
        e.mem.set_u32(index_slot, 0);
        let mut index = 0u32;
        while index < count {
            if e.mem.u32(e.mem.u32(from + FIELD_MAP_ELEMENTS) + 4 * index) != 0 {
                match index {
                    5 => {
                        let block = memory_allocate(e, BUMP_MAP_SIZE);
                        if block == 0 {
                            e.mem.set_u32(local, 0);
                        } else {
                            let source = e.mem.u32(e.mem.u32(from + FIELD_MAP_ELEMENTS) + 0x14);
                            typed_call!(
                                super::FAMILY,
                                0x00a6_a8b0,
                                map_copy_construct(e, Ptr::new(block), Ptr::new(source))
                            );
                            e.mem.set_u32(block, SLOT_5_MAP_VTABLE);
                            for at in (0x10..0x28).step_by(4) {
                                let value = x87_quiet_bits(e.mem.u32(source + at));
                                e.mem.set_u32(block + at, value);
                                if at == 0x10 {
                                    e.mem.set_u32(local, block);
                                }
                            }
                        }
                        array_reserve(e, array, 5);
                        array_set_element(e, Ptr::new(array), 5, Ptr::new(local));
                    }
                    7 => {
                        let block = memory_allocate(e, PARALLAX_MAP_SIZE);
                        if block == 0 {
                            e.mem.set_u32(local, 0);
                        } else {
                            let source = e.mem.u32(e.mem.u32(from + FIELD_MAP_ELEMENTS) + 0x1c);
                            typed_call!(
                                super::FAMILY,
                                0x00a6_a8b0,
                                map_copy_construct(e, Ptr::new(block), Ptr::new(source))
                            );
                            e.mem.set_u32(block, SLOT_7_MAP_VTABLE);
                            let value = x87_quiet_bits(e.mem.u32(source + 0x10));
                            e.mem.set_u32(block + 0x10, value);
                            e.mem.set_u32(local, block);
                        }
                        array_reserve(e, array, 7);
                        array_set_element(e, Ptr::new(array), 7, Ptr::new(local));
                    }
                    _ => {
                        let block = memory_allocate(e, MAP_SIZE);
                        let copy = if block == 0 {
                            0
                        } else {
                            let source =
                                e.mem.u32(e.mem.u32(from + FIELD_MAP_ELEMENTS) + 4 * index);
                            typed_call!(
                                super::FAMILY,
                                0x00a6_a8b0,
                                map_copy_construct(e, Ptr::new(block), Ptr::new(source))
                            )
                            .addr()
                        };
                        e.mem.set_u32(index_slot, copy);
                        array_reserve(e, array, index);
                        array_set_element(e, Ptr::new(array), index, Ptr::new(index_slot));
                    }
                }
            }
            index += 1;
            e.mem.set_u32(index_slot, index);
        }
    });
    if e.mem.u32(from + FIELD_SHADER_MAPS) == 0 {
        return;
    }
    if e.mem.u32(to.wrapping_add(FIELD_SHADER_MAPS)) == 0 {
        let block = memory_allocate(e, MAP_SIZE);
        if block != 0 {
            e.mem.set_u16(block + 0x0e, 1);
            e.mem.set_u16(block + 8, 0);
            e.mem.set_u16(block + 0x0a, 0);
            e.mem.set_u16(block + 0x0c, 0);
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block, SHADER_MAP_ARRAY_VTABLE);
        }
        e.mem.set_u32(to.wrapping_add(FIELD_SHADER_MAPS), block);
    }
    let count = u32::from(e.mem.u16(e.mem.u32(from + FIELD_SHADER_MAPS) + 0x0a));
    let target = e.mem.u32(to.wrapping_add(FIELD_SHADER_MAPS));
    array_set_size(e, Ptr::new(target), count);
    for index in 0..count {
        let base = e.mem.u32(e.mem.u32(from + FIELD_SHADER_MAPS) + 4);
        if e.mem.u32(base + 4 * index) == 0 {
            continue;
        }
        let block = memory_allocate(e, SHADER_MAP_SIZE);
        let copy = if block == 0 {
            0
        } else {
            let base = e.mem.u32(e.mem.u32(from + FIELD_SHADER_MAPS) + 4);
            let source = e.mem.u32(base + 4 * index);
            typed_call!(
                super::FAMILY,
                0x00a6_a8b0,
                map_copy_construct(e, Ptr::new(block), Ptr::new(source))
            );
            e.mem.set_u32(block, SHADER_MAP_VTABLE);
            let word = e.mem.u32(source + MAP_FIELD_EXTRA);
            e.mem.set_u32(block + MAP_FIELD_EXTRA, word);
            block
        };
        let target = e.mem.u32(to.wrapping_add(FIELD_SHADER_MAPS));
        array_reserve(e, target, index);
        array_set_counted(e, target, index, copy);
    }
}

// Typed from 00a6bdd0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let at = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(0xcc, |e, frame| {
        let result = frame.addr();
        let count_word = frame.addr() + 4;
        let texture_buffer = frame.addr() + 0x0c;
        let apply_buffer = frame.addr() + 0x4c;
        let decal_buffer = frame.addr() + 0x8c;
        let class_name = e.global::<u32>(TEXTURING_PROPERTY_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, count_word, text);
        let count = u32::from(e.mem.u16(at + FIELD_MAP_COUNT));
        e.call(NI_SPRINTF, &args![apply_buffer, 0x40u32, TEXT_APPLY_MODE]);
        e.mem.set_u32(count_word, count);
        let apply = (u32::from(e.mem.u16(at + FIELD_FLAGS)) >> 1) & 7;
        let text = viewer_i32_word(e, apply_buffer, apply);
        append_slot_viewer_text(e, strings, result, text);
        let mut add_through_set_at = |e: &mut Engine, text: u32| {
            append_slot_viewer_text(e, strings, result, text);
        };
        let mut i = 0u32;
        while i < e.mem.u32(count_word) {
            let map = e.mem.u32(e.mem.u32(at + FIELD_MAP_ELEMENTS) + 4 * i);
            if map != 0 {
                if i <= 7 {
                    let idx = usize::try_from(i).unwrap_or(0);
                    let text = viewer_u32(e, TEXT_MAP_NAMES[idx], i);
                    e.mem.set_u32(result, text);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x0096_a610,
                        crate::ai::playercharacter_p4::fn_0096a610(e, strings, result)
                    );
                    let floats: &[(u32, u32)] = match i {
                        5 => &[
                            (TEXT_BUMP_FLOATS[0], 0x10),
                            (TEXT_BUMP_FLOATS[1], 0x14),
                            (TEXT_BUMP_FLOATS[2], 0x18),
                            (TEXT_BUMP_FLOATS[3], 0x1c),
                            (TEXT_BUMP_FLOATS[4], 0x20),
                            (TEXT_BUMP_FLOATS[5], 0x24),
                        ],
                        7 => &[(TEXT_PARALLAX_OFFSET, 0x10)],
                        _ => &[],
                    };
                    for &(name, offset) in floats {
                        let value = x87_quiet_bits(e.mem.u32(map + offset));
                        e.mem.set_u32(result, value);
                        let pushed = x87_quiet_bits(e.mem.u32(result));
                        let text = viewer_f32_bits(e, name, pushed);
                        e.mem.set_u32(result, text);
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0096_a610,
                            crate::ai::playercharacter_p4::fn_0096a610(e, strings, result)
                        );
                    }
                } else {
                    e.call(
                        NI_SPRINTF,
                        &args![decal_buffer, 0x40u32, TEXT_DECAL_MAP, i.wrapping_sub(8)],
                    );
                    let text = viewer_u32(e, decal_buffer, i);
                    add_through_set_at(e, text);
                }
                map_strings(e, map, texture_buffer, &mut add_through_set_at);
            }
            i += 1;
        }
        let shader = e.mem.u32(at + FIELD_SHADER_MAPS);
        if shader == 0 {
            return;
        }
        let shader_count = u32::from(e.mem.u16(shader + 0x0a));
        e.mem.set_u32(count_word, shader_count);
        e.mem.set_u32(result, 0);
        let mut add_inline = |e: &mut Engine, text: u32| {
            store_viewer_string_inline(e, strings.addr(), text);
        };
        while e.mem.u32(result) < e.mem.u32(count_word) {
            let index = e.mem.u32(result);
            let map = e
                .mem
                .u32(e.mem.u32(e.mem.u32(at + FIELD_SHADER_MAPS) + 4) + 4 * index);
            if map != 0 {
                let text = viewer_u32(e, TEXT_SHADER_MAP, index);
                add_inline(e, text);
                let id = e.mem.u32(map + MAP_FIELD_EXTRA);
                let text = viewer_u32(e, TEXT_ID, id);
                add_inline(e, text);
                map_strings(e, map, texture_buffer, &mut add_inline);
            }
            e.mem.set_u32(result, index.wrapping_add(1));
        }
    });
}

// Typed from 00a6c610
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: u32) -> Ptr {
    if e.mem.u32(this.addr() + FIELD_CONTROLLERS) == 0 {
        typed_call!(
            super::FAMILY,
            0x00a5_d450,
            object::copy_members(e, this, this, Ptr::new(cloning))
        );
        return this;
    }
    let block = ni_new(e, TEXTURING_PROPERTY_SIZE);
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(super::FAMILY, 0x00a6_aa40, construct(e, Ptr::new(block)))
    };
    typed_call!(
        super::FAMILY,
        0x00a6_bb00,
        copy_members(e, this, clone, cloning)
    );
    clone
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_9b00, texture_transform_default(Ptr) -> Ptr),
        entry!(0x00a6_9b40, update_multitexture_flag(Ptr, u32)),
        entry!(0x00a6_9b90, viewer_string_clamp_mode(u32, u32) -> u32),
        entry!(0x00a6_9c50, viewer_string_filter_mode(u32, u32) -> u32),
        entry!(0x00a6_9d80, find_map_index_from_name(u32, u32) -> bool),
        entry!(0x00a6_9dd0, map_construct_default(Ptr) -> Ptr),
        entry!(
            0x00a6_9e00,
            map_construct(Ptr, u32, u32, u32, u32, u32) -> Ptr
        ),
        entry!(0x00a6_9e60, map_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_9ed0, bump_map_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_9f50, shader_map_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_9f80, parallax_map_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_9fb0, bump_map_construct_default(Ptr) -> Ptr),
        entry!(0x00a6_a000, property_type(Ptr) -> u32),
        entry!(0x00a6_a010, parallax_map_construct_default(Ptr) -> Ptr),
        entry!(
            0x00a6_a050,
            map_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(
            0x00a6_a080,
            shader_map_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x00a6_a0b0, destruct(Ptr)),
        entry!(0x00a6_a140, get_rtti() -> Ptr),
        entry!(0x00a6_a150, set_decal_map(Ptr, u32, u32)),
        entry!(0x00a6_a240, link_object(Ptr, Ptr)),
        entry!(0x00a6_a560, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a6_a5f0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a6_a6f0, sdm_shutdown()),
        entry!(0x00a6_a8b0, map_copy_construct(Ptr, Ptr) -> Ptr),
        entry!(
            0x00a6_a990,
            shader_map_array_construct(Ptr, u32, u32) -> Ptr
        ),
        entry!(0x00a6_a9f0, map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_aa40, construct(Ptr) -> Ptr),
        entry!(0x00a6_ab90, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_abb0, construct_from_file(Ptr, u32, Ptr, u32) -> Ptr),
        entry!(0x00a6_ad40, create_object() -> Ptr),
        entry!(0x00a6_ad60, load_binary(Ptr, Ptr)),
        entry!(0x00a6_b250, save_binary(Ptr, Ptr)),
        entry!(0x00a6_b410, sdm_init()),
        entry!(0x00a6_b640, map_load_binary(Ptr, Ptr)),
        entry!(0x00a6_b830, map_save_binary(Ptr, Ptr)),
        entry!(0x00a6_b8c0, bump_map_load_binary(Ptr, Ptr)),
        entry!(0x00a6_b9a0, bump_map_save_binary(Ptr, Ptr)),
        entry!(0x00a6_ba80, extra_map_load_binary(Ptr, Ptr)),
        entry!(0x00a6_bac0, extra_map_save_binary(Ptr, Ptr)),
        entry!(0x00a6_bb00, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a6_bdd0, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a6_c610, create_clone(Ptr, u32) -> Ptr),
    ]
}
