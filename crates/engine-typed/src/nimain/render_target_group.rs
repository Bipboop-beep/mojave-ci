//! `NiRenderTargetGroup`: constructors, destructors, buffer attachment, queries and viewer strings
//! (`00ee8460`..`00ee8800`, 21 functions).

use super::helpers::{
    append_viewer_class_name, assign_ref_counted, ni_new, ni_sized_delete, release_ref,
};
use super::object;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const RENDER_TARGET_GROUP_RTTI: u32 = 0x0127_08ec;
const RENDER_TARGET_GROUP_VTABLE: u32 = 0x0110_10ec;
const RENDER_TARGET_GROUP_SIZE: u32 = 0x28;

const FIELD_RESOLVE_DEPTH_MODE: u32 = 0x08;
const FIELD_BUFFERS: u32 = 0x0c;
const FIELD_NUM_BUFFERS: u32 = 0x1c;
const FIELD_DEPTH_STENCIL: u32 = 0x20;
const FIELD_RENDERER_DATA: u32 = 0x24;

const MAX_BUFFERS: u32 = 4;

const BUFFER_WIDTH: u32 = 0x08;
const BUFFER_HEIGHT: u32 = 0x0c;
const BUFFER_RENDERER_DATA: u32 = 0x10;
const BUFFER_DATA_PIXEL_FORMAT: u32 = 0x0c;

const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_ATTACH_BUFFER: u32 = 0xa8;
const SLOT_ATTACH_DEPTH_STENCIL: u32 = 0xac;
const SLOT_SET_RENDERER_DATA: u32 = 0xc4;
const SLOT_RENDERER_MAX_BUFFERS: u32 = 0xd8;

fn buffer_at(e: &Engine, this: Ptr, index: u32) -> u32 {
    e.mem.u32(
        this.addr()
            .wrapping_add(FIELD_BUFFERS)
            .wrapping_add(index.wrapping_mul(4)),
    )
}

fn buffer_field_or_zero(e: &Engine, buffer: u32, offset: u32) -> u32 {
    if buffer == 0 {
        0
    } else {
        e.mem.u32(buffer + offset)
    }
}

fn buffer_pixel_format(e: &Engine, buffer: u32) -> u32 {
    if buffer == 0 {
        return 0;
    }
    let data = e.mem.u32(buffer + BUFFER_RENDERER_DATA);
    if data == 0 {
        return 0;
    }
    e.mem.u32(data + BUFFER_DATA_PIXEL_FORMAT)
}

// Typed from 00ee8460
pub fn set_renderer_data(e: &mut Engine, this: Ptr, data: Ptr) {
    let old = e.mem.u32(this.addr() + FIELD_RENDERER_DATA);
    if old != 0 {
        e.vcall(old, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
    }
    e.mem
        .set_u32(this.addr() + FIELD_RENDERER_DATA, data.addr());
}

// Typed from 00ee8490
pub fn get_width(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    buffer_field_or_zero(e, buffer_at(e, this, index), BUFFER_WIDTH)
}

// Typed from 00ee84b0
pub fn get_height(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    buffer_field_or_zero(e, buffer_at(e, this, index), BUFFER_HEIGHT)
}

// Typed from 00ee84d0
pub fn get_depth_stencil_width(e: &mut Engine, this: Ptr) -> u32 {
    buffer_field_or_zero(
        e,
        e.mem.u32(this.addr() + FIELD_DEPTH_STENCIL),
        BUFFER_WIDTH,
    )
}

// Typed from 00ee84e0
pub fn get_depth_stencil_height(e: &mut Engine, this: Ptr) -> u32 {
    buffer_field_or_zero(
        e,
        e.mem.u32(this.addr() + FIELD_DEPTH_STENCIL),
        BUFFER_HEIGHT,
    )
}

// Typed from 00ee84f0
pub fn get_buffer(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    buffer_at(e, this, index)
}

// Typed from 00ee8500
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    let at = this.addr();
    e.mem.set_u8(at + FIELD_RESOLVE_DEPTH_MODE, 0);
    e.mem.set_u32(at, RENDER_TARGET_GROUP_VTABLE);
    for offset in (FIELD_BUFFERS..=FIELD_RENDERER_DATA).step_by(4) {
        e.mem.set_u32(at + offset, 0);
    }
    this
}

// Typed from 00ee8530
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RENDER_TARGET_GROUP_RTTI)
}

// Typed from 00ee8540
pub fn get_resolve_depth_buffer_mode(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + FIELD_RESOLVE_DEPTH_MODE)
}

// Typed from 00ee8550
pub fn set_resolve_depth_buffer_mode(e: &mut Engine, this: Ptr, mode: u8) {
    e.mem.set_u8(this.addr() + FIELD_RESOLVE_DEPTH_MODE, mode);
}

// Typed from 00ee8560
pub fn destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let data = e.mem.u32(at + FIELD_RENDERER_DATA);
    e.mem.set_u32(at, RENDER_TARGET_GROUP_VTABLE);
    if data != 0 {
        e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
    }
    let depth_stencil = e.mem.u32(at + FIELD_DEPTH_STENCIL);
    if depth_stencil != 0 {
        release_ref(e, depth_stencil);
    }
    for index in (0..MAX_BUFFERS).rev() {
        let buffer = buffer_at(e, this, index);
        if buffer != 0 {
            release_ref(e, buffer);
        }
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00ee85e0
pub fn get_pixel_format(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    buffer_pixel_format(e, buffer_at(e, this, index))
}

// Typed from 00ee8600
pub fn get_depth_stencil_pixel_format(e: &mut Engine, this: Ptr) -> u32 {
    buffer_pixel_format(e, e.mem.u32(this.addr() + FIELD_DEPTH_STENCIL))
}

// Typed from 00ee8620
pub fn attach_buffer(e: &mut Engine, this: Ptr, buffer: Ptr, index: u32) -> bool {
    e.vcall(this.addr(), SLOT_SET_RENDERER_DATA, &args![0u32]);
    if index >= e.mem.u32(this.addr() + FIELD_NUM_BUFFERS) {
        return false;
    }
    let slot = this
        .addr()
        .wrapping_add(FIELD_BUFFERS)
        .wrapping_add(index.wrapping_mul(4));
    assign_ref_counted(e, slot, buffer.addr());
    true
}

// Typed from 00ee8690
pub fn attach_depth_stencil_buffer(e: &mut Engine, this: Ptr, buffer: Ptr) -> bool {
    e.vcall(this.addr(), SLOT_SET_RENDERER_DATA, &args![0u32]);
    assign_ref_counted(e, this.addr() + FIELD_DEPTH_STENCIL, buffer.addr());
    true
}

// Typed from 00ee86e0
pub fn get_buffer_renderer_data(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    buffer_field_or_zero(e, buffer_at(e, this, index), BUFFER_RENDERER_DATA)
}

// Typed from 00ee8700
pub fn get_depth_stencil_buffer_renderer_data(e: &mut Engine, this: Ptr) -> u32 {
    buffer_field_or_zero(
        e,
        e.mem.u32(this.addr() + FIELD_DEPTH_STENCIL),
        BUFFER_RENDERER_DATA,
    )
}

// Typed from 00ee8710
pub fn create_with_count(e: &mut Engine, count: u32, renderer: Ptr) -> Ptr {
    if renderer.is_null() {
        return Ptr::NULL;
    }
    let most = e
        .vcall(renderer.addr(), SLOT_RENDERER_MAX_BUFFERS, &args![])
        .u32();
    if most < count || count > MAX_BUFFERS {
        return Ptr::NULL;
    }
    let memory = ni_new(e, RENDER_TARGET_GROUP_SIZE);
    let group = if memory != 0 {
        typed_call!(super::FAMILY, 0x00ee_8500, construct(e, Ptr::new(memory)))
    } else {
        Ptr::NULL
    };
    e.mem
        .set_u32(group.addr().wrapping_add(FIELD_NUM_BUFFERS), count);
    group
}

// Typed from 00ee8760
pub fn create_with_buffer(e: &mut Engine, buffer: Ptr, renderer: Ptr, depth_stencil: Ptr) -> Ptr {
    if renderer.is_null() || buffer.is_null() {
        return Ptr::NULL;
    }
    let most = e
        .vcall(renderer.addr(), SLOT_RENDERER_MAX_BUFFERS, &args![])
        .u32();
    if most < 1 {
        return Ptr::NULL;
    }
    let memory = ni_new(e, RENDER_TARGET_GROUP_SIZE);
    let group = if memory != 0 {
        typed_call!(super::FAMILY, 0x00ee_8500, construct(e, Ptr::new(memory)))
    } else {
        Ptr::NULL
    };
    let vtable = e.mem.u32(group.addr());
    let attach = e.mem.u32(vtable + SLOT_ATTACH_BUFFER);
    e.mem
        .set_u32(group.addr().wrapping_add(FIELD_NUM_BUFFERS), 1);
    e.call(attach, &args![group, buffer, 0u32]);
    if !depth_stencil.is_null() {
        e.vcall(
            group.addr(),
            SLOT_ATTACH_DEPTH_STENCIL,
            &args![depth_stencil],
        );
    }
    group
}

// Typed from 00ee87e0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00ee_8560, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDER_TARGET_GROUP_SIZE);
    }
    this
}

// Typed from 00ee8800
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    append_viewer_class_name(e, RENDER_TARGET_GROUP_RTTI, strings);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00ee_8460, set_renderer_data(Ptr, Ptr)),
        entry!(0x00ee_8490, get_width(Ptr, u32) -> u32),
        entry!(0x00ee_84b0, get_height(Ptr, u32) -> u32),
        entry!(0x00ee_84d0, get_depth_stencil_width(Ptr) -> u32),
        entry!(0x00ee_84e0, get_depth_stencil_height(Ptr) -> u32),
        entry!(0x00ee_84f0, get_buffer(Ptr, u32) -> u32),
        entry!(0x00ee_8500, construct(Ptr) -> Ptr),
        entry!(0x00ee_8530, get_rtti() -> Ptr),
        entry!(0x00ee_8540, get_resolve_depth_buffer_mode(Ptr) -> u8),
        entry!(0x00ee_8550, set_resolve_depth_buffer_mode(Ptr, u8)),
        entry!(0x00ee_8560, destruct(Ptr)),
        entry!(0x00ee_85e0, get_pixel_format(Ptr, u32) -> u32),
        entry!(0x00ee_8600, get_depth_stencil_pixel_format(Ptr) -> u32),
        entry!(0x00ee_8620, attach_buffer(Ptr, Ptr, u32) -> bool),
        entry!(0x00ee_8690, attach_depth_stencil_buffer(Ptr, Ptr) -> bool),
        entry!(0x00ee_86e0, get_buffer_renderer_data(Ptr, u32) -> u32),
        entry!(0x00ee_8700, get_depth_stencil_buffer_renderer_data(Ptr) -> u32),
        entry!(0x00ee_8710, create_with_count(u32, Ptr) -> Ptr),
        entry!(0x00ee_8760, create_with_buffer(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00ee_87e0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00ee_8800, get_viewer_strings(Ptr, Ptr)),
    ]
}
