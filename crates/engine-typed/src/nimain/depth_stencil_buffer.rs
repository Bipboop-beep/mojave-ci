//! `NiDepthStencilBuffer` (`gamebryo-024`, 2 functions): RTTI and scalar deleting destructor.

use super::helpers::{assign_ref_counted, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DEPTH_STENCIL_BUFFER_RTTI: u32 = 0x011f_603c;
const NI_DEPTH_STENCIL_BUFFER_VTABLE: u32 = 0x010a_2084;
const NI_DEPTH_STENCIL_BUFFER_SIZE: u32 = 0x14;
const FORMAT_KIND_DEPTH_STENCIL: u32 = 0xf;
const SLOT_SETUP_DEPTH_STENCIL: u32 = 0x94;
const SLOT_FIND_FORMAT: u32 = 0x94;

fn pixel_data_word(e: &Engine, buffer: u32, offset: u32) -> u32 {
    let data = e.mem.u32(buffer + 0x10);
    if data == 0 {
        0
    } else {
        e.mem.u32(data + offset)
    }
}

fn alloc_depth_stencil_buffer(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_DEPTH_STENCIL_BUFFER_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::render::FAMILY,
        0x00a8_f190,
        crate::render::buffer_2d::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_DEPTH_STENCIL_BUFFER_VTABLE);
    block
}

// Typed from 00a9fe50
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_DEPTH_STENCIL_BUFFER_RTTI)
}

// Typed from 00a9fe60
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_DEPTH_STENCIL_BUFFER_VTABLE);
    typed_call!(
        crate::render::FAMILY,
        0x00a8_f1c0,
        crate::render::buffer_2d::destructor(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_DEPTH_STENCIL_BUFFER_SIZE);
    }
    this
}

// Typed from 00a9fe90
pub fn create_from_format(
    e: &mut Engine,
    width: u32,
    height: u32,
    _unused_2: u32,
    format: Ptr,
    extra: u32,
) -> Ptr {
    if e.mem.u32(format.addr().wrapping_add(4)) != FORMAT_KIND_DEPTH_STENCIL {
        return Ptr::NULL;
    }
    let buffer = alloc_depth_stencil_buffer(e);
    let vtable = e.mem.u32(buffer);
    let slot = e.mem.u32(vtable.wrapping_add(SLOT_SETUP_DEPTH_STENCIL));
    e.mem.set_u32(buffer.wrapping_add(8), width);
    e.mem.set_u32(buffer.wrapping_add(0xc), height);
    if !e.call(slot, &args![buffer, format, extra]).bool() {
        e.vcall(buffer, 0, &args![1u32]);
        return Ptr::NULL;
    }
    Ptr::new(buffer)
}

// Typed from 00a9ff00
pub fn create_for_buffer(e: &mut Engine, buffer: Ptr, renderer: Ptr) -> Ptr {
    let buffer = buffer.addr();
    let renderer = renderer.addr();
    if buffer == 0 || renderer == 0 {
        return Ptr::NULL;
    }
    let source = pixel_data_word(e, buffer, 0xc);
    let format = e
        .vcall(renderer, SLOT_FIND_FORMAT, &args![source, 0x20u32, 8u32])
        .u32();
    let data = pixel_data_word(e, buffer, 0x10);
    let height = e.mem.u32(buffer + 0xc);
    let width = e.mem.u32(buffer + 8);
    typed_call!(
        super::FAMILY,
        0x00a9_fe90,
        create_from_format(e, width, height, renderer, Ptr::new(format), data)
    )
}

// Typed from 00a9ff60
pub fn create_with_renderer_data(e: &mut Engine, width: u32, height: u32, object: Ptr) -> Ptr {
    let buffer = alloc_depth_stencil_buffer(e);
    e.mem.set_u32(buffer.wrapping_add(8), width);
    e.mem.set_u32(buffer.wrapping_add(0xc), height);
    assign_ref_counted(e, buffer.wrapping_add(0x10), object.addr());
    Ptr::new(buffer)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_fe50, get_rtti() -> Ptr),
        entry!(0x00a9_fe60, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00a9_fe90,
            create_from_format(u32, u32, u32, Ptr, u32) -> Ptr
        ),
        entry!(0x00a9_ff00, create_for_buffer(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_ff60, create_with_renderer_data(u32, u32, Ptr) -> Ptr),
    ]
}
