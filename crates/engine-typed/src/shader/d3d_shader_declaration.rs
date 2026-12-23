//! `NiD3DShaderDeclaration` (20), `NiD3DTextureStage` pool (2), and `NiD3DUtility` (1)
//! (`gamebryo-055`, 23 functions).

use crate::geometry::layout::PackerEntry;
use crate::geometry::pack::{fill_vertices, indexed, vertex_count, zero_words};
use crate::nimain::helpers::{ni_free, ni_sized_delete};
use crate::nimain::string::cstr_len;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_load64, x87_m32, x87_mul, x87_quiet_bits, x87_store32,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const D3D_DECLARATION_VTABLE: u32 = 0x010e_e7cc;
const DECLARATION_RTTI: u32 = 0x0127_0900;
const PACKER_PRIMITIVE_ARRAY_VTABLE: u32 = 0x010e_e888;
const PACKER_ARRAY_BASE_VTABLE: u32 = 0x010e_e890;

const DECLARATION_SIZE: u32 = 0x2c;
const STREAM_SIZE: u32 = 0x10;
const ENTRY_SIZE: u32 = 0x1c;
const STAGE_SIZE: u32 = 0x68;
const POOL_BLOCK_SIZE: u32 = 0x0c;

const STREAM_CONSTRUCT: u32 = 0x00e7_8bd0;
const MEMORY_MANAGER_OBJECT: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;

const STAGE_POOL: u32 = 0x0126_f6cc;

const LOWER_BOUND: u32 = 0x0101_2054;
const TWO_TO_32: u32 = 0x0109_9378;
const SCALE_I32: u32 = 0x0102_29b8;
const SCALE_U32: u32 = 0x0102_29c0;
const SCALE_I16: u32 = 0x0102_9790;
const SCALE_U16: u32 = 0x0102_17d0;
const SCALE_I8: u32 = 0x0102_dfe0;
const SCALE_U8: u32 = 0x0101_e568;

const RENDERER_VB_MANAGER_OFFSET: u32 = 0x8bc;
const RENDERER_DEVICE_OFFSET: u32 = 0x288;
const SLOT_COM_ADD_REF: u32 = 0x04;
const SLOT_COM_RELEASE: u32 = 0x08;

const EXT_FRAME_SIZE: u32 = 0x308;
const EXT_DRIVE_LEN: u32 = 0x03;
const EXT_DIR_LEN: u32 = 0x104;
const EXT_NAME_LEN: u32 = 0x100;
const EXT_SUFFIX_LEN: u32 = 0x100;

pub(super) fn array_bytes(count: u32, size: u32) -> u32 {
    let product = u64::from(count) * u64::from(size);
    u32::try_from(product).unwrap_or(u32::MAX)
}

pub(super) fn bits_to_i32(word: u32) -> i32 {
    i32::from_le_bytes(word.to_le_bytes())
}

pub(super) fn i32_to_bits(value: i32) -> u32 {
    u32::from_le_bytes(value.to_le_bytes())
}

fn opaque_format(e: &Engine, entry: u32, base: u16) -> bool {
    e.mem.u16(entry.wrapping_add(4)).wrapping_sub(base) == 3
}

#[derive(Clone, Copy)]
enum WordFill {
    AllOnes,
    Bytes,
}

fn pack_words(
    e: &mut Engine,
    entry_addr: u32,
    fill: WordFill,
    word: impl Fn(&Engine, u32) -> u32,
) -> u32 {
    let entry = Ptr::<PackerEntry>::new(entry_addr);
    let source = e.get(entry, PackerEntry::pSource);
    let index = e.get(entry, PackerEntry::pusIndex);
    if source == 0 {
        if let WordFill::Bytes = fill {
            return fill_vertices(e, entry, 0xff);
        }
    }
    let mut destination = e.get(entry, PackerEntry::pDestination);
    let mut total = 0u32;
    let mut current = source;
    let mut vertex = 0u16;
    while vertex < vertex_count(e, entry) {
        let value = if source == 0 {
            0xffff_ffff
        } else if index != 0 {
            word(e, indexed(e, entry, index, source, vertex))
        } else {
            word(e, current)
        };
        e.mem.set_u32(destination, value);
        if source != 0 && index == 0 {
            current = current.wrapping_add(e.get(entry, PackerEntry::uiSourceStride));
        }
        destination = destination.wrapping_add(e.get(entry, PackerEntry::uiDestinationStride));
        total = total.wrapping_add(e.get(entry, PackerEntry::uiWriteSize));
        vertex = vertex.wrapping_add(1);
    }
    total
}

fn pack_floats(
    e: &mut Engine,
    entry_addr: u32,
    base: u16,
    width: u32,
    convert: impl Fn(&Engine, u32) -> u32,
) -> u32 {
    let entry = Ptr::<PackerEntry>::new(entry_addr);
    let source = e.get(entry, PackerEntry::pSource);
    let index = e.get(entry, PackerEntry::pusIndex);
    if source == 0 {
        return fill_vertices(e, entry, 0);
    }
    let components = e.mem.u16(entry_addr.wrapping_add(4)).wrapping_sub(base);
    let floats = e.mem.u16(entry_addr).wrapping_add(1);
    let converted = components.min(floats);
    let mut destination = e.get(entry, PackerEntry::pDestination);
    let mut total = 0u32;
    let mut current = source;
    let mut vertex = 0u16;
    while vertex < vertex_count(e, entry) {
        let element = if index != 0 {
            indexed(e, entry, index, source, vertex)
        } else {
            current
        };
        for component in 0..u32::from(converted) {
            let value = convert(e, element.wrapping_add(width * component));
            e.mem
                .set_u32(destination.wrapping_add(4 * component), value);
        }
        if converted < floats {
            let end = destination.wrapping_add(4 * u32::from(converted));
            zero_words(e, end, floats - converted);
        }
        total = total.wrapping_add(e.get(entry, PackerEntry::uiWriteSize));
        if index == 0 {
            current = current.wrapping_add(e.get(entry, PackerEntry::uiSourceStride));
        }
        destination = destination.wrapping_add(e.get(entry, PackerEntry::uiDestinationStride));
        vertex = vertex.wrapping_add(1);
    }
    total
}

fn scale(e: &Engine, at: u32) -> f64 {
    x87_load64(e.mem.u64(at))
}

fn clamped(e: &Engine, value: f64) -> u32 {
    let stored = x87_store32(value);
    let bound = x87_load32(e.mem.u32(LOWER_BOUND));
    if x87_load32(stored) < bound {
        x87_quiet_bits(x87_store32(bound))
    } else {
        x87_quiet_bits(stored)
    }
}

pub(super) fn packer_array_delete_with(e: &mut Engine, this: Ptr, flags: u32, vtable: u32) -> Ptr {
    let base = this.addr();
    let data = e.mem.u32(base.wrapping_add(4));
    e.mem.set_u32(base, vtable);
    ni_free(e, data);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER_OBJECT, base]);
    }
    this
}

pub(super) fn new_pool_block(
    e: &mut Engine,
    growth: u32,
    make_elements: impl FnOnce(&mut Engine, u32) -> u32,
) -> u32 {
    let block = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER_OBJECT, POOL_BLOCK_SIZE],
        )
        .u32();
    if block != 0 {
        e.mem.set_u32(block.wrapping_add(4), growth);
        e.mem.set_u32(block.wrapping_add(8), 0);
        if growth != 0 {
            let elements = make_elements(e, growth);
            e.mem.set_u32(block, elements);
        } else {
            e.mem.set_u32(block, 0);
        }
    }
    block
}

pub(super) fn pool_add_block(e: &mut Engine, pool: u32, growth: u32, block: u32, size: u32) {
    let mut index = 0u32;
    let mut offset = 0u32;
    while index < growth {
        let element = if index < e.mem.u32(block.wrapping_add(4)) {
            e.mem.u32(block).wrapping_add(offset)
        } else {
            0
        };
        let capacity = e.mem.u32(pool.wrapping_add(4));
        if e.mem.u32(pool.wrapping_add(8)) == capacity {
            let new_capacity = if capacity != 0 {
                capacity.wrapping_add(capacity)
            } else {
                1
            };
            engine_core::typed_call!(
                crate::misc_arrays::FAMILY,
                0x00a3_11e0,
                crate::misc_arrays::arrays::resize_word_set(e, pool, new_capacity)
            );
        }
        let used = e.mem.u32(pool.wrapping_add(8));
        let elements = e.mem.u32(pool);
        e.mem
            .set_u32(elements.wrapping_add(used.wrapping_mul(4)), element);
        e.mem.set_u32(pool.wrapping_add(8), used.wrapping_add(1));
        index += 1;
        offset = offset.wrapping_add(size);
    }
    let chain = e.mem.u32(pool.wrapping_add(0xc));
    e.mem.set_u32(block.wrapping_add(8), chain);
    e.mem.set_u32(pool.wrapping_add(0xc), block);
}

fn stage_release(e: &mut Engine, stage: u32) {
    let left = e.mem.u32(stage.wrapping_add(0x60)).wrapping_sub(1);
    e.mem.set_u32(stage.wrapping_add(0x60), left);
    if left == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00e7_ecd0,
            crate::dispatch::runtime_objects::ni_fixed_string_update_body(e, Ptr::new(stage))
        );
    }
}

// Typed from 00e76320
pub fn entry_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base.wrapping_add(4), 0);
    e.mem.set_u32(base.wrapping_add(8), u32::MAX);
    e.mem.set_u32(base.wrapping_add(0xc), 0x11);
    for offset in [0x10u32, 0x14, 0x18] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00e766f0
pub fn get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    DECLARATION_RTTI
}

// Typed from 00e78870
pub fn set_constant_data(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
) -> bool {
    true
}

// Typed from 00e78880
pub fn pack_word_copy(e: &mut Engine, entry: u32) -> u32 {
    pack_words(e, entry, WordFill::AllOnes, |e, element| e.mem.u32(element))
}

// Typed from 00e78910
pub fn pack_signed_short_colour(e: &mut Engine, entry: u32) -> u32 {
    let source = e.mem.u32(entry.wrapping_add(0x10));
    let opaque = source != 0 && opaque_format(e, entry, 0xc);
    pack_words(e, entry, WordFill::AllOnes, |e, element| {
        let alpha_word = if opaque {
            0xffff
        } else {
            e.mem.u16(element.wrapping_add(6))
        };
        let widen = |word: u16| i32_to_bits(i32::from(i16::from_le_bytes(word.to_le_bytes())));
        let alpha = widen(alpha_word) & 0xffff_ff00;
        let red = widen(e.mem.u16(element)) & 0xff00;
        let green = widen(e.mem.u16(element.wrapping_add(2))) & 0xff00;
        let blue = u32::from(e.mem.u8(element.wrapping_add(5)));
        ((((alpha << 8) | red) << 8) | green) | blue
    })
}

// Typed from 00e78a70
pub fn pack_unsigned_short_colour(e: &mut Engine, entry: u32) -> u32 {
    let source = e.mem.u32(entry.wrapping_add(0x10));
    let opaque = source != 0 && opaque_format(e, entry, 0x10);
    pack_words(e, entry, WordFill::AllOnes, |e, element| {
        let alpha_word = if opaque {
            0xffff
        } else {
            e.mem.u16(element.wrapping_add(6))
        };
        let alpha = u32::from(alpha_word) & 0xffff_ff00;
        let red = u32::from(e.mem.u16(element)) & 0xff00;
        let green = u32::from(e.mem.u16(element.wrapping_add(2))) & 0xff00;
        let blue = u32::from(e.mem.u8(element.wrapping_add(5)));
        ((((alpha << 8) | red) << 8) | green) | blue
    })
}

// Typed from 00e78bd0
pub fn stream_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for offset in [4u32, 8, 0xc] {
        e.mem.set_u32(base.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00e78be0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, D3D_DECLARATION_VTABLE);
    if e.mem.u32(base.wrapping_add(0x24)) != 0 {
        let mut index = 0u32;
        let mut offset = 0u32;
        while index < e.mem.u32(base.wrapping_add(0x20)) {
            let stream = e.mem.u32(base.wrapping_add(0x24)).wrapping_add(offset);
            if stream != 0 {
                let entries = e.mem.u32(stream.wrapping_add(8));
                typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_1490,
                    crate::crt::ni_file::free(e, entries);
                    words entries;
                    unused ENTRY_SIZE
                );
            }
            index += 1;
            offset = offset.wrapping_add(STREAM_SIZE);
        }
        let streams = e.mem.u32(base.wrapping_add(0x24));
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1490,
            crate::crt::ni_file::free(e, streams);
            words streams;
            unused STREAM_SIZE
        );
    }
    let device = e.mem.u32(base.wrapping_add(0x10));
    e.mem.set_u32(base.wrapping_add(0x24), 0);
    e.mem.set_u32(base.wrapping_add(8), 0);
    e.vcall(device, SLOT_COM_RELEASE, &args![]);
    e.mem.set_u32(base.wrapping_add(0x10), 0);
    typed_call!(
        crate::nimain::FAMILY,
        0x00ee_88d0,
        crate::nimain::shader::declaration_destruct(e, this)
    );
}

// Typed from 00e78c60
pub fn initialize(
    e: &mut Engine,
    this: Ptr,
    renderer: Ptr,
    entry_count: u32,
    stream_count: u32,
) -> bool {
    let base = this.addr();
    let renderer_addr = renderer.addr();
    e.mem.set_u32(base.wrapping_add(8), renderer_addr);
    let manager = e
        .mem
        .u32(renderer_addr.wrapping_add(RENDERER_VB_MANAGER_OFFSET));
    e.mem.set_u32(base.wrapping_add(0xc), manager);
    let device = e
        .mem
        .u32(renderer_addr.wrapping_add(RENDERER_DEVICE_OFFSET));
    e.mem.set_u32(base.wrapping_add(0x10), device);
    e.vcall(device, SLOT_COM_ADD_REF, &args![]);
    e.mem.set_u32(base.wrapping_add(0x1c), entry_count);
    e.mem.set_u32(base.wrapping_add(0x20), stream_count);
    let stream_bytes = array_bytes(stream_count, STREAM_SIZE);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_1420,
        crate::crt::ni_file::allocate_kind_2(e, stream_bytes)
    );
    let streams = if block != 0 {
        let count_signed = bits_to_i32(stream_count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                block,
                STREAM_SIZE,
                count_signed,
                STREAM_CONSTRUCT
            )
        );
        block
    } else {
        0
    };
    e.mem.set_u32(base.wrapping_add(0x24), streams);
    let mut index = 0u32;
    if e.mem.u32(base.wrapping_add(0x20)) != 0 {
        loop {
            let count = e.mem.u32(base.wrapping_add(0x1c));
            let entry_bytes = array_bytes(count, ENTRY_SIZE);
            let entries = typed_call!(
                crate::crt::FAMILY,
                0x00aa_1420,
                crate::crt::ni_file::allocate_kind_2(e, entry_bytes)
            );
            if entries != 0 {
                // Signed countdown matches `LEA EBX,[EBP-1]` / `JL` in the exe.
                let mut left = bits_to_i32(count.wrapping_sub(1));
                let mut entry = entries;
                while left >= 0 {
                    typed_call!(
                        super::FAMILY,
                        0x00e7_6320,
                        entry_construct(e, Ptr::new(entry))
                    );
                    entry = entry.wrapping_add(ENTRY_SIZE);
                    left = left.wrapping_sub(1);
                }
            }
            let streams = e.mem.u32(base.wrapping_add(0x24));
            let stream = streams.wrapping_add(index.wrapping_mul(STREAM_SIZE));
            e.mem.set_u32(stream.wrapping_add(8), entries);
            index = index.wrapping_add(1);
            if index >= e.mem.u32(base.wrapping_add(0x20)) {
                break;
            }
        }
    }
    true
}

// Typed from 00e79160
pub fn pack_signed_int_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 4, 4, |e, at| {
        let value = f64::from(bits_to_i32(e.mem.u32(at)));
        clamped(e, x87_mul(value, scale(e, SCALE_I32)))
    })
}

// Typed from 00e79370
pub fn pack_unsigned_int_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 8, 4, |e, at| {
        let word = bits_to_i32(e.mem.u32(at));
        let mut value = f64::from(word);
        if word < 0 {
            value = x87_add(value, x87_m32(e.mem.u32(TWO_TO_32)));
        }
        x87_store32(x87_mul(value, scale(e, SCALE_U32)))
    })
}

// Typed from 00e79540
pub fn pack_signed_short_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 0xc, 2, |e, at| {
        let value = f64::from(i16::from_le_bytes(e.mem.u16(at).to_le_bytes()));
        clamped(e, x87_div(value, scale(e, SCALE_I16)))
    })
}

// Typed from 00e79760
pub fn pack_unsigned_short_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 0x10, 2, |e, at| {
        let value = f64::from(e.mem.u16(at));
        x87_store32(x87_div(value, scale(e, SCALE_U16)))
    })
}

// Typed from 00e79920
pub fn pack_signed_byte_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 0x14, 1, |e, at| {
        let value = f64::from(i8::from_le_bytes([e.mem.u8(at)]));
        clamped(e, x87_div(value, scale(e, SCALE_I8)))
    })
}

// Typed from 00e79b40
pub fn pack_unsigned_byte_to_float(e: &mut Engine, entry: u32) -> u32 {
    pack_floats(e, entry, 0x18, 1, |e, at| {
        let value = f64::from(e.mem.u8(at));
        x87_store32(x87_div(value, scale(e, SCALE_U8)))
    })
}

// Typed from 00e79f40
pub fn pack_signed_byte_colour(e: &mut Engine, entry: u32) -> u32 {
    let source = e.mem.u32(entry.wrapping_add(0x10));
    let opaque = source != 0 && opaque_format(e, entry, 0x14);
    pack_words(e, entry, WordFill::Bytes, |e, element| {
        let alpha = if opaque {
            0xff
        } else {
            e.mem.u8(element.wrapping_add(3))
        };
        let widened_alpha = i32_to_bits(i32::from(i8::from_le_bytes([alpha])));
        let first = u32::from(e.mem.u8(element));
        let second = u32::from(e.mem.u8(element.wrapping_add(1)));
        let third = u32::from(e.mem.u8(element.wrapping_add(2)));
        ((((first | (widened_alpha << 8)) << 8) | second) << 8) | third
    })
}

// Typed from 00e7a0a0
pub fn pack_unsigned_byte_colour(e: &mut Engine, entry: u32) -> u32 {
    let source = e.mem.u32(entry.wrapping_add(0x10));
    let opaque = source != 0 && opaque_format(e, entry, 0x18);
    pack_words(e, entry, WordFill::Bytes, |e, element| {
        let alpha = if opaque {
            0xff
        } else {
            u32::from(e.mem.u8(element.wrapping_add(3)))
        };
        let first = u32::from(e.mem.u8(element));
        let second = u32::from(e.mem.u8(element.wrapping_add(1)));
        let third = u32::from(e.mem.u8(element.wrapping_add(2)));
        ((((alpha << 8) | first) << 8) | second) << 8 | third
    })
}

// Typed from 00e7a1e0
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00e7_8be0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), DECLARATION_SIZE);
    }
    this
}

// Typed from 00e7a5e0
pub fn packer_primitive_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, PACKER_PRIMITIVE_ARRAY_VTABLE)
}

// Typed from 00e7a610
pub fn packer_array_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    packer_array_delete_with(e, this, flags, PACKER_ARRAY_BASE_VTABLE)
}

// Typed from 00e7eb50
pub fn stage_pool_grow(e: &mut Engine, this: Ptr, growth: u32) {
    let block = new_pool_block(e, growth, |e, n| {
        (engine_core::typed_call!(
            crate::render::FAMILY,
            0x00e7_e880,
            crate::render::unplaced_b_g5::stage_element_array_new(e, crate::word_as(n))
        ))
        .addr()
    });
    pool_add_block(e, this.addr(), growth, block, STAGE_SIZE);
}

// Typed from 00e7edf0
pub fn create_new_stage(e: &mut Engine, slot: Ptr) {
    let pool = e.global::<u32>(STAGE_POOL);
    if e.mem.u32(pool.wrapping_add(8)) == 0 {
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        typed_call!(
            super::FAMILY,
            0x00e7_eb50,
            stage_pool_grow(e, Ptr::new(pool), growth)
        );
        let growth = e.mem.u32(pool.wrapping_add(0x10));
        e.mem
            .set_u32(pool.wrapping_add(0x10), growth.wrapping_add(growth));
    }
    let elements = e.mem.u32(pool);
    let stage = e.mem.u32(elements);
    let count = e.mem.u32(pool.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(pool.wrapping_add(8), count);
    let last = e.mem.u32(elements.wrapping_add(count.wrapping_mul(4)));
    e.mem.set_u32(elements, last);
    if stage != 0 {
        let held = e.mem.u32(stage.wrapping_add(0x60)).wrapping_add(1);
        e.mem.set_u32(stage.wrapping_add(0x60), held);
    }
    e.mem.set_u8(stage.wrapping_add(0x5f), 1);
    let old = e.mem.u32(slot.addr());
    if old != stage {
        if old != 0 {
            stage_release(e, old);
        }
        e.mem.set_u32(slot.addr(), stage);
        let held = e.mem.u32(stage.wrapping_add(0x60)).wrapping_add(1);
        e.mem.set_u32(stage.wrapping_add(0x60), held);
    }
    stage_release(e, stage);
}

// Typed from 00e98430
pub fn get_file_extension(e: &mut Engine, path: u32, buffer: u32, size: u32) -> bool {
    e.with_stack(EXT_FRAME_SIZE, |e, locals| {
        let drive = locals.addr();
        let extension = drive.wrapping_add(4);
        let name = drive.wrapping_add(0x104);
        let directory = drive.wrapping_add(0x204);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_7f1e,
            crate::crt::ni_path::splitpath_s(
                e,
                path,
                drive,
                EXT_DRIVE_LEN,
                directory,
                EXT_DIR_LEN,
                name,
                EXT_NAME_LEN,
                extension,
                EXT_SUFFIX_LEN
            )
        );
        let length = cstr_len(e, extension);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_8d5f,
            crate::crt::string::strncpy_s(e, buffer, size, extension, length)
        );
    });
    true
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e7_6320, entry_construct(Ptr) -> Ptr),
        entry!(0x00e7_66f0, get_rtti(Ptr) -> u32),
        entry!(0x00e7_8870, set_constant_data(Ptr, u32, u32, u32) -> bool),
        entry!(0x00e7_8880, pack_word_copy(u32) -> u32),
        entry!(0x00e7_8910, pack_signed_short_colour(u32) -> u32),
        entry!(0x00e7_8a70, pack_unsigned_short_colour(u32) -> u32),
        entry!(0x00e7_8bd0, stream_construct(Ptr) -> Ptr),
        entry!(0x00e7_8be0, destruct(Ptr)),
        entry!(0x00e7_8c60, initialize(Ptr, Ptr, u32, u32) -> bool),
        entry!(0x00e7_9160, pack_signed_int_to_float(u32) -> u32),
        entry!(0x00e7_9370, pack_unsigned_int_to_float(u32) -> u32),
        entry!(0x00e7_9540, pack_signed_short_to_float(u32) -> u32),
        entry!(0x00e7_9760, pack_unsigned_short_to_float(u32) -> u32),
        entry!(0x00e7_9920, pack_signed_byte_to_float(u32) -> u32),
        entry!(0x00e7_9b40, pack_unsigned_byte_to_float(u32) -> u32),
        entry!(0x00e7_9f40, pack_signed_byte_colour(u32) -> u32),
        entry!(0x00e7_a0a0, pack_unsigned_byte_colour(u32) -> u32),
        entry!(0x00e7_a1e0, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e7_a5e0, packer_primitive_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_a610, packer_array_delete(Ptr, u32) -> Ptr),
        entry!(0x00e7_eb50, stage_pool_grow(Ptr, u32)),
        entry!(0x00e7_edf0, create_new_stage(Ptr)),
        entry!(0x00e9_8430, get_file_extension(u32, u32, u32) -> bool),
    ]
}
