//! BSShader: cube entries.
use super::FAMILY;
use engine_core::prelude::*;

const SLOT_COUNT: u32 = 0x011b_f558;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const ENTRIES_IN_USE: u32 = 0x011f_9ef8;

const EMPTY_ENTRY_Z: u32 = 0x0104_eb20;

const BOUND_START: u32 = 0x010b_c3ec;

const HALF: u32 = 0x0101_1588;

const GEOMETRY_RTTI: u32 = 0x0120_24c0;

const LOOKUP_ARGUMENT: u32 = 0x0120_24b8;

const RENDERER_LEVEL: u32 = 0x011f_91c0;

const RENDERER_FLAG: u32 = 0x011f_941e;
pub(super) fn release(e: &mut Engine, object: u32) {
    if object != 0 {
        super::bs_shader::release_reference(e, object);
    }
}

fn assign(e: &mut Engine, slot: u32, object: u32, check_null: bool) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    release(e, old);
    e.mem.set_u32(slot, object);
    if !check_null || object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

fn release_and_clear(e: &mut Engine, slot: u32) {
    let old = e.mem.u32(slot);
    if old != 0 {
        release(e, old);
        e.mem.set_u32(slot, 0);
    }
}

fn new_object(e: &mut Engine, size: u32, construct: impl FnOnce(&mut Engine, u32) -> u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(size))
    );
    if block == 0 {
        return 0;
    }
    construct(e, block)
}

pub(super) fn new_geometry(e: &mut Engine, data: u32, strips: bool) -> u32 {
    new_object(e, 0xd8, |e, block| {
        let geometry = if strips {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c1_a480,
                crate::dispatch::lifecycle::ni_tri_strips_ov2(e, Ptr::new(block), Ptr::new(data))
            )
        } else {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c1_a660,
                crate::dispatch::lifecycle::tall_grass_tri_shape_construct(
                    e,
                    Ptr::new(block),
                    data
                )
            )
        };
        geometry.addr()
    })
}

fn set_property_bit(e: &mut Engine, object: u32, bit: u32, on: bool) {
    let flags = e.mem.u32(object + 0x24);
    if (flags & bit != 0) != on {
        e.mem.set_u32(object + 0x38, 0);
    }
    let flags = e.mem.u32(object + 0x24);
    e.mem
        .set_u32(object + 0x24, if on { flags | bit } else { flags & !bit });
}
// Typed from 00bd84b0
pub fn click(e: &mut Engine, this: Ptr, word: u32) {
    let base = this.addr();
    match e.mem.u32(base + 0x114) {
        0 => {
            typed_call!(
                FAMILY,
                0x00bd_77c0,
                crate::shader::cube_camera::render_faces(e, crate::word_as(this))
            );
        }
        3 => {
            typed_call!(
                FAMILY,
                0x00bd_7bb0,
                crate::shader::cube_camera::render_selected(
                    e,
                    crate::word_as(this),
                    crate::word_as(word)
                )
            );
        }
        _ => {}
    }
    release_and_clear(e, base + 0x130);
    for index in 0..6u32 {
        release_and_clear(e, base + 0x118 + 4 * index);
    }
}

// Typed from 00bd8550
pub fn append(e: &mut Engine, this: Ptr, entry: u32, word: u32) -> u32 {
    let count = e.mem.u16(this.addr() + 0x12);
    if count == e.mem.u16(this.addr() + 0x10) || entry == 0 {
        return u32::from(count) & 0xff00;
    }
    let slot = (u32::from(count) << 4).wrapping_add(e.mem.u32(this.addr() + 0x14));
    for i in 0..4 {
        let value = e.mem.u32(entry + 4 * i);
        e.mem.set_u32(slot + 4 * i, value);
    }
    let count = e.mem.u16(this.addr() + 0x12);
    let words = e.mem.u32(this.addr() + 0x18);
    e.mem
        .set_u32(words.wrapping_add(u32::from(count) * 4), word);
    e.mem.set_u16(this.addr() + 0x12, count.wrapping_add(1));
    1
}

// Typed from 00bd85b0
pub fn remove(e: &mut Engine, this: Ptr, index: u32) -> u16 {
    let base = this.addr();
    let count = e.mem.u16(base + 0x12);
    let index = u16::try_from(index & 0xffff).unwrap();
    if index < count {
        let index = u32::from(index);
        if index != u32::from(count) - 1 {
            let entries = e.mem.u32(base + 0x14);
            let last = (u32::from(count) << 4)
                .wrapping_add(entries)
                .wrapping_sub(0x10);
            let slot = (index << 4).wrapping_add(entries);
            for i in 0..4 {
                let value = e.mem.u32(last + 4 * i);
                e.mem.set_u32(slot + 4 * i, value);
            }
            let count = u32::from(e.mem.u16(base + 0x12));
            let words = e.mem.u32(base + 0x18);
            let value = e.mem.u32(words.wrapping_add(count * 4).wrapping_sub(4));
            e.mem.set_u32(words.wrapping_add(index * 4), value);
        }

        let z = x87_quiet_bits(e.mem.u32(EMPTY_ENTRY_Z));
        for (offset, value) in [(0x10u32, 0u32), (0xc, 0), (8, z), (4, 0)] {
            let count = u32::from(e.mem.u16(base + 0x12));
            let entries = e.mem.u32(base + 0x14);
            e.mem.set_u32(
                (count << 4).wrapping_add(entries).wrapping_sub(offset),
                value,
            );
        }
        let count = u32::from(e.mem.u16(base + 0x12));
        let words = e.mem.u32(base + 0x18);
        e.mem
            .set_u32(words.wrapping_add(count * 4).wrapping_sub(4), 0);
        let count = e.mem.u16(base + 0x12);
        e.mem.set_u16(base + 0x12, count.wrapping_add(0xffff));
        let in_use = e.mem.u32(ENTRIES_IN_USE);
        e.mem.set_u32(ENTRIES_IN_USE, in_use.wrapping_sub(1));
    }
    e.mem.u16(base + 0x12)
}

// Typed from 00bd8670
pub fn remove_word(e: &mut Engine, this: Ptr, word: u32) -> u16 {
    let mut index = i32::from(e.mem.u16(this.addr() + 0x12)) - 1;
    while index >= 0 {
        let words = e.mem.u32(this.addr() + 0x18);
        if e.mem
            .u32(words.wrapping_add(u32::from_ne_bytes(index.to_ne_bytes()) * 4))
            == word
        {
            typed_call!(
                FAMILY,
                0x00bd_85b0,
                remove(e, this, u32::from_ne_bytes(index.to_ne_bytes()))
            );
        }
        index -= 1;
    }
    e.mem.u16(this.addr() + 0x12)
}

// Typed from 00bd86a0
pub fn set_settings(e: &mut Engine, this: Ptr, settings: u32) {
    let base = this.addr();
    if settings != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(base + 0x1c),
                crate::word_as(settings),
                0x20
            )
        );
    }
    for (flag, bit) in [(0x38u32, 0x400u32), (0x39, 0x800), (0x3a, 0x1000)] {
        let property = e.mem.u32(base + 0xc);
        let on = e.mem.u8(base + flag) != 0;
        set_property_bit(e, property, bit, on);
    }
}

// Typed from 00bd8750
pub fn update_bound(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.i16(base + 0x12);
    let start = if count == 0 {
        0.0
    } else {
        x87_load32(e.mem.u32(BOUND_START))
    };
    let start_bits = x87_store32(start);
    let minimum = f64::from(f32::from_bits(start_bits));

    let maximum = x87_load32(x87_store32(-minimum));
    let mut min = [minimum; 3];
    let mut max = [maximum; 3];
    let mut entry = e.mem.u32(base + 0x14);
    for _ in 0..count {
        for axis in 0..3 {
            let value = x87_load32(x87_store32(x87_load32(
                e.mem.u32(entry + 4 * u32::try_from(axis).unwrap()),
            )));
            if value.partial_cmp(&min[axis]) != Some(std::cmp::Ordering::Greater) {
                min[axis] = value;
            }
            if value.partial_cmp(&max[axis]) != Some(std::cmp::Ordering::Less) {
                max[axis] = value;
            }
        }
        entry = entry.wrapping_add(0x10);
    }

    let source = e.mem.u32(base + 8);
    if source == 0 {
        return;
    }
    let geometry = e.mem.u32(base);
    if geometry == 0 {
        return;
    }

    let extent: Vec<u32> = (0..3)
        .map(|axis| x87_store32(x87_sub(max[axis], min[axis])))
        .collect();
    let half = x87_load64(e.mem.u64(HALF));

    let half_extent = [
        x87_store32(x87_mul(x87_load32(extent[0]), half)),
        x87_store32(x87_mul(x87_load32(extent[1]), half)),
        x87_store32(x87_mul(half, x87_m32(extent[2]))),
    ];
    let center: Vec<u32> = (0..3)
        .map(|axis| x87_store32(x87_add(min[axis], x87_load32(half_extent[axis]))))
        .collect();
    let offset: Vec<f64> = (0..3)
        .map(|axis| {
            if axis < 2 {
                x87_load32(x87_store32(x87_sub(max[axis], x87_load32(center[axis]))))
            } else {
                x87_load32(x87_store32(x87_sub(max[axis], x87_m32(center[axis]))))
            }
        })
        .collect();

    let xx = x87_mul(offset[0], offset[0]);
    let yy = x87_mul(offset[1], offset[1]);
    let sum = x87_add(yy, xx);
    let zz = x87_mul(offset[2], offset[2]);
    let squared = x87_load32(x87_store32(x87_add(sum, zz)));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, squared)
    );
    let radius = x87_load32(x87_store32(root));
    let radius = x87_store32(x87_add(radius, x87_m32(e.mem.u32(source + 0x28))));

    let mut rtti = e.vcall(geometry, 8, &args![]).u32();
    let mut of_class = false;
    while rtti != 0 {
        if rtti == GEOMETRY_RTTI {
            of_class = true;
            break;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    let mut target = if of_class { geometry } else { 0 };
    if target == 0 {
        let geometry = e.mem.u32(base);
        if geometry != 0 {
            target = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(
                    e,
                    crate::word_as(geometry),
                    crate::word_as(LOOKUP_ARGUMENT)
                )
            )
            .addr();
        }
    }
    if target != 0 {
        e.vcall(
            target,
            0xfc,
            &args![center[0], center[1], center[2], radius],
        );
        let count = u32::from(e.mem.u16(base + 0x12));
        e.vcall(target, 0x100, &args![count]);
    }

    let node = e.mem.u32(base + 4);
    let bound = e.mem.u32(node + 0xac);
    let object = e.mem.u32(bound + 0xc);
    e.with_stack(0xc, |e, point| {
        for axis in 0..3 {
            e.mem
                .set_u32(point.addr() + 4 * axis, center[axis as usize]);
        }
        e.vcall(object, 0xb8, &args![point]);
        for axis in 0..3u32 {
            let value = x87_store32(x87_sub(
                max[axis as usize],
                x87_m32(e.mem.u32(point.addr() + 4 * axis)),
            ));
            e.mem.set_u32(object + 0x18 + 4 * axis, value);
        }
    });
}

// Typed from 00bd8a70
pub fn clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let capacity = u32::from(e.mem.u16(base + 0x10));
    let words = e.mem.u32(base + 0x18);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(words), 0, crate::word_as(capacity * 4))
    );
    let capacity = u32::from(e.mem.u16(base + 0x10));
    let entries = e.mem.u32(base + 0x14);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(entries), 0, crate::word_as(capacity << 4))
    );
    if e.mem.u16(base + 0x10) != 0 {
        let z = x87_quiet_bits(e.mem.u32(EMPTY_ENTRY_Z));
        let mut index = 0u32;
        let mut offset = 0u32;
        loop {
            let entries = e.mem.u32(base + 0x14);
            e.mem
                .set_u32(entries.wrapping_add(offset).wrapping_add(8), z);
            index += 1;
            offset = offset.wrapping_add(0x10);
            if i32::from_ne_bytes(index.to_ne_bytes()) >= i32::from(e.mem.u16(base + 0x10)) {
                break;
            }
        }
    }
    let count = u32::from(e.mem.u16(base + 0x12));
    let in_use = e.mem.u32(ENTRIES_IN_USE);
    e.mem.set_u32(ENTRIES_IN_USE, in_use.wrapping_sub(count));
    e.mem.set_u16(base + 0x12, 0);
    typed_call!(FAMILY, 0x00bd_8750, update_bound(e, this));
}

// Typed from 00bd8ae0
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    first_word: u32,
    second_word: u32,
    flag: u8,
) -> Ptr {
    let base = this.addr();
    for offset in [0u32, 4, 8, 0xc] {
        e.mem.set_u32(base + offset, 0);
    }
    typed_call!(
        FAMILY,
        0x00b6_00e0,
        crate::shader::grass::init_record(e, crate::word_as(base + 0x1c))
    );
    e.mem.set_u8(base + 0x44, flag);
    let capacity = e.mem.u16(source + 0x2c);
    e.mem.set_u16(base + 0x10, capacity);
    assign(e, base + 8, source, false);
    e.mem.set_u32(base + 0x3c, first_word);
    e.mem.set_u32(base + 0x40, second_word);
    let capacity = u32::from(e.mem.u16(base + 0x10));
    let size = capacity.saturating_mul(4);
    let words = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.mem.set_u32(base + 0x18, words);
    let capacity = u32::from(e.mem.u16(base + 0x10));
    let size = capacity.saturating_mul(0x10);
    let entries = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, size]).u32();
    e.mem.set_u32(base + 0x14, entries);
    e.mem.set_u16(base + 0x12, 0);
    typed_call!(FAMILY, 0x00bd_8a70, clear(e, this));
    release_and_clear(e, base);

    let data = e.mem.u32(source + 8);
    let geometry = new_geometry(e, data, e.mem.u8(source + 0x30) == 1);
    assign(e, base, geometry, true);

    let property = if e.mem.i32(RENDERER_LEVEL) >= 2 && e.mem.u8(RENDERER_FLAG) != 0 {
        e.mem.u32(source + 0x18)
    } else {
        e.mem.u32(source + 0x1c)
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
    let property = e.mem.u32(source + 0x20);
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

    let shader = new_object(e, 0x98, |e, block| {
        typed_call!(
            FAMILY,
            0x00b6_0cb0,
            super::grass::construct(e, Ptr::new(block))
        )
        .addr()
    });
    let held = e.mem.u32(shader.wrapping_add(0x84));
    if held != e.mem.u32(source + 0x14) {
        release(e, held);
        let texture = e.mem.u32(source + 0x14);
        e.mem.set_u32(shader.wrapping_add(0x84), texture);
        if texture != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![texture + 4]);
        }
    }
    e.mem.set_u32(shader.wrapping_add(0x7c), base);
    let flags = e.mem.u32(shader.wrapping_add(0x20));
    let on = flag != 0;
    if (flags & 4 != 0) != on {
        e.mem.set_u32(shader.wrapping_add(0x38), 0);
    }
    let flags = e.mem.u32(shader.wrapping_add(0x20));
    e.mem.set_u32(
        shader.wrapping_add(0x20),
        if on { flags | 4 } else { flags & !4 },
    );
    let on = e.mem.u8(source + 0x31) != 0;
    set_property_bit(e, shader, 0x2000, on);
    let geometry = e.mem.u32(base);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(geometry),
            crate::word_as(shader)
        )
    );
    e.mem.set_u32(shader.wrapping_add(0x58), 2);
    assign(e, base + 0xc, shader, false);

    let floats = e
        .mem
        .u32(source + 0x10)
        .wrapping_mul(e.mem.u32(source + 0x2c));
    let additional = new_object(e, 0x2c, |e, block| {
        typed_call!(
            FAMILY,
            0x00ba_63e0,
            super::particle_programs::additional_data(e, Ptr::new(block), crate::word_as(floats), 1);
            words block, floats, 1u32
        ).addr()
    });
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_2ca0,
        crate::nimain::additional_geometry_data::set_data_block_count(
            e,
            crate::word_as(additional),
            1
        )
    );
    let block = e.mem.u32(source + 0xc);
    typed_call!(crate::nimain::FAMILY, 0x00a7_2bb0, crate::nimain::additional_geometry_data::set_data_block(e, crate::word_as(additional), 0, crate::word_as(block), crate::word_as(floats.wrapping_mul(4)), crate::word_as(0u32)); words additional, 0u32, block, floats.wrapping_mul(4), 0u32);
    typed_call!(crate::nimain::FAMILY, 0x00a7_26a0, crate::nimain::additional_geometry_data::set_data_stream(e, crate::word_as(additional), 0, 0, 0, 1, crate::word_as(floats), 4, 4); words additional, 0u32, 0u32, 0u32, 1u32, floats, 4u32, 4u32);
    let geometry = e.mem.u32(base);
    let geometry_data = e.mem.u32(geometry + 0xb8);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_7260,
        crate::nimain::geometry_data::set_additional_data(
            e,
            crate::word_as(geometry_data),
            crate::word_as(additional)
        )
    );
    let geometry = e.mem.u32(base);
    typed_call!(FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(geometry), crate::word_as(0u32), crate::word_as(0u32)); words geometry, 0u32, 0u32);

    let node = new_object(e, 0xb4, |e, block| {
        typed_call!(
            crate::multibound::FAMILY,
            0x00c4_6970,
            crate::multibound::node::construct(e, Ptr::new(block))
        )
        .addr()
    });
    assign(e, base + 4, node, true);
    let multi_bound = new_object(e, 0x10, |e, block| {
        engine_core::typed_call!(
            crate::multibound::FAMILY, 0x00c3_5e00,
            crate::multibound::bsmultibound::bs_multi_bound_bs_multi_bound(e,
                crate::word_as(block)
            ); registers block
        )
        .u32()
    });
    let aabb = new_object(e, 0x24, |e, block| {
        engine_core::typed_call!(
            crate::multibound::FAMILY, 0x00c3_7ec0,
            crate::multibound::bsmultiboundaabb::bs_multi_bound_aabb_bs_multi_bound_aabb(e,
                crate::word_as(block)
            ); registers block
        )
        .u32()
    });
    assign(e, multi_bound.wrapping_add(0xc), aabb, true);
    let node = e.mem.u32(base + 4);
    assign(e, node.wrapping_add(0xac), multi_bound, true);
    let node = e.mem.u32(base + 4);
    let geometry = e.mem.u32(base);
    e.vcall(node, 0xdc, &args![geometry, 1u32]);
    this
}

// Typed from 00bd8f90
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let node = e.mem.u32(base + 4);
    let geometry = e.mem.u32(base);
    e.vcall(node, 0xe8, &args![geometry]);
    let node = e.mem.u32(base + 4);
    let parent = e.mem.u32(node + 0x18);
    if parent != 0 {
        e.vcall(parent, 0xe8, &args![node]);
    }
    for offset in [0u32, 4, 0xc, 8] {
        release_and_clear(e, base + offset);
    }
    typed_call!(FAMILY, 0x00bd_8a70, clear(e, this));
    let entries = e.mem.u32(base + 0x14);
    if entries != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, entries]);
        e.mem.set_u32(base + 0x14, 0);
    }
    let words = e.mem.u32(base + 0x18);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, words]);
    e.mem.set_u32(base + 0x18, 0);
    for offset in [0xcu32, 8, 4, 0] {
        let object = e.mem.u32(base + offset);
        release(e, object);
    }
}

// Typed from 00bd9120
pub fn construct_word(e: &mut Engine, this: Ptr) -> Ptr {
    let count = e.mem.u32(SLOT_COUNT);
    let size = count.saturating_mul(4);
    let block = e.call(MEMORY_ALLOCATE, &[MEMORY_MANAGER, size]).u32();
    e.mem.set_u32(this.addr(), block);
    this
}
