//! `NiExtraData`: constructors, destructor, copying, equality, streaming and viewer strings.

use super::helpers::{
    append_viewer_class_name, append_viewer_text, empty_fixed_string, name_add_ref, name_release,
    ni_alloc, ni_new, ni_sized_delete, stream_io_one,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiExtraData` vtable, size, RTTI record and field offsets.
const EXTRA_DATA_VTABLE: u32 = 0x0109_da1c;
const EXTRA_DATA_SIZE: u32 = 0x0c;
const EXTRA_DATA_RTTI: u32 = 0x011f_4a80;
const EXTRA_DATA_NAME: u32 = 0x08;
const LEGACY_BINARY_EXTRA_SIZE: u32 = 0x14;

/// `NiStream` version thresholds and offsets.
const STREAM_FILE_VERSION: u32 = 0xd8;
const NAMED_EXTRA_DATA_VERSION: u32 = 0x0500_000b;
const FIXED_STRING_VERSION: u32 = 0x1401_0001;

/// Vtable slots.
const SLOT_GET_RTTI: u32 = 0x08;
const SLOT_REGISTER_STRING: u32 = 0x20;
const SLOT_REGISTER_OBJECT: u32 = 0x28;

const TEXT_M_PC_NAME: u32 = 0x0109_7790;

/// Replaces the fixed-string handle at `slot` with `handle` when they differ.
fn set_name_handle(e: &mut Engine, slot: u32, handle: u32) {
    if e.mem.u32(slot) != handle {
        name_add_ref(e, handle);
        let old = e.mem.u32(slot);
        name_release(e, old);
        e.mem.set_u32(slot, handle);
    }
}

/// Initializes an `NiExtraData` at `block` with the empty fixed-string name.
fn init_default(e: &mut Engine, block: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, EXTRA_DATA_VTABLE);
    let empty = empty_fixed_string(e);
    e.mem.set_u32(block + EXTRA_DATA_NAME, empty);
}

// Typed from 00a7b290
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    if !typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    ) {
        return false;
    }
    e.vcall(
        stream.addr(),
        SLOT_REGISTER_STRING,
        &args![this.addr() + EXTRA_DATA_NAME],
    )
    .bool()
}

// Typed from 00a7b2c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    typed_call!(
        super::FAMILY,
        0x00a6_41f0,
        super::stream::save_fixed_string(e, stream.cast(), Ptr::new(this.addr() + EXTRA_DATA_NAME))
    );
}

// Typed from 00a7b2e0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    init_default(e, this.addr());
    this
}

// Typed from 00a7b300
pub fn destruct(e: &mut Engine, this: Ptr) {
    destruct_body(e, this);
}

fn destruct_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EXTRA_DATA_VTABLE);
    let name = e.mem.u32(this.addr() + EXTRA_DATA_NAME);
    name_release(e, name);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a7b330
pub fn copy_members(e: &mut Engine, this: Ptr, dest: Ptr, cloning: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_d450,
        object::copy_members(e, this, dest, Ptr::new(cloning))
    );
    let name = e.mem.u32(this.addr() + EXTRA_DATA_NAME);
    set_name_handle(e, dest.addr() + EXTRA_DATA_NAME, name);
}

// Typed from 00a7b380
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, EXTRA_DATA_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    init_default(e, block);
    Ptr::new(block)
}

// Typed from 00a7b3b0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    if e.mem.u32(stream.addr() + STREAM_FILE_VERSION) < NAMED_EXTRA_DATA_VERSION {
        let linked = typed_call!(
            super::FAMILY,
            0x00a6_3430,
            super::stream::get_object_from_link_id(e, stream.cast())
        );
        e.mem.set_u32(this.addr() + EXTRA_DATA_NAME, linked);
    }
}

// Typed from 00a7b3d0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    let base = typed_call!(
        super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other); registers this, other
    );
    if !base.bool() {
        return base.u32();
    }
    let name = e.mem.u32(this.addr() + EXTRA_DATA_NAME);
    let equal = name == e.mem.u32(other.addr().wrapping_add(EXTRA_DATA_NAME));
    (name & 0xffff_ff00) | u32::from(equal)
}

// Typed from 00a7b400
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    destruct_body(e, this);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), EXTRA_DATA_SIZE);
    }
    this
}

// Typed from 00a7b440
pub fn construct_with_name(e: &mut Engine, this: Ptr, name: Ptr) -> Ptr {
    init_default(e, this.addr());
    let handle = e.mem.u32(name.addr());
    set_name_handle(e, this.addr() + EXTRA_DATA_NAME, handle);
    this
}

// Typed from 00a7b4a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    let version = e.mem.u32(stream.addr() + STREAM_FILE_VERSION);
    if version >= NAMED_EXTRA_DATA_VERSION {
        let name = this.addr().wrapping_add(EXTRA_DATA_NAME);
        if version < FIXED_STRING_VERSION {
            typed_call!(
                super::FAMILY,
                0x00a6_4ea0,
                super::stream::load_c_string_as_fixed_string(e, stream.cast(), Ptr::new(name))
            );
        } else {
            typed_call!(
                super::FAMILY,
                0x00a6_4df0,
                super::stream::load_fixed_string(e, stream.cast(), Ptr::new(name))
            );
        }
        return;
    }
    typed_call!(
        super::FAMILY,
        0x00a6_45b0,
        super::stream::read_link_id(e, stream.cast())
    );
    let size = e.with_stack(8, |e, slots| {
        let buffer = slots.addr();
        let count = buffer + 4;
        e.mem.set_u32(buffer, stream.addr());
        stream_io_one(e, stream, false, buffer, 4, count, 4);
        e.mem.u32(buffer)
    });
    if size == 0 || this.is_null() {
        return;
    }
    if e.vcall(this.addr(), SLOT_GET_RTTI, &[]).u32() != EXTRA_DATA_RTTI {
        return;
    }
    let buffer = ni_alloc(e, size);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a4_71d0,
        crate::dispatch::object_callbacks::ni_stream_load_binary_u8(e, stream, buffer, size)
    );
    let block = ni_new(e, LEGACY_BINARY_EXTRA_SIZE);
    if block == 0 {
        return;
    }
    let made = typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_9f50,
        crate::cell_refs::operations::tesland_destruct(e, Ptr::new(block), size, buffer)
    )
    .addr();
    if made != 0 {
        e.vcall(stream.addr(), SLOT_REGISTER_OBJECT, &args![made]);
    }
}

// Typed from 00a7b580
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    append_viewer_class_name(e, EXTRA_DATA_RTTI, strings);
    let handle = e.mem.u32(this.addr() + EXTRA_DATA_NAME);
    let text = super::helpers::viewer_str(e, TEXT_M_PC_NAME, Ptr::new(handle));
    append_viewer_text(e, strings, text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a7_b290, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a7_b2c0, save_binary(Ptr, Ptr)),
        entry!(0x00a7_b2e0, construct(Ptr) -> Ptr),
        entry!(0x00a7_b300, destruct(Ptr)),
        entry!(0x00a7_b330, copy_members(Ptr, Ptr, u32)),
        entry!(0x00a7_b380, create_object() -> Ptr),
        entry!(0x00a7_b3b0, link_object(Ptr, Ptr)),
        entry!(0x00a7_b3d0, is_equal(Ptr, Ptr) -> u32),
        entry!(0x00a7_b400, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a7_b440, construct_with_name(Ptr, Ptr) -> Ptr),
        entry!(0x00a7_b4a0, load_binary(Ptr, Ptr)),
        entry!(0x00a7_b580, get_viewer_strings(Ptr, Ptr)),
    ]
}
