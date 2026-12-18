//! `NiD3DPixelShader`, `NiD3DHLSLPixelShader`, and `NiD3DHLSLVertexShader` (`gamebryo-051`, 20
//! functions).

use super::constant_map::entry_type;
use crate::nimain::helpers::{empty_fixed_string, name_add_ref, name_release};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const PIXEL_SHADER_VTABLE: u32 = 0x010e_f7d4;

const PIXEL_NOT_FOUND_FMT: u32 = 0x010f_13f0;
const PIXEL_ARRAY_NOT_FOUND_FMT: u32 = 0x010f_1438;
const VERTEX_NOT_FOUND_FMT: u32 = 0x010f_14a0;
const VERTEX_ARRAY_NOT_FOUND_FMT: u32 = 0x010f_14e8;

const PIXEL_TABLE_OFFSET: u32 = 0x38;
const VERTEX_TABLE_OFFSET: u32 = 0x44;
const RENDER_STATE_DEVICE_OFFSET: u32 = 0x10f8;

const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_TABLE_GET_DESC: u32 = 0x14;
const SLOT_TABLE_GET_CONSTANT_DESC: u32 = 0x18;
const SLOT_TABLE_GET_CONSTANT: u32 = 0x20;
const SLOT_TABLE_GET_CONSTANT_BY_NAME: u32 = 0x24;
const SLOT_DEVICE_SET_VS_F: u32 = 0x178;
const SLOT_DEVICE_SET_PS_F: u32 = 0x1b4;
const SLOT_DEVICE_SET_PS_I: u32 = 0x1bc;
const SLOT_DEVICE_SET_PS_B: u32 = 0x1c4;

#[derive(Clone, Copy)]
enum HlslStage {
    Pixel,
    Vertex,
}

impl HlslStage {
    const fn table_offset(self) -> u32 {
        match self {
            Self::Pixel => PIXEL_TABLE_OFFSET,
            Self::Vertex => VERTEX_TABLE_OFFSET,
        }
    }

    const fn not_found_fmt(self) -> u32 {
        match self {
            Self::Pixel => PIXEL_NOT_FOUND_FMT,
            Self::Vertex => VERTEX_NOT_FOUND_FMT,
        }
    }

    const fn device_float_slot(self) -> u32 {
        match self {
            Self::Pixel => SLOT_DEVICE_SET_PS_F,
            Self::Vertex => SLOT_DEVICE_SET_VS_F,
        }
    }
}

pub(super) fn state_device(e: &Engine, state: u32) -> u32 {
    e.mem.u32(state.wrapping_add(RENDER_STATE_DEVICE_OFFSET))
}

fn shader_device(e: &Engine, shader: u32) -> u32 {
    state_device(e, e.mem.u32(shader.wrapping_add(0x28)))
}

fn hlsl_variable_count(e: &mut Engine, table: u32) -> u32 {
    e.with_stack(0xc, |e, description| {
        let description = description.addr();
        let result = e
            .vcall(table, SLOT_TABLE_GET_DESC, &args![description])
            .i32();
        let mask = u32::from(result < 0).wrapping_sub(1);
        mask & e.mem.u32(description + 8)
    })
}

fn hlsl_variable_name(e: &mut Engine, table: u32, index: u32) -> u32 {
    let handle = e
        .vcall(table, SLOT_TABLE_GET_CONSTANT, &args![0u32, index])
        .u32();
    if handle == 0 {
        return 0;
    }
    e.with_stack(0x34, |e, frame| {
        let description = frame.addr();
        let count = description + 0x30;
        e.mem.set_u32(count, 1);
        let result = e
            .vcall(
                table,
                SLOT_TABLE_GET_CONSTANT_DESC,
                &args![handle, description, count],
            )
            .i32();
        if result < 0 || e.mem.u32(count) == 0 {
            0
        } else {
            e.mem.u32(description)
        }
    })
}

#[allow(clippy::too_many_arguments)]
fn hlsl_resolve_entry(
    e: &mut Engine,
    this: u32,
    entry: u32,
    frame: u32,
    name_at: u32,
    count_at: u32,
    table_at: u32,
    not_found: u32,
) -> bool {
    if e.mem.u8(entry.wrapping_add(0x35)) != 0 {
        return true;
    }
    let held = e.mem.u32(entry.wrapping_add(0x24));
    name_add_ref(e, held);
    let mut name = e.mem.u32(entry.wrapping_add(0x24));
    let slot = frame + name_at;
    e.mem.set_u32(slot, name);
    if name == empty_fixed_string(e) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_ba10,
            crate::cell_refs::reference_lifecycle::modelloader_initialize(
                e,
                Ptr::new(slot),
                Ptr::new(entry.wrapping_add(0xc)),
            )
        );
        typed_call!(
            super::FAMILY,
            0x00e8_1c60,
            super::constant_map::entry_set_variable_name(e, Ptr::new(entry), Ptr::new(slot))
        );
        name = e.mem.u32(slot);
    }
    let table = e.mem.u32(this.wrapping_add(table_at));
    let handle = e
        .vcall(table, SLOT_TABLE_GET_CONSTANT_BY_NAME, &args![0u32, name])
        .u32();
    if handle == 0 {
        let shader_name = e.mem.u32(this.wrapping_add(0xc));
        typed_call!(
            crate::crt::FAMILY,
            0x00a2_9680,
            crate::crt::ni_alloc::empty(e);
            words not_found, shader_name, name
        );
        name_release(e, name);
        return false;
    }
    let table = e.mem.u32(this.wrapping_add(table_at));
    let description = frame + 0x20;
    let count = frame + count_at;
    e.mem.set_u32(count, 1);
    e.vcall(
        table,
        SLOT_TABLE_GET_CONSTANT_DESC,
        &args![handle, description, count],
    );
    let register = e.mem.u32(description + 8);
    let registers = e.mem.u32(description + 0xc);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    e.mem.set_u32(entry.wrapping_add(0x20), registers);
    e.mem.set_u8(entry.wrapping_add(0x35), 1);
    name_release(e, name);
    true
}

fn hlsl_set_shader_constant(
    e: &mut Engine,
    this: u32,
    entry: u32,
    data: u32,
    stage: HlslStage,
) -> bool {
    let table_offset = stage.table_offset();
    if e.mem.u32(this.wrapping_add(table_offset)) == 0 || e.mem.u32(this.wrapping_add(0x20)) == 0 {
        return false;
    }
    let data = if data == 0 {
        e.mem.u32(entry.wrapping_add(0x30))
    } else {
        data
    };
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        if !hlsl_resolve_entry(
            e,
            this,
            entry,
            frame,
            0x18,
            0x18,
            table_offset,
            stage.not_found_fmt(),
        ) {
            return false;
        }
        let kind = entry_type(e, entry);
        if kind == 8 || kind == 9 {
            let matrix = frame + 0x20;
            typed_call!(
                crate::draw::FAMILY,
                0x00ee_6dd4,
                crate::draw::thunks::matrix_transpose(e, Ptr::new(matrix), Ptr::new(data))
            );
            let registers = e.mem.u32(entry.wrapping_add(0x20));
            let device = shader_device(e, this);
            let register = e.mem.u32(entry.wrapping_add(0x1c));
            return e
                .vcall(
                    device,
                    stage.device_float_slot(),
                    &args![register, matrix, registers],
                )
                .i32()
                >= 0;
        }
        let registers = e.mem.u32(entry.wrapping_add(0x20));
        let register = e.mem.u32(entry.wrapping_add(0x1c));
        let state = e.mem.u32(this.wrapping_add(0x28));
        match (stage, kind) {
            (HlslStage::Pixel, 4..=7 | 10) => typed_call!(
                super::FAMILY,
                0x00e8_9910,
                set_pixel_shader_constant_f(e, Ptr::new(state), register, data, registers, 0)
            ),
            (HlslStage::Pixel, 3) => typed_call!(
                super::FAMILY,
                0x00e8_9940,
                set_pixel_shader_constant_i(e, Ptr::new(state), register, data, registers, 0)
            ),
            (HlslStage::Pixel, 1) => typed_call!(
                super::FAMILY,
                0x00e8_98e0,
                set_pixel_shader_constant_b(e, Ptr::new(state), register, data, registers, 0)
            ),
            (HlslStage::Vertex, 4..=7 | 10) => typed_call!(
                super::FAMILY,
                0x00e8_9b10,
                super::d3d_shader_interface::renderer_set_vs_constant_f(
                    e,
                    Ptr::new(state),
                    register,
                    data,
                    registers,
                    0
                )
            ),
            (HlslStage::Vertex, 3) => typed_call!(
                super::FAMILY,
                0x00e8_9b40,
                super::d3d_shader_interface::renderer_set_vs_constant_i(
                    e,
                    Ptr::new(state),
                    register,
                    data,
                    registers,
                    0
                )
            ),
            (HlslStage::Vertex, 1) => typed_call!(
                super::FAMILY,
                0x00e8_9ae0,
                super::d3d_shader_interface::renderer_set_vs_constant_b(
                    e,
                    Ptr::new(state),
                    register,
                    data,
                    registers,
                    0
                )
            ),
            _ => false,
        }
    })
}

// Typed from 00e898c0
pub fn pixel_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(0x2c)) != 0 {
        let renderer = e.mem.u32(base.wrapping_add(0x24));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e6_99c0,
            crate::shader::dx9_renderer::purge_pixel_shader(
                e,
                crate::word_as(renderer),
                crate::word_as(this)
            )
        );
    }
}

// Typed from 00e898d0
pub fn pixel_shader_recreate_renderer_data(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(crate::shader::FAMILY, 0x00e9_2f30, crate::shader::program_factory::recreate_pixel_shader(e, crate::word_as(this)); registers this).u32()
}

// Typed from 00e898e0
pub fn set_pixel_shader_constant_b(
    e: &mut Engine,
    this: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    let device = state_device(e, this.addr());
    e.vcall(device, SLOT_DEVICE_SET_PS_B, &args![register, data, count])
        .i32()
        >= 0
}

// Typed from 00e89910
pub fn set_pixel_shader_constant_f(
    e: &mut Engine,
    this: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    let device = state_device(e, this.addr());
    e.vcall(device, SLOT_DEVICE_SET_PS_F, &args![register, data, count])
        .i32()
        >= 0
}

// Typed from 00e89940
pub fn set_pixel_shader_constant_i(
    e: &mut Engine,
    this: Ptr,
    register: u32,
    data: u32,
    count: u32,
    _unused_4: u32,
) -> bool {
    let device = state_device(e, this.addr());
    e.vcall(device, SLOT_DEVICE_SET_PS_I, &args![register, data, count])
        .i32()
        >= 0
}

// Typed from 00e89970
pub fn pixel_shader_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PIXEL_SHADER_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_37c0,
        crate::shader::program_factory::remove_pixel_shader_from_map(e, crate::word_as(this))
    );
    if e.mem.u32(base + 0x2c) != 0 {
        let renderer = e.mem.u32(base + 0x24);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00e6_99c0,
            crate::shader::dx9_renderer::purge_pixel_shader(
                e,
                crate::word_as(renderer),
                crate::word_as(this)
            )
        );
    }
    e.mem.set_u32(base + 0x2c, 0);
    typed_call!(
        super::FAMILY,
        0x00e8_9840,
        super::d3d_shader_interface::program_destruct(e, this)
    );
}

// Typed from 00e899a0
pub fn pixel_shader_set_shader_constant(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    count: u32,
) -> bool {
    let data = if data == 0 {
        e.mem.u32(entry.wrapping_add(0x30))
    } else {
        data
    };
    let mut count = count;
    if count == 0 {
        count = e.mem.u32(entry.wrapping_add(0x20));
        if count == 0 {
            count = 1;
        }
    }
    let register = e.mem.u32(entry.wrapping_add(0x1c));
    let device = shader_device(e, this.addr());
    let slot = match entry_type(e, entry) {
        1 => SLOT_DEVICE_SET_PS_B,
        3 => SLOT_DEVICE_SET_PS_I,
        _ => SLOT_DEVICE_SET_PS_F,
    };
    e.vcall(device, slot, &args![register, data, count]).i32() >= 0
}

// Typed from 00e89a40
pub fn pixel_shader_set_shader_constant_array(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    count: u32,
    registers: u32,
    indices: u32,
) -> bool {
    let kind = entry_type(e, entry);
    if kind != 8 && kind != 9 {
        return false;
    }
    let mut register = e.mem.u32(entry.wrapping_add(0x1c));
    for element in 0..count {
        let state = e.mem.u32(this.addr().wrapping_add(0x28));
        let index = u32::from(e.mem.u16(indices.wrapping_add(element.wrapping_mul(2))));
        let device = state_device(e, state);
        let source = (index.wrapping_mul(registers) << 4).wrapping_add(data);
        e.vcall(
            device,
            SLOT_DEVICE_SET_PS_F,
            &args![register, source, registers],
        );
        register = register.wrapping_add(registers);
    }
    true
}

// Typed from 00e96cd0
pub fn hlsl_pixel_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let table = e.mem.u32(base.wrapping_add(PIXEL_TABLE_OFFSET));
    if table != 0 {
        e.vcall(table, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(PIXEL_TABLE_OFFSET), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e8_98c0,
        pixel_shader_destroy_renderer_data(e, this)
    );
}

// Typed from 00e96d00
pub fn hlsl_pixel_shader_recreate_renderer_data(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_98d0,
        pixel_shader_recreate_renderer_data(e, this)
    )
}

// Typed from 00e96d10
pub fn hlsl_pixel_shader_get_variable_count(e: &mut Engine, this: Ptr) -> u32 {
    let table = e.mem.u32(this.addr().wrapping_add(PIXEL_TABLE_OFFSET));
    if table == 0 {
        return 0;
    }
    hlsl_variable_count(e, table)
}

// Typed from 00e96d40
pub fn hlsl_pixel_shader_get_variable_name(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let table = e.mem.u32(this.addr().wrapping_add(PIXEL_TABLE_OFFSET));
    hlsl_variable_name(e, table, index)
}

// Typed from 00e96da0
pub fn hlsl_pixel_shader_set_shader_constant(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    _unused_3: u32,
) -> bool {
    hlsl_set_shader_constant(e, this.addr(), entry, data, HlslStage::Pixel)
}

// Typed from 00e96fb0
pub fn hlsl_pixel_shader_set_shader_constant_array(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    count: u32,
    registers: u32,
    indices: u32,
) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(PIXEL_TABLE_OFFSET)) == 0
        || e.mem.u32(base.wrapping_add(0x20)) == 0
    {
        return false;
    }
    let kind = entry_type(e, entry);
    if kind != 8 && kind != 9 {
        return false;
    }
    let data = if data == 0 {
        e.mem.u32(entry.wrapping_add(0x30))
    } else {
        data
    };
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        if !hlsl_resolve_entry(
            e,
            base,
            entry,
            frame,
            0x14,
            0x1c,
            PIXEL_TABLE_OFFSET,
            PIXEL_ARRAY_NOT_FOUND_FMT,
        ) {
            return false;
        }
        let matrix = frame + 0x20;
        let mut register = e.mem.u32(entry.wrapping_add(0x1c));
        let mut source = data;
        for element in 0..count {
            if indices != 0 {
                let index = u32::from(e.mem.u16(indices.wrapping_add(element.wrapping_mul(2))));
                source = (index.wrapping_mul(registers) << 4).wrapping_add(data);
            }
            typed_call!(
                crate::draw::FAMILY,
                0x00ee_6dd4,
                crate::draw::thunks::matrix_transpose(e, Ptr::new(matrix), Ptr::new(source))
            );
            let device = shader_device(e, base);
            if e.vcall(
                device,
                SLOT_DEVICE_SET_PS_F,
                &args![register, matrix, registers],
            )
            .i32()
                < 0
            {
                return false;
            }
            if indices == 0 {
                source = source.wrapping_add(registers << 4);
            }
            register = register.wrapping_add(registers);
        }
        count != 0
    })
}

// Typed from 00e97210
pub fn hlsl_vertex_shader_destroy_renderer_data(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let table = e.mem.u32(base.wrapping_add(VERTEX_TABLE_OFFSET));
    if table != 0 {
        e.vcall(table, SLOT_COM_RELEASE, &args![]);
        e.mem.set_u32(base.wrapping_add(VERTEX_TABLE_OFFSET), 0);
    }
    typed_call!(
        super::FAMILY,
        0x00e8_9ac0,
        super::d3d_shader_interface::vertex_shader_destroy_renderer_data(e, this)
    );
}

// Typed from 00e97240
pub fn hlsl_vertex_shader_recreate_renderer_data(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        super::FAMILY,
        0x00e8_9ad0,
        super::d3d_shader_interface::vertex_shader_recreate_renderer_data(e, this)
    )
}

// Typed from 00e97250
pub fn hlsl_vertex_shader_get_variable_count(e: &mut Engine, this: Ptr) -> u32 {
    let table = e.mem.u32(this.addr().wrapping_add(VERTEX_TABLE_OFFSET));
    if table == 0 {
        return 0;
    }
    hlsl_variable_count(e, table)
}

// Typed from 00e97280
pub fn hlsl_vertex_shader_get_variable_name(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let table = e.mem.u32(this.addr().wrapping_add(VERTEX_TABLE_OFFSET));
    hlsl_variable_name(e, table, index)
}

// Typed from 00e972e0
pub fn hlsl_vertex_shader_set_shader_constant(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    _unused_3: u32,
) -> bool {
    hlsl_set_shader_constant(e, this.addr(), entry, data, HlslStage::Vertex)
}

// Typed from 00e974f0
pub fn hlsl_vertex_shader_set_shader_constant_array(
    e: &mut Engine,
    this: Ptr,
    entry: u32,
    data: u32,
    count: u32,
    registers: u32,
    indices: u32,
) -> bool {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(VERTEX_TABLE_OFFSET)) == 0
        || e.mem.u32(base.wrapping_add(0x20)) == 0
    {
        return false;
    }
    let kind = entry_type(e, entry);
    if kind != 8 && kind != 9 {
        return false;
    }
    let data = if data == 0 {
        e.mem.u32(entry.wrapping_add(0x30))
    } else {
        data
    };
    let untransposed = matches!(e.mem.u32(entry.wrapping_add(0x10)), 0x21..=0x24);
    e.with_stack(0x60, |e, frame| {
        let frame = frame.addr();
        if !hlsl_resolve_entry(
            e,
            base,
            entry,
            frame,
            0x14,
            0x14,
            VERTEX_TABLE_OFFSET,
            VERTEX_ARRAY_NOT_FOUND_FMT,
        ) {
            return false;
        }
        let matrix = frame + 0x20;
        if indices == 0 && untransposed {
            let registers = e.mem.u32(entry.wrapping_add(0x20));
            let register = e.mem.u32(entry.wrapping_add(0x1c));
            let state = e.mem.u32(base.wrapping_add(0x28));
            return typed_call!(
                super::FAMILY,
                0x00e8_9b10,
                super::d3d_shader_interface::renderer_set_vs_constant_f(
                    e,
                    Ptr::new(state),
                    register,
                    data,
                    registers,
                    0
                )
            );
        }
        let mut register = e.mem.u32(entry.wrapping_add(0x1c));
        let mut source = data;
        for element in 0..count {
            let mut handed = matrix;
            if indices != 0 {
                let index = u32::from(e.mem.u16(indices.wrapping_add(element.wrapping_mul(2))));
                let element_data = (index.wrapping_mul(registers) << 4).wrapping_add(data);
                if untransposed {
                    handed = element_data;
                } else {
                    typed_call!(
                        crate::draw::FAMILY,
                        0x00ee_6dd4,
                        crate::draw::thunks::matrix_transpose(
                            e,
                            Ptr::new(matrix),
                            Ptr::new(element_data),
                        )
                    );
                }
            } else {
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6dd4,
                    crate::draw::thunks::matrix_transpose(e, Ptr::new(matrix), Ptr::new(source))
                );
            }
            let device = shader_device(e, base);
            if e.vcall(
                device,
                SLOT_DEVICE_SET_VS_F,
                &args![register, handed, registers],
            )
            .i32()
                < 0
            {
                return false;
            }
            register = register.wrapping_add(registers);
            if indices == 0 {
                source = source.wrapping_add(registers << 4);
            }
        }
        count != 0
    })
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e8_98c0, pixel_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e8_98d0, pixel_shader_recreate_renderer_data(Ptr) -> u32),
        entry!(
            0x00e8_98e0,
            set_pixel_shader_constant_b(Ptr, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e8_9910,
            set_pixel_shader_constant_f(Ptr, u32, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e8_9940,
            set_pixel_shader_constant_i(Ptr, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00e8_9970, pixel_shader_destruct(Ptr)),
        entry!(
            0x00e8_99a0,
            pixel_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e8_9a40,
            pixel_shader_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00e9_6cd0, hlsl_pixel_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e9_6d00, hlsl_pixel_shader_recreate_renderer_data(Ptr) -> u32),
        entry!(0x00e9_6d10, hlsl_pixel_shader_get_variable_count(Ptr) -> u32),
        entry!(0x00e9_6d40, hlsl_pixel_shader_get_variable_name(Ptr, u32) -> u32),
        entry!(
            0x00e9_6da0,
            hlsl_pixel_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_6fb0,
            hlsl_pixel_shader_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32) -> bool
        ),
        entry!(0x00e9_7210, hlsl_vertex_shader_destroy_renderer_data(Ptr)),
        entry!(0x00e9_7240, hlsl_vertex_shader_recreate_renderer_data(Ptr) -> u32),
        entry!(0x00e9_7250, hlsl_vertex_shader_get_variable_count(Ptr) -> u32),
        entry!(0x00e9_7280, hlsl_vertex_shader_get_variable_name(Ptr, u32) -> u32),
        entry!(
            0x00e9_72e0,
            hlsl_vertex_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
        ),
        entry!(
            0x00e9_74f0,
            hlsl_vertex_shader_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32) -> bool
        ),
    ]
}
