//! BSShader: bounded effect.
use super::FAMILY;
use engine_core::prelude::*;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

const TEXTURE_CONSTRUCT_004EBB70: u32 = 0x004e_bb70;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const VTABLE_010BC410: u32 = 0x010b_c410;

const VTABLE_010BC3F0: u32 = 0x010b_c3f0;

const ARRAY_VTABLE_010B9D24: u32 = 0x010b_9d24;

const SHADER_MANAGER_CALL_00B54090: u32 = 0x00b5_4090;

const ENABLED_012023D4: u32 = 0x0120_23d4;

const SCENE_011F917C: u32 = 0x011f_917c;

const CONSTANT_012023E0: u32 = 0x0120_23e0;

const CONSTANT_01070218: u32 = 0x0107_0218;

const VECTOR_012004F0: u32 = 0x0120_04f0;

const DIVISOR_011F9410: u32 = 0x011f_9410;

const THIRTY_0101DB88: u32 = 0x0101_db88;

const THREE_01017718: u32 = 0x0101_7718;

const RESULT_012003C4: u32 = 0x0120_03c4;

const RENDERER_011F9508: u32 = 0x011f_9508;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const DATA_011ADD48: u32 = 0x011a_dd48;

const CONSTANT_01013974: u32 = 0x0101_3974;

const CONSTANT_01013D84: u32 = 0x0101_3d84;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const START_010BC3EC: u32 = 0x010b_c3ec;

const LOWEST_01094CF4: u32 = 0x0109_4cf4;

const HALF_01011588: u32 = 0x0101_1588;

const RTTI_012024C0: u32 = 0x0120_24c0;

const RTTI_012024B8: u32 = 0x0120_24b8;

const GEOMETRY_CONSTRUCT_00C1A480: u32 = 0x00c1_a480;

const GEOMETRY_CONSTRUCT_00C1A660: u32 = 0x00c1_a660;

const ADDITIONAL_DATA_CONSTRUCT: u32 = 0x00ba_63e0;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const MEMORY_MANAGER: u32 = 0x011f_6238;

use super::effect_passes::allocate_array;

fn renderer_dimension(e: &mut Engine, slot: u32) -> u32 {
    let renderer = e.global::<u32>(RENDERER_011F9508);
    let target = e.vcall(renderer, 0xc8, &args![]).u32();
    let value = e.vcall(target, slot, &args![0u32]).u32();
    let mut loaded = f64::from(value.cast_signed());
    if (value.cast_signed()) < 0 {
        loaded = x87_add(loaded, x87_m32(e.global::<u32>(TWO_TO_32_01099378)));
    }
    x87_store32(loaded)
}

use super::effect_passes::new_shader_param;

fn keep_lower(min: u32, value: u32) -> u32 {
    if x87_load32(value) > x87_load32(min) {
        min
    } else {
        value
    }
}

fn keep_higher(max: u32, value: u32) -> u32 {
    if x87_load32(value) < x87_load32(max) {
        max
    } else {
        value
    }
}

fn release_held(e: &mut Engine, object: u32) {
    let left = e
        .call(IMPORT_INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn assign_counted(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_held(e, old);
    }
    e.mem.set_u32(slot, object);
    e.call(IMPORT_INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
}

fn set_flag(e: &mut Engine, property: u32, flags: u32, bit: u32, on: bool) {
    let was = e.mem.u32(property + flags) & bit != 0;
    if was != on {
        e.mem.set_u32(property + 0x38, 0);
    }
    let value = e.mem.u32(property + flags);
    e.mem.set_u32(
        property + flags,
        if on { value | bit } else { value & !bit },
    );
}
// Typed from 00bd5d70
pub fn append(e: &mut Engine, this: Ptr, entry: u32, word: u32) -> u32 {
    let base = this.addr();
    let count = e.mem.u16(base + 0xe);
    if count == e.mem.u16(base + 0xc) || entry == 0 {
        return u32::from(count) & 0xff00;
    }
    let target = (u32::from(count) << 4).wrapping_add(e.mem.u32(base + 0x10));
    for offset in [0u32, 4, 8, 0xc] {
        let value = e.mem.u32(entry + offset);
        e.mem.set_u32(target + offset, value);
    }
    let count = u32::from(e.mem.u16(base + 0xe));
    let words = e.mem.u32(base + 0x14);
    e.mem.set_u32(words.wrapping_add(4 * count), word);
    let count = e.mem.u16(base + 0xe).wrapping_add(1);
    e.mem.set_u16(base + 0xe, count);
    1
}

// Typed from 00bd5dd0
pub fn set_center(e: &mut Engine, this: Ptr, words: u32) {
    let base = this.addr();
    if words != 0 {
        for offset in [0u32, 4, 8] {
            let value = e.mem.u32(words + offset);
            e.mem.set_u32(base + 0x18 + offset, value);
        }
    }
    for bit in [0x400u32, 0x800, 0x1000] {
        let object = e.mem.u32(base + 8);
        let flags = e.mem.u32(object + 0x24);
        if flags & bit != 0 {
            e.mem.set_u32(object + 0x38, 0);
        }
        let flags = e.mem.u32(object + 0x24);
        e.mem.set_u32(object + 0x24, flags & !bit);
    }
}

// Typed from 00bd5e40
pub fn update_bound(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let start = if e.mem.u16(base + 0xe) == 0 {
        0.0f32.to_bits()
    } else {
        x87_quiet_bits(e.global::<u32>(START_010BC3EC))
    };
    let negated = x87_store32(-x87_load32(start));
    let mut min = [start; 3];
    let mut max = [negated; 3];
    let count = u32::from(e.mem.u16(base + 0xe));
    if count > 0 {
        let lowest = x87_load32(e.global::<u32>(LOWEST_01094CF4));
        let mut entry = e.mem.u32(base + 0x10);
        for _ in 0..count {
            if lowest < x87_m32(e.mem.u32(entry + 8)) {
                for axis in 0..3 {
                    let value = x87_quiet_bits(e.mem.u32(entry + 4 * u32::try_from(axis).unwrap()));
                    min[axis] = keep_lower(min[axis], value);
                    max[axis] = keep_higher(max[axis], value);
                }
            }
            entry = entry.wrapping_add(0x10);
        }
    }
    let holder = e.mem.u32(base + 4);
    if holder == 0 {
        return;
    }
    let object = e.mem.u32(base);
    if object == 0 {
        return;
    }
    let mut size = [0u32; 3];
    for axis in 0..3 {
        size[axis] = x87_store32(x87_sub(x87_load32(max[axis]), x87_load32(min[axis])));
    }
    let half = f64::from_bits(e.global::<u64>(HALF_01011588));
    let halves = [
        x87_store32(x87_mul(x87_load32(size[0]), half)),
        x87_store32(x87_mul(x87_load32(size[1]), half)),
        x87_store32(x87_mul(half, x87_m32(size[2]))),
    ];
    let mut centre = [0u32; 3];
    let mut extent = [0u32; 3];
    for axis in 0..3 {
        centre[axis] = x87_store32(x87_add(x87_load32(min[axis]), x87_load32(halves[axis])));
    }
    for axis in 0..2 {
        extent[axis] = x87_store32(x87_sub(x87_load32(max[axis]), x87_load32(centre[axis])));
    }
    extent[2] = x87_store32(x87_sub(x87_load32(max[2]), x87_m32(centre[2])));
    let ex = x87_load32(extent[0]);
    let ey = x87_load32(extent[1]);
    let ez = x87_load32(extent[2]);
    let squares = x87_add(x87_mul(ey, ey), x87_mul(ex, ex));
    let total = x87_store32(x87_add(squares, x87_mul(ez, ez)));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(total))
    );
    let length = x87_load32(x87_store32(root));
    let radius = x87_store32(x87_add(length, x87_m32(e.mem.u32(holder + 0x28))));
    let mut record = e.vcall(object, 8, &args![]).u32();
    let mut found = false;
    while record != 0 {
        if record == RTTI_012024C0 {
            found = true;
            break;
        }
        record = e.mem.u32(record + 4);
    }
    let target = if found {
        object
    } else {
        let object = e.mem.u32(base);
        if object == 0 {
            return;
        }
        let target = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(object), crate::word_as(RTTI_012024B8))
        )
        .addr();
        if target == 0 {
            return;
        }
        target
    };
    e.vcall(
        target,
        0xfc,
        &args![centre[0], centre[1], centre[2], radius],
    );
    let count = u32::from(e.mem.u16(base + 0xe));
    e.vcall(target, 0x100, &args![count]);
}

// Typed from 00bd6150
pub fn clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base + 0xe)) {
        let entries = e.mem.u32(base + 0x10);
        e.mem.set_f32(entries.wrapping_add(16 * index + 8), 0.0);
        let entries = e.mem.u32(base + 0x10);
        e.mem.set_f32(entries.wrapping_add(16 * index + 0xc), 0.0);
        let words = e.mem.u32(base + 0x14);
        e.mem.set_u32(words.wrapping_add(4 * index), 0);
        index += 1;
    }
    e.mem.set_u16(base + 0xe, 0);
    typed_call!(FAMILY, 0x00bd_5e40, update_bound(e, this));
}

// Typed from 00bd6190
pub fn construct_entries(e: &mut Engine, this: Ptr, source: u32, word: u32, flag: u32) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 4, 8] {
        e.mem.set_u32(base + offset, 0);
    }
    typed_call!(
        FAMILY,
        0x00b5_7e70,
        crate::shader::distant::init_list(e, crate::word_as(base + 0x18))
    );
    let capacity = e.mem.u16(source + 0x2c);
    e.mem.set_u16(base + 0xc, capacity);
    assign_counted(e, base + 4, source);
    e.mem.set_u32(base + 0x24, word);
    let capacity = u32::from(e.mem.u16(base + 0xc));
    let entries = allocate_array(e, capacity, 0x10);
    e.mem.set_u32(base + 0x10, entries);
    let capacity = u32::from(e.mem.u16(base + 0xc));
    let words = allocate_array(e, capacity, 4);
    e.mem.set_u32(base + 0x14, words);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base + 0xc)) {
        for offset in [0u32, 4, 8, 0xc] {
            let entries = e.mem.u32(base + 0x10);
            e.mem
                .set_f32(entries.wrapping_add(16 * index + offset), 0.0);
        }
        let words = e.mem.u32(base + 0x14);
        e.mem.set_u32(words.wrapping_add(4 * index), 0);
        index += 1;
    }
    let capacity = e.mem.u16(base + 0xc);
    e.mem.set_u16(base + 0xe, capacity);
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(base + 0xe)) {
        for offset in [8u32, 0xc] {
            let entries = e.mem.u32(base + 0x10);
            e.mem
                .set_f32(entries.wrapping_add(16 * index + offset), 0.0);
        }
        let words = e.mem.u32(base + 0x14);
        e.mem.set_u32(words.wrapping_add(4 * index), 0);
        index += 1;
    }
    e.mem.set_u16(base + 0xe, 0);
    typed_call!(FAMILY, 0x00bd_5e40, update_bound(e, this));
    let old = e.mem.u32(base);
    if old != 0 {
        release_held(e, old);
        e.mem.set_u32(base, 0);
    }
    let first = e.mem.u32(source + 8);
    let constructor = if e.mem.u8(source + 0xc) == 1 {
        GEOMETRY_CONSTRUCT_00C1A480
    } else {
        GEOMETRY_CONSTRUCT_00C1A660
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xd8)
    );
    let geometry = if block != 0 {
        e.call(constructor, &args![block, first]).u32()
    } else {
        0
    };
    super::bs_shader::assign_pointer(e, base, geometry);
    let property = if e.global::<i32>(SHADER_MODEL_011F91C0) >= 2 {
        e.mem.u32(source + 0x1c)
    } else {
        e.mem.u32(source + 0x20)
    };
    if property != 0 {
        let geometry = e.mem.u32(base);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
    }
    let property = e.mem.u32(source + 0x24);
    if property != 0 {
        let geometry = e.mem.u32(base);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x8c)
    );
    let made = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b5_7f90,
            crate::shader::distant::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let texture = e.mem.u32(source + 0x18);
    if e.mem.u32(made.wrapping_add(0x80)) != texture {
        let old = e.mem.u32(made.wrapping_add(0x80));
        if old != 0 {
            release_held(e, old);
        }
        let texture = e.mem.u32(source + 0x18);
        e.mem.set_u32(made.wrapping_add(0x80), texture);
        if texture != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![texture + 4]);
        }
    }
    e.mem.set_u32(made.wrapping_add(0x7c), base);
    set_flag(e, made, 0x20, 4, super::low8(flag) != 0);
    set_flag(e, made, 0x24, 0x2000, e.mem.u8(source + 0x30) != 0);
    let geometry = e.mem.u32(base);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(geometry),
            crate::word_as(made)
        )
    );
    assign_counted(e, base + 8, made);
    let geometry = e.mem.u32(base);
    typed_call!(FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(geometry), crate::word_as(0u32), crate::word_as(0u32)); words geometry, 0u32, 0u32);
    let geometry = e.mem.u32(base);
    let data = e.mem.u32(geometry + 0xb8);
    if data == 0 || e.mem.u32(data + 0x30) == 0 {
        let floats = e
            .mem
            .u32(source + 0x14)
            .wrapping_mul(e.mem.u32(source + 0x2c));
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x2c)
        );
        let additional = if block != 0 {
            e.call(ADDITIONAL_DATA_CONSTRUCT, &args![block, floats, 1u32])
                .u32()
        } else {
            0
        };
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_2ca0,
            crate::nimain::additional_geometry_data::set_data_block_count(
                e,
                crate::word_as(additional),
                1
            )
        );
        let values = e.mem.u32(source + 0x10);
        typed_call!(crate::nimain::FAMILY, 0x00a7_2bb0, crate::nimain::additional_geometry_data::set_data_block(e, crate::word_as(additional), 0, crate::word_as(values), crate::word_as(floats.wrapping_mul(4)), crate::word_as(0u32)); words additional, 0u32, values, floats.wrapping_mul(4), 0u32);
        typed_call!(crate::nimain::FAMILY, 0x00a7_26a0, crate::nimain::additional_geometry_data::set_data_stream(e, crate::word_as(additional), 0, 0, 0, 1, crate::word_as(floats), 4, 4); words additional, 0u32, 0u32, 0u32, 1u32, floats, 4u32, 4u32);
        let geometry = e.mem.u32(base);
        let data = e.mem.u32(geometry + 0xb8);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_7260,
            crate::nimain::geometry_data::set_additional_data(
                e,
                crate::word_as(data),
                crate::word_as(additional)
            )
        );
    }
    this
}

// Typed from 00bd6570
pub fn destroy_entries(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for offset in [8u32, 4] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            release_held(e, held);
            e.mem.set_u32(base + offset, 0);
        }
    }
    let geometry = e.mem.u32(base);
    let owner = e.mem.u32(geometry + 0x18);
    if owner != 0 {
        e.vcall(owner, 0xe8, &args![geometry]);
    }
    let geometry = e.mem.u32(base);
    if geometry != 0 {
        release_held(e, geometry);
        e.mem.set_u32(base, 0);
    }
    typed_call!(FAMILY, 0x00bd_6150, clear(e, this));
    let entries = e.mem.u32(base + 0x10);
    if entries != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, entries]);
        e.mem.set_u32(base + 0x10, 0);
    }
    let words = e.mem.u32(base + 0x14);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, words]);
    e.mem.set_u32(base + 0x14, 0);
    for offset in [8u32, 4, 0] {
        let held = e.mem.u32(base + offset);
        if held != 0 {
            release_held(e, held);
        }
    }
}

// Typed from 00bd66c0
pub fn update(e: &mut Engine, this: Ptr, _unused_1: u32) -> bool {
    let base = this.addr();
    let scene = e.global::<u32>(SCENE_011F917C);
    let a_bits = x87_quiet_bits(e.mem.u32(scene + 0xec));
    let b_bits = x87_quiet_bits(e.mem.u32(scene + 0xf0));
    let mode = e.mem.u32(base + 0x74);
    let a = x87_load32(a_bits);
    let b = x87_load32(b_bits);
    let b_minus_a = x87_store32(x87_sub(b, a));
    let a_times_b = x87_store32(x87_mul(b, a));
    let first_flag = if mode == 1 || mode == 0 { 1.0f32 } else { 0.0 };
    let second_flag = if mode == 2 || mode == 0 { 1.0f32 } else { 0.0 };
    let p_bits = e.mem.u32(base + 0x68);
    let q_bits = e.mem.u32(base + 0x6c);
    let difference = x87_store32(x87_sub(x87_load32(p_bits), x87_m32(q_bits)));
    let sum = x87_store32(x87_add(x87_load32(q_bits), x87_m32(p_bits)));
    let mut parameter = 0;
    for element in [8u32, 0xc] {
        let elements = e.mem.u32(base + 0x1c);
        parameter = e.mem.u32(elements + element);
        let constant = x87_quiet_bits(e.global::<u32>(CONSTANT_012023E0));
        let p = x87_quiet_bits(e.mem.u32(base + 0x68));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(parameter),
                0,
                crate::word_as(difference),
                crate::word_as(sum),
                crate::word_as(p),
                crate::word_as(constant)
            )
        );
        let value = x87_quiet_bits(e.mem.u32(base + 0x70));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(parameter),
                1,
                crate::word_as(value),
                crate::word_as(first_flag),
                crate::word_as(second_flag),
                crate::word_as(0.0f32)
            )
        );
        let first_word = x87_quiet_bits(e.global::<u32>(CONSTANT_01070218));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(parameter),
                2,
                crate::word_as(first_word),
                crate::word_as(a_bits),
                crate::word_as(b_minus_a),
                crate::word_as(a_times_b)
            )
        );
    }
    let negated = [0x6cu32, 0x78, 0x84]
        .map(|offset| x87_store32(-x87_load32(x87_quiet_bits(e.mem.u32(scene + offset)))));
    let plain = [0x70u32, 0x7c, 0x88].map(|offset| x87_quiet_bits(e.mem.u32(scene + offset)));
    let vector = [0u32, 4, 8].map(|offset| e.global::<u32>(VECTOR_012004F0 + offset));
    let divisor = x87_quiet_bits(e.global::<u32>(DIVISOR_011F9410));
    let divisor = x87_load32(divisor);
    if divisor > 0.0 {
        let thirty = f64::from_bits(e.global::<u64>(THIRTY_0101DB88));
        let numerator = x87_load32(e.mem.u32(base + 0x78));
        let ratio = x87_store32(x87_div(numerator, x87_mul(divisor, thirty)));
        let [v0, v1, v2] = vector.map(x87_load32);
        let m1 = x87_mul(v1, x87_m32(negated[1]));
        let m2 = x87_mul(x87_load32(negated[0]), v0);
        let sum1 = x87_add(m2, m1);
        let m3 = x87_mul(v2, x87_m32(negated[2]));
        let second = x87_store32(x87_add(sum1, m3));
        let m4 = x87_mul(v1, x87_load32(plain[1]));
        let m5 = x87_mul(v0, x87_load32(plain[0]));
        let sum3 = x87_add(m5, m4);
        let m6 = x87_mul(v2, x87_load32(plain[2]));
        let first = x87_store32(x87_add(m6, sum3));
        typed_call!(
            FAMILY,
            0x00b8_a790,
            crate::shader::effect_parameters::set_pixel(
                e,
                crate::word_as(parameter),
                3,
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(ratio),
                crate::word_as(0.0f32)
            )
        );
    }
    let three = x87_quiet_bits(e.global::<u32>(THREE_01017718));
    e.set_global::<u32>(RESULT_012003C4, three);
    true
}

// Typed from 00bd6980
pub fn borrow(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let base = this.addr();
    let array = base + 0x28;
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, base + 0x8c);
        typed_call!(
            FAMILY,
            0x00ba_3840,
            crate::shader::effect_texture::borrow(e, crate::word_as(base + 0x8c), 0x25)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                2,
                crate::word_as(local)
            )
        );
        e.mem.set_u32(local, base + 0x9c);
        typed_call!(
            FAMILY,
            0x00ba_3840,
            crate::shader::effect_texture::borrow(e, crate::word_as(base + 0x9c), 0x26)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                3,
                crate::word_as(local)
            )
        );
        let flags = e.mem.u32(base + 0x5c);
        if e.mem.u8(flags + 3) != 0 {
            e.mem.set_u32(local, base + 0x7c);
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_39a0,
                crate::scene::frame::return_rendered_texture(e, crate::word_as(base + 0x7c))
            );
            e.mem.set_u32(local, 0);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                5,
                crate::word_as(local)
            )
        );
        e.mem.set_u32(local, base + 0xac);
        let texture = e.call(SHADER_MANAGER_CALL_00B54090, &args![]).u32();
        typed_call!(
            FAMILY,
            0x00ba_37f0,
            crate::shader::effect_texture::set_texture(
                e,
                crate::word_as(base + 0xac),
                crate::word_as(texture)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                4,
                crate::word_as(local)
            )
        );
    });
}

// Typed from 00bd6a30
pub fn release(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let array = base + 0x28;
    e.with_stack(4, |e, local| {
        let local = local.addr();
        let elements = e.mem.u32(base + 0x2c);
        let texture = e.mem.u32(elements + 8);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_39a0,
            crate::scene::frame::return_rendered_texture(e, crate::word_as(texture))
        );
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                2,
                crate::word_as(local)
            )
        );
        let elements = e.mem.u32(base + 0x2c);
        let texture = e.mem.u32(elements + 0xc);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_39a0,
            crate::scene::frame::return_rendered_texture(e, crate::word_as(texture))
        );
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                3,
                crate::word_as(local)
            )
        );
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                4,
                crate::word_as(local)
            )
        );
        let elements = e.mem.u32(base + 0x2c);
        if e.mem.u32(elements + 0x14) != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_39a0,
                crate::scene::frame::return_rendered_texture(e, crate::word_as(base + 0x7c))
            );
            e.mem.set_u32(local, 0);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(array),
                    5,
                    crate::word_as(local)
                )
            );
        }
    });
}

// Typed from 00bd6ab0
pub fn active(e: &mut Engine, this: Ptr) -> bool {
    let value = x87_load32(e.mem.u32(this.addr() + 0x70));
    if 0.0 < value
        && e.global::<u8>(ENABLED_012023D4) != 0
        && e.call(SHADER_MANAGER_CALL_00B54090, &args![]).u32() != 0
    {
        return true;
    }
    false
}

// Typed from 00bd6ae0
pub fn resize(e: &mut Engine, this: Ptr, size: u32) {
    let base = this.addr();
    if size == u32::from(e.mem.u16(base + 8)) {
        return;
    }
    let narrow = u16::try_from(size & 0xffff).unwrap();
    if size < u32::from(e.mem.u16(base + 0xa)) {
        let mut index = narrow;
        if index < e.mem.u16(base + 0xa) {
            loop {
                let byte = e.mem.u32(base + 4).wrapping_add(u32::from(index));
                if e.mem.u8(byte) != 0 {
                    e.mem.set_u8(byte, 0);
                    let count = e.mem.u16(base + 0xc).wrapping_add(0xffff);
                    e.mem.set_u16(base + 0xc, count);
                }
                index = index.wrapping_add(1);
                if index >= e.mem.u16(base + 0xa) {
                    break;
                }
            }
        }
        e.mem.set_u16(base + 0xa, narrow);
    }
    let old = e.mem.u32(base + 4);
    e.mem.set_u16(base + 8, narrow);
    if size == 0 {
        e.mem.set_u32(base + 4, 0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_10f0,
            crate::dispatch::object_callbacks::release(e, crate::word_as(old))
        );
        return;
    }
    let block = typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(u32::from(narrow)))
    )
    .addr();
    e.mem.set_u32(base + 4, block);
    let mut index = 0u16;
    while index < e.mem.u16(base + 0xa) {
        let byte = e.mem.u8(old.wrapping_add(u32::from(index)));
        let block = e.mem.u32(base + 4);
        e.mem.set_u8(block.wrapping_add(u32::from(index)), byte);
        index = index.wrapping_add(1);
    }
    let mut index = e.mem.u16(base + 0xa);
    while index < e.mem.u16(base + 8) {
        let block = e.mem.u32(base + 4);
        e.mem.set_u8(block.wrapping_add(u32::from(index)), 0);
        index = index.wrapping_add(1);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(old))
    );
}

// Typed from 00bd6bb0
pub fn setup(e: &mut Engine, this: Ptr, owner: Ptr, _unused_2: u32) {
    let base = this.addr();
    let array = base + 0x18;
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 4)
    );
    let first_dimension = renderer_dimension(e, 0x8c);
    let second_dimension = renderer_dimension(e, 0x90);
    let parameter = new_shader_param(e);
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(e, crate::word_as(parameter), 0, 0x18)
    );
    typed_call!(
        FAMILY,
        0x00b8_a8b0,
        crate::shader::effect_parameters::copy_range(
            e,
            crate::word_as(parameter),
            3,
            crate::word_as(DATA_011ADD48),
            0x40
        )
    );
    let inverse_second = x87_store32(x87_div(1.0, x87_load32(second_dimension)));
    let inverse_first = x87_store32(x87_div(1.0, x87_m32(first_dimension)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(parameter),
            2,
            crate::word_as(x87_quiet_bits(inverse_first)),
            crate::word_as(x87_quiet_bits(inverse_second)),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
    e.mem.set_u8(parameter + 0x55, 0);
    let textures = e.mem.u32(owner.addr() + 8);
    let texture = e.mem.u32(textures + 0x104);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(texture),
            crate::word_as(parameter),
            2
        )
    );
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, parameter);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                0,
                crate::word_as(local)
            )
        );
        typed_call!(
            FAMILY,
            0x00ba_3b10,
            crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 1)
        );
        e.mem.set_u32(local, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                1,
                crate::word_as(local)
            )
        );
        typed_call!(
            FAMILY,
            0x00ba_3b50,
            crate::shader::effects::set_two_inputs(e, crate::word_as(base), 1, 2, 3, 0, 0)
        );
        let textures = e.mem.u32(owner.addr() + 8);
        let texture = e.mem.u32(textures + 0x48);
        typed_call!(
            FAMILY,
            0x00ba_3c70,
            crate::shader::effects::set_effect_words(
                e,
                crate::word_as(base),
                1,
                crate::word_as(texture),
                0,
                2
            )
        );
        let one = 1.0f32.to_bits();
        for (index, registers, texture_offset) in [(2u32, 3u32, 0xccu32), (3, 4, 0xd0)] {
            let parameter = new_shader_param(e);
            typed_call!(
                FAMILY,
                0x00b8_ab10,
                crate::shader::effect_parameters::init_map(
                    e,
                    crate::word_as(parameter),
                    0,
                    crate::word_as(registers)
                )
            );
            let fourth = x87_quiet_bits(e.global::<u32>(CONSTANT_012023E0));
            let third = x87_quiet_bits(e.global::<u32>(CONSTANT_01013D84));
            let second = x87_quiet_bits(e.global::<u32>(CONSTANT_01013974));
            typed_call!(
                FAMILY,
                0x00b8_a790,
                crate::shader::effect_parameters::set_pixel(
                    e,
                    crate::word_as(parameter),
                    0,
                    crate::word_as(one),
                    crate::word_as(second),
                    crate::word_as(third),
                    crate::word_as(fourth)
                )
            );
            e.mem.set_u8(parameter + 0x56, 0);
            e.mem.set_u32(local, parameter);
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3aa0,
                crate::scene::frame::texture_array_set_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    crate::word_as(local)
                )
            );
            if index == 2 {
                typed_call!(
                    FAMILY,
                    0x00ba_3ba0,
                    crate::shader::effects::set_three_inputs(
                        e,
                        crate::word_as(base),
                        2,
                        1,
                        2,
                        4,
                        0,
                        1,
                        0
                    )
                );
            } else {
                typed_call!(
                    FAMILY,
                    0x00ba_3c00,
                    crate::shader::effects::set_four_inputs(
                        e,
                        crate::word_as(base),
                        3,
                        1,
                        2,
                        4,
                        5,
                        0,
                        1,
                        0,
                        0
                    )
                );
            }
            let textures = e.mem.u32(owner.addr() + 8);
            let texture = e.mem.u32(textures + texture_offset);
            typed_call!(
                FAMILY,
                0x00ba_3c70,
                crate::shader::effects::set_effect_words(
                    e,
                    crate::word_as(base),
                    crate::word_as(index),
                    crate::word_as(texture),
                    crate::word_as(parameter),
                    0
                )
            );
        }
    });
}

// Typed from 00bd6ec0
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BC3F0);
    e.mem.set_u16(base + 0x60, 0);
    e.mem.set_u16(base + 0x64, 0);
    e.mem.set_u32(base + 0x5c, 0);
    e.mem.set_u16(base + 0x66, 1);
    e.mem.set_u16(base + 0x62, 0);
    e.mem.set_u32(base + 0x58, ARRAY_VTABLE_010B9D24);
    this
}

// Typed from 00bd6f30
pub fn destroy_base(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let block = e.mem.u32(base + 0x5c);
    e.mem.set_u32(base + 0x58, ARRAY_VTABLE_010B9D24);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(block))
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00bd6fc0
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010BC410);
    e.with_stack(4, |e, local| {
        let local = local.addr();
        for index in [2u32, 1, 0, 0, 3] {
            let elements = e.mem.u32(base + 0x1c);
            if e.mem.u32(elements + 4 * index) != 0 {
                let parameter = e.mem.u32(elements + 4 * index);
                if parameter != 0 {
                    e.vcall(parameter, 0, &args![1u32]);
                }
                e.mem.set_u32(local, 0);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00ba_3aa0,
                    crate::scene::frame::texture_array_set_at(
                        e,
                        crate::word_as(base + 0x18),
                        crate::word_as(index),
                        crate::word_as(local)
                    )
                );
            }
        }
    });
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0x8c),
            0x10,
            crate::word_as(3u32),
            crate::word_as(TEXTURE_DESTRUCT_00BA3A00)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + 0x7c))
    );
    typed_call!(FAMILY, 0x00bd_6f30, destroy_base(e, this));
}

// Typed from 00bd7120
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00bd_6ec0,
        crate::shader::bounded_effect::construct_base(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010BC410);
    for offset in [0x7cu32, 0x7d, 0x7e] {
        e.mem.set_u8(base + offset, 0);
    }
    for offset in [0x80u32, 0x84, 0x88] {
        e.mem.set_u32(base + offset, 0);
    }
    e.call(
        VECTOR_CONSTRUCT_00EC782F,
        &args![
            base + 0x8c,
            0x10u32,
            3u32,
            TEXTURE_CONSTRUCT_004EBB70,
            TEXTURE_DESTRUCT_00BA3A00
        ],
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 6)
    );
    for offset in [0x68u32, 0x6c, 0x70, 0x74] {
        e.mem.set_u32(base + offset, 0);
    }
    typed_call!(
        FAMILY,
        0x00bd_6ae0,
        crate::shader::bounded_effect::resize(e, crate::word_as(base + 0x58), 4)
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x00b8_bc20,
        crate::game_update::image_space::effect_passes_on(e, crate::word_as(base))
    );
    this
}
