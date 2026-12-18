//! DX9 2D / depth-stencil buffer data and texture stage helpers (`gamebryo-059`, 35 functions
//! from `NiXenonRenderer/run_00e7cd50`: `00e7cd50`..`00e7ec90`).

use super::buffer_2d;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;

const VTABLE_2D_BUFFER_DATA: u32 = 0x010e_eed4;
const VTABLE_TEXTURE_BUFFER_DATA: u32 = 0x010e_efbc;
const VTABLE_IMPLICIT_BUFFER_DATA: u32 = 0x010e_f06c;
const VTABLE_IMPLICIT_DEPTH_DATA: u32 = 0x010e_f114;
const VTABLE_ADDITIONAL_DEPTH_DATA: u32 = 0x010e_f184;

const RTTI_TEXTURE_BUFFER_DATA: u32 = 0x0126_f5a4;
const RTTI_IMPLICIT_DEPTH_DATA: u32 = 0x0126_f5b4;
const RTTI_ADDITIONAL_DEPTH_DATA: u32 = 0x0126_f5c4;
const RTTI_IMPLICIT_BUFFER_DATA: u32 = 0x0126_f5e0;

const SIZE_2D_BUFFER_DATA: u32 = 0x20;
const SIZE_TEXTURE_BUFFER_DATA: u32 = 0x24;
const SIZE_ADDITIONAL_DEPTH_DATA: u32 = 0x28;
const SIZE_IMPLICIT_BUFFER_DATA: u32 = 0x5c;
const SURFACE_DESC_SIZE: u32 = 0x20;

const RENDERER_GLOBAL: u32 = 0x011f_4748;
const DIRECT3D_GLOBAL: u32 = 0x0126_f0d8;
const RENDER_TARGETS_CACHE: u32 = 0x0126_f580;
const DEPTH_SURFACE_CACHE: u32 = 0x0126_f590;
const MAX_RENDER_TARGETS: u32 = 0x0126_f594;
const INDEPENDENT_BIT_DEPTHS: u32 = 0x0126_f598;
const DEPTH_LIST_HEAD: u32 = 0x0126_f5cc;
const DEPTH_LIST_TAIL: u32 = 0x0126_f5d0;
const DEPTH_LIST_COUNT: u32 = 0x0126_f5d4;
const DEPTH_LIST_LOCK: u32 = 0x0126_f600;
const STAGE_STATE_TARGET: u32 = 0x0126_f6c8;
const STAGE_MANAGER_GLOBAL: u32 = 0x0126_f6cc;
const DISCARD_DEPTH_GLOBAL: u32 = 0x011b_f400;
const STAGE_LIMIT_FIXED: u32 = 0x011b_f558;
const STAGE_LIMIT_ALL: u32 = 0x011b_f560;

const MSG_RECREATE_DEPTH_FAILED: u32 = 0x010e_ef40;
const MSG_RECREATE_BACKBUFFER: u32 = 0x010e_ef7c;
const MSG_TEXTURE_GET_SURFACE_FAILED: u32 = 0x010e_f028;
const MSG_CREATE_BACKBUFFER: u32 = 0x010e_f0d8;
const MSG_CREATE_DEPTH_FAILED: u32 = 0x010e_f1f0;

fn convert_d3d_format(e: &mut Engine, format: u32) -> u32 {
    typed_call!(
        crate::shader::FAMILY,
        0x00e7_c500,
        crate::shader::d3d_system_desc::create_pixel_format_from_d3d(e, format)
    )
}

const SLOT_DELETING_DESTRUCTOR: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_CHECK_DEVICE_FORMAT: u32 = 0x28;
const SLOT_SURFACE_GET_DESC: u32 = 0x30;
const SLOT_GET_CUBE_MAP_SURFACE: u32 = 0x48;
const SLOT_RELEASE_SURFACE: u32 = 0x54;
const SLOT_RECREATE: u32 = 0x58;
const SLOT_CREATE_DEPTH_STENCIL: u32 = 0x74;
const SLOT_SET_RENDER_TARGET: u32 = 0x94;
const SLOT_GET_RENDER_TARGET: u32 = 0x98;
const SLOT_SET_DEPTH_STENCIL: u32 = 0x9c;
const SLOT_GET_DEPTH_STENCIL: u32 = 0xa0;
const SLOT_SET_STAGE_STATE: u32 = 0xc0;
const SLOT_RENDERER_ENSURE_D3D: u32 = 0xc8;
const SLOT_RENDERER_MAX_TARGETS: u32 = 0xd8;
const SLOT_RENDERER_INDEPENDENT_DEPTHS: u32 = 0xdc;
const SLOT_SET_STAGE_TEXTURE: u32 = 0xdc;

fn report_dx9_message(e: &mut Engine, format: u32, detail: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00a2_9680,
        crate::crt::ni_alloc::empty(e); words format, detail
    );
}

fn allocate_object(e: &mut Engine, size: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, size)
    )
}

fn free_sized(e: &mut Engine, block: u32, size: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x00aa_1460,
        crate::crt::ni_file::free_sized(e, block, size)
    );
}

fn multisample_type(kind: u32) -> u32 {
    match kind {
        1 => 2,
        2 => 4,
        3 => 8,
        _ => 0,
    }
}

fn release_com_slot(e: &mut Engine, slot: u32) {
    let held = e.mem.u32(slot);
    if held != 0 {
        engine_core::native_draw::release(e, held);
        e.mem.set_u32(slot, 0);
    }
}

fn release_surface_and_format(e: &mut Engine, base: u32) {
    release_com_slot(e, base.wrapping_add(0x14));
    let block = e.mem.u32(base.wrapping_add(0x0c));
    e.call(MEMORY_FREE, &args![MEMORY_MANAGER, block]);
    e.mem.set_u32(base.wrapping_add(0x0c), 0);
}

fn buffer_data_down(e: &mut Engine, base: u32) {
    e.mem.set_u32(base, VTABLE_2D_BUFFER_DATA);
    release_surface_and_format(e, base);
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

fn init_buffer_data(e: &mut Engine, block: u32, vtable: u32) {
    e.mem.set_u32(block, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(block.wrapping_add(4), 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(block.wrapping_add(8), 0);
    e.mem.set_u32(block.wrapping_add(0x0c), 0);
    e.mem.set_u32(block.wrapping_add(0x14), 0);
    e.mem.set_u32(block, vtable);
}

fn new_buffer_data(e: &mut Engine, size: u32, vtable: u32) -> u32 {
    let block = allocate_object(e, size);
    if block == 0 {
        return 0;
    }
    init_buffer_data(e, block, vtable);
    block
}

fn describe_surface(e: &mut Engine, base: u32, desc: u32) -> bool {
    let surface = e.mem.u32(base.wrapping_add(0x14));
    if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![desc]).i32() < 0 {
        release_com_slot(e, base.wrapping_add(0x14));
        return false;
    }
    true
}

fn attach_or_create_2d_buffer(e: &mut Engine, data: u32, group_out: Ptr, desc: u32) {
    let held = e.mem.u32(group_out.addr());
    if held == 0 {
        let width = e.mem.u32(desc + 0x18);
        let height = e.mem.u32(desc + 0x1c);
        let group = typed_call!(
            super::FAMILY,
            0x00a8_f2c0,
            buffer_2d::create_with_data(e, width, height, Ptr::new(data))
        )
        .addr();
        e.mem.set_u32(group_out.addr(), group);
        e.mem.set_u32(data.wrapping_add(8), group);
    } else {
        typed_call!(
            super::FAMILY,
            0x00a8_f140,
            buffer_2d::set_renderer_data(e, Ptr::new(held), Ptr::new(data))
        );
        let group = e.mem.u32(group_out.addr());
        e.mem.set_u32(data.wrapping_add(8), group);
    }
}

fn has_channel_bits(e: &mut Engine, this: Ptr, kind: u32) -> bool {
    let base = this.addr();
    let format = e.mem.u32(base.wrapping_add(0x0c));
    if format != 0 && e.mem.u32(base.wrapping_add(0x14)) != 0 {
        return typed_call!(
            crate::nimain::FAMILY,
            0x00a7_7980,
            crate::nimain::dev_image_converter::format_get_bits(e, Ptr::new(format), kind)
        ) != 0;
    }
    false
}

// Typed from 00e7cd50
pub fn set_render_target(e: &mut Engine, this: Ptr, device: u32, index: u32) -> bool {
    let base = this.addr();
    let mut surface = e.mem.u32(base.wrapping_add(0x14));
    if surface == 0 || index > e.mem.u32(MAX_RENDER_TARGETS) {
        return false;
    }
    let other = e.mem.u32(base.wrapping_add(0x18));
    if other != 0 {
        surface = other;
    }
    let slot = RENDER_TARGETS_CACHE.wrapping_add(index.wrapping_mul(4));
    if surface != e.mem.u32(slot) {
        if e.vcall(device, SLOT_SET_RENDER_TARGET, &args![index, surface])
            .i32()
            < 0
        {
            return false;
        }
        e.mem.set_u32(slot, surface);
    }
    true
}

// Typed from 00e7cdb0
pub fn set_depth_stencil_target(e: &mut Engine, this: Ptr, device: u32) -> bool {
    let base = this.addr();
    let surface = e.mem.u32(base.wrapping_add(0x14));
    if surface == 0 {
        return false;
    }
    if surface != e.mem.u32(DEPTH_SURFACE_CACHE) {
        if e.vcall(device, SLOT_SET_DEPTH_STENCIL, &args![surface])
            .i32()
            < 0
        {
            return false;
        }
        let surface = e.mem.u32(base.wrapping_add(0x14));
        e.mem.set_u32(DEPTH_SURFACE_CACHE, surface);
    }
    true
}

// Typed from 00e7cdf0
pub fn has_depth_bits(e: &mut Engine, this: Ptr) -> bool {
    has_channel_bits(e, this, 0x11)
}

// Typed from 00e7ce10
pub fn has_stencil_bits(e: &mut Engine, this: Ptr) -> bool {
    has_channel_bits(e, this, 0x12)
}

// Typed from 00e7ce30
pub fn recreate_implicit_depth_stencil(e: &mut Engine, this: Ptr, device: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x14)) != 0 {
        e.vcall(base, SLOT_RELEASE_SURFACE, &args![]);
    }
    if e.vcall(
        device,
        SLOT_GET_DEPTH_STENCIL,
        &args![base.wrapping_add(0x14)],
    )
    .i32()
        < 0
    {
        return false;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        if !describe_surface(e, base, desc) {
            return false;
        }
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        let (width, height) = (e.mem.u32(desc + 0x18), e.mem.u32(desc + 0x1c));
        let group = e.mem.u32(base.wrapping_add(8));
        e.mem.set_u32(base.wrapping_add(0x0c), converted);
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_f080,
            crate::geometry::nimain_lifecycle::store_buffer_pair(e, Ptr::new(group), width, height)
        );
        true
    })
}

// Typed from 00e7cec0
pub fn release_all_additional_depth_buffers(e: &mut Engine) {
    e.call(ENTER_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    let mut item = e.mem.u32(DEPTH_LIST_HEAD);
    while item != 0 {
        let element = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        e.vcall(element, SLOT_RELEASE_SURFACE, &args![]);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
}

// Typed from 00e7cf00
pub fn recreate_all_additional_depth_buffers(e: &mut Engine, device: u32) {
    e.call(ENTER_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    let mut item = e.mem.u32(DEPTH_LIST_HEAD);
    while item != 0 {
        let element = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        e.vcall(element, SLOT_RECREATE, &args![device]);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
}

// Typed from 00e7cf50
pub fn recreate_additional_depth_stencil(e: &mut Engine, this: Ptr, device: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x14)) != 0 {
        e.vcall(base, SLOT_RELEASE_SURFACE, &args![]);
    }
    if e.mem.u32(base.wrapping_add(0x20)) == 0 {
        return false;
    }
    typed_call!(
        super::FAMILY,
        0x00e7_cf72,
        recreate_additional_depth_stencil_body(e, this, device)
    )
}

// Typed from 00e7cf72
pub fn recreate_additional_depth_stencil_body(e: &mut Engine, this: Ptr, device: u32) -> bool {
    let base = this.addr();
    let renderer = e.mem.u32(RENDERER_GLOBAL);
    e.vcall(renderer, SLOT_RENDERER_ENSURE_D3D, &args![]);
    let format = e.mem.u32(base.wrapping_add(0x20));
    let adapter_format = e.mem.u32(renderer.wrapping_add(0x5d0));
    let device_type = e.mem.u32(renderer.wrapping_add(0x5c8));
    let direct3d = e.mem.u32(DIRECT3D_GLOBAL);
    let adapter = e.mem.u32(renderer.wrapping_add(0x5c4));
    let mut result = e
        .vcall(
            direct3d,
            SLOT_CHECK_DEVICE_FORMAT,
            &args![adapter, device_type, adapter_format, 2u32, 1u32, format],
        )
        .i32();
    if result >= 0 {
        let samples = multisample_type(e.mem.u32(base.wrapping_add(0x10)));
        let discard = e.mem.u32(base.wrapping_add(0x24));
        let group = e.mem.u32(base.wrapping_add(8));
        let height = e.mem.u32(group.wrapping_add(0x0c));
        let width = e.mem.u32(group.wrapping_add(8));
        let format = e.mem.u32(base.wrapping_add(0x20));
        result = e
            .vcall(
                device,
                SLOT_CREATE_DEPTH_STENCIL,
                &args![
                    width,
                    height,
                    format,
                    samples,
                    0u32,
                    discard,
                    base.wrapping_add(0x14),
                    0u32
                ],
            )
            .i32();
        if result >= 0 {
            return e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
                let desc = desc.addr();
                if !describe_surface(e, base, desc) {
                    return false;
                }
                let format = e.mem.u32(desc);
                let converted = convert_d3d_format(e, format);
                e.mem.set_u32(base.wrapping_add(0x0c), converted);
                true
            });
        }
    }
    let name = typed_call!(
        crate::shader::FAMILY,
        0x00e8_9d50,
        crate::shader::d3d_fragment_shader::xenon_error_string(
            e,
            u32::from_le_bytes(result.to_le_bytes())
        )
    );
    report_dx9_message(e, MSG_RECREATE_DEPTH_FAILED, name);
    false
}

// Typed from 00e7d0a0
pub fn recreate_implicit_back_buffer(e: &mut Engine, this: Ptr, device: u32) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x14)) != 0 {
        e.vcall(base, SLOT_RELEASE_SURFACE, &args![]);
    }
    e.mem.set_u32(RENDER_TARGETS_CACHE, 0);
    e.mem.set_u32(DEPTH_SURFACE_CACHE, 0);
    release_com_slot(e, base.wrapping_add(0x58));
    e.mem.set_u32(base.wrapping_add(0x58), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    let held = e.mem.u32(base.wrapping_add(0x58));
    if e.vcall(
        held,
        SLOT_GET_RENDER_TARGET,
        &args![0u32, base.wrapping_add(0x14)],
    )
    .i32()
        < 0
    {
        return false;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        if !describe_surface(e, base, desc) {
            return false;
        }
        let (width, height) = (e.mem.u32(desc + 0x18), e.mem.u32(desc + 0x1c));
        let group = e.mem.u32(base.wrapping_add(8));
        typed_call!(
            crate::geometry::FAMILY,
            0x00a8_f080,
            crate::geometry::nimain_lifecycle::store_buffer_pair(e, Ptr::new(group), width, height)
        );
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        e.mem.set_u32(base.wrapping_add(0x0c), converted);
        let format = e.mem.u32(desc);
        let name = engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_a9a0, crate::shader::dx9_renderer_ops::get_d3d_format_string(e, crate::word_as(format)); registers format).u32();
        report_dx9_message(e, MSG_RECREATE_BACKBUFFER, name);
        true
    })
}

// Typed from 00e7d180
pub fn release_buffer_surface(e: &mut Engine, this: Ptr) {
    release_surface_and_format(e, this.addr());
}

// Typed from 00e7d1b0
pub fn texture_buffer_data_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_TEXTURE_BUFFER_DATA);
    release_com_slot(e, base.wrapping_add(0x20));
    buffer_data_down(e, base);
}

// Typed from 00e7d220
pub fn texture_buffer_data_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_TEXTURE_BUFFER_DATA
}

// Typed from 00e7d230
pub fn texture_buffer_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e7_d1b0,
        texture_buffer_data_destruct(e, this)
    );
    if flags & 1 != 0 {
        free_sized(e, this.addr(), SIZE_TEXTURE_BUFFER_DATA);
    }
    this
}

// Typed from 00e7d250
pub fn texture_buffer_data_create(
    e: &mut Engine,
    texture: u32,
    group_out: Ptr,
    kind: u32,
    word: u32,
) -> u32 {
    let data = new_buffer_data(e, SIZE_TEXTURE_BUFFER_DATA, VTABLE_TEXTURE_BUFFER_DATA);
    if data != 0 {
        e.mem.set_u32(data + 0x20, 0);
    }
    e.mem.set_u32(data.wrapping_add(0x20), texture);
    if texture != 0 {
        engine_core::native_draw::add_ref(e, texture);
    }
    e.mem.set_u32(data.wrapping_add(0x10), kind);
    e.mem
        .set_u32(data.wrapping_add(0x1c), multisample_type(kind));
    let result =
        engine_core::native_draw::surface_level(e, texture, 0, data.wrapping_add(0x14)).i32();
    e.mem.set_u32(data.wrapping_add(0x18), word);
    if result < 0 {
        let name = typed_call!(
            crate::shader::FAMILY,
            0x00e8_9d50,
            crate::shader::d3d_fragment_shader::xenon_error_string(
                e,
                u32::from_le_bytes(result.to_le_bytes())
            )
        );
        report_dx9_message(e, MSG_TEXTURE_GET_SURFACE_FAILED, name);
        e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return 0;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        let surface = e.mem.u32(data.wrapping_add(0x14));
        if engine_core::native_draw::surface_desc(e, surface, desc).i32() < 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        e.mem.set_u32(data.wrapping_add(0x0c), converted);
        attach_or_create_2d_buffer(e, data, group_out, desc);
        data
    })
}

// Typed from 00e7d390
pub fn texture_buffer_data_create_cube_face(
    e: &mut Engine,
    texture: u32,
    face: u32,
    _unused_3: u32,
    _unused_4: u32,
    group_out: Ptr,
) -> u32 {
    let data = new_buffer_data(e, SIZE_TEXTURE_BUFFER_DATA, VTABLE_TEXTURE_BUFFER_DATA);
    if data != 0 {
        e.mem.set_u32(data + 0x20, 0);
    }
    e.mem.set_u32(data.wrapping_add(0x20), texture);
    e.vcall(texture, SLOT_COM_ADD_REF, &args![]);
    let held = e.mem.u32(data.wrapping_add(0x20));
    let result = e
        .vcall(
            held,
            SLOT_GET_CUBE_MAP_SURFACE,
            &args![face, 0u32, data.wrapping_add(0x14)],
        )
        .i32();
    if result < 0 {
        let name = typed_call!(
            crate::shader::FAMILY,
            0x00e8_9d50,
            crate::shader::d3d_fragment_shader::xenon_error_string(
                e,
                u32::from_le_bytes(result.to_le_bytes())
            )
        );
        report_dx9_message(e, MSG_TEXTURE_GET_SURFACE_FAILED, name);
        e.mem.set_u32(data.wrapping_add(0x14), 0);
        e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return 0;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        let surface = e.mem.u32(data.wrapping_add(0x14));
        if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![desc]).i32() < 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        e.mem.set_u32(data.wrapping_add(0x0c), converted);
        attach_or_create_2d_buffer(e, data, group_out, desc);
        data
    })
}

// Typed from 00e7d490
pub fn texture_buffer_data_shutdown(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_surface_and_format(e, base);
    release_com_slot(e, base.wrapping_add(0x20));
}

// Typed from 00e7d4e0
pub fn implicit_buffer_data_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_IMPLICIT_BUFFER_DATA);
    release_com_slot(e, base.wrapping_add(0x58));
    buffer_data_down(e, base);
}

// Typed from 00e7d550
pub fn implicit_buffer_data_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_IMPLICIT_BUFFER_DATA
}

// Typed from 00e7d560
pub fn implicit_buffer_data_shutdown(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    release_surface_and_format(e, base);
    release_com_slot(e, base.wrapping_add(0x58));
}

// Typed from 00e7d620
pub fn buffer_data_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    buffer_data_down(e, this.addr());
    if flags & 1 != 0 {
        free_sized(e, this.addr(), SIZE_2D_BUFFER_DATA);
    }
    this
}

// Typed from 00e7d680
pub fn implicit_depth_stencil_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_IMPLICIT_DEPTH_DATA
}

// Typed from 00e7d690
pub fn implicit_buffer_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e7_d4e0,
        implicit_buffer_data_destruct(e, this)
    );
    if flags & 1 != 0 {
        free_sized(e, this.addr(), SIZE_IMPLICIT_BUFFER_DATA);
    }
    this
}

// Typed from 00e7d6b0
pub fn implicit_buffer_data_create(
    e: &mut Engine,
    device: u32,
    present: Ptr,
    group_out: Ptr,
) -> u32 {
    let data = new_buffer_data(e, SIZE_IMPLICIT_BUFFER_DATA, VTABLE_IMPLICIT_BUFFER_DATA);
    if data != 0 {
        e.mem.set_u32(data + 0x58, 0);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(e, data.wrapping_add(0x20), present.addr(), 0x38)
    );
    e.mem.set_u32(data.wrapping_add(0x58), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        let target = data.wrapping_add(0x14);
        if e.vcall(device, SLOT_GET_RENDER_TARGET, &args![0u32, target])
            .i32()
            < 0
        {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let surface = e.mem.u32(target);
        if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![desc]).i32() < 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        e.mem.set_u32(data.wrapping_add(0x0c), converted);
        let format = e.mem.u32(desc);
        let name = engine_core::typed_call!(crate::shader::FAMILY, 0x00e7_a9a0, crate::shader::dx9_renderer_ops::get_d3d_format_string(e, crate::word_as(format)); registers format).u32();
        report_dx9_message(e, MSG_CREATE_BACKBUFFER, name);
        if e.mem.u32(MAX_RENDER_TARGETS) == 0 {
            let source = e.mem.u32(RENDERER_GLOBAL);
            let value = e.vcall(source, SLOT_RENDERER_MAX_TARGETS, &args![]).u32();
            e.mem.set_u32(MAX_RENDER_TARGETS, value);
            let flag = e
                .vcall(source, SLOT_RENDERER_INDEPENDENT_DEPTHS, &args![])
                .u8();
            e.mem.set_u8(INDEPENDENT_BIT_DEPTHS, flag);
        }
        attach_or_create_2d_buffer(e, data, group_out, desc);
        data
    })
}

// Typed from 00e7d850
pub fn implicit_depth_stencil_create(e: &mut Engine, device: u32, group_out: Ptr) -> u32 {
    let data = new_buffer_data(e, SIZE_2D_BUFFER_DATA, VTABLE_IMPLICIT_DEPTH_DATA);
    let surface_at = data.wrapping_add(0x14);
    if e.vcall(device, SLOT_GET_DEPTH_STENCIL, &args![surface_at])
        .i32()
        < 0
    {
        if data != 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        }
        return 0;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        let surface = e.mem.u32(surface_at);
        if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![desc]).i32() < 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, format);
        e.mem.set_u32(data.wrapping_add(0x0c), converted);
        let held = e.mem.u32(group_out.addr());
        if held == 0 {
            let (width, height) = (e.mem.u32(desc + 0x18), e.mem.u32(desc + 0x1c));
            let group = typed_call!(
                crate::nimain::FAMILY,
                0x00a9_ff60,
                crate::nimain::depth_stencil_buffer::create_with_renderer_data(
                    e,
                    width,
                    height,
                    Ptr::new(data)
                )
            )
            .addr();
            e.mem.set_u32(group_out.addr(), group);
        } else {
            typed_call!(
                super::FAMILY,
                0x00a8_f140,
                buffer_2d::set_renderer_data(e, Ptr::new(held), Ptr::new(data))
            );
        }
        let group = e.mem.u32(group_out.addr());
        let surface = e.mem.u32(surface_at);
        e.mem.set_u32(data.wrapping_add(8), group);
        e.mem.set_u32(DEPTH_SURFACE_CACHE, surface);
        data
    })
}

// Typed from 00e7d940
pub fn additional_depth_stencil_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    init_buffer_data(e, base, VTABLE_ADDITIONAL_DEPTH_DATA);
    e.mem.set_u32(base.wrapping_add(0x20), 0);
    e.call(ENTER_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    let item = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(DEPTH_LIST_COUNT))
    )
    .addr();
    e.mem.set_u32(item.wrapping_add(8), base);
    e.mem.set_u32(item.wrapping_add(4), 0);
    let head = e.mem.u32(DEPTH_LIST_HEAD);
    e.mem.set_u32(item, head);
    let head = e.mem.u32(DEPTH_LIST_HEAD);
    if head != 0 {
        e.mem.set_u32(head.wrapping_add(4), item);
    } else {
        e.mem.set_u32(DEPTH_LIST_TAIL, item);
    }
    let count = e.mem.u32(DEPTH_LIST_COUNT).wrapping_add(1);
    e.mem.set_u32(DEPTH_LIST_COUNT, count);
    e.mem.set_u32(DEPTH_LIST_HEAD, item);
    e.call(LEAVE_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    this
}

// Typed from 00e7d9c0
pub fn additional_depth_stencil_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    RTTI_ADDITIONAL_DEPTH_DATA
}

// Typed from 00e7d9d0
pub fn additional_depth_stencil_create(
    e: &mut Engine,
    device: u32,
    group_out: Ptr,
    pixel_format: u32,
    kind: u32,
) -> u32 {
    if pixel_format == 0 {
        return 0;
    }
    let format = typed_call!(
        crate::shader::FAMILY,
        0x00e7_bd20,
        crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(pixel_format))
    );
    if format == 0 {
        return 0;
    }
    let renderer = e.mem.u32(RENDERER_GLOBAL);
    e.vcall(renderer, SLOT_RENDERER_ENSURE_D3D, &args![]);
    let adapter_format = e.mem.u32(renderer.wrapping_add(0x5d0));
    let device_type = e.mem.u32(renderer.wrapping_add(0x5c8));
    let direct3d = e.mem.u32(DIRECT3D_GLOBAL);
    let adapter = e.mem.u32(renderer.wrapping_add(0x5c4));
    let result = e
        .vcall(
            direct3d,
            SLOT_CHECK_DEVICE_FORMAT,
            &args![adapter, device_type, adapter_format, 2u32, 1u32, format],
        )
        .i32();
    if result < 0 {
        let name = typed_call!(
            crate::shader::FAMILY,
            0x00e8_9d50,
            crate::shader::d3d_fragment_shader::xenon_error_string(
                e,
                u32::from_le_bytes(result.to_le_bytes())
            )
        );
        report_dx9_message(e, MSG_CREATE_DEPTH_FAILED, name);
        return 0;
    }
    let block = allocate_object(e, SIZE_ADDITIONAL_DEPTH_DATA);
    let data = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e7_d940,
            additional_depth_stencil_construct(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    };
    let discard = e.mem.u32(DISCARD_DEPTH_GLOBAL);
    e.mem.set_u32(data.wrapping_add(0x24), discard);
    e.mem.set_u32(data.wrapping_add(0x10), kind);
    let samples = multisample_type(kind);
    let group = e.mem.u32(group_out.addr());
    let height = e.mem.u32(group.wrapping_add(0x0c));
    let width = e.mem.u32(group.wrapping_add(8));
    let discard = e.mem.u32(data.wrapping_add(0x24));
    let result = e
        .vcall(
            device,
            SLOT_CREATE_DEPTH_STENCIL,
            &args![
                width,
                height,
                format,
                samples,
                0u32,
                discard,
                data.wrapping_add(0x14),
                0u32
            ],
        )
        .i32();
    if result < 0 {
        let name = typed_call!(
            crate::shader::FAMILY,
            0x00e8_9d50,
            crate::shader::d3d_fragment_shader::xenon_error_string(
                e,
                u32::from_le_bytes(result.to_le_bytes())
            )
        );
        report_dx9_message(e, MSG_CREATE_DEPTH_FAILED, name);
        e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
        return 0;
    }
    e.with_stack(SURFACE_DESC_SIZE, |e, desc| {
        let desc = desc.addr();
        let surface = e.mem.u32(data.wrapping_add(0x14));
        if e.vcall(surface, SLOT_SURFACE_GET_DESC, &args![desc]).i32() < 0 {
            e.vcall(data, SLOT_DELETING_DESTRUCTOR, &args![1u32]);
            return 0;
        }
        let surface_format = e.mem.u32(desc);
        let converted = convert_d3d_format(e, surface_format);
        e.mem.set_u32(data.wrapping_add(0x0c), converted);
        e.mem.set_u32(data.wrapping_add(0x20), format);
        let group = e.mem.u32(group_out.addr());
        typed_call!(
            super::FAMILY,
            0x00a8_f140,
            buffer_2d::set_renderer_data(e, Ptr::new(group), Ptr::new(data))
        );
        let group = e.mem.u32(group_out.addr());
        e.mem.set_u32(data.wrapping_add(8), group);
        data
    })
}

// Typed from 00e7dbc0
pub fn additional_depth_stencil_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_ADDITIONAL_DEPTH_DATA);
    e.call(ENTER_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_db70,
            crate::scene_node::pointer_list::remove_element(e, Ptr::new(DEPTH_LIST_HEAD), slot)
        );
    });
    e.call(LEAVE_CRITICAL_SECTION, &args![DEPTH_LIST_LOCK]);
    buffer_data_down(e, base);
}

// Typed from 00e7dc40
pub fn additional_depth_stencil_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00e7_dbc0,
        additional_depth_stencil_destruct(e, this)
    );
    if flags & 1 != 0 {
        free_sized(e, this.addr(), SIZE_ADDITIONAL_DEPTH_DATA);
    }
    this
}

// Typed from 00e7dc60
pub fn texture_stage_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.mem.set_u32(base.wrapping_add(0x0c), 0);
    e.mem.set_u32(base.wrapping_add(0x14), 0);
    e.mem.set_u32(base.wrapping_add(0x18), 0);
    e.mem.set_u16(base.wrapping_add(0x5c), 0);
    e.mem.set_u8(base.wrapping_add(0x5e), 0);
    e.mem.set_u8(base.wrapping_add(0x5f), 0);
    e.mem.set_u32(base.wrapping_add(0x60), 0);
    e.mem.set_u8(base.wrapping_add(0x64), 1);
    let block = typed_call!(
        crate::shader::FAMILY,
        0x00e8_9630,
        crate::shader::d3d_stage_state_pool::stage_state_pool_acquire(e)
    );
    e.mem.set_u32(base.wrapping_add(0x10), block);
    this
}

// Typed from 00e7dd50
pub fn disable_unused_stages(e: &mut Engine, first: u32) {
    let mut stage = first;
    while stage < e.mem.u32(STAGE_LIMIT_FIXED) {
        let target = e.mem.u32(STAGE_STATE_TARGET);
        e.vcall(target, SLOT_SET_STAGE_TEXTURE, &args![stage, 0u32]);
        for (state, value) in [(1u32, 1u32), (4, 1), (0x18, 0)] {
            let target = e.mem.u32(STAGE_STATE_TARGET);
            e.vcall(
                target,
                SLOT_SET_STAGE_STATE,
                &args![stage, state, value, 0u32],
            );
        }
        stage = stage.wrapping_add(1);
    }
    while stage < e.mem.u32(STAGE_LIMIT_ALL) {
        let target = e.mem.u32(STAGE_STATE_TARGET);
        e.vcall(target, SLOT_SET_STAGE_TEXTURE, &args![stage, 0u32]);
        stage = stage.wrapping_add(1);
    }
}

// Typed from 00e7ddf0
pub fn texture_stage_coord_index(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(0x10));
    e.with_stack(8, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 4, 0);
        e.mem.set_u8(frame + 3, 0);
        let found = typed_call!(
            crate::shader::FAMILY,
            0x00e8_9060,
            crate::shader::state::cached_stage_state(
                e,
                Ptr::new(object),
                0x0b,
                frame + 4,
                frame + 3
            )
        );
        if found {
            e.mem.u32(frame + 4)
        } else {
            e.mem.u32(base.wrapping_add(4))
        }
    })
}

// Typed from 00e7de30
pub fn texture_stage_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let entry_ptr = e.mem.u32(base + 0x18);
    if entry_ptr != 0 {
        let text = e.mem.u32(entry_ptr + 8);
        if text != e.global::<u32>(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_INCREMENT, &args![text.wrapping_sub(8)]);
        }
        e.with_stack(4, |e, slot| {
            let slot_addr = slot.addr();
            let text = e.mem.u32(entry_ptr + 8);
            e.mem.set_u32(slot_addr, text);
            typed_call!(
                crate::nimain::FAMILY,
                0x00aa_04e0,
                crate::nimain::shader_factory::release_global_shader_constant(e, slot)
            );
            let left = e.mem.u32(slot_addr);
            if left != e.global::<u32>(EMPTY_FIXED_STRING) {
                e.call(INTERLOCKED_DECREMENT, &args![left.wrapping_sub(8)]);
            }
        });
    }
    let word = e.mem.u32(base + 0x10);
    typed_call!(
        crate::shader::FAMILY,
        0x00e8_9670,
        crate::shader::d3d_stage_state_pool::stage_state_pool_release(e, Ptr::new(word))
    );
}

// Typed from 00e7ec90
pub fn init_texture_stage_pool(e: &mut Engine) {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x18u32])
        .u32();
    if block == 0 {
        e.mem.set_u32(STAGE_MANAGER_GLOBAL, 0);
        return;
    }
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 8, 0);
    e.mem.set_u32(block + 0x0c, 0);
    e.mem.set_u32(block + 0x10, 8);
    e.mem.set_u32(block + 0x14, 8);
    e.mem.set_u32(STAGE_MANAGER_GLOBAL, block);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_cd50, set_render_target(Ptr, u32, u32) -> bool),
        entry!(0x00e7_cdb0, set_depth_stencil_target(Ptr, u32) -> bool),
        entry!(0x00e7_cdf0, has_depth_bits(Ptr) -> bool),
        entry!(0x00e7_ce10, has_stencil_bits(Ptr) -> bool),
        entry!(0x00e7_ce30, recreate_implicit_depth_stencil(Ptr, u32) -> bool),
        entry!(0x00e7_cec0, release_all_additional_depth_buffers()),
        entry!(0x00e7_cf00, recreate_all_additional_depth_buffers(u32)),
        entry!(0x00e7_cf50, recreate_additional_depth_stencil(Ptr, u32) -> bool),
        entry!(0x00e7_cf72, recreate_additional_depth_stencil_body(Ptr, u32) -> bool),
        entry!(0x00e7_d0a0, recreate_implicit_back_buffer(Ptr, u32) -> bool),
        entry!(0x00e7_d180, release_buffer_surface(Ptr)),
        entry!(0x00e7_d1b0, texture_buffer_data_destruct(Ptr)),
        entry!(0x00e7_d220, texture_buffer_data_get_rtti(Ptr) -> u32),
        entry!(0x00e7_d230, texture_buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e7_d250, texture_buffer_data_create(u32, Ptr, u32, u32) -> u32),
        entry!(0x00e7_d390, texture_buffer_data_create_cube_face(u32, u32, u32, u32, Ptr) -> u32),
        entry!(0x00e7_d490, texture_buffer_data_shutdown(Ptr)),
        entry!(0x00e7_d4e0, implicit_buffer_data_destruct(Ptr)),
        entry!(0x00e7_d550, implicit_buffer_data_get_rtti(Ptr) -> u32),
        entry!(0x00e7_d560, implicit_buffer_data_shutdown(Ptr)),
        entry!(0x00e7_d620, buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e7_d680, implicit_depth_stencil_get_rtti(Ptr) -> u32),
        entry!(0x00e7_d690, implicit_buffer_data_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e7_d6b0, implicit_buffer_data_create(u32, Ptr, Ptr) -> u32),
        entry!(0x00e7_d850, implicit_depth_stencil_create(u32, Ptr) -> u32),
        entry!(0x00e7_d940, additional_depth_stencil_construct(Ptr) -> Ptr),
        entry!(0x00e7_d9c0, additional_depth_stencil_get_rtti(Ptr) -> u32),
        entry!(0x00e7_d9d0, additional_depth_stencil_create(u32, Ptr, u32, u32) -> u32),
        entry!(0x00e7_dbc0, additional_depth_stencil_destruct(Ptr)),
        entry!(0x00e7_dc40, additional_depth_stencil_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e7_dc60, texture_stage_construct(Ptr) -> Ptr),
        entry!(0x00e7_dd50, disable_unused_stages(u32)),
        entry!(0x00e7_ddf0, texture_stage_coord_index(Ptr) -> u32),
        entry!(0x00e7_de30, texture_stage_destruct(Ptr)),
        entry!(0x00e7_ec90, init_texture_stage_pool()),
    ]
}
