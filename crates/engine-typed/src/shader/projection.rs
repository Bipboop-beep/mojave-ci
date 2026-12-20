//! BSShader: projection.
use super::FAMILY;
use engine_core::prelude::*;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

const TEXTURE_CONSTRUCT_004EBB70: u32 = 0x004e_bb70;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const VTABLE_010ADC48: u32 = 0x010a_dc48;

const VTABLE_010ADC68: u32 = 0x010a_dc68;

const HALF_01016248: u32 = 0x0101_6248;

const CONSTANT_01013974: u32 = 0x0101_3974;

const CONSTANT_012023E0: u32 = 0x0120_23e0;

const CONSTANT_0101786C: u32 = 0x0101_786c;

const ONE_BITS: u32 = 0x3f80_0000;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const CLEARED_011F963C: u32 = 0x011f_963c;

const CLEARED_011F9640: u32 = 0x011f_9640;

const ENABLED_011F968C: u32 = 0x011f_968c;

const EFFECT_INDEX_011F9698: u32 = 0x011f_9698;

const CONSTANT_0101E2BC: u32 = 0x0101_e2bc;

const CONSTANT_01013D84: u32 = 0x0101_3d84;

const CACHED_GEOMETRY_00B587C0: u32 = 0x00b5_87c0;

const GRID_SIZE_011F9654: u32 = 0x011f_9654;

const RENDERER_011F9644: u32 = 0x011f_9644;

const VIEW_011F9684: u32 = 0x011f_9684;

const MINUS_ONE_01012054: u32 = 0x0101_2054;

const HALF_DOUBLE_01011588: u32 = 0x0101_1588;

const SCALE_01017870: u32 = 0x0101_7870;

const CAMERA_011F917C: u32 = 0x011f_917c;

const MANAGER_TEXTURE_00B54090: u32 = 0x00b5_4090;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

fn first_position(e: &Engine, map: u32) -> u32 {
    let size = e.mem.u32(map + 4);
    let buckets = e.mem.u32(map + 8);
    for index in 0..size {
        let head = e.mem.u32(buckets.wrapping_add(4 * index));
        if head != 0 {
            return head;
        }
    }
    0
}

fn set_at(e: &mut Engine, array: u32, index: u32, value: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), value);
        typed_call!(
            crate::scene::FAMILY,
            0x00ba_3aa0,
            crate::scene::frame::texture_array_set_at(
                e,
                crate::word_as(array),
                crate::word_as(index),
                crate::word_as(local.addr())
            )
        );
    });
}

fn delete_param(e: &mut Engine, this: u32, index: u32) {
    let element = e.mem.u32(this + 0x1c) + 4 * index;
    if e.mem.u32(element) != 0 {
        let param = e.mem.u32(element);
        if param != 0 {
            e.vcall(param, 0, &args![1u32]);
        }
        set_at(e, this + 0x18, index, 0);
    }
}

fn active_when_positive(e: &Engine, value: f32) -> u32 {
    u32::from(0.0 < value && e.global::<u8>(ENABLED_011F968C) != 0)
}

fn new_param(e: &mut Engine, map: u32) -> u32 {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x88u32])
        .u32();
    let param = if block != 0 {
        typed_call!(
            FAMILY,
            0x00b8_a9e0,
            crate::shader::effect_parameters::construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00b8_ab10,
        crate::shader::effect_parameters::init_map(
            e,
            crate::word_as(param),
            0,
            crate::word_as(map)
        )
    );
    param
}

fn indexed_effect(e: &Engine, manager: u32) -> u32 {
    let index = e.global::<u32>(EFFECT_INDEX_011F9698);
    let list = e.mem.u32(manager + 8);
    e.mem
        .u32(list.wrapping_add(index.wrapping_mul(4)).wrapping_add(0xd8))
}

fn set_constant_from(e: &mut Engine, param: u32, index: u32, object: u32, offsets: [u32; 4]) {
    let words = offsets.map(|offset| x87_quiet_bits(e.mem.u32(object + offset)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            crate::word_as(index),
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3])
        )
    );
}
// Typed from 00b595b0
pub fn destroy_entries(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    super::bs_shader::clear_pointer(e, base + 0x18);
    typed_call!(
        FAMILY,
        0x00b5_8530,
        crate::shader::distant::clear(e, crate::word_as(base + 0x1c))
    );
    let mut node = e.mem.u32(base + 0xc);
    while node != 0 {
        let item = e.mem.u32(node + 8);
        node = e.mem.u32(node);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x00bd_6570,
                crate::shader::bounded_effect::destroy_entries(e, crate::word_as(item))
            );
            e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, item]);
        }
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0xc))
    );
    typed_call!(
        FAMILY,
        0x00b5_8530,
        crate::shader::distant::clear(e, crate::word_as(base + 0x1c))
    );
    let pointer = e.mem.u32(base + 0x18);
    if pointer != 0 {
        super::bs_shader::release_reference(e, pointer);
    }
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, crate::word_as(base + 0xc))
    );
}

// Typed from 00b596a0
pub fn insert(e: &mut Engine, key: Ptr, position: u32, out: Ptr, _unused_3: u32) -> u32 {
    let grid = e.global::<u32>(GRID_SIZE_011F9654);
    let size = grid.cast_signed();
    let cell = if size > 1 {
        let half = size / 2;
        let high = position.cast_signed() >> 16;
        let low = position.cast_signed() << 16 >> 16;
        let high_cell =
            (position >> 16).wrapping_add(half.wrapping_sub(high % size).cast_unsigned());
        let low_cell = half
            .wrapping_sub(low % size)
            .wrapping_add(position.cast_signed())
            .cast_unsigned();
        (low_cell & 0xffff) | ((high_cell & 0xffff) << 16)
    } else {
        grid
    };
    let out = out.addr();
    e.mem.set_u32(out, 0);
    let geometry = e.call(CACHED_GEOMETRY_00B587C0, &args![key]).u32();
    if geometry == 0 {
        return 0;
    }
    let map_key = e.mem.u32(key.addr() + 8);
    let value = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
        let found = typed_call!(crate::animation::FAMILY, 0x00a5_3c30, crate::animation::sequence_map::pointer_map_get_at(e, crate::word_as(map), crate::word_as(map_key), crate::word_as(slot)); registers map, map_key, slot).u8() != 0;
        if found {
            return e.mem.u32(slot.addr());
        }
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x28u32])
            .u32();
        if block != 0 {
            for offset in [8u32, 4, 0, 0x14, 0xc, 0x10, 0x18, 0x24, 0x1c, 0x20] {
                e.mem.set_u32(block + offset, 0);
            }
        }
        typed_call!(crate::dispatch::FAMILY, 0x00a5_f860, crate::dispatch::methods::interlocked_decrement_initialize(e, crate::word_as(block.wrapping_add(0x18)), crate::word_as(geometry)));
        for offset in [0u32, 4, 8] {
            let word = e.mem.u32(key.addr() + offset);
            e.mem.set_u32(block.wrapping_add(offset), word);
        }
        let map_key = e.mem.u32(key.addr() + 8);
        let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
        typed_call!(crate::dispatch::FAMILY, 0x00b5_7ea0, crate::dispatch::object_callbacks::set_at_initialize_slot(e, crate::word_as(map), crate::word_as(map_key), crate::word_as(block)));
        block
    });
    let list = value.wrapping_add(0xc);
    let mut current = e.mem.u32(out);
    if current == 0 {
        let mut node = e.mem.u32(list);
        while node != 0 {
            let item = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            if e.mem.u16(item + 0xe) != e.mem.u16(item + 0xc) && cell == e.mem.u32(item + 0x24) {
                e.mem.set_u32(out, item);
                break;
            }
            if e.mem.u32(out) != 0 {
                break;
            }
        }
        current = e.mem.u32(out);
    }
    if current == 0 || e.mem.u16(current + 0xc) == e.mem.u16(current + 0xe) {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x28u32])
            .u32();
        let batch = if block != 0 {
            typed_call!(
                FAMILY,
                0x00bd_6190,
                crate::shader::bounded_effect::construct_entries(
                    e,
                    crate::word_as(block),
                    crate::word_as(geometry),
                    crate::word_as(cell),
                    0
                )
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(out, batch);
        let made: u32 = e.global(CLEARED_011F963C);
        e.set_global(CLEARED_011F963C, made.wrapping_add(1));
        let batch = e.mem.u32(out);
        typed_call!(
            FAMILY,
            0x00bd_5dd0,
            crate::shader::bounded_effect::set_center(
                e,
                crate::word_as(batch),
                crate::word_as(key)
            )
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_8570,
            crate::scene_node::pointer_list::add_tail(e, crate::word_as(list), crate::word_as(out))
        );
        let renderer = e.global::<u32>(RENDERER_011F9644);
        let first = e.mem.u32(e.mem.u32(out));
        e.vcall(renderer, 0xdc, &args![first, 1u32]);
    }
    let batch = e.mem.u32(out);
    u32::from(e.mem.u16(batch + 0xc)).wrapping_sub(u32::from(e.mem.u16(batch + 0xe)))
}

// Typed from 00b59890
pub fn clear(e: &mut Engine) {
    let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
    let first = first_position(e, map);
    e.with_stack(0xc, |e, locals| {
        let value_slot = locals.addr();
        let position_slot = value_slot + 4;
        let key_slot = value_slot + 8;
        e.mem.set_u32(position_slot, first);
        e.mem.set_u32(value_slot, 0);
        let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
        if e.mem.u32(map + 0xc) != 0 && first != 0 {
            loop {
                let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
                typed_call!(
                    crate::misc_arrays::FAMILY,
                    0x00b5_7f20,
                    crate::misc_arrays::arrays::next_word(
                        e,
                        crate::word_as(map),
                        crate::word_as(position_slot),
                        crate::word_as(key_slot),
                        crate::word_as(value_slot)
                    )
                );
                let value = e.mem.u32(value_slot);
                if value != 0 {
                    typed_call!(
                        FAMILY,
                        0x00b5_95b0,
                        crate::shader::projection::destroy_entries(e, crate::word_as(value))
                    );
                    e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, value]);
                }
                if e.mem.u32(position_slot) == 0 {
                    break;
                }
            }
        }
    });
    let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
            e,
            crate::word_as(map)
        )
    );
    e.set_global(CLEARED_011F963C, 0u32);
    e.set_global(CLEARED_011F9640, 0u32);
}

// Typed from 00b59940
pub fn update_entries(e: &mut Engine) {
    typed_call!(FAMILY, 0x00b5_9890, clear(e));
    let map = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
    let first = first_position(e, map);
    let mut value = 0u32;
    e.with_stack(0xc, |e, locals| {
        let value_slot = locals.addr();
        let position_slot = value_slot + 4;
        let key_slot = value_slot + 8;
        e.mem.set_u32(position_slot, first);
        e.mem.set_u32(value_slot, 0);
        let map = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
        if e.mem.u32(map + 0xc) == 0 {
            return;
        }
        if first != 0 {
            loop {
                let map = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
                typed_call!(
                    FAMILY,
                    0x00e6_e630,
                    crate::shader::d3d_renderer_misc::pointer_map_get_next_ref(
                        e,
                        crate::word_as(map),
                        crate::word_as(position_slot),
                        crate::word_as(key_slot),
                        crate::word_as(value_slot)
                    )
                );
                value = e.mem.u32(value_slot);
                if value != 0 {
                    super::bs_shader::clear_pointer(e, value + 8);
                    let block = e.mem.u32(value + 0x10);
                    e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, block]);
                    e.mem.set_u32(value + 0x10, 0);
                    for offset in [0x18u32, 0x20, 0x1c, 0x24] {
                        super::bs_shader::clear_pointer(e, value + offset);
                    }
                }
                if e.mem.u32(position_slot) == 0 {
                    break;
                }
            }
        }
        let map = typed_call!(FAMILY, 0x00b5_8670, crate::shader::distant::shared_map(e));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00b6_01a0,
            crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(
                e,
                crate::word_as(map)
            )
        );
    });
    if value != 0 {
        super::bs_shader::release_reference(e, value);
    }
}

// Typed from 00b59ae0
pub fn append(
    e: &mut Engine,
    position: u32,
    item: u32,
    object: u32,
    key: Ptr,
    points: u32,
    values: u32,
    count: u32,
) {
    let added: u32 = e.global(CLEARED_011F9640);
    e.set_global(CLEARED_011F9640, added.wrapping_add(count & 0xffff));
    let mut left = count;
    let mut index = 0u32;
    while left & 0xffff != 0 {
        let (room, batch) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), 0);
            let room = typed_call!(FAMILY, 0x00b5_96a0, insert(e, key, position, slot, object));
            (room & 0xffff, e.mem.u32(slot.addr()))
        });
        if batch == 0 {
            return;
        }
        if room.cast_signed() > 0 {
            let mut done = 0u32;
            let mut point = points.wrapping_add(index.wrapping_mul(12)).wrapping_add(8);
            while left & 0xffff != 0 {
                let words = [
                    x87_quiet_bits(e.mem.u32(point.wrapping_sub(8))),
                    x87_quiet_bits(e.mem.u32(point.wrapping_sub(4))),
                    x87_quiet_bits(e.mem.u32(point)),
                    x87_quiet_bits(e.mem.u32(values.wrapping_add(index.wrapping_mul(4)))),
                ];
                e.with_stack(0x10, |e, local| {
                    for (i, word) in words.iter().enumerate() {
                        e.mem
                            .set_u32(local.addr() + 4 * u32::try_from(i).unwrap(), *word);
                    }
                    typed_call!(
                        FAMILY,
                        0x00bd_5d70,
                        crate::shader::bounded_effect::append(
                            e,
                            crate::word_as(batch),
                            crate::word_as(local),
                            crate::word_as(item)
                        )
                    );
                });
                done += 1;
                left = left.wrapping_add(0xffff);
                index = index.wrapping_add(1);
                point = point.wrapping_add(12);
                if done.cast_signed() >= room.cast_signed() {
                    break;
                }
            }
        }
        typed_call!(
            FAMILY,
            0x00bd_5e40,
            crate::shader::bounded_effect::update_bound(e, crate::word_as(batch))
        );
    }
    e.vcall(object, 0xbc, &args![]);
    let map_key = e.mem.u32(key.addr() + 8);
    let value = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), 0);
        let map = typed_call!(FAMILY, 0x00b5_85c0, crate::shader::distant::group_map(e));
        typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(map_key),
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot.addr())
    });
    let list = value.wrapping_add(0x1c);
    let mut node = e.mem.u32(list);
    while node != 0 {
        if item == e.mem.u32(node + 8) {
            return;
        }
        node = e.mem.u32(node);
    }
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), item);
        typed_call!(
            FAMILY,
            0x00b5_84e0,
            crate::shader::distant::append(e, crate::word_as(list), crate::word_as(word))
        );
    });
}

// Typed from 00b59c20
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010ADC48);
    delete_param(e, base, 0);
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00b59cb0
pub fn update(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let param = e.mem.u32(e.mem.u32(base + 0x1c));
    let float = |e: &Engine, offset: u32| x87_quiet_bits(e.mem.u32(base + offset));
    let first = [
        float(e, 0x58),
        float(e, 0x5c),
        float(e, 0x60),
        float(e, 0x64),
    ];
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(first[0]),
            crate::word_as(first[1]),
            crate::word_as(first[2]),
            crate::word_as(first[3])
        )
    );
    let second = [float(e, 0x6c), float(e, 0x70), float(e, 0x68)];
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            1,
            crate::word_as(second[0]),
            crate::word_as(second[1]),
            crate::word_as(second[2]),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 00b59d10
pub fn active(e: &mut Engine, this: Ptr) -> u32 {
    let value = e.mem.f32(this.addr() + 0x58);
    active_when_positive(e, value)
}

// Typed from 00b59d30
pub fn project(e: &mut Engine, point: Ptr, out: Ptr, scale: Ptr) {
    let p = point.addr();
    let x_bits = e.mem.u32(p);
    let y_bits = e.mem.u32(p + 4);
    let z_bits = e.mem.u32(p + 8);
    let view = e.global::<u32>(VIEW_011F9684);
    let a_bits = e.mem.u32(view + 0x100);
    let b_bits = e.mem.u32(view + 0x104);
    let c_bits = e.mem.u32(view + 0x108);
    let d_bits = e.mem.u32(view + 0x10c);
    let m: Vec<u32> = e.with_stack(0x40, |e, local| {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, crate::word_as(local), crate::word_as(view + 0x9c), 0x40)
        );
        (0..16).map(|i| e.mem.u32(local.addr() + 4 * i)).collect()
    });
    let ld = x87_load32;
    let y = ld(y_bits);
    let m13y = x87_mul(ld(m[13]), y);
    let x = ld(x_bits);
    let m12x = x87_mul(ld(m[12]), x);
    let depth_xy = x87_add(m12x, m13y);
    let z = ld(z_bits);
    let m14z = x87_mul(ld(m[14]), z);
    let depth = x87_add(x87_add(depth_xy, m14z), ld(m[15]));
    let depth_bits = x87_store32(depth);
    let below = ld(depth_bits) < 0.0;
    let abs_bits = x87_store32(ld(depth_bits).abs());
    let inverse_bits = x87_store32(x87_div(1.0, ld(abs_bits)));
    let inverse = ld(inverse_bits);
    let row0_xy = x87_add(x87_mul(ld(m[1]), y), x87_mul(ld(m[0]), x));
    let row0 = x87_add(x87_add(x87_mul(ld(m[2]), z), row0_xy), x87_m32(m[3]));
    let row0_bits = x87_store32(row0);
    let s_bits = x87_store32(x87_mul(ld(row0_bits), inverse));
    let m5y = x87_mul(y, ld(m[5]));
    let m4x = x87_mul(x, ld(m[4]));
    let row1_xy = x87_add(m4x, m5y);
    let row1 = x87_add(x87_add(x87_mul(ld(m[6]), z), row1_xy), x87_m32(m[7]));
    let row1_bits = x87_store32(row1);
    let t_bits = x87_store32(x87_mul(inverse, ld(row1_bits)));
    let minus_one = ld(e.global::<u32>(MINUS_ONE_01012054));
    let s = ld(s_bits);
    let t = ld(t_bits);
    let half = x87_load64(e.global::<u64>(HALF_DOUBLE_01011588));
    let inside = s >= minus_one && 1.0 >= s && minus_one <= t && 1.0 >= t;
    if inside || !below {
        let z2_bits = x87_store32(x87_add(z, ld(e.mem.u32(p + 0xc))));
        let z2 = ld(z2_bits);
        let depth2 = x87_add(x87_mul(ld(m[14]), z2), depth_xy);
        let depth2_bits = x87_store32(x87_add(depth2, x87_m32(m[15])));
        let q_bits = x87_store32(x87_sub(1.0, t));
        let row0_2 = x87_add(row0_xy, x87_mul(ld(m[2]), z2));
        let row0_2_bits = x87_store32(x87_add(row0_2, ld(m[3])));
        let depth2 = ld(depth2_bits);
        let s2_bits = x87_store32(x87_div(ld(row0_2_bits), depth2));
        let row1_2 = x87_add(row1_xy, x87_mul(z2, ld(m[6])));
        let row1_2_bits = x87_store32(x87_add(row1_2, ld(m[7])));
        let t2_bits = x87_store32(x87_div(ld(row1_2_bits), depth2));
        let q2_bits = x87_store32(x87_sub(1.0, ld(t2_bits)));
        let ds_bits = x87_store32(x87_sub(s, x87_m32(s2_bits)));
        let dq_bits = x87_store32(x87_sub(ld(q_bits), x87_m32(q2_bits)));
        let dq = ld(dq_bits);
        let ds = ld(ds_bits);
        let sum_bits = x87_store32(x87_add(x87_mul(dq, dq), x87_mul(ds, ds)));
        let root = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, ld(sum_bits))
        );
        let root_bits = x87_store32(root);
        let scaled_bits = x87_store32(x87_mul(ld(root_bits), half));
        let scaled = ld(scaled_bits);
        e.mem.set_u32(scale.addr(), x87_store32(scaled));
        let limit = ld(e.global::<u32>(HALF_01016248));
        if limit < scaled {
            e.mem.set_u32(scale.addr(), x87_store32(limit));
        }
    } else {
        let fallback = ld(e.global::<u32>(SCALE_01017870));
        e.mem.set_u32(scale.addr(), x87_store32(fallback));
    }
    let a = ld(a_bits);
    let b = ld(b_bits);
    let x1_bits = x87_store32(x87_mul(s, x87_mul(x87_sub(b, a), half)));
    let u = x87_add(ld(x1_bits), x87_mul(x87_add(b, a), half));
    let mut u_bits = x87_store32(u);
    let c = ld(c_bits);
    let d = ld(d_bits);
    let y1_bits = x87_store32(x87_mul(t, x87_mul(x87_sub(c, d), half)));
    let v = x87_add(x87_mul(half, x87_add(c, d)), ld(y1_bits));
    let v_bits = x87_store32(v);
    let mut q_bits = x87_store32(x87_sub(1.0, x87_m32(v_bits)));
    let u = ld(u_bits);
    let clamped_u = if u > 1.0 {
        u_bits = x87_store32(1.0);
        1.0
    } else if 0.0 > u {
        u_bits = x87_store32(0.0);
        0.0
    } else {
        u
    };
    let q = ld(q_bits);
    if q > 1.0 {
        q_bits = x87_store32(1.0);
    } else if q < 0.0 {
        q_bits = x87_store32(0.0);
    }
    let first = if below {
        if clamped_u <= 0.0 {
            x87_store32(0.0)
        } else if clamped_u > 0.0 {
            x87_store32(1.0)
        } else {
            u_bits
        }
    } else {
        u_bits
    };
    e.mem.set_u32(out.addr(), first);
    e.mem.set_u32(out.addr() + 4, q_bits);
}

// Typed from 00b5a110
pub fn destroy_pair(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE_010ADC68);
    let element = e.mem.u32(base + 0x2c) + 8;
    if e.mem.u32(element) != 0 {
        let texture = e.mem.u32(element);
        if texture != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00ba_3a00,
                crate::scene::frame::image_space_texture_destruct(e, crate::word_as(texture))
            );
            e.call(MEMORY_DEALLOCATE_00AA4060, &args![MEMORY_MANAGER, texture]);
        }
        set_at(e, base + 0x28, 2, 0);
    }
    delete_param(e, base, 1);
    delete_param(e, base, 0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(base + 0xb4),
            0x10,
            crate::word_as(2u32),
            crate::word_as(TEXTURE_DESTRUCT_00BA3A00)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_3a00,
        crate::scene::frame::image_space_texture_destruct(e, crate::word_as(base + 0xa4))
    );
    typed_call!(
        FAMILY,
        0x00ba_3d30,
        crate::shader::effect_base::destroy(e, crate::word_as(base))
    );
}

// Typed from 00b5a220
pub fn update_pair(e: &mut Engine, this: Ptr, _unused_0: u32) -> bool {
    let base = this.addr();
    let second = e.mem.u32(e.mem.u32(base + 0x1c) + 4);
    let camera = e.global::<u32>(CAMERA_011F917C);
    let near_bits = x87_quiet_bits(e.mem.u32(camera + 0xec));
    let far_bits = x87_quiet_bits(e.mem.u32(camera + 0xf0));
    let near = x87_load32(near_bits);
    let far = x87_load32(far_bits);
    e.mem.set_u32(base + 0x60, x87_store32(near));
    e.mem.set_u32(base + 0x64, x87_store32(x87_sub(far, near)));
    e.mem.set_u32(base + 0x68, x87_store32(x87_mul(near, far)));
    set_constant_from(e, second, 0, base, [0x7c, 0x80, 0x84, 0x88]);
    set_constant_from(e, second, 1, base, [0x6c, 0x70, 0x74, 0x78]);
    set_constant_from(e, second, 2, base, [0x5c, 0x60, 0x64, 0x68]);
    let first = e.mem.u32(e.mem.u32(base + 0x1c));
    let words = [0x8cu32, 0x90, 0x94].map(|offset| x87_quiet_bits(e.mem.u32(base + offset)));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(first),
            0,
            crate::word_as(words[0]),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(0u32)
        )
    );
    let half = x87_quiet_bits(e.global::<u32>(HALF_01016248));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(first),
            1,
            crate::word_as(half),
            crate::word_as(half),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    true
}

// Typed from 00b5a340
pub fn borrow(e: &mut Engine, this: Ptr, _unused_0: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3840,
        crate::shader::effect_texture::borrow(e, crate::word_as(base + 0xb4), 0x28)
    );
    set_at(e, base + 0x28, 2, base + 0xb4);
    let texture = e.call(MANAGER_TEXTURE_00B54090, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00ba_37f0,
        crate::shader::effect_texture::set_texture(
            e,
            crate::word_as(base + 0xc4),
            crate::word_as(texture)
        )
    );
    set_at(e, base + 0x28, 3, base + 0xc4);
}

// Typed from 00b5a3a0
pub fn give_back(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let texture = e.mem.u32(e.mem.u32(base + 0x2c) + 8);
    typed_call!(
        crate::scene::FAMILY,
        0x00ba_39a0,
        crate::scene::frame::return_rendered_texture(e, crate::word_as(texture))
    );
    set_at(e, base + 0x28, 2, 0);
    set_at(e, base + 0x28, 3, 0);
}

// Typed from 00b5a3f0
pub fn active_pair(e: &mut Engine, this: Ptr) -> u32 {
    let value = e.mem.f32(this.addr() + 0x6c);
    active_when_positive(e, value)
}

// Typed from 00b5a410
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010ADC48);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 2)
    );
    let half = x87_quiet_bits(e.global::<u32>(HALF_01016248));
    e.mem.set_u32(base + 0x6c, half);
    e.mem.set_u32(base + 0x70, half);
    this
}

// Typed from 00b5a4a0
pub fn setup(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 1)
    );
    let param = new_param(e, 2);
    let scale = x87_quiet_bits(e.global::<u32>(CONSTANT_0101E2BC));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(param),
            0,
            crate::word_as(scale),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let effect = indexed_effect(e, manager);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(effect),
            crate::word_as(param),
            0
        )
    );
    set_at(e, base + 0x18, 0, param);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 0)
    );
}

// Typed from 00b5a590
pub fn construct_pair(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_4080,
        crate::shader::effect_passes::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, VTABLE_010ADC68);
    for offset in (0x5cu32..=0x98).step_by(4) {
        e.mem.set_u32(base + offset, 0);
    }
    for offset in [0xa4u32, 0xa5, 0xa6] {
        e.mem.set_u8(base + offset, 0);
    }
    for offset in [0xa8u32, 0xac, 0xb0] {
        e.mem.set_u32(base + offset, 0);
    }
    e.call(
        VECTOR_CONSTRUCT_00EC782F,
        &args![
            base + 0xb4,
            0x10u32,
            2u32,
            TEXTURE_CONSTRUCT_004EBB70,
            TEXTURE_DESTRUCT_00BA3A00
        ],
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(e, crate::word_as(base + 0x28), 4)
    );
    let thousand = x87_quiet_bits(e.global::<u32>(CONSTANT_01013974));
    let copied = x87_quiet_bits(e.global::<u32>(CONSTANT_012023E0));
    let six_hundred = x87_quiet_bits(e.global::<u32>(CONSTANT_0101786C));
    e.mem.set_u32(base + 0x7c, ONE_BITS);
    e.mem.set_u32(base + 0x80, thousand);
    e.mem.set_u32(base + 0x84, 0);
    e.mem.set_u32(base + 0x6c, 0);
    e.mem.set_u32(base + 0x88, copied);
    e.mem.set_u32(base + 0x9c, six_hundred);
    e.mem.set_u32(base + 0x70, ONE_BITS);
    e.mem.set_u32(base + 0x74, ONE_BITS);
    e.mem.set_u32(base + 0x78, 0);
    e.mem.set_u32(base + 0x58, 0);
    this
}

// Typed from 00b5a720
pub fn setup_pair(e: &mut Engine, this: Ptr, manager: u32, _unused_1: u32) {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00ba_3f90,
        crate::shader::effect_passes::resize(e, crate::word_as(base), 2)
    );
    let first = new_param(e, 2);
    let scale = x87_quiet_bits(e.global::<u32>(CONSTANT_0101E2BC));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(first),
            0,
            crate::word_as(scale),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let effect = indexed_effect(e, manager);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            0,
            crate::word_as(effect),
            crate::word_as(first),
            2
        )
    );
    set_at(e, base + 0x18, 0, first);
    typed_call!(
        FAMILY,
        0x00ba_3b10,
        crate::shader::effects::set_one_input(e, crate::word_as(base), 0, 1, 1)
    );
    let second = new_param(e, 3);
    let last = x87_quiet_bits(e.global::<u32>(CONSTANT_012023E0));
    let middle = x87_quiet_bits(e.global::<u32>(CONSTANT_01013D84));
    let thousand = x87_quiet_bits(e.global::<u32>(CONSTANT_01013974));
    typed_call!(
        FAMILY,
        0x00b8_a790,
        crate::shader::effect_parameters::set_pixel(
            e,
            crate::word_as(second),
            0,
            crate::word_as(ONE_BITS),
            crate::word_as(thousand),
            crate::word_as(middle),
            crate::word_as(last)
        )
    );
    e.mem.set_u8(second + 0x56, 0);
    set_at(e, base + 0x18, 1, second);
    typed_call!(
        FAMILY,
        0x00ba_3ba0,
        crate::shader::effects::set_three_inputs(e, crate::word_as(base), 1, 1, 2, 3, 0, 1, 0)
    );
    let effect = e.mem.u32(e.mem.u32(manager + 8) + 0xcc);
    typed_call!(
        FAMILY,
        0x00ba_3c70,
        crate::shader::effects::set_effect_words(
            e,
            crate::word_as(base),
            1,
            crate::word_as(effect),
            crate::word_as(second),
            0
        )
    );
}

// Typed from 00b5a8c0
pub fn unused(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
) {
}
