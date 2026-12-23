//! `NiD3DShaderConstantMap` and `NiShaderConstantMapEntry` (`gamebryo-050`, 43 functions):
//! entry construction/destruction/setters, entry array resizing and insertion/removal,
//! entry lookup and typed addition, constant/attribute/global/object/operator/defined mapping,
//! texture transform matrix setup, operator arithmetic, and dynamic effect data extraction.

use crate::draw::defined::{copy_float, store_vector, unsigned_to_float};
use crate::nimain::helpers::{
    add_ref, assign_fixed_string, copy_words, empty_fixed_string, low_u16, low_u8, name_add_ref,
    name_release, ni_alloc, ni_free, ni_new, ni_sized_delete, release_ref, INTERLOCKED_DECREMENT,
    INTERLOCKED_INCREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
    x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const ENTRY_VTABLE: u32 = 0x010e_f4d8;
const ENTRY_SIZE: u32 = 0x38;
const MAP_VTABLE: u32 = 0x010e_f544;
const ENTRY_ARRAY_VTABLE: u32 = 0x010e_f53c;
const BASE_MAP_SIZE: u32 = 0x0c;

const OBJECT_FLAGS_TABLE: u32 = 0x011f_5f7c;
const OBJECT_KIND_TABLE: u32 = 0x011f_5f90;
const PREDEFINED_TYPE_TABLE: u32 = 0x011f_5fb4;
const CONSTANT_TYPE_TABLE: u32 = 0x011f_5fc4;

const PREDEFINED_DATA_50: u32 = 0x011b_f63c;
const PREDEFINED_DATA_51: u32 = 0x011b_f64c;
const EXTRA_DATA_TIME_NAME: u32 = 0x011b_f65c;
const AMBIENT_VECTOR: u32 = 0x011f_4998;
const ENTRY_KEY_SHIFT: u32 = 0x0110_1294;
const LIGHT_RTTI: u32 = 0x011f_5f6c;
const ATTRIBUTE_VECTOR_RTTI: u32 = 0x011f_5b60;
const ATTRIBUTE_COLOR_RTTI: u32 = 0x011f_5b68;
const SPOT_LIGHT_RTTI: u32 = 0x011f_4a98;
const ORIGIN_POINT: u32 = 0x011f_426c;
const FAR_SCALE_DOUBLE: u32 = 0x010e_f4e0;
const PI_DOUBLE: u32 = 0x0101_ff40;
const HALF_TURN_DEGREES_DOUBLE: u32 = 0x0104_ed58;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
const THREE_FLOAT: u32 = 0x0101_7718;

const TEXT_INVALID_ENTRIES: u32 = 0x010e_f4e8;
const TEXT_INVALID_OPERANDS: u32 = 0x010e_f510;

const EFFECT_DATA_SCRATCH: u32 = 0x0126_f770;
const CONSTANT_BYTE_SCRATCH: u32 = 0x0126_f7b0;
const CONSTANT_WORDS_SCRATCH: u32 = 0x0126_f7b4;
const CONSTANT_FLOATS_SCRATCH: u32 = 0x0126_f7cc;
const CONSTANT_MATRIX_SCRATCH: u32 = 0x0126_f7e0;
const FIRST_MATRIX_SCRATCH: u32 = 0x0126_f820;
const SECOND_MATRIX_SCRATCH: u32 = 0x0126_f860;
const FIRST_VECTOR_SCRATCH: u32 = 0x0126_f8a0;
const SECOND_VECTOR_SCRATCH: u32 = 0x0126_f8b0;
const MATRIX_RESULT_SCRATCH: u32 = 0x0126_f8c0;
const VECTOR_RESULT_SCRATCH: u32 = 0x0126_f900;

/// Unconverted callees remaining on `e.call`.
const MAKE_FIXED_STRING: u32 = 0x00a5_b690;

const KIND_MASK: u32 = 0xf000_0000;
const KIND_CONSTANT: u32 = 0x1000_0000;
const KIND_PREDEFINED: u32 = 0x2000_0000;
const KIND_ATTRIBUTE: u32 = 0x3000_0000;
const KIND_GLOBAL: u32 = 0x4000_0000;
const KIND_OPERATOR: u32 = 0x5000_0000;
const KIND_OBJECT: u32 = 0x6000_0000;

const ERR_NOT_FOUND: u32 = 0x10;
const ERR_DUPLICATE: u32 = 0x20;
const ERR_INSERT_FAILED: u32 = 0x30;
const ERR_INVALID: u32 = 0x40;
const ERR_PROGRAM_REJECTED: u32 = 0x50;
const ERR_EFFECT_FAILED: u32 = 0x60;

const OPERAND_MATRIX: u32 = 9;
const ZERO_BITS: u32 = 0;
const ONE_BITS: u32 = 0x3f80_0000;

const SLOT_DELETE: u32 = 0x00;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;
const SLOT_ADD_ATTRIBUTE_ENTRY: u32 = 0x10;
const SLOT_ADD_CONSTANT_ENTRY: u32 = 0x14;
const SLOT_ADD_GLOBAL_ENTRY: u32 = 0x18;
const SLOT_ADD_OPERATOR_ENTRY: u32 = 0x1c;
const SLOT_ADD_OBJECT_ENTRY: u32 = 0x20;
const SLOT_ADD_PREDEFINED_ENTRY: u32 = 0x68;
const SLOT_GET_ENTRY: u32 = 0x70;
const SLOT_GET_ENTRY_AT_INDEX: u32 = 0x74;
const SLOT_SET_SHADER_CONSTANT: u32 = 0x74;
const SLOT_GET_ENTRY_INDEX: u32 = 0x7c;
const SLOT_INSERT_ENTRY: u32 = 0x80;
const SLOT_INSERT_DEFINED_ENTRY: u32 = 0x84;
const SLOT_SETUP_PREDEFINED_ENTRY: u32 = 0x88;
const SLOT_SETUP_OBJECT_ENTRY: u32 = 0xa0;

#[derive(Clone, Copy, PartialEq)]
enum OperandSide {
    Scalar,
    Vector,
}

fn operand_side(kind: u32) -> Option<OperandSide> {
    match kind {
        3 | 4 => Some(OperandSide::Scalar),
        7 | 10 => Some(OperandSide::Vector),
        _ => None,
    }
}

fn assign_entry_slot(e: &mut Engine, slot: u32, object: u32, element: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    release_ref(e, old);
    let new = e.mem.u32(element);
    e.mem.set_u32(slot, new);
    if new != 0 {
        add_ref(e, new);
    }
}

fn set_fixed_string(e: &mut Engine, field: u32, text: u32) {
    let handle = if text == 0 {
        empty_fixed_string(e)
    } else {
        e.call(MAKE_FIXED_STRING, &args![text]).u32()
    };
    assign_fixed_string(e, field, handle);
    name_release(e, handle);
}

fn set_data_source(e: &mut Engine, entry: u32, size: u32, source: u32, copy: bool) {
    if copy {
        let old = e.mem.u32(entry.wrapping_add(0x30));
        e.mem.set_u8(entry.wrapping_add(0x34), 1);
        ni_free(e, old);
        let block = ni_alloc(e, size);
        e.mem.set_u32(entry.wrapping_add(0x30), block);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, block, source, size)
        );
    } else {
        e.mem.set_u8(entry.wrapping_add(0x34), 0);
        e.mem.set_u32(entry.wrapping_add(0x30), source);
    }
}

fn new_entry(e: &mut Engine) -> u32 {
    let block = ni_new(e, ENTRY_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_1ba0,
            entry_construct(e, Ptr::new(block))
        )
        .addr()
    } else {
        0
    }
}

fn insert_into(e: &mut Engine, this: Ptr, array: u32, entry: Ptr) -> u32 {
    let base = this.addr();
    let entry_addr = entry.addr();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), entry_addr);
        if entry_addr != 0 {
            add_ref(e, entry_addr);
        }
        let index = typed_call!(
            super::FAMILY,
            0x00e8_7800,
            array_add_first_empty(e, Ptr::new(base.wrapping_add(array)), local)
        );
        let failed = index == 0xffff_ffff;
        release_ref(e, entry_addr);
        if failed {
            e.mem.set_u32(base.wrapping_add(0x34), ERR_INSERT_FAILED);
        }
        e.mem.u32(base.wrapping_add(0x34))
    })
}

fn insert_or_delete(e: &mut Engine, this: u32, entry: u32) -> u32 {
    let error = e.vcall(this, SLOT_INSERT_ENTRY, &args![entry]).u32();
    e.mem.set_u32(this.wrapping_add(0x34), error);
    if error == 0 {
        return 0;
    }
    e.vcall(entry, SLOT_DELETE, &args![1u32]);
    e.mem.u32(this.wrapping_add(0x34))
}

pub(super) fn entry_type(e: &Engine, entry: u32) -> u32 {
    let flags = e.mem.u32(entry.wrapping_add(0x14)) & 0xff;
    e.mem
        .u32(CONSTANT_TYPE_TABLE.wrapping_add(flags.wrapping_mul(4)))
}

fn invert_transpose(e: &mut Engine, matrix: u32, inverse: bool, transpose: bool) {
    if inverse {
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dda,
            crate::draw::thunks::matrix_inverse(e, Ptr::new(matrix), 0, Ptr::new(matrix))
        );
    }
    if transpose {
        typed_call!(
            crate::draw::FAMILY,
            0x00ee_6dd4,
            crate::draw::thunks::matrix_transpose(e, Ptr::new(matrix), Ptr::new(matrix))
        );
    }
}

fn set_constant_with(e: &mut Engine, program: u32, entry: u32, data: u32, word: u32) -> u32 {
    if e.vcall(program, SLOT_SET_SHADER_CONSTANT, &args![entry, data, word])
        .bool()
    {
        0
    } else {
        ERR_PROGRAM_REJECTED
    }
}

fn copy_floats_to(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let value = copy_float(e, from.wrapping_add(i.wrapping_mul(4)));
        e.mem.set_u32(to.wrapping_add(i.wrapping_mul(4)), value);
    }
}

fn widen_rows(e: &mut Engine, to: u32, from: u32) {
    for row in 0..3u32 {
        copy_floats_to(
            e,
            to.wrapping_add(row.wrapping_mul(0x10)),
            from.wrapping_add(row.wrapping_mul(0x0c)),
            3,
        );
        e.mem
            .set_u32(to.wrapping_add(row.wrapping_mul(0x10) + 0x0c), ZERO_BITS);
    }
}

fn store_identity(e: &mut Engine, at: u32) {
    for offset in [
        0x38u32, 0x34, 0x30, 0x2c, 0x24, 0x20, 0x1c, 0x18, 0x10, 0x0c, 0x08, 0x04,
    ] {
        e.mem.set_u32(at.wrapping_add(offset), ZERO_BITS);
    }
    for offset in [0x3cu32, 0x28, 0x14, 0] {
        e.mem.set_u32(at.wrapping_add(offset), ONE_BITS);
    }
}

fn scale_first_matrix(e: &mut Engine, factor: f64) {
    for i in 0..16u32 {
        let addr = FIRST_MATRIX_SCRATCH + i.wrapping_mul(4);
        let entry = if i == 15 {
            x87_m32(e.mem.u32(addr))
        } else {
            x87_load32(e.mem.u32(addr))
        };
        let product = x87_store32(x87_mul(entry, factor));
        e.mem
            .set_u32(MATRIX_RESULT_SCRATCH + i.wrapping_mul(4), product);
    }
}

fn scale_first_vector(e: &mut Engine, factor: f64) {
    for i in 0..4u32 {
        let addr = FIRST_VECTOR_SCRATCH + i.wrapping_mul(4);
        let component = if i == 3 {
            x87_m32(e.mem.u32(addr))
        } else {
            x87_load32(e.mem.u32(addr))
        };
        let product = x87_store32(x87_mul(component, factor));
        e.mem
            .set_u32(VECTOR_RESULT_SCRATCH + i.wrapping_mul(4), product);
    }
}

fn finish_matrix(e: &mut Engine, program: u32, entry: u32, inverse: u8, transpose: u8) -> u32 {
    invert_transpose(e, MATRIX_RESULT_SCRATCH, inverse != 0, transpose != 0);
    set_constant_with(e, program, entry, MATRIX_RESULT_SCRATCH, 0)
}

fn inverse_scalar(e: &Engine) -> f64 {
    let scalar = x87_load32(e.mem.u32(SECOND_VECTOR_SCRATCH));
    x87_load32(x87_store32(x87_div(1.0, scalar)))
}

fn fill_operand(e: &mut Engine, operand: u32, kind: u32, data: u32) -> u32 {
    let vector = FIRST_VECTOR_SCRATCH.wrapping_add(operand << 4);
    let matrix = FIRST_MATRIX_SCRATCH.wrapping_add(operand << 6);
    match kind {
        3 | 4 => copy_floats_to(e, vector, data, 1),
        5 => copy_floats_to(e, vector, data, 2),
        6 => copy_floats_to(e, vector, data, 3),
        7 | 10 => copy_floats_to(e, vector, data, 4),
        8 => {
            widen_rows(e, matrix, data);
            for i in 12..15u32 {
                e.mem
                    .set_u32(matrix.wrapping_add(i.wrapping_mul(4)), ZERO_BITS);
            }
            e.mem.set_u32(matrix.wrapping_add(0x3c), ONE_BITS);
        }
        9 => copy_floats_to(e, matrix, data, 16),
        _ => return 0,
    }
    kind
}

fn far_point(e: &mut Engine, light: u32, to: u32) {
    let scale = x87_load64(e.mem.u64(FAR_SCALE_DOUBLE));
    let x = x87_mul(x87_load32(e.mem.u32(light.wrapping_add(0xf0))), scale);
    e.mem.set_u32(to, x87_store32(x));
    let y = x87_mul(x87_load32(e.mem.u32(light.wrapping_add(0xf4))), scale);
    e.mem.set_u32(to + 4, x87_store32(y));
    let z = x87_mul(scale, x87_m32(e.mem.u32(light.wrapping_add(0xf8))));
    e.mem.set_u32(to + 8, x87_store32(z));
}

fn trig_bits(e: &mut Engine, kind: u32, time: u32) -> u32 {
    let input = x87_load32(time);
    let result = match kind {
        0 => typed_call!(
            crate::crt::FAMILY,
            0x00ec_a0a0,
            crate::crt::trig::ci_sin(e, input)
        ),
        1 => typed_call!(
            crate::crt::FAMILY,
            0x00ec_9f70,
            crate::crt::trig::ci_cos(e, input)
        ),
        _ => typed_call!(
            crate::crt::FAMILY,
            0x00ec_a5d0,
            crate::crt::trig::ci_tan(e, input)
        ),
    };
    x87_quiet_bits(x87_store32(result))
}

fn set_up_operand(
    e: &mut Engine,
    this: Ptr,
    operand: u32,
    entry: u32,
    words: [u32; 7],
    second: bool,
) -> Option<u32> {
    let [word_3, word_4, word_5, word_6, word_7, word_8, word_9] = words;
    let kind = e.mem.u32(entry.wrapping_add(0x14)) & KIND_MASK;
    let attribute = |e: &mut Engine| {
        typed_call!(
            super::FAMILY,
            0x00e8_6ca0,
            setup_attribute_constant_value(
                e,
                this,
                operand,
                Ptr::new(entry),
                word_3,
                word_4,
                word_5,
                word_7,
                word_8,
                word_9
            )
        );
    };
    match kind {
        KIND_PREDEFINED => {
            let key = e.mem.u32(entry.wrapping_add(0x0c));
            let mapping = typed_call!(
                crate::nimain::FAMILY,
                0x00a9_c0a0,
                crate::nimain::shader_constant_map::look_up_predefined_mapping_type_by_key(e, key)
            );
            typed_call!(
                super::FAMILY,
                0x00e8_5d10,
                setup_defined_constant_value(
                    e, this, operand, entry, word_3, word_4, word_5, word_6, word_7, word_8
                )
            );
            return Some(mapping);
        }
        KIND_GLOBAL => {
            typed_call!(
                super::FAMILY,
                0x00e8_6a50,
                setup_constant_constant_value(e, operand, Ptr::new(entry), word_9)
            );
        }
        KIND_ATTRIBUTE => attribute(e),
        KIND_CONSTANT => {
            if second {
                typed_call!(
                    super::FAMILY,
                    0x00e8_6a50,
                    setup_constant_constant_value(e, operand, Ptr::new(entry), word_9)
                );
            } else {
                attribute(e);
            }
        }
        _ => {}
    }
    None
}

// Typed from 00a9beb0
pub fn base_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), BASE_MAP_SIZE);
    }
    this
}

// Typed from 00e81b00
pub fn copy_matrix_floats(e: &mut Engine, destination: Ptr, source: Ptr) {
    copy_floats_to(e, destination.addr(), source.addr(), 16);
}

// Typed from 00e81b60
pub fn scm_extra_data_get_next_entry(
    e: &mut Engine,
    this: Ptr,
    register: u32,
    program_type: u32,
    index: u32,
    _unused_4: u32,
) -> u32 {
    let t = this.addr();
    let shift = e.mem.u32(ENTRY_KEY_SHIFT);
    let key = program_type.wrapping_shl(shift) | register;
    let pairs = e.mem.u32(t.wrapping_add(0x24 + index.wrapping_mul(4)));
    let cursor_at = t.wrapping_add(0x18 + index.wrapping_mul(4));
    let cursor = e.mem.u32(cursor_at);
    let pair = pairs.wrapping_add(cursor.wrapping_mul(8));
    if e.mem.u32(pair) != key {
        return 0;
    }
    let value = e.mem.u32(pair.wrapping_add(4));
    e.mem.set_u32(cursor_at, cursor.wrapping_add(1));
    value
}

// Typed from 00e81ba0
pub fn entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(base + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![REF_OBJECT_COUNT]);
    e.mem.set_u32(base, ENTRY_VTABLE);
    e.mem.set_u8(base + 8, 1);
    let null = empty_fixed_string(e);
    e.mem.set_u32(base + 0x0c, null);
    for offset in [0x14u32, 0x18, 0x1c, 0x20] {
        e.mem.set_u32(base + offset, 0);
    }
    let null = empty_fixed_string(e);
    e.mem.set_u32(base + 0x24, null);
    for offset in [0x28u32, 0x2c, 0x30] {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in [0x34u32, 0x35, 0x36] {
        e.mem.set_u8(base + offset, 0);
    }
    this
}

// Typed from 00e81c00
pub fn entry_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, ENTRY_VTABLE);
    if e.mem.u8(base + 0x34) != 0 {
        let data = e.mem.u32(base + 0x30);
        ni_free(e, data);
    }
    for field in [0x24u32, 0x0c] {
        let handle = e.mem.u32(base + field);
        name_release(e, handle);
    }
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00e81c60
pub fn entry_set_variable_name(e: &mut Engine, this: Ptr, name: Ptr) {
    let handle = e.mem.u32(name.addr());
    assign_fixed_string(e, this.addr().wrapping_add(0x24), handle);
}

// Typed from 00e81ca0
pub fn entry_set_data(e: &mut Engine, this: Ptr, size: u32, stride: u32, source: u32, copy: u8) {
    let t = this.addr();
    e.mem.set_u32(t.wrapping_add(0x28), size);
    e.mem.set_u32(t.wrapping_add(0x2c), stride);
    set_data_source(e, t, size, source, copy != 0);
}

// Typed from 00e81d00
pub fn set_renderer(e: &mut Engine, this: Ptr, renderer: Ptr) {
    let base = this.addr();
    let renderer = renderer.addr();
    e.mem.set_u32(base + 0x3c, renderer);
    if renderer != 0 {
        let device = e.mem.u32(renderer + 0x288);
        let old = e.mem.u32(base + 0x38);
        if old != 0 {
            e.vcall(old, SLOT_COM_RELEASE, &args![]);
        }
        e.mem.set_u32(base + 0x38, device);
        if device != 0 {
            e.vcall(device, SLOT_COM_ADD_REF, &args![]);
        }
        let renderer = e.mem.u32(base + 0x3c);
        let state = e.mem.u32(renderer.wrapping_add(0x8b8));
        e.mem.set_u32(base + 0x40, state);
        return;
    }
    let old = e.mem.u32(base + 0x38);
    if old != 0 {
        e.vcall(old, SLOT_COM_RELEASE, &args![]);
    }
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_u32(base + 0x40, 0);
}

// Typed from 00e81d70
#[allow(clippy::too_many_arguments)]
pub fn add_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    flags: u32,
    extra: u32,
    register: u32,
    register_count: u32,
    variable: u32,
    data_size: u32,
    data_stride: u32,
    data_source: u32,
    copy_data: u32,
) -> u32 {
    let base = this.addr();
    e.mem.set_u32(base + 0x34, 0);
    let entry = e.vcall(base, SLOT_GET_ENTRY, &args![key]).u32();
    if entry != 0 && e.mem.u32(entry + 0x18) == extra {
        e.mem.set_u32(base + 0x34, ERR_DUPLICATE);
        return ERR_DUPLICATE;
    }
    let all = args![
        key,
        flags,
        extra,
        register,
        register_count,
        variable,
        data_size,
        data_stride,
        data_source,
        copy_data
    ];
    let result = match flags & KIND_MASK {
        KIND_ATTRIBUTE => e.vcall(base, SLOT_ADD_ATTRIBUTE_ENTRY, &all).u32(),
        KIND_CONSTANT => e.vcall(base, SLOT_ADD_CONSTANT_ENTRY, &all).u32(),
        KIND_PREDEFINED => e
            .vcall(
                base,
                SLOT_ADD_PREDEFINED_ENTRY,
                &args![key, extra, register, variable, 0u32, 0u32, 0u32, 0u32],
            )
            .u32(),
        KIND_GLOBAL => e.vcall(base, SLOT_ADD_GLOBAL_ENTRY, &all).u32(),
        KIND_OPERATOR => e
            .vcall(
                base,
                SLOT_ADD_OPERATOR_ENTRY,
                &args![key, flags, extra, register, register_count, variable],
            )
            .u32(),
        KIND_OBJECT => {
            let object = e
                .mem
                .u32(OBJECT_KIND_TABLE + ((flags >> 8) & 0xff).wrapping_mul(4));
            e.vcall(
                base,
                SLOT_ADD_OBJECT_ENTRY,
                &args![key, register, variable, extra, object],
            )
            .u32()
        }
        _ => {
            e.mem.set_u32(base + 0x34, ERR_INVALID);
            return e.mem.u32(base + 0x34);
        }
    };
    e.mem.set_u32(base + 0x34, result);
    result
}

// Typed from 00e81f10
#[allow(clippy::too_many_arguments)]
pub fn add_predefined_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    extra: u32,
    register: u32,
    variable: u32,
    data_size: u32,
    data_stride: u32,
    data_source: u32,
    copy_data: bool,
) -> u32 {
    let base = this.addr();
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    e.mem.set_u32(entry.wrapping_add(0x18), extra);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    e.mem.set_u32(entry.wrapping_add(0x28), data_size);
    e.mem.set_u32(entry.wrapping_add(0x2c), data_stride);
    set_data_source(e, entry, data_size, data_source, copy_data);
    e.mem.set_u32(entry.wrapping_add(0x14), KIND_PREDEFINED);
    let error = e
        .vcall(base, SLOT_SETUP_PREDEFINED_ENTRY, &args![entry])
        .u32();
    e.mem.set_u32(base + 0x34, error);
    if error == 0 {
        let error = e
            .vcall(base, SLOT_INSERT_DEFINED_ENTRY, &args![entry])
            .u32();
        e.mem.set_u32(base + 0x34, error);
        return error;
    }
    e.vcall(entry, SLOT_DELETE, &args![1u32]);
    e.mem.u32(base + 0x34)
}

// Typed from 00e82090
#[allow(clippy::too_many_arguments)]
pub fn add_attribute_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    flags: u32,
    extra: u32,
    register: u32,
    register_count: u32,
    variable: u32,
    data_size: u32,
    data_stride: u32,
    data_source: u32,
    copy_data: u8,
) -> u32 {
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    e.mem.set_u32(
        entry.wrapping_add(0x14),
        (flags & 0x0fff_ffff) | KIND_ATTRIBUTE,
    );
    e.mem.set_u32(entry.wrapping_add(0x18), extra);
    e.mem.set_u32(entry.wrapping_add(0x20), register_count);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    if data_source != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_1ca0,
            entry_set_data(
                e,
                Ptr::new(entry),
                data_size,
                data_stride,
                data_source,
                copy_data
            )
        );
    }
    insert_or_delete(e, this.addr(), entry)
}

// Typed from 00e821e0
#[allow(clippy::too_many_arguments)]
pub fn add_global_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    flags: u32,
    extra: u32,
    register: u32,
    register_count: u32,
    variable: u32,
    data_size: u32,
    data_stride: u32,
    data_source: u32,
    copy_data: u8,
) -> u32 {
    let t = this.addr();
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    let entry_flags = (flags & 0x0fff_ffff) | KIND_GLOBAL;
    e.mem.set_u32(entry.wrapping_add(0x20), register_count);
    e.mem.set_u32(entry.wrapping_add(0x14), entry_flags);
    e.mem.set_u32(entry.wrapping_add(0x18), extra);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    e.mem.set_u32(entry.wrapping_add(0x28), data_size);
    e.mem.set_u32(entry.wrapping_add(0x2c), data_stride);
    set_data_source(e, entry, data_size, data_source, copy_data != 0);
    let error = e.vcall(t, SLOT_INSERT_ENTRY, &args![entry]).u32();
    e.mem.set_u32(t.wrapping_add(0x34), error);
    if error != 0 {
        e.vcall(entry, SLOT_DELETE, &args![1u32]);
        return e.mem.u32(t.wrapping_add(0x34));
    }
    let kind = e
        .mem
        .u32(CONSTANT_TYPE_TABLE.wrapping_add((entry_flags & 0xff).wrapping_mul(4)));
    let handle = if key == 0 {
        empty_fixed_string(e)
    } else {
        e.call(MAKE_FIXED_STRING, &args![key]).u32()
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0400,
            crate::nimain::shader_factory::register_global_shader_constant(
                e,
                slot,
                kind,
                data_size,
                Ptr::new(data_source)
            )
        );
        let handle = e.mem.u32(slot.addr());
        name_release(e, handle);
    });
    e.mem.u32(t.wrapping_add(0x34))
}

// Typed from 00e823d0
#[allow(clippy::too_many_arguments)]
pub fn add_operator_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    flags: u32,
    extra: u32,
    register: u32,
    register_count: u32,
    variable: u32,
) -> u32 {
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    e.mem.set_u32(
        entry.wrapping_add(0x14),
        (flags & 0x0fff_ffff) | KIND_OPERATOR,
    );
    e.mem.set_u32(entry.wrapping_add(0x18), extra);
    e.mem.set_u32(entry.wrapping_add(0x20), register_count);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    insert_or_delete(e, this.addr(), entry)
}

// Typed from 00e82500
pub fn add_object_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    register: u32,
    variable: u32,
    extra: u32,
    object_type: u32,
) -> u32 {
    let t = this.addr();
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    e.mem.set_u32(entry.wrapping_add(0x18), extra);
    let object_flags = u32::from(
        e.mem
            .u16(OBJECT_FLAGS_TABLE.wrapping_add(object_type.wrapping_mul(2))),
    );
    e.mem
        .set_u32(entry.wrapping_add(0x14), object_flags | KIND_OBJECT);
    let error = e.vcall(t, SLOT_SETUP_OBJECT_ENTRY, &args![entry]).u32();
    e.mem.set_u32(t.wrapping_add(0x34), error);
    if error == 0 {
        let error = e.vcall(t, SLOT_INSERT_ENTRY, &args![entry]).u32();
        e.mem.set_u32(t.wrapping_add(0x34), error);
        return error;
    }
    e.vcall(entry, SLOT_DELETE, &args![1u32]);
    e.mem.u32(t.wrapping_add(0x34))
}

// Typed from 00e82640
pub fn get_entry(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let base = this.addr();
    for array in [0x1cu32, 0x0c] {
        let size = u32::from(e.mem.u16(base + array + 0x0a));
        let mut index = 0u32;
        while index < size {
            let elements = e.mem.u32(base + array + 4);
            let entry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
            if entry != 0 {
                let name = e.mem.u32(entry + 0x0c);
                let cmp = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1360,
                    crate::crt::ni_system::ni_stricmp(e, key, name)
                );
                if cmp == 0 {
                    return entry;
                }
            }
            index += 1;
        }
    }
    0
}

// Typed from 00e826c0
pub fn get_entry_at_index(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let elements = e.mem.u32(this.addr().wrapping_add(0x10));
    e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00e82960
pub fn get_entry_index(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let t = this.addr();
    let size = u32::from(e.mem.u16(t.wrapping_add(0x16)));
    let mut index = 0u32;
    while index < size {
        let elements = e.mem.u32(t.wrapping_add(0x10));
        let entry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
        if entry != 0 {
            let name = e.mem.u32(entry.wrapping_add(0x0c));
            let cmp = typed_call!(
                crate::crt::FAMILY,
                0x00aa_1360,
                crate::crt::ni_system::ni_stricmp(e, key, name)
            );
            if cmp == 0 {
                return index;
            }
        }
        index += 1;
    }
    0xffff_ffff
}

// Typed from 00e829b0
pub fn setup_predefined_entry(e: &mut Engine, _unused_0: Ptr, entry: Ptr) -> u32 {
    let entry = entry.addr();
    e.with_stack(8, |e, locals| {
        let mapping_word = locals.addr();
        let count_word = locals.addr() + 4;
        e.mem.set_u32(count_word, 4);
        let key = e.mem.u32(entry + 0x0c);
        let found = typed_call!(
            crate::nimain::FAMILY,
            0x00a9_bfd0,
            crate::nimain::shader_constant_map::look_up_predefined_mapping(
                e,
                key,
                Ptr::new(mapping_word),
                Ptr::new(count_word)
            )
        );
        if !found {
            return ERR_INVALID;
        }
        let mapping = e.mem.u32(mapping_word);
        let count = e.mem.u32(count_word);
        let kind = typed_call!(
            crate::nimain::FAMILY,
            0x00a9_bbf0,
            crate::nimain::shader_constant_map::look_up_predefined_mapping_type(e, mapping, count)
        );
        let byte = u32::from(e.mem.u8(PREDEFINED_TYPE_TABLE.wrapping_add(kind)));
        let flags = e.mem.u32(entry + 0x14);
        e.mem.set_u32(entry + 0x14, byte | (flags & 0xffff_ff00));
        let mapping = e.mem.u32(mapping_word);
        if mapping == 0 {
            return ERR_INVALID;
        }
        if mapping < 0x45 {
            let registers = match mapping {
                0x21 | 0x23 => u32::from(e.mem.u16(entry + 0x1a)) * 3,
                0x22 | 0x24 => u32::from(e.mem.u16(entry + 0x1a)) * 4,
                0x19..=0x20 | 0x60..=0x63 => 4,
                _ => e.mem.u32(count_word),
            };
            e.mem.set_u32(entry + 0x20, registers);
        }
        e.mem.set_u32(entry + 0x10, mapping);
        let data = match mapping {
            0x50 => PREDEFINED_DATA_50,
            0x51 => PREDEFINED_DATA_51,
            _ => return 0,
        };
        e.mem.set_u32(entry + 0x30, data);
        e.mem.set_u8(entry + 0x34, 0);
        e.mem.set_u32(entry + 0x2c, 0x10);
        e.mem.set_u32(entry + 0x28, 0x10);
        0
    })
}

// Typed from 00e82ac0
pub fn setup_object_entry(e: &mut Engine, _this: Ptr, entry: Ptr) -> u32 {
    let entry = entry.addr();
    e.with_stack(0x0c, |e, locals| {
        let mapping_word = locals.addr();
        let first = mapping_word + 4;
        let second = mapping_word + 8;
        let key = e.mem.u32(entry.wrapping_add(0x0c));
        e.mem.set_u32(mapping_word, entry);
        e.mem.set_u32(first, 0);
        let found = typed_call!(
            crate::nimain::FAMILY,
            0x00a9_c0e0,
            crate::nimain::shader_constant_map::look_up_object_mapping(
                e,
                key,
                Ptr::new(mapping_word)
            )
        );
        if !found {
            return ERR_INVALID;
        }
        let mapping = e.mem.u32(mapping_word);
        let kind = typed_call!(
            crate::nimain::FAMILY,
            0x00a9_bcd0,
            crate::nimain::shader_constant_map::look_up_object_mapping_type(
                e,
                mapping,
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        let byte = u32::from(e.mem.u8(PREDEFINED_TYPE_TABLE.wrapping_add(kind)));
        let flags = e.mem.u32(entry.wrapping_add(0x14));
        e.mem
            .set_u32(entry.wrapping_add(0x14), byte | (flags & 0xffff_ff00));
        let mapping = e.mem.u32(mapping_word);
        if mapping == 0 {
            return ERR_INVALID;
        }
        let count = e.mem.u32(first);
        e.mem.set_u32(entry.wrapping_add(0x10), mapping);
        e.mem.set_u32(entry.wrapping_add(0x20), count);
        0
    })
}

// Typed from 00e82b40
pub fn perform_operator_multiply(
    e: &mut Engine,
    program: u32,
    entry: u32,
    first: u32,
    second: u32,
    inverse: u8,
    transpose: u8,
) -> u32 {
    match first {
        OPERAND_MATRIX => match second {
            3 | 4 => {
                let scalar = x87_load32(e.mem.u32(SECOND_VECTOR_SCRATCH));
                scale_first_matrix(e, scalar);
                finish_matrix(e, program, entry, inverse, transpose)
            }
            7 | 10 => {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_6e34,
                    crate::dispatch::forward::forward_71(
                        e,
                        Ptr::new(VECTOR_RESULT_SCRATCH),
                        Ptr::new(SECOND_VECTOR_SCRATCH),
                        Ptr::new(FIRST_MATRIX_SCRATCH)
                    )
                );
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            OPERAND_MATRIX => {
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(MATRIX_RESULT_SCRATCH),
                        Ptr::new(FIRST_MATRIX_SCRATCH),
                        Ptr::new(SECOND_MATRIX_SCRATCH)
                    )
                );
                finish_matrix(e, program, entry, inverse, transpose)
            }
            _ => 1,
        },
        7 | 10 => match second {
            3 | 4 => {
                let scalar = x87_load32(e.mem.u32(SECOND_VECTOR_SCRATCH));
                scale_first_vector(e, scalar);
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            7 | 10 => {
                for i in 0..4u32 {
                    let (loaded, operand) = if i == 0 {
                        (FIRST_VECTOR_SCRATCH, SECOND_VECTOR_SCRATCH)
                    } else {
                        (
                            SECOND_VECTOR_SCRATCH + i.wrapping_mul(4),
                            FIRST_VECTOR_SCRATCH + i.wrapping_mul(4),
                        )
                    };
                    let product = x87_store32(x87_mul(
                        x87_load32(e.mem.u32(loaded)),
                        x87_m32(e.mem.u32(operand)),
                    ));
                    e.mem
                        .set_u32(VECTOR_RESULT_SCRATCH + i.wrapping_mul(4), product);
                }
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            OPERAND_MATRIX => {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00ee_6e34,
                    crate::dispatch::forward::forward_71(
                        e,
                        Ptr::new(VECTOR_RESULT_SCRATCH),
                        Ptr::new(FIRST_VECTOR_SCRATCH),
                        Ptr::new(SECOND_MATRIX_SCRATCH)
                    )
                );
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            _ => 1,
        },
        _ => 1,
    }
}

// Typed from 00e82e70
pub fn perform_operator_divide(
    e: &mut Engine,
    program: u32,
    entry: u32,
    first: u32,
    second: u32,
    inverse: u8,
    transpose: u8,
) -> u32 {
    match first {
        OPERAND_MATRIX => {
            let signed = i32::from_ne_bytes(second.to_ne_bytes());
            if !(3..=4).contains(&signed) {
                return 1;
            }
            let factor = inverse_scalar(e);
            scale_first_matrix(e, factor);
            finish_matrix(e, program, entry, inverse, transpose)
        }
        7 | 10 => match second {
            3 | 4 => {
                let factor = inverse_scalar(e);
                scale_first_vector(e, factor);
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            7 | 10 => {
                for i in 0..4u32 {
                    let a = x87_load32(e.mem.u32(FIRST_VECTOR_SCRATCH + i.wrapping_mul(4)));
                    let b = x87_m32(e.mem.u32(SECOND_VECTOR_SCRATCH + i.wrapping_mul(4)));
                    let quotient = x87_store32(x87_div(a, b));
                    e.mem
                        .set_u32(VECTOR_RESULT_SCRATCH + i.wrapping_mul(4), quotient);
                }
                set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
            }
            _ => 1,
        },
        _ => 1,
    }
}

// Typed from 00e830f0
pub fn perform_operator_add(
    e: &mut Engine,
    program: u32,
    entry: u32,
    first: u32,
    second: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let (Some(first), Some(second)) = (operand_side(first), operand_side(second)) else {
        return 1;
    };
    for i in 0..4u32 {
        let a = FIRST_VECTOR_SCRATCH + i.wrapping_mul(4);
        let b = SECOND_VECTOR_SCRATCH + i.wrapping_mul(4);
        let sum = match (first, second) {
            (OperandSide::Scalar, OperandSide::Vector) => {
                let scalar = x87_load32(e.mem.u32(FIRST_VECTOR_SCRATCH));
                let component = if i == 0 || i == 3 {
                    x87_m32(e.mem.u32(b))
                } else {
                    x87_load32(e.mem.u32(b))
                };
                x87_add(scalar, component)
            }
            (OperandSide::Vector, OperandSide::Scalar) => {
                let scalar = x87_load32(e.mem.u32(SECOND_VECTOR_SCRATCH));
                let component = if i == 3 {
                    x87_m32(e.mem.u32(a))
                } else {
                    x87_load32(e.mem.u32(a))
                };
                x87_add(component, scalar)
            }
            _ => x87_add(x87_load32(e.mem.u32(a)), x87_m32(e.mem.u32(b))),
        };
        e.mem
            .set_u32(VECTOR_RESULT_SCRATCH + i.wrapping_mul(4), x87_store32(sum));
    }
    set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
}

// Typed from 00e83320
pub fn perform_operator_subtract(
    e: &mut Engine,
    program: u32,
    entry: u32,
    first: u32,
    second: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let (Some(first), Some(second)) = (operand_side(first), operand_side(second)) else {
        return 1;
    };
    for i in 0..4u32 {
        let a = FIRST_VECTOR_SCRATCH + i.wrapping_mul(4);
        let b = SECOND_VECTOR_SCRATCH + i.wrapping_mul(4);
        let difference = match (first, second) {
            (OperandSide::Scalar, OperandSide::Vector) => {
                let scalar = x87_load32(e.mem.u32(FIRST_VECTOR_SCRATCH));
                x87_sub(scalar, x87_m32(e.mem.u32(b)))
            }
            (OperandSide::Vector, OperandSide::Scalar) => {
                let scalar = x87_load32(e.mem.u32(SECOND_VECTOR_SCRATCH));
                let component = if i == 3 {
                    x87_m32(e.mem.u32(a))
                } else {
                    x87_load32(e.mem.u32(a))
                };
                x87_sub(component, scalar)
            }
            _ => x87_sub(x87_load32(e.mem.u32(a)), x87_m32(e.mem.u32(b))),
        };
        e.mem.set_u32(
            VECTOR_RESULT_SCRATCH + i.wrapping_mul(4),
            x87_store32(difference),
        );
    }
    set_constant_with(e, program, entry, VECTOR_RESULT_SCRATCH, 0)
}

// Typed from 00e83550
pub fn setup_texture_transform_matrix(
    e: &mut Engine,
    out: Ptr,
    matrix: Ptr,
    inverse: u8,
    transpose: u8,
    dimension: u32,
) {
    let o = out.addr();
    let m = matrix.addr();
    if m == 0 {
        store_identity(e, o);
        return;
    }
    for (to, from) in [(0u32, 0u32), (0x10, 4), (4, 0x0c), (0x14, 0x10)] {
        let value = copy_float(e, m.wrapping_add(from));
        e.mem.set_u32(o.wrapping_add(to), value);
    }
    if dimension == 4 || dimension == 3 {
        e.mem.set_u32(o.wrapping_add(0x20), ZERO_BITS);
        let value = copy_float(e, m.wrapping_add(8));
        e.mem.set_u32(o.wrapping_add(0x30), value);
        e.mem.set_u32(o.wrapping_add(0x24), ZERO_BITS);
        let value = copy_float(e, m.wrapping_add(0x14));
        e.mem.set_u32(o.wrapping_add(0x34), value);
    } else if dimension == 2 {
        let value = copy_float(e, m.wrapping_add(8));
        e.mem.set_u32(o.wrapping_add(0x20), value);
        e.mem.set_u32(o.wrapping_add(0x30), ZERO_BITS);
        let value = copy_float(e, m.wrapping_add(0x14));
        e.mem.set_u32(o.wrapping_add(0x24), value);
        e.mem.set_u32(o.wrapping_add(0x34), ZERO_BITS);
    }
    for offset in [0x38u32, 0x28, 0x18, 0x08, 0x3c, 0x2c, 0x1c, 0x0c] {
        e.mem.set_u32(o.wrapping_add(offset), ZERO_BITS);
    }
    invert_transpose(e, o, inverse != 0, transpose != 0);
}

// Typed from 00e83630
pub fn entry_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e8_1c00, entry_destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), ENTRY_SIZE);
    }
    this
}

// Typed from 00e83650
#[allow(clippy::too_many_arguments)]
pub fn add_constant_entry(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    flags: u32,
    extra: u32,
    register: u32,
    register_count: u32,
    variable: u32,
    data_size: u32,
    data_stride: u32,
    data_source: u32,
    copy_data: bool,
) -> u32 {
    let base = this.addr();
    let entry = new_entry(e);
    set_fixed_string(e, entry.wrapping_add(0x0c), key);
    let mut entry_flags = (flags & 0x0fff_ffff) | KIND_CONSTANT;
    match data_size {
        8 => entry_flags |= 5,
        0x0c => entry_flags |= 6,
        0x10 => entry_flags |= 7,
        0x24 => entry_flags |= 8,
        0x20 | 0x30 | 0x40 => entry_flags |= 9,
        _ => {}
    }
    e.mem.set_u32(entry.wrapping_add(0x14), entry_flags);
    let mut chosen = None;
    if data_size & 3 == 0 && data_stride == 4 {
        let kind = e
            .mem
            .u32(CONSTANT_TYPE_TABLE.wrapping_add((entry_flags & 0xff).wrapping_mul(4)));
        if kind != 1 && kind != 3 {
            match e.mem.u32(base + 8) {
                0 => chosen = Some(data_stride.wrapping_sub(3)),
                2 => chosen = Some(2),
                _ => {}
            }
        }
    }
    e.mem
        .set_u32(entry.wrapping_add(0x18), chosen.unwrap_or(extra));
    e.mem.set_u32(entry.wrapping_add(0x20), register_count);
    e.mem.set_u32(entry.wrapping_add(0x1c), register);
    set_fixed_string(e, entry.wrapping_add(0x24), variable);
    e.mem.set_u32(entry.wrapping_add(0x2c), data_stride);
    e.mem.set_u32(entry.wrapping_add(0x28), data_size);
    set_data_source(e, entry, data_size, data_source, copy_data);
    insert_or_delete(e, base, entry)
}

// Typed from 00e83840
pub fn map_attribute_value(e: &mut Engine, entry: Ptr, attribute: Ptr) -> u32 {
    let a = attribute.addr();
    match entry_type(e, entry.addr()) {
        1 => {
            let byte = u32::from(e.mem.u8(a.wrapping_add(0x0c)));
            e.mem.set_u32(CONSTANT_BYTE_SCRATCH, byte);
            CONSTANT_BYTE_SCRATCH
        }
        2 => 0,
        3 => {
            let value = e.mem.u32(a.wrapping_add(0x0c));
            store_vector(e, CONSTANT_WORDS_SCRATCH, [value; 4]);
            CONSTANT_WORDS_SCRATCH
        }
        4 => {
            let value = copy_float(e, a.wrapping_add(0x0c));
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH, value);
            let value = copy_float(e, CONSTANT_FLOATS_SCRATCH);
            for i in 1..4u32 {
                e.mem
                    .set_u32(CONSTANT_FLOATS_SCRATCH + i.wrapping_mul(4), value);
            }
            CONSTANT_FLOATS_SCRATCH
        }
        5 => {
            let p = e.mem.u32(a.wrapping_add(0x10));
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, p, 2);
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH + 8, p, 2);
            CONSTANT_FLOATS_SCRATCH
        }
        6 => {
            let p = e.mem.u32(a.wrapping_add(0x10));
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, p, 3);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 0x0c, ONE_BITS);
            CONSTANT_FLOATS_SCRATCH
        }
        7 => {
            let is_vec = typed_call!(
                crate::multibound::FAMILY,
                0x0045_bad0,
                crate::multibound::getters::is_exactly(e, ATTRIBUTE_VECTOR_RTTI, attribute)
            );
            if is_vec {
                let p = e.mem.u32(a.wrapping_add(0x10));
                copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, p, 4);
            } else {
                let is_color = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_bad0,
                    crate::multibound::getters::is_exactly(e, ATTRIBUTE_COLOR_RTTI, attribute)
                );
                if is_color {
                    copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, a.wrapping_add(0x0c), 4);
                }
            }
            CONSTANT_FLOATS_SCRATCH
        }
        8 => {
            let p = e.mem.u32(a.wrapping_add(0x10));
            widen_rows(e, CONSTANT_MATRIX_SCRATCH, p);
            CONSTANT_MATRIX_SCRATCH
        }
        9 => e.mem.u32(a.wrapping_add(0x10)),
        10 => {
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, a.wrapping_add(0x0c), 4);
            CONSTANT_FLOATS_SCRATCH
        }
        _ => 0,
    }
}

// Typed from 00e83a90
pub fn map_constant_value(e: &mut Engine, entry: Ptr) -> u32 {
    let entry = entry.addr();
    let size = e.mem.u32(entry.wrapping_add(0x28));
    let stride = e.mem.u32(entry.wrapping_add(0x2c));
    let count = size / stride;
    let kind = entry_type(e, entry);
    let data = e.mem.u32(entry.wrapping_add(0x30));
    let word = |e: &Engine, i: u32| e.mem.u32(data.wrapping_add(i.wrapping_mul(4)));
    let float = |e: &Engine, i: u32| copy_float(e, data.wrapping_add(i.wrapping_mul(4)));
    match count {
        1 => {
            if kind == 1 {
                let byte = u32::from(e.mem.u8(data));
                e.mem.set_u32(CONSTANT_BYTE_SCRATCH, byte);
                return CONSTANT_BYTE_SCRATCH;
            }
            if kind == 3 {
                let value = word(e, 0);
                store_vector(e, CONSTANT_WORDS_SCRATCH, [value; 4]);
                return CONSTANT_WORDS_SCRATCH;
            }
            let value = float(e, 0);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH, value);
            let value = copy_float(e, CONSTANT_FLOATS_SCRATCH);
            for i in 1..4u32 {
                e.mem
                    .set_u32(CONSTANT_FLOATS_SCRATCH + i.wrapping_mul(4), value);
            }
            CONSTANT_FLOATS_SCRATCH
        }
        2 => {
            if kind == 3 {
                let first = word(e, 0);
                e.mem.set_u32(CONSTANT_WORDS_SCRATCH, first);
                let second = word(e, 1);
                e.mem.set_u32(CONSTANT_WORDS_SCRATCH + 8, first);
                e.mem.set_u32(CONSTANT_WORDS_SCRATCH + 4, second);
                e.mem.set_u32(CONSTANT_WORDS_SCRATCH + 0x0c, second);
                return CONSTANT_WORDS_SCRATCH;
            }
            let first = float(e, 0);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH, first);
            let second = float(e, 1);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 4, second);
            let first = copy_float(e, CONSTANT_FLOATS_SCRATCH);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 8, first);
            let second = copy_float(e, CONSTANT_FLOATS_SCRATCH + 4);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 0x0c, second);
            CONSTANT_FLOATS_SCRATCH
        }
        3 => {
            if kind == 3 {
                let values = [word(e, 0), word(e, 1), word(e, 2), 1];
                store_vector(e, CONSTANT_WORDS_SCRATCH, values);
                return CONSTANT_WORDS_SCRATCH;
            }
            let values = [float(e, 0), float(e, 1), float(e, 2), ONE_BITS];
            store_vector(e, CONSTANT_FLOATS_SCRATCH, values);
            CONSTANT_FLOATS_SCRATCH
        }
        4 | 16 => data,
        8 => {
            copy_floats_to(e, CONSTANT_MATRIX_SCRATCH, data, 8);
            for i in 8..16u32 {
                e.mem
                    .set_u32(CONSTANT_MATRIX_SCRATCH + i.wrapping_mul(4), ZERO_BITS);
            }
            CONSTANT_MATRIX_SCRATCH
        }
        9 => {
            for row in 0..3u32 {
                for column in 0..3u32 {
                    let value = float(e, row * 3 + column);
                    e.mem.set_u32(
                        CONSTANT_MATRIX_SCRATCH + row.wrapping_mul(0x10) + column.wrapping_mul(4),
                        value,
                    );
                }
                if row < 2 {
                    e.mem.set_u32(
                        CONSTANT_MATRIX_SCRATCH + row.wrapping_mul(0x10) + 0x0c,
                        ZERO_BITS,
                    );
                }
            }
            for i in 11..16u32 {
                e.mem
                    .set_u32(CONSTANT_MATRIX_SCRATCH + i.wrapping_mul(4), ZERO_BITS);
            }
            CONSTANT_MATRIX_SCRATCH
        }
        12 => {
            copy_floats_to(e, CONSTANT_MATRIX_SCRATCH, data, 12);
            for i in 12..16u32 {
                e.mem
                    .set_u32(CONSTANT_MATRIX_SCRATCH + i.wrapping_mul(4), ZERO_BITS);
            }
            CONSTANT_MATRIX_SCRATCH
        }
        _ => {
            if stride == 4 && count & 3 == 0 {
                data
            } else {
                0
            }
        }
    }
}

// Typed from 00e84b60
pub fn set_constant_constant(
    e: &mut Engine,
    _this: Ptr,
    program: u32,
    entry: u32,
    _unused_3: u32,
) -> u32 {
    let data = typed_call!(
        super::FAMILY,
        0x00e8_3a90,
        map_constant_value(e, Ptr::new(entry))
    );
    if data == 0 {
        return 1;
    }
    set_constant_with(e, program, entry, data, 0)
}

// Typed from 00e84ba0
#[allow(clippy::too_many_arguments)]
pub fn set_attribute_constant(
    e: &mut Engine,
    this: Ptr,
    program: u32,
    entry: u32,
    object: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
    _unused_10: u32,
    eleventh: u32,
    twelfth: u32,
    extra: u32,
) -> u32 {
    let t = this.addr();
    if object == 0 {
        return 1;
    }
    let key = entry.wrapping_add(0x0c);
    let found = if extra != 0 {
        let program_type = e.mem.u32(t.wrapping_add(8));
        let register = e.mem.u32(entry.wrapping_add(0x1c));
        let next = typed_call!(
            super::FAMILY,
            0x00e8_1b60,
            scm_extra_data_get_next_entry(
                e,
                Ptr::new(extra),
                register,
                eleventh,
                program_type,
                twelfth
            )
        );
        let matches = next != 0 && {
            let name = typed_call!(
                crate::animation::FAMILY,
                0x00a6_2660,
                crate::animation::bspline::degree3_basis(e, Ptr::new(next))
            );
            e.mem.u32(name.addr()) == e.mem.u32(key)
        };
        if matches {
            next
        } else {
            let data = typed_call!(
                crate::scene::FAMILY,
                0x00a5_bdd0,
                crate::scene::extra::get_extra_data(e, Ptr::new(object), Ptr::new(key))
            )
            .addr();
            if data != 0 {
                let program_type = e.mem.u32(t.wrapping_add(8));
                let register = e.mem.u32(entry.wrapping_add(0x1c));
                typed_call!(
                    super::FAMILY,
                    0x00e8_0640,
                    super::d3d_shader::scm_extra_data_add_entry(
                        e,
                        Ptr::new(extra),
                        register,
                        eleventh,
                        program_type,
                        data,
                        low_u8(twelfth),
                    )
                );
            }
            data
        }
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_bdd0,
            crate::scene::extra::get_extra_data(e, Ptr::new(object), Ptr::new(key))
        )
        .addr()
    };
    let data = if found == 0 {
        let data = typed_call!(
            super::FAMILY,
            0x00e8_3a90,
            map_constant_value(e, Ptr::new(entry))
        );
        if data == 0 {
            return ERR_NOT_FOUND;
        }
        data
    } else {
        let data = typed_call!(
            super::FAMILY,
            0x00e8_3840,
            map_attribute_value(e, Ptr::new(entry), Ptr::new(found))
        );
        if data == 0 {
            return ERR_INVALID;
        }
        data
    };
    match entry_type(e, entry) {
        9 => set_constant_with(e, program, entry, data, 4),
        1 | 3 | 4 | 5 | 6 | 7 | 10 => set_constant_with(e, program, entry, data, 0),
        8 => set_constant_with(e, program, entry, data, 3),
        _ => 0,
    }
}

// Typed from 00e84d00
pub fn set_global_constant(
    e: &mut Engine,
    _this: Ptr,
    program: u32,
    entry: u32,
    _unused_3: u32,
) -> u32 {
    let data = e.mem.u32(entry.wrapping_add(0x30));
    let values = match entry_type(e, entry) {
        1 => {
            let byte = u32::from(e.mem.u8(data));
            e.mem.set_u32(CONSTANT_BYTE_SCRATCH, byte);
            CONSTANT_BYTE_SCRATCH
        }
        3 => {
            let value = e.mem.u32(data);
            store_vector(e, CONSTANT_WORDS_SCRATCH, [value; 4]);
            CONSTANT_WORDS_SCRATCH
        }
        4 => {
            let value = copy_float(e, data);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH, value);
            let value = copy_float(e, CONSTANT_FLOATS_SCRATCH);
            for i in 1..4u32 {
                e.mem
                    .set_u32(CONSTANT_FLOATS_SCRATCH + i.wrapping_mul(4), value);
            }
            CONSTANT_FLOATS_SCRATCH
        }
        5 => {
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, data, 2);
            let first = copy_float(e, CONSTANT_FLOATS_SCRATCH);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 8, first);
            let second = copy_float(e, CONSTANT_FLOATS_SCRATCH + 4);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 0x0c, second);
            CONSTANT_FLOATS_SCRATCH
        }
        6 => {
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, data, 3);
            e.mem.set_u32(CONSTANT_FLOATS_SCRATCH + 0x0c, ONE_BITS);
            CONSTANT_FLOATS_SCRATCH
        }
        7 | 10 => {
            copy_floats_to(e, CONSTANT_FLOATS_SCRATCH, data, 4);
            CONSTANT_FLOATS_SCRATCH
        }
        8 => {
            widen_rows(e, CONSTANT_MATRIX_SCRATCH, data);
            CONSTANT_MATRIX_SCRATCH
        }
        9 => data,
        _ => return 0,
    };
    set_constant_with(e, program, entry, values, 0)
}

// Typed from 00e84ed0
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn get_dynamic_effect_data(
    e: &mut Engine,
    out: Ptr,
    size: u32,
    mapping: u32,
    light: Ptr,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
    _unused_9: u32,
    _unused_10: u32,
    eye: Ptr,
    other: Ptr,
    _unused_13: u32,
) -> bool {
    let o = out.addr();
    let l = light.addr();
    let eye_addr = eye.addr();
    let other_addr = other.addr();
    e.with_stack(0x260, |e, frame| {
        let f = frame.addr();
        let point = f + 8;
        let l14 = f + 0x14;
        let l18 = f + 0x18;
        let second = f + 0x28;
        let l68 = f + 0x68;
        let identity = f + 0x74;
        let inverse = f + 0xb4;
        let copy = f + 0xe8;
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, identity, 0, 0x40)
        );
        for offset in [0x3cu32, 0x28, 0x14, 0] {
            e.mem.set_u32(identity + offset, ONE_BITS);
        }
        let kind = |e: &Engine| e.mem.u8(l.wrapping_add(0x9d));
        let point_and_one = |e: &mut Engine| {
            let values = [
                copy_float(e, point),
                copy_float(e, point + 4),
                copy_float(e, point + 8),
                ONE_BITS,
            ];
            store_vector(e, o, values);
            true
        };
        let identity_out = |e: &mut Engine| {
            typed_call!(
                super::FAMILY,
                0x00e8_1b00,
                copy_matrix_floats(e, out, Ptr::new(identity))
            );
            false
        };
        let zero_one = |e: &mut Engine| {
            store_vector(e, o, [ZERO_BITS, ZERO_BITS, ZERO_BITS, ONE_BITS]);
            false
        };
        let second_matrix = |e: &mut Engine| {
            for offset in [0x2cu32, 0x1c, 0x0c] {
                e.mem.set_u32(second + offset, ZERO_BITS);
            }
            e.mem.set_u32(second + 0x3c, ONE_BITS);
        };
        let light_matrix = |e: &mut Engine, from: u32, with: u32| {
            typed_call!(
                super::FAMILY,
                0x00b7_1a40,
                super::accumulator::make_matrix(
                    e,
                    second,
                    Ptr::new(from),
                    Ptr::new(with),
                    f32::from_bits(ONE_BITS)
                )
            );
            typed_call!(
                super::FAMILY,
                0x00e8_1b00,
                copy_matrix_floats(e, out, Ptr::new(second))
            );
            true
        };
        let inverted_eye = |e: &mut Engine| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x004b_4880,
                crate::dispatch::math::invert_non_uniform(e, Ptr::new(eye_addr), Ptr::new(inverse))
            );
        };
        let transformed_point = |e: &mut Engine, result: u32, from: u32| {
            let at = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c40,
                crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                    e,
                    Ptr::new(inverse),
                    Ptr::new(result),
                    from
                )
            )
            .addr();
            copy_words(e, point, at, 3);
        };
        let direction = |e: &mut Engine, result: u32| match kind(e) {
            2 => {
                let at = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        Ptr::new(other_addr),
                        Ptr::new(result),
                        Ptr::new(l.wrapping_add(0x8c))
                    )
                )
                .addr();
                copy_words(e, point, at, 3);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, Ptr::new(point))
                );
            }
            3 => copy_words(e, point, l.wrapping_add(0xf0), 3),
            _ => copy_words(e, point, l.wrapping_add(0xfc), 3),
        };
        match mapping {
            1 => {
                if l == 0 {
                    store_vector(e, o, [ZERO_BITS; 4]);
                    return false;
                }
                let value = copy_float(e, l.wrapping_add(0xc4));
                store_vector(e, o, [value, ZERO_BITS, ZERO_BITS, ZERO_BITS]);
                true
            }
            2 | 3 | 4 | 18 => {
                if l == 0 {
                    return zero_one(e);
                }
                let at = l.wrapping_add(match mapping {
                    2 => 0xc8,
                    3 => 0xd4,
                    4 => 0xe0,
                    _ => 0x118,
                });
                let values = [
                    copy_float(e, at),
                    copy_float(e, at + 4),
                    copy_float(e, at + 8),
                    ONE_BITS,
                ];
                store_vector(e, o, values);
                true
            }
            5..=7 => {
                if l == 0 {
                    return zero_one(e);
                }
                let from = l.wrapping_add(match mapping {
                    5 => 0xc8,
                    6 => 0xd4,
                    _ => 0xe0,
                });
                copy_words(e, point, from, 3);
                let scale = copy_float(e, l.wrapping_add(0xc4));
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9180,
                    crate::pathing::point::scale_by(e, Ptr::new(point), f32::from_bits(scale))
                );
                point_and_one(e)
            }
            8 => {
                if l == 0 {
                    return zero_one(e);
                }
                if kind(e) == 3 {
                    far_point(e, l, point);
                    return point_and_one(e);
                }
                let at = l.wrapping_add(0x8c);
                let values = [
                    copy_float(e, at),
                    copy_float(e, at + 4),
                    copy_float(e, at + 8),
                    ONE_BITS,
                ];
                store_vector(e, o, values);
                true
            }
            9 => {
                if l == 0 {
                    return zero_one(e);
                }
                inverted_eye(e);
                if kind(e) == 3 {
                    far_point(e, l, point);
                    transformed_point(e, f + 0x140, point);
                } else {
                    transformed_point(e, f + 0x134, l.wrapping_add(0x8c));
                }
                point_and_one(e)
            }
            10 | 11 => {
                if l == 0 {
                    store_vector(e, o, [ONE_BITS, ZERO_BITS, ZERO_BITS, ONE_BITS]);
                    return false;
                }
                direction(e, f + if mapping == 10 { 0x14c } else { 0x164 });
                if mapping == 11 {
                    let transposed = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0047_68c0,
                        crate::dispatch::math::transpose(
                            e,
                            Ptr::new(eye_addr),
                            Ptr::new(f + 0x200)
                        )
                    );
                    let at = typed_call!(
                        crate::dispatch::FAMILY,
                        0x004b_4500,
                        crate::dispatch::math::rotate(
                            e,
                            transposed,
                            Ptr::new(f + 0x158),
                            Ptr::new(point)
                        )
                    )
                    .addr();
                    copy_words(e, point, at, 3);
                }
                point_and_one(e)
            }
            12 => {
                if l == 0 {
                    return identity_out(e);
                }
                for offset in [0x2cu32, 0x1c, 0x0c] {
                    e.mem.set_u32(identity + offset, ZERO_BITS);
                }
                e.mem.set_u32(identity + 0x3c, ONE_BITS);
                if kind(e) == 3 {
                    far_point(e, l, point);
                    let range = copy_float(e, l.wrapping_add(0x98));
                    typed_call!(
                        super::FAMILY,
                        0x00b7_1a40,
                        super::accumulator::make_matrix(
                            e,
                            identity,
                            Ptr::new(l.wrapping_add(0x68)),
                            Ptr::new(point),
                            f32::from_bits(range)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00b7_99a0,
                        crate::shader::dx9_renderer::get_d3d_from_ni(
                            e,
                            crate::word_as(identity),
                            crate::word_as(l.wrapping_add(0x68))
                        )
                    );
                }
                typed_call!(
                    super::FAMILY,
                    0x00e8_1b00,
                    copy_matrix_floats(e, out, Ptr::new(identity))
                );
                true
            }
            13 => {
                if l == 0 {
                    return identity_out(e);
                }
                inverted_eye(e);
                second_matrix(e);
                let product = if kind(e) == 3 {
                    copy_words(e, copy, l.wrapping_add(0x68), 13);
                    far_point(e, l, point);
                    copy_words(e, copy + 0x24, point, 3);
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0062_c250,
                        crate::dispatch::math::compose(
                            e,
                            Ptr::new(inverse),
                            Ptr::new(f + 0x224),
                            Ptr::new(copy)
                        )
                    )
                    .addr()
                } else {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0062_c250,
                        crate::dispatch::math::compose(
                            e,
                            Ptr::new(inverse),
                            Ptr::new(identity),
                            Ptr::new(l.wrapping_add(0x68))
                        )
                    )
                    .addr()
                };
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b7_99a0,
                    crate::shader::dx9_renderer::get_d3d_from_ni(
                        e,
                        crate::word_as(second),
                        crate::word_as(product)
                    )
                );
                typed_call!(
                    super::FAMILY,
                    0x00e8_1b00,
                    copy_matrix_floats(e, out, Ptr::new(second))
                );
                true
            }
            14 => {
                let minus_one = copy_float(e, MINUS_ONE_FLOAT);
                if l == 0 || kind(e) != 4 {
                    store_vector(e, o, [minus_one, minus_one, ZERO_BITS, ZERO_BITS]);
                    return l != 0;
                }
                let pi = x87_load64(e.mem.u64(PI_DOUBLE));
                let degrees = x87_load64(e.mem.u64(HALF_TURN_DEGREES_DOUBLE));
                let cosine = |e: &mut Engine, at: u32| {
                    let radians =
                        x87_store32(x87_div(x87_mul(x87_load32(e.mem.u32(at)), pi), degrees));
                    trig_bits(e, 1, radians)
                };
                let first = cosine(e, l.wrapping_add(0x10c));
                e.mem.set_u32(o, first);
                let second_value = cosine(e, l.wrapping_add(0x108));
                e.mem.set_u32(o + 4, second_value);
                let third = copy_float(e, l.wrapping_add(0x110));
                e.mem.set_u32(o + 8, third);
                e.mem.set_u32(o + 0x0c, ZERO_BITS);
                true
            }
            15 => {
                if l == 0 {
                    store_vector(e, o, [ONE_BITS, ZERO_BITS, ZERO_BITS, ZERO_BITS]);
                    return false;
                }
                let is_spot = typed_call!(
                    crate::draw_f::FAMILY,
                    0x0043_b300,
                    crate::draw_f::helpers::is_kind_of(e, SPOT_LIGHT_RTTI, light)
                );
                if is_spot {
                    let at = l.wrapping_add(0xf0);
                    let values = [
                        copy_float(e, at),
                        copy_float(e, at + 4),
                        copy_float(e, at + 8),
                        ZERO_BITS,
                    ];
                    store_vector(e, o, values);
                } else {
                    store_vector(e, o, [ONE_BITS, ZERO_BITS, ZERO_BITS, ZERO_BITS]);
                }
                true
            }
            16 | 23 => {
                if l == 0 {
                    return identity_out(e);
                }
                second_matrix(e);
                let with = if mapping == 16 {
                    ORIGIN_POINT
                } else {
                    l.wrapping_add(0x118)
                };
                light_matrix(e, l.wrapping_add(0xf4), with)
            }
            17 => {
                if l == 0 {
                    return identity_out(e);
                }
                second_matrix(e);
                let transposed = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_68c0,
                    crate::dispatch::math::transpose(e, Ptr::new(eye_addr), Ptr::new(f + 0x194))
                );
                let rotated = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        transposed,
                        Ptr::new(f + 0x1b8),
                        Ptr::new(l.wrapping_add(0xf4))
                    )
                )
                .addr();
                light_matrix(e, rotated, ORIGIN_POINT)
            }
            19 => {
                if l == 0 {
                    return zero_one(e);
                }
                inverted_eye(e);
                copy_words(e, point, l.wrapping_add(0x118), 3);
                transformed_point(e, f + 0x128, point);
                point_and_one(e)
            }
            20 | 21 => {
                if l == 0 {
                    store_vector(e, o, [ONE_BITS, ZERO_BITS, ZERO_BITS, ZERO_BITS]);
                    return false;
                }
                if e.mem.u8(l.wrapping_add(0x138)) == 0 {
                    store_vector(e, o, [ZERO_BITS; 4]);
                    return true;
                }
                if mapping == 20 {
                    let at = l.wrapping_add(0x14c);
                    let values = [
                        copy_float(e, at),
                        copy_float(e, at + 4),
                        copy_float(e, at + 8),
                        copy_float(e, at + 0x0c),
                    ];
                    store_vector(e, o, values);
                    return true;
                }
                inverted_eye(e);
                copy_words(e, l18, l.wrapping_add(0x14c), 4);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        Ptr::new(inverse),
                        Ptr::new(point),
                        Ptr::new(l18)
                    )
                );
                let w = x87_load32(e.mem.u32(l18 + 0x0c));
                let x = x87_store32(x87_mul(w, x87_m32(e.mem.u32(l18))));
                e.mem.set_u32(l68, x);
                let y = x87_store32(x87_mul(x87_load32(e.mem.u32(l18 + 4)), w));
                e.mem.set_u32(l68 + 4, y);
                let z = x87_store32(x87_mul(w, x87_m32(e.mem.u32(l18 + 8))));
                e.mem.set_u32(l68 + 8, z);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        Ptr::new(inverse),
                        Ptr::new(l18),
                        l68
                    )
                );
                let values = [
                    copy_float(e, point),
                    copy_float(e, point + 4),
                    copy_float(e, point + 8),
                ];
                for (i, value) in (0u32..).zip(values) {
                    e.mem.set_u32(o + i.wrapping_mul(4), value);
                }
                let dot = typed_call!(
                    engine_core::typed::leaf::FAMILY,
                    0x004b_6190,
                    engine_core::typed::leaf::point3_dot(e, point, l18)
                )
                .into_ret()
                .f64();
                e.mem.set_u32(o + 0x0c, x87_store32(dot));
                true
            }
            22 => {
                if l == 0 {
                    store_vector(e, o, [ZERO_BITS; 4]);
                    return false;
                }
                e.mem.set_u32(l14, ZERO_BITS);
                let first = match e.mem.u32(l.wrapping_add(0x134)) {
                    0 | 1 => copy_float(e, TWO_FLOAT),
                    2 | 3 => copy_float(e, THREE_FLOAT),
                    4 => ONE_BITS,
                    _ => ZERO_BITS,
                };
                e.mem.set_u32(l14, first);
                store_vector(e, o, [first, ZERO_BITS, ZERO_BITS, ZERO_BITS]);
                true
            }
            24 => {
                if l == 0 {
                    return identity_out(e);
                }
                second_matrix(e);
                inverted_eye(e);
                copy_words(e, point, l.wrapping_add(0x118), 3);
                let at = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        Ptr::new(inverse),
                        Ptr::new(f + 0x11c),
                        point
                    )
                )
                .addr();
                copy_words(e, point, at, 3);
                let transposed = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0047_68c0,
                    crate::dispatch::math::transpose(e, Ptr::new(eye_addr), Ptr::new(f + 0x1dc))
                );
                let rotated = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        transposed,
                        Ptr::new(f + 0x170),
                        Ptr::new(l.wrapping_add(0xf4))
                    )
                )
                .addr();
                light_matrix(e, rotated, point)
            }
            _ => {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, o, 0, size)
                );
                false
            }
        }
    })
}

// Typed from 00e85c40
#[allow(clippy::too_many_arguments)]
pub fn set_object_constant(
    e: &mut Engine,
    _this: Ptr,
    program: u32,
    entry: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    effects: u32,
    word_9: u32,
    word_10: u32,
    word_11: u32,
) -> u32 {
    let kind = u32::from(e.mem.u8(entry.wrapping_add(0x15)));
    let object_kind = e
        .mem
        .u32(OBJECT_KIND_TABLE.wrapping_add(kind.wrapping_mul(4)));
    let index = e.mem.u32(entry.wrapping_add(0x18));
    let effect = typed_call!(
        crate::nimain::FAMILY,
        0x00a9_c130,
        crate::nimain::shader_constant_map::get_dynamic_effect_for_object(
            e,
            Ptr::new(effects),
            object_kind,
            index
        )
    );
    let mapping = e.mem.u32(entry.wrapping_add(0x10));
    e.with_stack(8, |e, outs| {
        let first = outs.addr();
        let second = first + 4;
        e.mem.set_u32(first, entry);
        e.mem.set_u32(second, effects);
        let found = typed_call!(
            crate::nimain::FAMILY,
            0x00a9_bcd0,
            crate::nimain::shader_constant_map::look_up_object_mapping_type(
                e,
                mapping,
                Ptr::new(first),
                Ptr::new(second)
            )
        );
        if found == 0 {
            return ERR_NOT_FOUND;
        }
        let size = e.mem.u32(first).wrapping_mul(16);
        let mut result = 0u32;
        let filled = typed_call!(
            super::FAMILY,
            0x00e8_4ed0,
            get_dynamic_effect_data(
                e,
                Ptr::new(EFFECT_DATA_SCRATCH),
                size,
                mapping,
                effect,
                word_3,
                word_4,
                word_5,
                word_6,
                word_7,
                effects,
                Ptr::new(word_9),
                Ptr::new(word_10),
                word_11
            )
        );
        if !filled {
            result = ERR_EFFECT_FAILED;
        }
        if !e
            .vcall(
                program,
                SLOT_SET_SHADER_CONSTANT,
                &args![entry, EFFECT_DATA_SCRATCH, 0u32],
            )
            .bool()
        {
            result = ERR_PROGRAM_REJECTED;
        }
        result
    })
}

// Typed from 00e85d10, read against fnv_decomp
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
pub fn setup_defined_constant_value(
    e: &mut Engine,
    this: Ptr,
    operand: u32,
    entry: u32,
    object: u32,
    fourth: u32,
    properties: u32,
    effects: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> u32 {
    let base = this.addr();
    let id = e.mem.u32(entry.wrapping_add(0x10));
    let matrix = FIRST_MATRIX_SCRATCH.wrapping_add(operand << 6);
    let vector = FIRST_VECTOR_SCRATCH.wrapping_add(operand << 4);
    let flags = |first: u32| {
        (
            id == first + 1 || id == first + 3,
            id == first + 2 || id == first + 3,
        )
    };
    let renderer = |e: &Engine| e.mem.u32(base.wrapping_add(0x3c));
    e.with_stack(0x1e0, |e, frame| {
        let frame = frame.addr();
        let name = frame;
        let time = frame + 4;
        let helper = frame + 8;
        let offset_out = frame + 0x0c;
        let scratch_30 = frame + 0x20;
        let scratch_70 = frame + 0x60;
        let scratch_b0 = frame + 0xa0;
        let scratch_f0 = frame + 0xe0;
        let scratch_130 = frame + 0x120;
        let scratch_170 = frame + 0x160;
        let finish = |e: &mut Engine, inverse: bool, transpose: bool| {
            invert_transpose(e, matrix, inverse, transpose);
            OPERAND_MATRIX
        };
        let texture = |e: &mut Engine, map: u32, first: u32| {
            let mut source = 0u32;
            let (mut inverse, mut transpose) = (false, false);
            if map != 0 {
                let transform = e.mem.u32(map.wrapping_add(0x0c));
                if transform != 0 {
                    source = typed_call!(
                        crate::nimain::FAMILY,
                        0x00bc_5c20,
                        crate::nimain::texture_transform::update_matrix(e, Ptr::new(transform))
                    )
                    .addr();
                    (inverse, transpose) = flags(first);
                }
            }
            typed_call!(
                super::FAMILY,
                0x00e8_3550,
                setup_texture_transform_matrix(
                    e,
                    Ptr::new(matrix),
                    Ptr::new(source),
                    u8::from(inverse),
                    u8::from(transpose),
                    4
                )
            );
            OPERAND_MATRIX
        };
        let texturing = |e: &Engine| e.mem.u32(properties.wrapping_add(0x14));
        let slot_map = |e: &Engine, offset: u32| {
            let texturing = texturing(e);
            if texturing == 0 {
                return 0;
            }
            let maps = e.mem.u32(texturing.wrapping_add(0x20));
            e.mem.u32(maps.wrapping_add(offset))
        };
        match id {
            1 | 2 | 13 | 14 => {
                let from = renderer(e).wrapping_add(0x9c0);
                copy_words(e, scratch_30, from, 16);
                copy_words(e, matrix, scratch_30, 16);
                finish(e, id == 2 || id == 14, id == 13 || id == 14)
            }
            3 | 4 | 15 | 16 => {
                let from = renderer(e).wrapping_add(0x980);
                copy_words(e, scratch_30, from, 16);
                copy_words(e, matrix, scratch_30, 16);
                finish(e, id == 4 || id == 16, id == 15 || id == 16)
            }
            5 | 6 | 17 | 18 => {
                let from = renderer(e).wrapping_add(0x940);
                copy_words(e, matrix, from, 16);
                finish(e, id == 6 || id == 18, id == 17 || id == 18)
            }
            7 | 8 | 19 | 20 => {
                let r = renderer(e);
                copy_words(e, scratch_70, r.wrapping_add(0x940), 16);
                copy_words(e, scratch_30, r.wrapping_add(0x980), 16);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(scratch_170),
                        Ptr::new(scratch_70),
                        Ptr::new(scratch_30)
                    )
                );
                copy_words(e, matrix, scratch_170, 16);
                finish(e, id == 8 || id == 20, id == 19 || id == 20)
            }
            9 | 10 | 21 | 22 => {
                let r = renderer(e);
                copy_words(e, scratch_30, r.wrapping_add(0x980), 16);
                copy_words(e, scratch_70, r.wrapping_add(0x9c0), 16);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(scratch_130),
                        Ptr::new(scratch_30),
                        Ptr::new(scratch_70)
                    )
                );
                copy_words(e, matrix, scratch_130, 16);
                finish(e, id == 10 || id == 22, id == 21 || id == 22)
            }
            11 | 12 | 23 | 24 => {
                let r = renderer(e);
                copy_words(e, scratch_30, r.wrapping_add(0x940), 16);
                copy_words(e, scratch_70, r.wrapping_add(0x980), 16);
                copy_words(e, scratch_f0, r.wrapping_add(0x9c0), 16);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(scratch_b0),
                        Ptr::new(scratch_30),
                        Ptr::new(scratch_70)
                    )
                );
                let scratch_1b0 = scratch_170 + 0x40;
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(scratch_1b0),
                        Ptr::new(scratch_b0),
                        Ptr::new(scratch_f0)
                    )
                );
                copy_words(e, matrix, scratch_1b0, 16);
                finish(e, id == 12 || id == 24, id == 23 || id == 24)
            }
            25..=28 => {
                if fourth == 0 {
                    return 0;
                }
                store_identity(e, matrix);
                let (inverse, transpose) = flags(0x19);
                let from = renderer(e).wrapping_add(0x980);
                copy_words(e, scratch_b0, from, 16);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(matrix),
                        Ptr::new(matrix),
                        Ptr::new(scratch_b0)
                    )
                );
                finish(e, inverse, transpose)
            }
            29..=32 => {
                if fourth == 0 {
                    return 0;
                }
                store_identity(e, matrix);
                let (inverse, transpose) = flags(0x1d);
                let r = renderer(e);
                copy_words(e, scratch_b0, r.wrapping_add(0x980), 16);
                copy_words(e, scratch_f0, r.wrapping_add(0x9c0), 16);
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(matrix),
                        Ptr::new(matrix),
                        Ptr::new(scratch_b0)
                    )
                );
                typed_call!(
                    crate::draw::FAMILY,
                    0x00ee_6de0,
                    crate::draw::thunks::matrix_multiply(
                        e,
                        Ptr::new(matrix),
                        Ptr::new(matrix),
                        Ptr::new(scratch_f0)
                    )
                );
                finish(e, inverse, transpose)
            }
            37..=40 => {
                let map = slot_map(e, 0);
                texture(e, map, 0x25)
            }
            // Exe reads +0x14 (map 5) for ids 41..=44.
            41..=44 => {
                let map = slot_map(e, 0x14);
                texture(e, map, 0x29)
            }
            45..=48 => {
                let map = slot_map(e, 8);
                texture(e, map, 0x2d)
            }
            49..=52 => {
                let map = slot_map(e, 0x0c);
                texture(e, map, 0x31)
            }
            53..=56 => {
                let map = slot_map(e, 0x10);
                texture(e, map, 0x35)
            }
            57..=60 => {
                let map = slot_map(e, 0x14);
                texture(e, map, 0x39)
            }
            61..=64 => {
                let index = e.mem.u32(entry.wrapping_add(0x18));
                let map = slot_map(e, index.wrapping_mul(4).wrapping_add(0x20));
                texture(e, map, 0x3d)
            }
            65..=68 => {
                let texturing = texturing(e);
                let map = if texturing != 0 {
                    let index = e.mem.u32(entry.wrapping_add(0x18));
                    typed_call!(
                        crate::animation::FAMILY,
                        0x00a4_63e0,
                        crate::animation::texture_transform::shader_map_at(
                            e,
                            Ptr::new(texturing),
                            index
                        )
                    )
                } else {
                    0
                };
                texture(e, map, 0x41)
            }
            73..=77 => {
                let source = e.mem.u32(properties.wrapping_add(8));
                if source == 0 {
                    return 0;
                }
                let at = |offset: u32| source.wrapping_add(offset);
                match id {
                    73 | 74 => {
                        copy_floats_to(e, vector, AMBIENT_VECTOR, 3);
                        let w = copy_float(e, at(0x3c));
                        e.mem.set_u32(vector + 0x0c, w);
                    }
                    75 => {
                        copy_floats_to(e, vector, at(0x1c), 3);
                        let w = copy_float(e, at(0x3c));
                        e.mem.set_u32(vector + 0x0c, w);
                    }
                    76 => {
                        for i in 0..3u32 {
                            let held = e.mem.u32(at(0x34));
                            let from = if held != 0 { held } else { at(0x28) };
                            let value = copy_float(e, from.wrapping_add(i.wrapping_mul(4)));
                            e.mem.set_u32(vector + i.wrapping_mul(4), value);
                        }
                        let w = copy_float(e, at(0x3c));
                        e.mem.set_u32(vector + 0x0c, w);
                    }
                    _ => {
                        for i in 0..4u32 {
                            let value = copy_float(e, at(0x38));
                            e.mem.set_u32(vector + i.wrapping_mul(4), value);
                        }
                    }
                }
                0x0a
            }
            78 | 79 => {
                let from = renderer(e).wrapping_add(0xa40);
                copy_words(e, scratch_30, from, 16);
                let row = scratch_30 + if id == 78 { 0x30 } else { 0x20 };
                copy_floats_to(e, vector, row, 4);
                7
            }
            82..=86 => {
                let handle = e.mem.u32(EXTRA_DATA_TIME_NAME);
                let held = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(e, Ptr::new(name), handle)
                );
                let extra = typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_bdd0,
                    crate::scene::extra::get_extra_data(e, Ptr::new(object), held)
                )
                .addr();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(e, Ptr::new(name))
                );
                if extra == 0 {
                    return ERR_NOT_FOUND;
                }
                let value = copy_float(e, extra.wrapping_add(0x0c));
                e.mem.set_u32(time, value);
                let values = match id - 0x52 {
                    0 => [value; 4],
                    1 => [trig_bits(e, 0, value); 4],
                    2 => [trig_bits(e, 1, value); 4],
                    3 => [trig_bits(e, 2, value); 4],
                    _ => {
                        e.mem.set_u32(vector, value);
                        let a = trig_bits(e, 0, value);
                        e.mem.set_u32(helper, a);
                        e.mem.set_u32(vector + 4, a);
                        let b = trig_bits(e, 1, value);
                        e.mem.set_u32(helper, b);
                        e.mem.set_u32(vector + 8, b);
                        let c = trig_bits(e, 2, value);
                        e.mem.set_u32(helper, c);
                        [value, a, b, c]
                    }
                };
                store_vector(e, vector, values);
                7
            }
            87 => {
                store_vector(e, vector, [ZERO_BITS, ZERO_BITS, ZERO_BITS, ONE_BITS]);
                let mut node = if effects != 0 {
                    e.mem.u32(effects.wrapping_add(0x0c))
                } else {
                    0
                };
                while node != 0 {
                    let light = e.mem.u32(node.wrapping_add(4));
                    node = e.mem.u32(node);
                    if light == 0 {
                        continue;
                    }
                    let found = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0065_3290,
                        crate::dispatch::scene::cast(e, Ptr::new(light), LIGHT_RTTI)
                    )
                    .addr();
                    if found == 0 || e.mem.u8(found.wrapping_add(0x9c)) == 0 {
                        continue;
                    }
                    let strength = copy_float(e, found.wrapping_add(0xc4));
                    typed_call!(
                        crate::sky::FAMILY,
                        0x0063_3b40,
                        crate::sky::runs::scale_point(
                            e,
                            Ptr::new(found.wrapping_add(0xc8)),
                            Ptr::new(offset_out),
                            f32::from_bits(strength)
                        )
                    );
                    let first = x87_add(
                        x87_load32(e.mem.u32(offset_out)),
                        x87_m32(e.mem.u32(vector)),
                    );
                    e.mem.set_u32(vector, x87_store32(first));
                    let second = x87_add(
                        x87_load32(e.mem.u32(vector + 4)),
                        x87_m32(e.mem.u32(offset_out + 4)),
                    );
                    e.mem.set_u32(vector + 4, x87_store32(second));
                    let third = x87_add(
                        x87_load32(e.mem.u32(offset_out + 8)),
                        x87_m32(e.mem.u32(vector + 8)),
                    );
                    e.mem.set_u32(vector + 8, x87_store32(third));
                }
                7
            }
            96..=99 => {
                if fourth == 0 {
                    return 0;
                }
                store_identity(e, matrix);
                let (inverse, transpose) = flags(0x60);
                finish(e, inverse, transpose)
            }
            _ => 0,
        }
    })
}

// Typed from 00e86a50
pub fn setup_constant_constant_value(
    e: &mut Engine,
    operand: u32,
    entry: Ptr,
    _unused_3: u32,
) -> u32 {
    let entry = entry.addr();
    let data = e.mem.u32(entry.wrapping_add(0x30));
    let kind = entry_type(e, entry);
    fill_operand(e, operand, kind, data)
}

// Typed from 00e86ca0
#[allow(clippy::too_many_arguments)]
pub fn setup_attribute_constant_value(
    e: &mut Engine,
    _this: Ptr,
    operand: u32,
    entry: Ptr,
    object: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
    _unused_8: u32,
) -> u32 {
    if object == 0 {
        return 1;
    }
    let entry_addr = entry.addr();
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(
            e,
            Ptr::new(object),
            Ptr::new(entry_addr.wrapping_add(0x0c))
        )
    )
    .addr();
    if extra == 0 {
        return ERR_NOT_FOUND;
    }
    let data = typed_call!(
        super::FAMILY,
        0x00e8_3840,
        map_attribute_value(e, entry, Ptr::new(extra))
    );
    let kind = entry_type(e, entry_addr);
    if kind == 3 {
        let value = e.mem.u32(data);
        let converted = unsigned_to_float(e, value);
        let vector = FIRST_VECTOR_SCRATCH.wrapping_add(operand << 4);
        e.mem.set_u32(vector, converted);
        return 3;
    }
    fill_operand(e, operand, kind, data)
}

// Typed from 00e87010
pub fn remove_entry(e: &mut Engine, this: Ptr, key: u32) -> u32 {
    let t = this.addr();
    let index = e.vcall(t, SLOT_GET_ENTRY_INDEX, &args![key]).u32();
    if index == 0xffff_ffff {
        e.mem.set_u32(t.wrapping_add(0x34), ERR_NOT_FOUND);
        return e.mem.u32(t.wrapping_add(0x34));
    }
    let elements = e.mem.u32(t.wrapping_add(0x10));
    let entry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
    e.with_stack(4, |e, slot| {
        let slot_addr = slot.addr();
        if entry != 0 && e.mem.u32(entry.wrapping_add(0x14)) & KIND_MASK == KIND_GLOBAL {
            let handle = e.mem.u32(entry.wrapping_add(0x0c));
            name_add_ref(e, handle);
            let handle = e.mem.u32(entry.wrapping_add(0x0c));
            e.mem.set_u32(slot_addr, handle);
            typed_call!(
                crate::nimain::FAMILY,
                0x00aa_04e0,
                crate::nimain::shader_factory::release_global_shader_constant(e, slot)
            );
            let handle = e.mem.u32(slot_addr);
            name_release(e, handle);
        }
        e.mem.set_u32(slot_addr, 0);
        typed_call!(
            super::FAMILY,
            0x00e8_6f40,
            super::state::array_set_at(e, Ptr::new(t.wrapping_add(0x0c)), index, slot_addr)
        );
    });
    e.mem.u32(t.wrapping_add(0x34))
}

// Typed from 00e87220
#[allow(clippy::too_many_arguments)]
pub fn set_operator_constant(
    e: &mut Engine,
    this: Ptr,
    program: u32,
    entry: u32,
    word_3: u32,
    word_4: u32,
    word_5: u32,
    word_6: u32,
    word_7: u32,
    word_8: u32,
    word_9: u32,
) -> u32 {
    let t = this.addr();
    let descriptor = e.mem.u32(entry.wrapping_add(0x18));
    let transpose = low_u8((descriptor >> 25) & 1);
    let operator = descriptor & KIND_MASK;
    let inverse = low_u8((descriptor >> 24) & 1);
    let first = e
        .vcall(t, SLOT_GET_ENTRY_AT_INDEX, &args![descriptor & 0xfff])
        .u32();
    let second = e
        .vcall(
            t,
            SLOT_GET_ENTRY_AT_INDEX,
            &args![(descriptor >> 12) & 0xfff],
        )
        .u32();
    if first == 0 || second == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0020,
            crate::nimain::shader_factory::report_error_entry(e, &args![1u32, 0u32, TEXT_INVALID_ENTRIES]);
            words 1u32, 0u32, TEXT_INVALID_ENTRIES
        );
        return 1;
    }
    let mut first_type = entry_type(e, first);
    let mut second_type = entry_type(e, second);
    let words = [word_3, word_4, word_5, word_6, word_7, word_8, word_9];
    if let Some(mapping) = set_up_operand(e, this, 0, first, words, false) {
        first_type = mapping;
    }
    if let Some(mapping) = set_up_operand(e, this, 1, second, words, true) {
        second_type = mapping;
    }
    if first_type == 0 || second_type == 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00aa_0020,
            crate::nimain::shader_factory::report_error_entry(e, &args![1u32, 0u32, TEXT_INVALID_OPERANDS]);
            words 1u32, 0u32, TEXT_INVALID_OPERANDS
        );
        return 1;
    }
    match operator {
        0x1000_0000 => typed_call!(
            super::FAMILY,
            0x00e8_2b40,
            perform_operator_multiply(
                e,
                program,
                entry,
                first_type,
                second_type,
                inverse,
                transpose
            )
        ),
        0x2000_0000 => typed_call!(
            super::FAMILY,
            0x00e8_2e70,
            perform_operator_divide(
                e,
                program,
                entry,
                first_type,
                second_type,
                inverse,
                transpose
            )
        ),
        0x3000_0000 => typed_call!(
            super::FAMILY,
            0x00e8_30f0,
            perform_operator_add(
                e,
                program,
                entry,
                first_type,
                second_type,
                u32::from(inverse),
                u32::from(transpose)
            )
        ),
        0x4000_0000 => typed_call!(
            super::FAMILY,
            0x00e8_3320,
            perform_operator_subtract(
                e,
                program,
                entry,
                first_type,
                second_type,
                u32::from(inverse),
                u32::from(transpose)
            )
        ),
        _ => 1,
    }
}

// Typed from 00e87510
pub fn array_set_size(e: &mut Engine, this: Ptr, capacity: u32) {
    let array = this.addr();
    if capacity == u32::from(e.mem.u16(array + 8)) {
        return;
    }
    let size = e.mem.u16(array + 0x0a);
    let capacity16 = low_u16(capacity);
    if capacity < u32::from(size) {
        let mut index = capacity16;
        if index < size {
            loop {
                let elements = e.mem.u32(array + 4);
                let slot = elements.wrapping_add(u32::from(index).wrapping_mul(4));
                if e.mem.u32(slot) != 0 {
                    let object = e.mem.u32(slot);
                    if object != 0 {
                        release_ref(e, object);
                        e.mem.set_u32(slot, 0);
                    }
                    let count = e.mem.u16(array + 0x0c).wrapping_add(0xffff);
                    e.mem.set_u16(array + 0x0c, count);
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(array + 0x0a) {
                    break;
                }
            }
        }
        e.mem.set_u16(array + 0x0a, capacity16);
    }
    let old = e.mem.u32(array + 4);
    e.mem.set_u16(array + 8, capacity16);
    if capacity == 0 {
        e.mem.set_u32(array + 4, 0);
    } else {
        let elements = typed_call!(
            super::FAMILY,
            0x00b7_9a60,
            super::d3d_renderer_misc::new_pointer_array(e, u32::from(capacity16))
        )
        .addr();
        e.mem.set_u32(array + 4, elements);
        let mut index: u16 = 0;
        if index < e.mem.u16(array + 0x0a) {
            loop {
                let elements = e.mem.u32(array + 4);
                let offset = u32::from(index).wrapping_mul(4);
                let slot = elements.wrapping_add(offset);
                let source = old.wrapping_add(offset);
                let object = e.mem.u32(source);
                assign_entry_slot(e, slot, object, source);
                index = index.wrapping_add(1);
                if index >= e.mem.u16(array + 0x0a) {
                    break;
                }
            }
        }
        let mut index = e.mem.u16(array + 0x0a);
        if index < e.mem.u16(array + 8) {
            loop {
                let elements = e.mem.u32(array + 4);
                let slot = elements.wrapping_add(u32::from(index).wrapping_mul(4));
                let object = e.mem.u32(slot);
                if object != 0 {
                    release_ref(e, object);
                    e.mem.set_u32(slot, 0);
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(array + 8) {
                    break;
                }
            }
        }
    }
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_ce30,
        crate::shader::shadow_programs::delete_pointers(e, crate::word_as(old))
    );
}

// Typed from 00e87690
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MAP_VTABLE);
    e.with_stack(4, |e, local| {
        let local_addr = local.addr();
        let mut index = 0u32;
        if e.mem.u16(base + 0x14) != 0 {
            loop {
                let elements = e.mem.u32(base + 0x10);
                let entry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
                if entry != 0 {
                    add_ref(e, entry);
                    if e.mem.u32(entry + 0x14) & KIND_MASK == KIND_GLOBAL {
                        let key = e.mem.u32(entry + 0x0c);
                        name_add_ref(e, key);
                        let key = e.mem.u32(entry + 0x0c);
                        e.mem.set_u32(local_addr, key);
                        typed_call!(
                            crate::nimain::FAMILY,
                            0x00aa_04e0,
                            crate::nimain::shader_factory::release_global_shader_constant(e, local)
                        );
                        let key = e.mem.u32(local_addr);
                        name_release(e, key);
                    }
                    release_ref(e, entry);
                }
                index += 1;
                if index >= u32::from(e.mem.u16(base + 0x14)) {
                    break;
                }
            }
        }
    });
    typed_call!(
        super::FAMILY,
        0x00b7_99c0,
        super::d3d_renderer_misc::pointer_array_remove_all(e, Ptr::new(base + 0x0c))
    );
    let mut index = 0u32;
    if e.mem.u16(base + 0x24) != 0 {
        loop {
            let elements = e.mem.u32(base + 0x20);
            let entry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
            if entry != 0 {
                add_ref(e, entry);
                if e.mem.u32(entry + 0x14) & KIND_MASK == KIND_GLOBAL {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00aa_04e0,
                        crate::nimain::shader_factory::release_global_shader_constant(
                            e,
                            Ptr::new(entry + 0x0c)
                        )
                    );
                }
                release_ref(e, entry);
            }
            index += 1;
            if index >= u32::from(e.mem.u16(base + 0x24)) {
                break;
            }
        }
    }
    typed_call!(
        super::FAMILY,
        0x00b7_99c0,
        super::d3d_renderer_misc::pointer_array_remove_all(e, Ptr::new(base + 0x1c))
    );
    let device = e.mem.u32(base + 0x38);
    e.mem.set_u32(base + 0x3c, 0);
    if device != 0 {
        e.vcall(device, SLOT_COM_RELEASE, &args![]);
    }
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_u32(base + 0x40, 0);
    let elements = e.mem.u32(base + 0x20);
    e.mem.set_u32(base + 0x1c, ENTRY_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_ce30,
        crate::shader::shadow_programs::delete_pointers(e, crate::word_as(elements))
    );
    let elements = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0x0c, ENTRY_ARRAY_VTABLE);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b7_ce30,
        crate::shader::shadow_programs::delete_pointers(e, crate::word_as(elements))
    );
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00e87800
pub fn array_add_first_empty(e: &mut Engine, this: Ptr, element: Ptr) -> u32 {
    let array = this.addr();
    let element_addr = element.addr();
    let object = e.mem.u32(element_addr);
    if object == 0 {
        return 0xffff_ffff;
    }
    let size = e.mem.u16(array + 0x0a);
    let mut index: u16 = 0;
    if index < size {
        let elements = e.mem.u32(array + 4);
        loop {
            let slot = elements.wrapping_add(u32::from(index).wrapping_mul(4));
            if e.mem.u32(slot) == 0 {
                assign_entry_slot(e, slot, object, element_addr);
                let count = e.mem.u16(array + 0x0c).wrapping_add(1);
                e.mem.set_u16(array + 0x0c, count);
                return u32::from(index);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.u16(array + 0x0a) {
                break;
            }
        }
    }
    let size = u32::from(size);
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow = u32::from(e.mem.u16(array + 0x0e));
        typed_call!(
            super::FAMILY,
            0x00e8_7510,
            array_set_size(e, this, grow + size)
        );
    }
    typed_call!(
        super::FAMILY,
        0x00e8_6f40,
        super::state::array_set_at(e, this.cast(), size, element_addr)
    );
    size
}

// Typed from 00e878c0
pub fn insert_entry(e: &mut Engine, this: Ptr, entry: Ptr) -> u32 {
    insert_into(e, this, 0x0c, entry)
}

// Typed from 00e87920
pub fn insert_defined_entry(e: &mut Engine, this: Ptr, entry: Ptr) -> u32 {
    insert_into(e, this, 0x1c, entry)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_beb0, base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e8_1b00, copy_matrix_floats(Ptr, Ptr)),
        entry!(0x00e8_1b60, scm_extra_data_get_next_entry(Ptr, u32, u32, u32, u32) -> u32),
        entry!(0x00e8_1ba0, entry_construct(Ptr) -> Ptr),
        entry!(0x00e8_1c00, entry_destruct(Ptr)),
        entry!(0x00e8_1c60, entry_set_variable_name(Ptr, Ptr)),
        entry!(0x00e8_1ca0, entry_set_data(Ptr, u32, u32, u32, u8)),
        entry!(0x00e8_1d00, set_renderer(Ptr, Ptr)),
        entry!(
            0x00e8_1d70,
            add_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_1f10,
            add_predefined_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, bool) -> u32
        ),
        entry!(
            0x00e8_2090,
            add_attribute_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8) -> u32
        ),
        entry!(
            0x00e8_21e0,
            add_global_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u8) -> u32
        ),
        entry!(
            0x00e8_23d0,
            add_operator_entry(Ptr, u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_2500,
            add_object_entry(Ptr, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(0x00e8_2640, get_entry(Ptr, u32) -> u32),
        entry!(0x00e8_26c0, get_entry_at_index(Ptr, u32) -> u32),
        entry!(0x00e8_2960, get_entry_index(Ptr, u32) -> u32),
        entry!(0x00e8_29b0, setup_predefined_entry(Ptr, Ptr) -> u32),
        entry!(0x00e8_2ac0, setup_object_entry(Ptr, Ptr) -> u32),
        entry!(
            0x00e8_2b40,
            perform_operator_multiply(u32, u32, u32, u32, u8, u8) -> u32
        ),
        entry!(
            0x00e8_2e70,
            perform_operator_divide(u32, u32, u32, u32, u8, u8) -> u32
        ),
        entry!(
            0x00e8_30f0,
            perform_operator_add(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_3320,
            perform_operator_subtract(u32, u32, u32, u32, u32, u32) -> u32
        ),
        entry!(
            0x00e8_3550,
            setup_texture_transform_matrix(Ptr, Ptr, u8, u8, u32)
        ),
        entry!(0x00e8_3630, entry_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00e8_3650,
            add_constant_entry(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, bool) -> u32
        ),
        entry!(0x00e8_3840, map_attribute_value(Ptr, Ptr) -> u32),
        entry!(0x00e8_3a90, map_constant_value(Ptr) -> u32),
        entry!(0x00e8_4b60, set_constant_constant(Ptr, u32, u32, u32) -> u32),
        entry!(
            0x00e8_4ba0,
            set_attribute_constant(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(0x00e8_4d00, set_global_constant(Ptr, u32, u32, u32) -> u32),
        entry!(
            0x00e8_4ed0,
            get_dynamic_effect_data(
                Ptr, u32, u32, Ptr, u32, u32, u32, u32, u32, u32, Ptr, Ptr, u32
            ) -> bool
        ),
        entry!(
            0x00e8_5c40,
            set_object_constant(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(
            0x00e8_5d10,
            setup_defined_constant_value(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(0x00e8_6a50, setup_constant_constant_value(u32, Ptr, u32) -> u32),
        entry!(
            0x00e8_6ca0,
            setup_attribute_constant_value(
                Ptr, u32, Ptr, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(0x00e8_7010, remove_entry(Ptr, u32) -> u32),
        entry!(
            0x00e8_7220,
            set_operator_constant(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> u32
        ),
        entry!(0x00e8_7510, array_set_size(Ptr, u32)),
        entry!(0x00e8_7690, destruct(Ptr)),
        entry!(0x00e8_7800, array_add_first_empty(Ptr, Ptr) -> u32),
        entry!(0x00e8_78c0, insert_entry(Ptr, Ptr) -> u32),
        entry!(0x00e8_7920, insert_defined_entry(Ptr, Ptr) -> u32),
    ]
}
