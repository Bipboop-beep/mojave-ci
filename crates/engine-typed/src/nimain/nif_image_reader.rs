//! `NiNIFImageReader`: constructor, destructor, deleting destructor, `CanReadFile`,
//! `ReadHeader` and `ReadFile`.

use super::helpers::{
    add_ref, release_ref, DELETE_CRITICAL_SECTION, ENTER_CRITICAL_SECTION,
    INITIALIZE_CRITICAL_SECTION, LEAVE_CRITICAL_SECTION,
};
use super::palette::memory_deallocate;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// Vtables for `NiImageReader` and `NiNIFImageReader`.
const NI_IMAGE_READER_VTABLE: u32 = 0x0109_f3d0;
const NI_NIF_IMAGE_READER_VTABLE: u32 = 0x0109_f3e4;

const STREAM_LOAD_SLOT: u32 = 0x4;

/// `".nif"` literal and `NiPixelData::ms_RTTI`.
const TEXT_NIF: u32 = 0x0102_0e98;
const NI_PIXEL_DATA_RTTI: u32 = 0x011f_4a90;
const RTTI_BASE: u32 = 0x4;

/// Field offsets in `NiNIFImageReader`.
const LOCK: u32 = 0x80;
const STREAM: u32 = 0x100;
const TOP_OBJECTS_BASE: u32 = 0x320;
const TOP_OBJECTS_COUNT: u32 = 0x328;

/// Vtable slots.
const GET_RTTI_SLOT: u32 = 0x8;
const READ_FILE_SLOT: u32 = 0x8;

/// `NiPixelFormat` size in 32-bit words (0x44 / 4).
const PIXEL_FORMAT_WORDS: u32 = 0x11;

// Typed from 00a8ae50
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), NI_IMAGE_READER_VTABLE);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![this.addr() + LOCK]);
    e.mem.set_u32(this.addr(), NI_NIF_IMAGE_READER_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a6_6150,
        super::stream::construct(e, Ptr::new(this.addr() + STREAM))
    );
    this
}

// Typed from 00a8ada0
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_NIF_IMAGE_READER_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a6_5300,
        super::stream::destruct(e, Ptr::new(this.addr() + STREAM))
    );
    e.mem.set_u32(this.addr(), NI_IMAGE_READER_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![this.addr() + LOCK]);
}

// Typed from 00a8ad80
pub fn can_read_file(e: &mut Engine, _this: Ptr, extension: Ptr) -> bool {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1360,
        crate::crt::ni_system::ni_stricmp(e, extension.addr(), TEXT_NIF)
    ) == 0
}

// Typed from 00a8add0
#[allow(clippy::too_many_arguments)]
pub fn read_header(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    width: Ptr,
    height: Ptr,
    format: Ptr,
    mipmap: Ptr,
    faces: Ptr,
) -> bool {
    let data = e
        .vcall(this.addr(), READ_FILE_SLOT, &args![file, 0u32])
        .u32();
    if data == 0 {
        return false;
    }
    add_ref(e, data);
    let first_width = e.mem.u32(e.mem.u32(data + 0x54));
    e.mem.set_u32(width.addr(), first_width);
    let first_height = e.mem.u32(e.mem.u32(data + 0x58));
    e.mem.set_u32(height.addr(), first_height);
    for word in 0..PIXEL_FORMAT_WORDS {
        let value = e.mem.u32(data + 8 + 4 * word);
        e.mem.set_u32(format.addr() + 4 * word, value);
    }
    let levels = e.mem.u32(data + 0x60);
    e.mem.set_u8(mipmap.addr(), u8::from(levels > 1));
    let count = e.mem.u32(data + 0x6c);
    e.mem.set_u32(faces.addr(), count);
    release_ref(e, data);
    true
}

// Typed from 00a8ae80
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_NIF_IMAGE_READER_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00a6_5300,
        super::stream::destruct(e, Ptr::new(this.addr() + STREAM))
    );
    e.mem.set_u32(this.addr(), NI_IMAGE_READER_VTABLE);
    e.call(DELETE_CRITICAL_SECTION, &args![this.addr() + LOCK]);
    if flags & 1 != 0 {
        memory_deallocate(e, this.addr());
    }
    this
}

// Typed from 00a8aec0
pub fn read_file(e: &mut Engine, this: Ptr, file: Ptr, _unused: u32) -> Ptr {
    let reader = this.addr();
    let lock = reader + LOCK;
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let stream = reader + STREAM;
    typed_call!(
        super::FAMILY,
        0x00a6_44f0,
        super::stream::remove_all_objects(e, Ptr::new(stream))
    );
    e.vcall(stream, STREAM_LOAD_SLOT, &args![file]);
    if e.mem.u32(reader + TOP_OBJECTS_COUNT) == 1 {
        let object = e.mem.u32(e.mem.u32(reader + TOP_OBJECTS_BASE));
        if object != 0 {
            let mut rtti = e.vcall(object, GET_RTTI_SLOT, &args![]).u32();
            while rtti != 0 {
                if rtti == NI_PIXEL_DATA_RTTI {
                    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
                    return Ptr::new(object);
                }
                rtti = e.mem.u32(rtti + RTTI_BASE);
            }
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    Ptr::NULL
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_ad80, can_read_file(Ptr, Ptr) -> bool),
        entry!(0x00a8_ada0, destruct(Ptr)),
        entry!(
            0x00a8_add0,
            read_header(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
        ),
        entry!(0x00a8_ae50, construct(Ptr) -> Ptr),
        entry!(0x00a8_ae80, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_aec0, read_file(Ptr, Ptr, u32) -> Ptr),
    ]
}
