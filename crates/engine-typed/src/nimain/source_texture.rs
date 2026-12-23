//! `NiSourceTexture`: lifecycle, renderer data, sizing, file loading, upgrade/degrade,
//! stream IO, equality and viewer strings.

use super::helpers::{
    add_ref, append_viewer_class_name, append_viewer_text, assign_fixed_string, empty_fixed_string,
    low_u8, name_release, ni_new, ni_sized_delete, release_and_clear, release_ref, stream_io,
    stream_io_stack, viewer_str, ENTER_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION,
};
use super::{image_converter, object_net, texture};
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

layout! {
    /// `NiSourceTexture` (0x48 bytes).
    pub struct NiSourceTexture: 0x48 {
        0x18 m_ePixelLayout: u32,
        0x1c m_eAlphaFmt: u32,
        0x20 m_eMipMapped: u32,
        0x24 m_pkRendererData: u32,
        0x30 m_kFilename: u32,
        0x34 m_kPlatformFilename: u32,
        0x38 m_spPersistentSrcRendererData: u32,
        0x3c m_spSrcPixelData: u32,
        0x40 m_bStatic: u8,
        0x41 m_bLoadDirectToRendererHint: u8,
        0x42 m_bSrcRendererDataIsPersistent: u8,
        0x43 cLooked: u8,
        0x44 m_pFile: u32,
    }
}

/// `NiSourceTexture` RTTI, vtables and allocation size.
const SOURCE_TEXTURE_RTTI: u32 = 0x011f_444c;
const TEXTURE_VTABLE: u32 = 0x0109_b944;
const SOURCE_TEXTURE_VTABLE: u32 = 0x0109_b9ec;
const SOURCE_TEXTURE_SIZE: u32 = 0x48;

/// Default `NiTexture::FormatPrefs` values set by the constructor.
const DEFAULT_PIXEL_LAYOUT: u32 = 6;
const DEFAULT_ALPHA_FMT: u32 = 3;
const DEFAULT_MIP_MAPPED: u32 = 2;

/// Field offsets on `NiSourceTexture`, `NiTexture::RendererData`, persistent data and pixel data.
const FIELD_FILENAME: u32 = 0x30;
const FIELD_PLATFORM_FILENAME: u32 = 0x34;
const FIELD_PERSISTENT_DATA: u32 = 0x38;
const FIELD_PIXEL_DATA: u32 = 0x3c;
const RENDERER_DATA_WIDTH: u32 = 0x0c;
const RENDERER_DATA_HEIGHT: u32 = 0x10;
const RENDERER_DATA_STATE: u32 = 0x5b;
const PERSISTENT_WIDTHS: u32 = 0x64;
const PERSISTENT_HEIGHTS: u32 = 0x68;
const PIXEL_DATA_WIDTHS: u32 = 0x54;
const PIXEL_DATA_HEIGHTS: u32 = 0x58;

/// Global state slots (`NiRenderer::ms_pkRenderer`, post-create/preload flags, load lock).
const RENDERER_INSTANCE: u32 = 0x011f_4748;
const CALL_AFTER_CREATE: u32 = 0x011f_4448;
const LOAD_AT_ONCE: u32 = 0x011a_9594;
const LOAD_CRITICAL_SECTION: u32 = 0x011f_4800;
const LOOKING_FOR_FILE: u32 = 0x011f_4780;

/// Virtual table slots used on textures, renderer data, streams, converters and files.
const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_CONVERTER_READ_FILE: u32 = 0x0c;
const SLOT_STREAM_REGISTER_FIXED_STRING: u32 = 0x20;
const SLOT_STREAM_FOUND_TEXTURE: u32 = 0x28;
const SLOT_STREAM_SAVE_LINK_ID: u32 = 0x30;
const SLOT_OBJECT_REGISTER_STREAMABLES: u32 = 0x54;
const SLOT_OBJECT_IS_EQUAL: u32 = 0x5c;
const SLOT_RENDERER_DATA_UPGRADE: u32 = 0x8c;
const SLOT_RENDERER_DATA_DEGRADE: u32 = 0x90;
const SLOT_GET_FILENAME: u32 = 0x9c;
const SLOT_AFTER_CREATE: u32 = 0xa8;
const SLOT_LOAD_PIXELS: u32 = 0xac;
const SLOT_RENDERER_CREATE_SOURCE_TEXTURE_DATA: u32 = 0x13c;

/// Non-native `NiTexture`, `NiFixedString` and `NiStream` callees.
const FIXED_STRING_FROM: u32 = 0x00a5_b690;

/// `NiStream` version offset and file-version gates.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_3_3_0_12: u32 = 0x0303_000c;
const VERSION_5_0_0_1: u32 = 0x0500_0001;
const VERSION_10_0_1_4: u32 = 0x0a00_0104;
const VERSION_10_1_0_103: u32 = 0x0a01_0067;
const VERSION_20_1_0_1: u32 = 0x1401_0001;
const VERSION_20_2_0_4: u32 = 0x1402_0004;

/// Buffer sizes, states and viewer-string label.
const PATH_BUFFER_SIZE: u32 = 0x104;
const UPGRADE_FILE_BUFFER_SIZE: u32 = 0x8000;
const STATE_UPGRADE_LOW: u8 = 2;
const STATE_UPGRADE_HIGH: u8 = 3;
const STATE_DEGRADE: u8 = 4;
const LABEL_FILE: u32 = 0x0109_ba9c;

fn set_filename_inline(e: &mut Engine, this: Ptr<NiSourceTexture>, name: u32) {
    let slot = this.addr() + FIELD_FILENAME;
    assign_fixed_string(e, slot, name);
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_7500,
        crate::animation::kfm_tool::standardize_file_path(e, Ptr::new(slot))
    );
    typed_call!(
        super::FAMILY,
        0x00a7_6960,
        image_converter::convert_filename_to_platform_specific_fixed(
            e,
            Ptr::new(slot),
            Ptr::new(this.addr() + FIELD_PLATFORM_FILENAME)
        )
    );
}

fn load_at_once(e: &mut Engine, texture: Ptr<NiSourceTexture>) -> Ptr<NiSourceTexture> {
    if e.mem.u8(LOAD_AT_ONCE) != 0 && !e.vcall(texture.addr(), SLOT_LOAD_PIXELS, &args![]).bool() {
        e.vcall(texture.addr(), SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return Ptr::NULL;
    }
    texture
}

fn new_texture(e: &mut Engine) -> Ptr<NiSourceTexture> {
    let memory = ni_new(e, SOURCE_TEXTURE_SIZE);
    if memory != 0 {
        typed_call!(super::FAMILY, 0x00a5_fc10, construct(e, Ptr::new(memory)))
    } else {
        Ptr::NULL
    }
}

fn set_prefs(e: &mut Engine, texture: Ptr<NiSourceTexture>, prefs: u32) {
    let layout = e.mem.u32(prefs);
    e.set(texture, NiSourceTexture::m_ePixelLayout, layout);
    let alpha = e.mem.u32(prefs + 4);
    e.set(texture, NiSourceTexture::m_eAlphaFmt, alpha);
    let mipmap = e.mem.u32(prefs + 8);
    e.set(texture, NiSourceTexture::m_eMipMapped, mipmap);
}

fn write_byte(e: &mut Engine, stream: Ptr, value: u8) {
    e.with_stack(4, |e, byte| {
        e.mem.set_u8(byte.addr(), value);
        stream_io_stack(e, stream, true, byte.addr(), 1);
    });
}

fn source_equal(e: &mut Engine, mine: u32, other: u32) -> bool {
    if mine != 0 {
        if other == 0 {
            return false;
        }
    } else if other != 0 {
        return false;
    }
    mine == 0 || e.vcall(mine, SLOT_OBJECT_IS_EQUAL, &args![other]).bool()
}

// Typed from 00a5f8b0
pub fn create_renderer_data(e: &mut Engine, this: Ptr<NiSourceTexture>) -> bool {
    let renderer = e.mem.u32(RENDERER_INSTANCE);
    if renderer == 0 {
        let file = e.get(this, NiSourceTexture::m_pFile);
        if file != 0 {
            e.vcall(file, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            e.set(this, NiSourceTexture::m_pFile, 0);
        }
        return false;
    }
    if e.get(this, NiSourceTexture::m_pkRendererData) != 0 {
        let file = e.get(this, NiSourceTexture::m_pFile);
        if file != 0 {
            e.vcall(file, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            e.set(this, NiSourceTexture::m_pFile, 0);
        }
        return true;
    }
    if !e
        .vcall(
            renderer,
            SLOT_RENDERER_CREATE_SOURCE_TEXTURE_DATA,
            &args![this],
        )
        .bool()
    {
        return false;
    }
    if e.mem.u8(CALL_AFTER_CREATE) != 0
        && e.get(this, NiSourceTexture::m_pkRendererData) != 0
        && e.get(this, NiSourceTexture::m_bStatic) != 0
    {
        e.vcall(this.addr(), SLOT_AFTER_CREATE, &args![]);
    }
    e.set(this, NiSourceTexture::m_pFile, 0);
    true
}

// Typed from 00a5f940
pub fn get_width(e: &mut Engine, this: Ptr<NiSourceTexture>) -> u32 {
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    if data != 0 {
        return e.mem.u32(data + RENDERER_DATA_WIDTH);
    }
    let persistent = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData);
    if persistent != 0 {
        return e.mem.u32(e.mem.u32(persistent + PERSISTENT_WIDTHS));
    }
    let pixels = e.get(this, NiSourceTexture::m_spSrcPixelData);
    if pixels != 0 {
        return e.mem.u32(e.mem.u32(pixels + PIXEL_DATA_WIDTHS));
    }
    0
}

// Typed from 00a5f970
pub fn get_height(e: &mut Engine, this: Ptr<NiSourceTexture>) -> u32 {
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    if data != 0 {
        return e.mem.u32(data + RENDERER_DATA_HEIGHT);
    }
    let persistent = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData);
    if persistent != 0 {
        return e.mem.u32(e.mem.u32(persistent + PERSISTENT_HEIGHTS));
    }
    let pixels = e.get(this, NiSourceTexture::m_spSrcPixelData);
    if pixels != 0 {
        return e.mem.u32(e.mem.u32(pixels + PIXEL_DATA_HEIGHTS));
    }
    0
}

// Typed from 00a5f9a0
pub fn link_object(e: &mut Engine, this: Ptr<NiSourceTexture>, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7360,
        crate::animation::forwarding::ni_sequence_stream_helper_link_object(
            e,
            Ptr::new(base),
            stream
        )
    );
    if typed_call!(
        super::FAMILY,
        0x00a6_3460,
        super::stream::get_number_of_link_ids(e, stream.cast())
    ) == 0
    {
        return;
    }
    let persistent = e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_20_2_0_4
        && e.get(this, NiSourceTexture::m_bSrcRendererDataIsPersistent) != 0;
    let object = typed_call!(
        super::FAMILY,
        0x00a6_3430,
        super::stream::get_object_from_link_id(e, stream.cast())
    );
    if persistent {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                Ptr::new(base + FIELD_PERSISTENT_DATA),
                Ptr::new(object)
            )
        );
        release_and_clear(e, base + FIELD_PIXEL_DATA);
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_f860,
            crate::dispatch::methods::interlocked_decrement_initialize(
                e,
                Ptr::new(base + FIELD_PIXEL_DATA),
                Ptr::new(object)
            )
        );
        release_and_clear(e, base + FIELD_PERSISTENT_DATA);
    }
}

// Typed from 00a5fa50
pub fn preload_locked(e: &mut Engine, this: Ptr<NiSourceTexture>, _unused: u32) {
    if e.mem.u8(LOAD_AT_ONCE) == 0 {
        return;
    }
    e.call(ENTER_CRITICAL_SECTION, &args![LOAD_CRITICAL_SECTION]);
    e.vcall(this.addr(), SLOT_LOAD_PIXELS, &args![]);
    e.call(LEAVE_CRITICAL_SECTION, &args![LOAD_CRITICAL_SECTION]);
}

// Typed from 00a5fa90
pub fn register_streamables(e: &mut Engine, this: Ptr<NiSourceTexture>, stream: Ptr) -> u8 {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2130,
        crate::animation::forwarding::ni_sequence_stream_helper_register_streamables(
            e,
            Ptr::new(this.addr()),
            stream
        )
    ) {
        return 0;
    }
    e.vcall(
        stream.addr(),
        SLOT_STREAM_REGISTER_FIXED_STRING,
        &args![this.addr() + FIELD_FILENAME],
    );
    let mut data = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData);
    if data == 0 {
        data = e.get(this, NiSourceTexture::m_spSrcPixelData);
        if data == 0 {
            return 1;
        }
    }
    e.vcall(data, SLOT_OBJECT_REGISTER_STREAMABLES, &args![stream])
        .u8()
}

// Typed from 00a5fae0
pub fn is_equal(e: &mut Engine, this: Ptr<NiSourceTexture>, other: Ptr<NiSourceTexture>) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(
            e,
            Ptr::new(this.addr()),
            Ptr::new(other.addr())
        )
    ) {
        return false;
    }
    if e.get(this, NiSourceTexture::m_kFilename) != e.get(other, NiSourceTexture::m_kFilename) {
        return false;
    }
    let mine = e.get(this, NiSourceTexture::m_spSrcPixelData);
    let theirs = e.get(other, NiSourceTexture::m_spSrcPixelData);
    if !source_equal(e, mine, theirs) {
        return false;
    }
    let mine = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData);
    let theirs = e.get(other, NiSourceTexture::m_spPersistentSrcRendererData);
    if !source_equal(e, mine, theirs) {
        return false;
    }
    e.get(this, NiSourceTexture::m_ePixelLayout) == e.get(other, NiSourceTexture::m_ePixelLayout)
        && e.get(this, NiSourceTexture::m_eMipMapped) == e.get(other, NiSourceTexture::m_eMipMapped)
        && e.get(this, NiSourceTexture::m_eAlphaFmt) == e.get(other, NiSourceTexture::m_eAlphaFmt)
        && e.get(this, NiSourceTexture::m_bStatic) == e.get(other, NiSourceTexture::m_bStatic)
        && e.get(this, NiSourceTexture::m_bLoadDirectToRendererHint)
            == e.get(other, NiSourceTexture::m_bLoadDirectToRendererHint)
        && e.get(this, NiSourceTexture::m_bSrcRendererDataIsPersistent)
            == e.get(other, NiSourceTexture::m_bSrcRendererDataIsPersistent)
}

// Typed from 00a5fba0
pub fn set_filename(e: &mut Engine, this: Ptr<NiSourceTexture>, name: Ptr) {
    let handle = e.mem.u32(name.addr());
    set_filename_inline(e, this, handle);
}

// Typed from 00a5fc10
pub fn construct(e: &mut Engine, this: Ptr<NiSourceTexture>) -> Ptr<NiSourceTexture> {
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(this.addr()))
    );
    e.mem.set_u32(this.addr(), TEXTURE_VTABLE);
    e.set(this, NiSourceTexture::m_ePixelLayout, DEFAULT_PIXEL_LAYOUT);
    e.set(this, NiSourceTexture::m_eAlphaFmt, DEFAULT_ALPHA_FMT);
    e.set(this, NiSourceTexture::m_eMipMapped, DEFAULT_MIP_MAPPED);
    e.set(this, NiSourceTexture::m_pkRendererData, 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_f7b0,
        crate::dispatch::methods::ni_source_texture_construct(e, Ptr::new(this.addr()))
    );
    e.mem.set_u32(this.addr(), SOURCE_TEXTURE_VTABLE);
    let empty = empty_fixed_string(e);
    e.set(this, NiSourceTexture::m_kFilename, empty);
    let empty = empty_fixed_string(e);
    e.set(this, NiSourceTexture::m_kPlatformFilename, empty);
    e.set(this, NiSourceTexture::m_spPersistentSrcRendererData, 0);
    e.set(this, NiSourceTexture::m_spSrcPixelData, 0);
    e.set(this, NiSourceTexture::m_bStatic, 1);
    e.set(this, NiSourceTexture::m_bLoadDirectToRendererHint, 1);
    e.set(this, NiSourceTexture::m_bSrcRendererDataIsPersistent, 0);
    e.set(this, NiSourceTexture::cLooked, 0);
    e.set(this, NiSourceTexture::m_pFile, 0);
    this
}

// Typed from 00a5fc80
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(SOURCE_TEXTURE_RTTI)
}

// Typed from 00a5fc90
pub fn get_filename(_e: &mut Engine, this: Ptr<NiSourceTexture>) -> Ptr {
    Ptr::new(this.addr() + FIELD_FILENAME)
}

// Typed from 00a5fca0
pub fn destruct(e: &mut Engine, this: Ptr<NiSourceTexture>) {
    let base = this.addr();
    e.mem.set_u32(base, SOURCE_TEXTURE_VTABLE);
    release_and_clear(e, base + FIELD_PIXEL_DATA);
    release_and_clear(e, base + FIELD_PERSISTENT_DATA);
    let pixels = e.get(this, NiSourceTexture::m_spSrcPixelData);
    if pixels != 0 {
        release_ref(e, pixels);
    }
    let persistent = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData);
    if persistent != 0 {
        release_ref(e, persistent);
    }
    let platform = e.get(this, NiSourceTexture::m_kPlatformFilename);
    name_release(e, platform);
    let name = e.get(this, NiSourceTexture::m_kFilename);
    name_release(e, name);
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    e.mem.set_u32(base, TEXTURE_VTABLE);
    if data != 0 {
        e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
    }
    typed_call!(
        crate::shader::FAMILY,
        0x00a5_f800,
        crate::shader::d3d_xenon_decl::texture_destructor(e, this.cast())
    );
    typed_call!(
        super::FAMILY,
        0x00a5_c240,
        object_net::destruct(e, Ptr::new(base))
    );
}

// Typed from 00a5fd70
pub fn create(
    e: &mut Engine,
    name: Ptr,
    prefs: Ptr,
    load_direct: u32,
    persistent: u32,
) -> Ptr<NiSourceTexture> {
    let texture = new_texture(e);
    set_prefs(e, texture, prefs.addr());
    e.set(
        texture,
        NiSourceTexture::m_bLoadDirectToRendererHint,
        low_u8(load_direct),
    );
    e.set(
        texture,
        NiSourceTexture::m_bSrcRendererDataIsPersistent,
        low_u8(persistent),
    );
    let handle = e.mem.u32(name.addr());
    set_filename_inline(e, texture, handle);
    load_at_once(e, texture)
}

// Typed from 00a5ff10
pub fn create_from_pixel_data(
    e: &mut Engine,
    pixel_data: Ptr,
    name: Ptr,
    prefs: Ptr,
) -> Ptr<NiSourceTexture> {
    let texture = new_texture(e);
    set_prefs(e, texture, prefs.addr());
    let slot = texture.addr() + FIELD_PIXEL_DATA;
    let old = e.mem.u32(slot);
    if old != pixel_data.addr() {
        if old != 0 {
            release_ref(e, old);
        }
        e.mem.set_u32(slot, pixel_data.addr());
        if !pixel_data.is_null() {
            add_ref(e, pixel_data.addr());
        }
    }
    if !name.is_null() {
        let handle = e.call(FIXED_STRING_FROM, &args![name]).u32();
        e.with_stack(4, |e, temporary| {
            e.mem.set_u32(temporary.addr(), handle);
            typed_call!(
                super::FAMILY,
                0x00a5_fba0,
                set_filename(e, texture, temporary)
            );
        });
        name_release(e, handle);
    }
    load_at_once(e, texture)
}

// Typed from 00a5ffe0
pub fn load_pixel_data_from_file(e: &mut Engine, this: Ptr<NiSourceTexture>) {
    if e.get(this, NiSourceTexture::m_kFilename) == empty_fixed_string(e) {
        return;
    }
    if e.get(this, NiSourceTexture::m_spSrcPixelData) != 0
        || e.get(this, NiSourceTexture::m_spPersistentSrcRendererData) != 0
    {
        return;
    }
    let converter = typed_call!(
        super::FAMILY,
        0x00a7_6640,
        image_converter::get_image_converter(e)
    )
    .addr();
    let pixel_data = e.get(this, NiSourceTexture::m_spSrcPixelData);
    let platform_name = e.get(this, NiSourceTexture::m_kPlatformFilename);
    let data = e
        .vcall(
            converter,
            SLOT_CONVERTER_READ_FILE,
            &args![platform_name, pixel_data, 0u32],
        )
        .u32();
    e.with_stack(4, |e, held| {
        e.mem.set_u32(held.addr(), data);
        if data != 0 {
            add_ref(e, data);
        }
        let current = e.get(this, NiSourceTexture::m_spSrcPixelData);
        if current == 0 || data != current {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_63d0,
                crate::havok::bodies::ref_assign(e, Ptr::new(this.addr() + FIELD_PIXEL_DATA), held)
            );
        }
    });
    if data != 0 {
        release_ref(e, data);
    }
}

// Typed from 00a60070
pub fn create_object(e: &mut Engine) -> Ptr<NiSourceTexture> {
    let memory = ni_new(e, SOURCE_TEXTURE_SIZE);
    if memory == 0 {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a5_fc10, construct(e, Ptr::new(memory)))
}

// Typed from 00a60090
pub fn upgrade(e: &mut Engine, this: Ptr<NiSourceTexture>) {
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    if data == 0 {
        return;
    }
    let state = e.mem.u8(data + RENDERER_DATA_STATE);
    if state != STATE_UPGRADE_LOW && state != STATE_UPGRADE_HIGH {
        return;
    }
    let name_slot = e.vcall(this.addr(), SLOT_GET_FILENAME, &args![]).u32();
    let name = e.mem.u32(name_slot);
    let file = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1a20,
        crate::crt::ni_file::get_file(e, name, 0, UPGRADE_FILE_BUFFER_SIZE)
    );
    e.set(this, NiSourceTexture::m_pFile, file);
    if file == 0 {
        return;
    }
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    e.vcall(data, SLOT_RENDERER_DATA_UPGRADE, &args![this]);
    let file = e.get(this, NiSourceTexture::m_pFile);
    if file != 0 {
        e.vcall(file, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
    }
    e.set(this, NiSourceTexture::m_pFile, 0);
}

// Typed from 00a60100
pub fn degrade(e: &mut Engine, this: Ptr<NiSourceTexture>) {
    let data = e.get(this, NiSourceTexture::m_pkRendererData);
    if data != 0 && e.mem.u8(data + RENDERER_DATA_STATE) == STATE_DEGRADE {
        e.vcall(data, SLOT_RENDERER_DATA_DEGRADE, &args![this]);
    }
}

// Typed from 00a60160
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_fca0,
        destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SOURCE_TEXTURE_SIZE);
    }
    this
}

// Typed from 00a60180
pub fn load_binary(e: &mut Engine, this: Ptr<NiSourceTexture>, stream: Ptr) {
    let base = this.addr();
    let stream_addr = stream.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x00a4_7350,
        crate::animation::forwarding::ni_sequence_stream_helper_load_binary(
            e,
            Ptr::new(base),
            stream
        )
    );
    add_ref(e, base);
    e.with_stack(0x11c, |e, frame| {
        let frame = frame.addr();
        let byte_03 = frame + 0x03;
        let found = frame + 0x04;
        let external = frame + 0x0b;
        let word_0c = frame + 0x0c;
        let byte_12 = frame + 0x12;
        let old_external = frame + 0x13;
        let path = frame + 0x14;
        let version = e.mem.u32(stream_addr + STREAM_VERSION);
        e.mem.set_u8(external, 0);
        e.mem.set_u32(found, 1);
        let name_slot = base + FIELD_FILENAME;
        if version < VERSION_10_0_1_4 {
            stream_io(e, stream, false, old_external, 1, found, 1);
            if e.mem.u8(old_external) != 0 {
                typed_call!(
                    super::FAMILY,
                    0x00a6_4ea0,
                    super::stream::load_c_string_as_fixed_string(
                        e,
                        stream.cast(),
                        Ptr::new(name_slot)
                    )
                );
                release_and_clear(e, base + FIELD_PIXEL_DATA);
                e.mem.set_u8(external, 1);
                typed_call!(
                    super::FAMILY,
                    0x00a6_4700,
                    super::stream::set_number_of_link_ids(e, stream.cast(), 0u32)
                );
            } else {
                let old = e.mem.u32(name_slot);
                if old != 0 {
                    let handle = e.call(FIXED_STRING_FROM, &args![0u32]).u32();
                    e.mem.set_u32(name_slot, handle);
                    name_release(e, old);
                }
                e.mem.set_u32(found, 1);
                stream_io(e, stream, false, byte_03, 1, found, 1);
                if e.mem.u8(byte_03) == 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4700,
                        super::stream::set_number_of_link_ids(e, stream.cast(), 0u32)
                    );
                } else {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_4700,
                        super::stream::set_number_of_link_ids(e, stream.cast(), 1u32)
                    );
                    typed_call!(
                        super::FAMILY,
                        0x00a6_45b0,
                        super::stream::read_link_id(e, stream.cast())
                    );
                }
            }
            release_and_clear(e, base + FIELD_PERSISTENT_DATA);
        } else {
            stream_io(e, stream, false, external, 1, found, 1);
            if version < VERSION_20_1_0_1 {
                typed_call!(
                    super::FAMILY,
                    0x00a6_4ea0,
                    super::stream::load_c_string_as_fixed_string(
                        e,
                        stream.cast(),
                        Ptr::new(name_slot)
                    )
                );
            } else {
                typed_call!(
                    super::FAMILY,
                    0x00a6_4df0,
                    super::stream::load_fixed_string(e, stream.cast(), Ptr::new(name_slot))
                );
            }
            typed_call!(
                super::FAMILY,
                0x00a6_4700,
                super::stream::set_number_of_link_ids(e, stream.cast(), 1u32)
            );
            typed_call!(
                super::FAMILY,
                0x00a6_45b0,
                super::stream::read_link_id(e, stream.cast())
            );
        }
        if e.mem.u32(name_slot) != 0 {
            typed_call!(
                super::FAMILY,
                0x00a7_6960,
                image_converter::convert_filename_to_platform_specific_fixed(
                    e,
                    Ptr::new(name_slot),
                    Ptr::new(base + FIELD_PLATFORM_FILENAME)
                )
            );
        }
        let platform_slot = base + FIELD_PLATFORM_FILENAME;
        let mut release_found = true;
        if e.mem.u8(external) != 0 {
            let platform = e.mem.u32(platform_slot);
            typed_call!(
                super::FAMILY,
                0x00a6_36f0,
                super::stream::set_file_path(e, stream.cast(), Ptr::new(platform))
            );
            e.mem.set_u8(LOOKING_FOR_FILE, 1);
            e.mem.set_u32(found, 0);
            loop {
                let more = typed_call!(
                    super::FAMILY,
                    0x00a6_36b0,
                    super::stream::take_default_path(
                        e,
                        stream.cast(),
                        Ptr::new(path),
                        PATH_BUFFER_SIZE
                    )
                );
                if !more {
                    break;
                }
                typed_call!(
                    super::FAMILY,
                    0x00a6_33d0,
                    super::stream::get_texture(e, stream.cast(), path, Ptr::new(found))
                );
                if e.mem.u32(found) != 0 {
                    break;
                }
            }
            if e.mem.u32(found) != 0 {
                let old = e.mem.u32(platform_slot);
                if old != path {
                    let handle = e.call(FIXED_STRING_FROM, &args![path]).u32();
                    e.mem.set_u32(platform_slot, handle);
                    name_release(e, old);
                }
                let texture = e.mem.u32(found);
                e.vcall(stream_addr, SLOT_STREAM_FOUND_TEXTURE, &args![texture]);
            } else {
                e.mem.set_u8(LOOKING_FOR_FILE, 1);
                let mut more = typed_call!(
                    super::FAMILY,
                    0x00a6_36b0,
                    super::stream::take_default_path(
                        e,
                        stream.cast(),
                        Ptr::new(path),
                        PATH_BUFFER_SIZE
                    )
                );
                while more {
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00aa_1a30,
                        crate::crt::ni_file::access(e, path, 0)
                    ) {
                        typed_call!(
                            crate::animation::FAMILY,
                            0x00a2_e750,
                            crate::animation::controller_manager::fixed_string_assign_chars(
                                e,
                                Ptr::new(platform_slot),
                                path
                            )
                        );
                        typed_call!(
                            super::FAMILY,
                            0x00a6_33b0,
                            super::stream::set_texture(e, stream.cast(), this.addr())
                        );
                        break;
                    }
                    more = typed_call!(
                        super::FAMILY,
                        0x00a6_36b0,
                        super::stream::take_default_path(
                            e,
                            stream.cast(),
                            Ptr::new(path),
                            PATH_BUFFER_SIZE
                        )
                    );
                }
            }
        } else {
            let platform = e.mem.u32(platform_slot);
            if platform == empty_fixed_string(e) {
                release_found = false;
            } else {
                e.mem.set_u32(found, 0);
                typed_call!(
                    super::FAMILY,
                    0x00a6_33d0,
                    super::stream::get_texture(e, stream.cast(), platform, Ptr::new(found))
                );
                let texture = e.mem.u32(found);
                if texture == 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00a6_33b0,
                        super::stream::set_texture(e, stream.cast(), this.addr())
                    );
                } else {
                    e.vcall(stream_addr, SLOT_STREAM_FOUND_TEXTURE, &args![texture]);
                }
            }
        }
        if release_found {
            let texture = e.mem.u32(found);
            if texture != 0 {
                release_ref(e, texture);
            }
        }
        e.mem.set_u32(found, 4);
        stream_io(e, stream, false, word_0c, 4, found, 1);
        let layout = e.mem.u32(word_0c);
        e.set(this, NiSourceTexture::m_ePixelLayout, layout);
        e.mem.set_u32(word_0c, 4);
        stream_io(e, stream, false, found, 4, word_0c, 1);
        let mipmap = e.mem.u32(found);
        e.set(this, NiSourceTexture::m_eMipMapped, mipmap);
        e.mem.set_u32(word_0c, 4);
        stream_io(e, stream, false, found, 4, word_0c, 1);
        let alpha = e.mem.u32(found);
        e.set(this, NiSourceTexture::m_eAlphaFmt, alpha);
        let version = e.mem.u32(stream_addr + STREAM_VERSION);
        let old_layout = if version < VERSION_3_3_0_12 {
            Some(4)
        } else if version < VERSION_5_0_0_1 {
            Some(5)
        } else {
            None
        };
        if let Some(old_layout) = old_layout {
            if e.get(this, NiSourceTexture::m_ePixelLayout) == old_layout {
                e.set(this, NiSourceTexture::m_ePixelLayout, DEFAULT_PIXEL_LAYOUT);
            }
        }
        e.mem.set_u32(word_0c, 1);
        stream_io(e, stream, false, byte_12, 1, word_0c, 1);
        let value = u8::from(e.mem.u8(byte_12) != 0);
        e.set(this, NiSourceTexture::m_bStatic, value);
        if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_10_1_0_103 {
            e.mem.set_u32(word_0c, 1);
            stream_io(e, stream, false, byte_03, 1, word_0c, 1);
            let value = u8::from(e.mem.u8(byte_03) != 0);
            e.set(this, NiSourceTexture::m_bLoadDirectToRendererHint, value);
        }
        if e.mem.u32(stream_addr + STREAM_VERSION) >= VERSION_20_2_0_4 {
            e.mem.set_u32(word_0c, 1);
            stream_io(e, stream, false, byte_03, 1, word_0c, 1);
            let value = u8::from(e.mem.u8(byte_03) != 0);
            e.set(this, NiSourceTexture::m_bSrcRendererDataIsPersistent, value);
        }
    });
    release_ref(e, base);
}

// Typed from 00a60600
pub fn save_binary(e: &mut Engine, this: Ptr<NiSourceTexture>, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(
            e,
            Ptr::new(this.addr()),
            stream
        )
    );
    let external = e.get(this, NiSourceTexture::m_spPersistentSrcRendererData) == 0
        && e.get(this, NiSourceTexture::m_spSrcPixelData) == 0;
    write_byte(e, stream, u8::from(external));
    typed_call!(
        super::FAMILY,
        0x00a6_41f0,
        super::stream::save_fixed_string(e, stream.cast(), Ptr::new(this.addr() + FIELD_FILENAME))
    );
    let linked = if e.get(this, NiSourceTexture::m_bSrcRendererDataIsPersistent) != 0 {
        e.get(this, NiSourceTexture::m_spPersistentSrcRendererData)
    } else {
        e.get(this, NiSourceTexture::m_spSrcPixelData)
    };
    e.vcall(stream.addr(), SLOT_STREAM_SAVE_LINK_ID, &args![linked]);
    stream_io_stack(e, stream, true, this.addr() + 0x18, 4);
    stream_io_stack(e, stream, true, this.addr() + 0x20, 4);
    stream_io_stack(e, stream, true, this.addr() + 0x1c, 4);
    let value = e.get(this, NiSourceTexture::m_bStatic);
    write_byte(e, stream, value);
    let value = e.get(this, NiSourceTexture::m_bLoadDirectToRendererHint);
    write_byte(e, stream, value);
    let value = e.get(this, NiSourceTexture::m_bSrcRendererDataIsPersistent);
    write_byte(e, stream, value);
}

// Typed from 00a60770
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiSourceTexture>, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a6_2a40,
        texture::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    append_viewer_class_name(e, SOURCE_TEXTURE_RTTI, strings);
    let platform_name = e.get(this, NiSourceTexture::m_kPlatformFilename);
    let text = viewer_str(e, LABEL_FILE, Ptr::new(platform_name));
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00a5_f8b0,
            create_renderer_data(Ptr<NiSourceTexture>) -> bool
        ),
        entry!(0x00a5_f940, get_width(Ptr<NiSourceTexture>) -> u32),
        entry!(0x00a5_f970, get_height(Ptr<NiSourceTexture>) -> u32),
        entry!(0x00a5_f9a0, link_object(Ptr<NiSourceTexture>, Ptr)),
        entry!(0x00a5_fa50, preload_locked(Ptr<NiSourceTexture>, u32)),
        entry!(
            0x00a5_fa90,
            register_streamables(Ptr<NiSourceTexture>, Ptr) -> u8
        ),
        entry!(
            0x00a5_fae0,
            is_equal(Ptr<NiSourceTexture>, Ptr<NiSourceTexture>) -> bool
        ),
        entry!(0x00a5_fba0, set_filename(Ptr<NiSourceTexture>, Ptr)),
        entry!(
            0x00a5_fc10,
            construct(Ptr<NiSourceTexture>) -> Ptr<NiSourceTexture>
        ),
        entry!(0x00a5_fc80, get_rtti() -> Ptr),
        entry!(0x00a5_fc90, get_filename(Ptr<NiSourceTexture>) -> Ptr),
        entry!(0x00a5_fca0, destruct(Ptr<NiSourceTexture>)),
        entry!(0x00a5_fd70, create(Ptr, Ptr, u32, u32) -> Ptr<NiSourceTexture>),
        entry!(0x00a5_ff10, create_from_pixel_data(Ptr, Ptr, Ptr) -> Ptr<NiSourceTexture>),
        entry!(0x00a5_ffe0, load_pixel_data_from_file(Ptr<NiSourceTexture>)),
        entry!(0x00a6_0070, create_object() -> Ptr<NiSourceTexture>),
        entry!(0x00a6_0090, upgrade(Ptr<NiSourceTexture>)),
        entry!(0x00a6_0100, degrade(Ptr<NiSourceTexture>)),
        entry!(0x00a6_0160, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a6_0180, load_binary(Ptr<NiSourceTexture>, Ptr)),
        entry!(0x00a6_0600, save_binary(Ptr<NiSourceTexture>, Ptr)),
        entry!(0x00a6_0770, get_viewer_strings(Ptr<NiSourceTexture>, Ptr)),
    ]
}
