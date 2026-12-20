//! `NiSkinPartition` and `NiSkinPartition::Partition` (`gamebryo-032`, 39 functions):
//! partition lifecycle, binary streaming, equality, viewer strings, bone-weight map operations,
//! weight normalization, sorted bone-set algebra, influence reduction, bone-set merging, and
//! triangle-to-partition assignment.

use super::geometry_data;
use super::helpers::{
    enter_spin_lock, low_u16, low_u8, ni_alloc, ni_free, ni_new, ni_sized_delete,
    store_viewer_string_inline, stream_read, stream_write, viewer_class_name, POOL_FREE_LIST,
    POOL_LOCK, POOL_LOCK_COUNT, STRING_ARRAY_SET_SIZE,
};
use super::object;
use crate::native::{directed_rounding, float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiSkinPartition::ms_RTTI` record and vtable.
const NI_SKIN_PARTITION_RTTI: u32 = 0x011f_5b1c;
const NI_SKIN_PARTITION_VTABLE: u32 = 0x0109_e47c;

/// `NiSkinPartition` object size and fields.
const NI_SKIN_PARTITION_SIZE: u32 = 0x10;
const FIELD_PARTITIONS: u32 = 0x08;
const FIELD_PARTITION_ARRAY: u32 = 0x0c;

/// `NiSkinPartition::Partition` size and fields.
const PARTITION_SIZE: u32 = 0x2c;
const PART_BONES: u32 = 0x04;
const PART_WEIGHTS: u32 = 0x08;
const PART_VERTEX_MAP: u32 = 0x0c;
const PART_BONE_PALETTE: u32 = 0x10;
const PART_TRI_LIST: u32 = 0x14;
const PART_STRIP_LENGTHS: u32 = 0x18;
const PART_VERTICES: u32 = 0x1c;
const PART_TRIANGLES: u32 = 0x1e;
const PART_BONE_COUNT: u32 = 0x20;
const PART_STRIPS: u32 = 0x22;
const PART_BONES_PER_VERTEX: u32 = 0x24;
const PART_COUNTS: [u32; 5] = [
    PART_VERTICES,
    PART_TRIANGLES,
    PART_BONE_COUNT,
    PART_STRIPS,
    PART_BONES_PER_VERTEX,
];

/// Stream version field and threshold where `Partition::LoadBinary` reads has-array tags.
const STREAM_VERSION: u32 = 0xd8;
const VERSION_10_0_1_18: u32 = 0x0a00_0112;

/// Global renderer singleton (`NiRenderer::ms_pkRenderer`) and partition-release vtable slot.
const RENDERER_SINGLETON: u32 = 0x011f_4748;
const RENDERER_PURGE_SKIN_PARTITION_SLOT: u32 = 0x100;

/// Overridable `MemoryManager` singleton and allocator/deallocator entries.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;

/// Function-pointer callbacks passed to `construct_array`, `qsort` and `bsearch`.
const PARTITION_CONSTRUCT: u32 = 0x00a8_1ba0;
const COMPARE_INFLUENCES: u32 = 0x00a8_1b30;
const COMPARE_U16: u32 = 0x00a8_1b80;

/// Geometry-data vertex/triangle fields and virtual `GetTriangleIndices` slot.
const GEOM_VERTEX_COUNT: u32 = 0x08;
const GEOM_TRIANGLE_COUNT: u32 = 0x40;
const GET_TRIANGLE_SLOT: u32 = 0xac;

/// `NiTMapBase<NiTPointerAllocator<u32>, u32, f32>` and `NiTPointerMap<u32, f32>` vtables and slots.
const NI_T_MAP_BASE_VTABLE: u32 = 0x0109_e50c;
const NI_T_POINTER_MAP_VTABLE: u32 = 0x0109_e52c;
const MAP_KEY_TO_HASH_INDEX_SLOT: u32 = 0x04;
const MAP_IS_KEYS_EQUAL_SLOT: u32 = 0x08;
const MAP_SET_VALUE_SLOT: u32 = 0x0c;
const MAP_NEW_ITEM_SLOT: u32 = 0x14;
const DEFAULT_MAP_BUCKETS: u32 = 0x25;
const DEFAULT_MAP_BUCKET_BYTES: u32 = DEFAULT_MAP_BUCKETS * 4;

/// `NiTMap<int, int>` vtables and non-native helpers used during `assign_partitions`.
const INT_MAP_VTABLE: u32 = 0x0101_ee00;
const INT_MAP_BASE_VTABLE: u32 = 0x0101_ee20;

/// Non-native helpers for viewer formatting and word-set reallocation.
const FORMAT_PRINTF: u32 = 0x0040_6d00;
const PARTITION_FORMAT: u32 = 0x0109_e548;
const WORD_SET_REALLOC: u32 = 0x00a3_11e0;

/// `.rdata` float bounds (`-FLT_MAX` and `FLT_MAX`).
const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const POSITIVE_FLOAT_MAX: u32 = 0x0101_6970;

/// Sentinel stored in `merge_iterator_step` when a bone set is exhausted.
const MERGE_SENTINEL: u16 = 0xffff;

/// Fixed 50-word stack table size in `merge_bone_sets` (`50 * 4 = 0xc8`).
const MERGE_GROUP_TABLE_BYTES: u32 = 50 * 4;

/// Bone-set struct size (`array`, `capacity`, `count`, `tag`).
const BONE_SET_SIZE: u32 = 0x10;

/// Influence-list entry stride (`[array, capacity, count]`) and `(bone, weight)` pair stride.
const INFLUENCE_LIST_STRIDE: u32 = 12;
const INFLUENCE_PAIR_STRIDE: u32 = 8;

#[inline]
fn u16_at(e: &Engine, address: u32) -> u32 {
    u32::from(e.mem.u16(address))
}

#[inline]
fn set_u16(e: &Engine, set: u32, index: u32) -> u32 {
    u16_at(e, e.mem.u32(set).wrapping_add(index.wrapping_mul(2)))
}

fn same_bytes(e: &Engine, a: u32, b: u32, bytes: u32) -> bool {
    (0..bytes).all(|i| e.mem.u8(a.wrapping_add(i)) == e.mem.u8(b.wrapping_add(i)))
}

fn tri_list_count(e: &mut Engine, this: Ptr, read_lengths: bool, stream: Ptr) -> u32 {
    let base = this.addr();
    let strips = e.mem.u16(base + PART_STRIPS);
    if strips == 0 {
        return u16_at(e, base + PART_TRIANGLES) * 3;
    }
    let bytes = u32::from(strips) * 2;
    if read_lengths {
        let lengths = ni_alloc(e, bytes);
        e.mem.set_u32(base + PART_STRIP_LENGTHS, lengths);
        let bytes = u16_at(e, base + PART_STRIPS) * 2;
        stream_read(e, stream, lengths, bytes, 2);
    } else {
        let lengths = e.mem.u32(base + PART_STRIP_LENGTHS);
        stream_write(e, stream, lengths, bytes, 2);
    }
    typed_call!(
        super::FAMILY,
        0x00a8_1c20,
        partition_strip_index_count(e, this)
    )
}

fn merge_step(e: &mut Engine, iterator: u32, index_off: u32, value_off: u32, set_off: u32) {
    let next = e.mem.u32(iterator + index_off).wrapping_add(1);
    e.mem.set_u32(iterator + index_off, next);
    let set = e.mem.u32(iterator + set_off);
    let current = if next < e.mem.u32(set + 8) {
        e.mem.u16(e.mem.u32(set).wrapping_add(next.wrapping_mul(2)))
    } else {
        MERGE_SENTINEL
    };
    e.mem.set_u16(iterator + value_off, current);
}

fn init_merge_iterator(e: &mut Engine, iterator: u32, first: u32, second: u32) {
    let a = e.mem.u16(e.mem.u32(first));
    let b = e.mem.u16(e.mem.u32(second));
    e.mem.set_u32(iterator + 4, 0);
    e.mem.set_u32(iterator, 0);
    e.mem.set_u16(iterator + 8, a);
    e.mem.set_u16(iterator + 0x0a, b);
    e.mem.set_u32(iterator + 0x0c, first);
    e.mem.set_u32(iterator + 0x10, second);
}

fn set_realloc(e: &mut Engine, set: u32, size: u32, stride: u32) {
    if size == e.mem.u32(set + 4) {
        return;
    }
    let array = if size != 0 {
        let array = ni_alloc(e, size.wrapping_mul(stride));
        let mut index = 0u32;
        while index < e.mem.u32(set + 8) {
            let from = e.mem.u32(set).wrapping_add(index.wrapping_mul(stride));
            let bytes = e.mem.bytes(from, stride);
            e.mem
                .write(array.wrapping_add(index.wrapping_mul(stride)), &bytes);
            index += 1;
        }
        array
    } else {
        0
    };
    let old = e.mem.u32(set);
    ni_free(e, old);
    e.mem.set_u32(set, array);
    e.mem.set_u32(set + 4, size);
}

fn set_add_u16(e: &mut Engine, set: u32, value: u16) {
    let capacity = e.mem.u32(set + 4);
    if e.mem.u32(set + 8) == capacity {
        let size = if capacity != 0 {
            capacity.wrapping_mul(2)
        } else {
            1
        };
        typed_call!(
            super::FAMILY,
            0x00a8_2710,
            u16_set_realloc(e, Ptr::new(set), size)
        );
    }
    let count = e.mem.u32(set + 8);
    e.mem
        .set_u16(e.mem.u32(set).wrapping_add(count.wrapping_mul(2)), value);
    e.mem.set_u32(set + 8, count.wrapping_add(1));
}

fn delete_bone_set(e: &mut Engine, set: u32) {
    if set != 0 {
        let array = e.mem.u32(set);
        ni_free(e, array);
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, set]);
    }
}

fn set_remove_word(e: &mut Engine, set: u32, index: u32) {
    let count = e.mem.u32(set + 8).wrapping_sub(1);
    e.mem.set_u32(set + 8, count);
    let array = e.mem.u32(set);
    let last = e.mem.u32(array.wrapping_add(count.wrapping_mul(4)));
    e.mem
        .set_u32(array.wrapping_add(index.wrapping_mul(4)), last);
}

fn same_bones(e: &Engine, list: u32, other: u32) -> bool {
    let count = e.mem.u32(list + 8);
    if count != e.mem.u32(other + 8) {
        return false;
    }
    let (a, b) = (e.mem.u32(list), e.mem.u32(other));
    (0..count).all(|i| {
        e.mem
            .u32(a.wrapping_add(i.wrapping_mul(INFLUENCE_PAIR_STRIDE)))
            == e.mem
                .u32(b.wrapping_add(i.wrapping_mul(INFLUENCE_PAIR_STRIDE)))
    })
}

struct WordSet {
    array: u32,
    capacity: u32,
    count: u32,
}

impl WordSet {
    fn add(&mut self, e: &mut Engine, value: u32) {
        if self.count == self.capacity {
            let size = if self.capacity != 0 {
                self.capacity.wrapping_mul(2)
            } else {
                1
            };
            if size != self.capacity {
                let array = if size != 0 {
                    let array = ni_alloc(e, size.wrapping_mul(4));
                    for index in 0..self.count {
                        let word = e.mem.u32(self.array.wrapping_add(index.wrapping_mul(4)));
                        e.mem
                            .set_u32(array.wrapping_add(index.wrapping_mul(4)), word);
                    }
                    array
                } else {
                    0
                };
                ni_free(e, self.array);
                self.array = array;
                self.capacity = size;
            }
        }
        e.mem
            .set_u32(self.array.wrapping_add(self.count.wrapping_mul(4)), value);
        self.count = self.count.wrapping_add(1);
    }
}

fn map_remove_all(e: &mut Engine, map: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_01a0,
        crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, map)
    );
}

fn init_stack_hash_map(e: &mut Engine, map: u32, base_vtable: u32, derived_vtable: u32) {
    e.mem.set_u32(map, base_vtable);
    e.mem.set_u32(map + 4, DEFAULT_MAP_BUCKETS);
    e.mem.set_u32(map + 0x0c, 0);
    let buckets = ni_alloc(e, DEFAULT_MAP_BUCKET_BYTES);
    let size = e.mem.u32(map + 4).wrapping_mul(4);
    e.mem.set_u32(map + 8, buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, buckets, 0, size)
    );
    e.mem.set_u32(map, derived_vtable);
}

fn finish_reduce_influences(e: &mut Engine, map: u32, sorted: u32, positions: u32, touched: u32) {
    ni_free(e, sorted);
    ni_free(e, positions);
    ni_free(e, touched);
    e.mem.set_u32(map, NI_T_POINTER_MAP_VTABLE);
    map_remove_all(e, Ptr::new(map));
    e.mem.set_u32(map, NI_T_MAP_BASE_VTABLE);
    map_remove_all(e, Ptr::new(map));
    let buckets = e.mem.u32(map + 8);
    ni_free(e, buckets);
}

fn destroy_int_map(e: &mut Engine, map: u32) {
    e.mem.set_u32(map, INT_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    e.mem.set_u32(map, INT_MAP_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
    let buckets = e.mem.u32(map + 8);
    ni_free(e, buckets);
}

fn add_bone(e: &mut Engine, set: u32, bone: u32) {
    let count = e.mem.u32(set + 8);
    let array = e.mem.u32(set);
    if (0..count).any(|i| u16_at(e, array.wrapping_add(i.wrapping_mul(2))) == bone) {
        return;
    }
    set_add_u16(e, set, low_u16(bone));
}

fn add_triangle_bones(e: &mut Engine, set: u32, corners: u32, lists: u32) {
    for corner in 0..3u32 {
        let vertex = u16_at(e, corners.wrapping_add(corner * 2));
        let list = lists.wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
        let mut index = 0u32;
        while index < e.mem.u32(list + 8) {
            let bone = u16_at(
                e,
                e.mem
                    .u32(list)
                    .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE)),
            );
            add_bone(e, set, bone);
            index += 1;
        }
    }
    let array = e.mem.u32(set);
    let count = e.mem.u32(set + 8);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6f20,
        crate::crt::sort::qsort(e, array, count, 2, COMPARE_U16)
    );
}

fn new_bone_set(e: &mut Engine) -> u32 {
    let set = e
        .call(
            MEMORY_MANAGER_ALLOCATE,
            &args![MEMORY_MANAGER, BONE_SET_SIZE],
        )
        .u32();
    if set != 0 {
        for offset in [0u32, 4, 8] {
            e.mem.set_u32(set + offset, 0);
        }
    }
    set
}

fn normalize_weights_in<R: Real>(e: &mut Engine, this: Ptr) {
    let list = this.addr();
    let count = e.mem.u32(list + 8);
    let weight = |e: &Engine, index: u32| {
        let pairs = e.mem.u32(list);
        e.mem.u32(
            pairs
                .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE))
                .wrapping_add(4),
        )
    };
    let mut sum = 0u32;
    let mut index = 0u32;
    if i32::from_ne_bytes(count.to_ne_bytes()) >= 4 {
        let groups = ((count - 4) >> 2) + 1;
        for group in 0..groups {
            let first = group * 4;
            sum = (R::load(weight(e, first)) + R::load(sum)).store();
            for step in 1..4u32 {
                sum = (R::load(sum) + R::load(weight(e, first + step))).store();
            }
        }
        index = groups * 4;
    }
    while index < count {
        sum = (R::load(weight(e, index)) + R::load(sum)).store();
        index += 1;
    }
    let scale = R::load((R::ONE / R::load(sum)).store());
    if count != 0 {
        let mut index = 0u32;
        loop {
            let at = e
                .mem
                .u32(list)
                .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE))
                .wrapping_add(4);
            let product = scale * R::load(e.mem.u32(at));
            e.mem.set_u32(at, product.store());
            index += 1;
            if index >= e.mem.u32(list + 8) {
                break;
            }
        }
    }
}

// Typed from 00a820d0
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_SKIN_PARTITION_RTTI)
}

// Typed from 00a82c70
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00a8_24d0, destruct(e, this));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_SKIN_PARTITION_SIZE);
    }
    this
}

// Typed from 00a81fb0
pub fn create_object(e: &mut Engine) -> Ptr {
    let object = ni_new(e, NI_SKIN_PARTITION_SIZE);
    if object == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, Ptr::new(object))
    );
    e.mem.set_u32(object, NI_SKIN_PARTITION_VTABLE);
    e.mem.set_u32(object + FIELD_PARTITION_ARRAY, 0);
    Ptr::new(object)
}

// Typed from 00a81fe0
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00a5_d2f0,
        object::register_streamables(e, this, stream)
    )
}

// Typed from 00a824d0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NI_SKIN_PARTITION_VTABLE);
    let renderer = e.global::<u32>(RENDERER_SINGLETON);
    if renderer != 0 {
        e.vcall(renderer, RENDERER_PURGE_SKIN_PARTITION_SLOT, &args![this]);
    }
    let parts = e.mem.u32(base + FIELD_PARTITION_ARRAY);
    if parts != 0 {
        let block = parts.wrapping_sub(4);
        if e.mem.u32(block) != 0 {
            e.vcall(parts, 0, &args![3u32]);
        } else {
            e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, block]);
        }
    }
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00a81c20
pub fn partition_strip_index_count(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    let strips = u16_at(e, base + PART_STRIPS);
    let mut odd = 0u32;
    let mut first = 0u32;
    let mut second = 0u32;
    let mut index = 0u32;
    if strips >= 2 {
        let lengths = e.mem.u32(base + PART_STRIP_LENGTHS);
        let pairs = ((strips - 2) >> 1) + 1;
        for pair in 0..pairs {
            first = first.wrapping_add(u16_at(e, lengths.wrapping_add(pair * 4)));
            second = second.wrapping_add(u16_at(e, lengths.wrapping_add(pair * 4 + 2)));
        }
        index = pairs * 2;
    }
    if index < strips {
        let lengths = e.mem.u32(base + PART_STRIP_LENGTHS);
        odd = u16_at(e, lengths.wrapping_add(index * 2));
    }
    second.wrapping_add(first).wrapping_add(odd)
}

// Typed from 00a82d90
pub fn partition_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    for offset in PART_COUNTS {
        stream_read(e, stream, base + offset, 2, 2);
    }
    let bones = ni_alloc(e, u16_at(e, base + PART_BONE_COUNT) * 2);
    let bytes = u16_at(e, base + PART_BONE_COUNT) * 2;
    e.mem.set_u32(base + PART_BONES, bones);
    stream_read(e, stream, bones, bytes, 2);
    let tagged = e.mem.u32(stream.addr() + STREAM_VERSION) >= VERSION_10_0_1_18;
    e.with_stack(4, |e, flags| {
        let flag = |e: &mut Engine, at: u32| {
            if tagged {
                stream_read(e, stream, at, 1, 1);
            } else {
                e.mem.set_u8(at, 1);
            }
            e.mem.u8(at) != 0
        };
        let has = flags.addr();
        if flag(e, has) {
            let map = ni_alloc(e, u16_at(e, base + PART_VERTICES) * 2);
            let bytes = u16_at(e, base + PART_VERTICES) * 2;
            e.mem.set_u32(base + PART_VERTEX_MAP, map);
            stream_read(e, stream, map, bytes, 2);
        }
        let weight_count =
            u16_at(e, base + PART_BONES_PER_VERTEX).wrapping_mul(u16_at(e, base + PART_VERTICES));
        if flag(e, has + 1) {
            let bytes = weight_count.wrapping_mul(4);
            let weights = ni_alloc(e, bytes);
            e.mem.set_u32(base + PART_WEIGHTS, weights);
            stream_read(e, stream, weights, bytes, 4);
        }
        let count = tri_list_count(e, this, true, stream);
        if flag(e, has + 2) {
            let bytes = count.wrapping_mul(2);
            let list = ni_alloc(e, bytes);
            e.mem.set_u32(base + PART_TRI_LIST, list);
            stream_read(e, stream, list, bytes, 2);
        }
        stream_read(e, stream, has + 3, 1, 1);
        if e.mem.u8(has + 3) != 0 {
            let palette = ni_alloc(e, weight_count);
            e.mem.set_u32(base + PART_BONE_PALETTE, palette);
            stream_read(e, stream, palette, weight_count, 1);
        }
    });
}

// Typed from 00a830d0
pub fn partition_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    for offset in PART_COUNTS {
        stream_write(e, stream, base + offset, 2, 2);
    }
    let bones = e.mem.u32(base + PART_BONES);
    stream_write(e, stream, bones, u16_at(e, base + PART_BONE_COUNT) * 2, 2);
    e.with_stack(4, |e, flags| {
        let has = flags.addr();
        let flag = |e: &mut Engine, at: u32, field: u32| {
            let set = e.mem.u32(base + field) != 0;
            e.mem.set_u8(at, u8::from(set));
            stream_write(e, stream, at, 1, 1);
            e.mem.u8(at) != 0
        };
        if flag(e, has, PART_VERTEX_MAP) {
            let map = e.mem.u32(base + PART_VERTEX_MAP);
            stream_write(e, stream, map, u16_at(e, base + PART_VERTICES) * 2, 2);
        }
        let weight_count =
            u16_at(e, base + PART_BONES_PER_VERTEX).wrapping_mul(u16_at(e, base + PART_VERTICES));
        if flag(e, has + 1, PART_WEIGHTS) {
            let weights = e.mem.u32(base + PART_WEIGHTS);
            stream_write(e, stream, weights, weight_count.wrapping_mul(4), 4);
        }
        let count = tri_list_count(e, this, false, stream);
        if flag(e, has + 2, PART_TRI_LIST) {
            let list = e.mem.u32(base + PART_TRI_LIST);
            stream_write(e, stream, list, count.wrapping_mul(2), 2);
        }
        if flag(e, has + 3, PART_BONE_PALETTE) {
            let palette = e.mem.u32(base + PART_BONE_PALETTE);
            stream_write(e, stream, palette, weight_count, 1);
        }
    });
}

// Typed from 00a83c30
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d610,
        object::load_binary(e, this, stream)
    );
    stream_read(e, stream, base + FIELD_PARTITIONS, 4, 4);
    let count = e.mem.u32(base + FIELD_PARTITIONS);
    let bytes = count.saturating_mul(PARTITION_SIZE).saturating_add(4);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
        .u32();
    let parts = if block != 0 {
        e.mem.set_u32(block, count);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                block.wrapping_add(4),
                PARTITION_SIZE,
                i32::from_ne_bytes(count.to_ne_bytes()),
                PARTITION_CONSTRUCT
            )
        );
        block.wrapping_add(4)
    } else {
        0
    };
    e.mem.set_u32(base + FIELD_PARTITION_ARRAY, parts);
    let mut index = 0u32;
    while index < e.mem.u32(base + FIELD_PARTITIONS) {
        let part = e
            .mem
            .u32(base + FIELD_PARTITION_ARRAY)
            .wrapping_add(index.wrapping_mul(PARTITION_SIZE));
        typed_call!(
            super::FAMILY,
            0x00a8_2d90,
            partition_load_binary(e, Ptr::new(part), stream)
        );
        index += 1;
    }
}

// Typed from 00a83ce0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, this, stream.addr())
    );
    stream_write(e, stream, base + FIELD_PARTITIONS, 4, 4);
    let mut index = 0u32;
    while index < e.mem.u32(base + FIELD_PARTITIONS) {
        let part = e
            .mem
            .u32(base + FIELD_PARTITION_ARRAY)
            .wrapping_add(index.wrapping_mul(PARTITION_SIZE));
        typed_call!(
            super::FAMILY,
            0x00a8_30d0,
            partition_save_binary(e, Ptr::new(part), stream)
        );
        index += 1;
    }
}

// Typed from 00a81c90
pub fn partition_is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (a, b) = (this.addr(), other.addr());
    for offset in PART_COUNTS {
        if e.mem.u16(a + offset) != e.mem.u16(b + offset) {
            return false;
        }
    }
    let vertices = u16_at(e, a + PART_VERTICES);
    let compare = |e: &Engine, field: u32, bytes: u32| {
        same_bytes(e, e.mem.u32(a + field), e.mem.u32(b + field), bytes)
    };
    if !compare(e, PART_BONES, u16_at(e, a + PART_BONE_COUNT) * 2) {
        return false;
    }
    if !compare(e, PART_VERTEX_MAP, vertices * 2) {
        return false;
    }
    let weights = u16_at(e, a + PART_BONES_PER_VERTEX).wrapping_mul(vertices);
    if !compare(e, PART_WEIGHTS, weights.wrapping_mul(4)) {
        return false;
    }
    let strips = u16_at(e, a + PART_STRIPS);
    if strips == 0 {
        if !compare(e, PART_TRI_LIST, u16_at(e, a + PART_TRIANGLES) * 6) {
            return false;
        }
    } else {
        if !compare(e, PART_STRIP_LENGTHS, strips * 2) {
            return false;
        }
        let indices = typed_call!(
            super::FAMILY,
            0x00a8_1c20,
            partition_strip_index_count(e, this)
        );
        if !compare(e, PART_TRI_LIST, indices.wrapping_mul(2)) {
            return false;
        }
    }
    let mine = e.mem.u32(a + PART_BONE_PALETTE);
    let theirs = e.mem.u32(b + PART_BONE_PALETTE);
    if (mine == 0) != (theirs == 0) {
        return false;
    }
    mine == 0 || same_bytes(e, mine, theirs, weights)
}

// Typed from 00a81f90
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), NI_SKIN_PARTITION_VTABLE);
    e.mem.set_u32(this.addr() + FIELD_PARTITION_ARRAY, 0);
    this
}

// Typed from 00a81ff0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(super::FAMILY, 0x00a5_d470, object::is_equal(e, this, other)) {
        return false;
    }
    let count = e.mem.u32(this.addr() + FIELD_PARTITIONS);
    if count != e.mem.u32(other.addr() + FIELD_PARTITIONS) {
        return false;
    }
    let mine = e.mem.u32(this.addr() + FIELD_PARTITION_ARRAY);
    let theirs = e.mem.u32(other.addr() + FIELD_PARTITION_ARRAY);
    let mut index = 0u32;
    while index < count {
        let offset = index.wrapping_mul(PARTITION_SIZE);
        let a = Ptr::new(mine.wrapping_add(offset));
        let b = Ptr::new(theirs.wrapping_add(offset));
        if !typed_call!(super::FAMILY, 0x00a8_1c90, partition_is_equal(e, a, b)) {
            return false;
        }
        index += 1;
    }
    true
}

// Typed from 00a82050
pub fn bone_weight_map_set_at(e: &mut Engine, this: Ptr, key: u32, value: f32) {
    let map = this.addr();
    let bucket = e.vcall(map, MAP_KEY_TO_HASH_INDEX_SLOT, &args![key]).u32();
    let mut item = e
        .mem
        .u32(e.mem.u32(map + 8).wrapping_add(bucket.wrapping_mul(4)));
    while item != 0 {
        let item_key = e.mem.u32(item + 4);
        if e.vcall(map, MAP_IS_KEYS_EQUAL_SLOT, &args![key, item_key])
            .bool()
        {
            e.mem.set_u32(item + 8, x87_quiet_bits(value.to_bits()));
            return;
        }
        item = e.mem.u32(item);
    }
    let item = e.vcall(map, MAP_NEW_ITEM_SLOT, &args![]).u32();
    e.vcall(
        map,
        MAP_SET_VALUE_SLOT,
        &args![item, key, x87_quiet_bits(value.to_bits())],
    );
    let head = e.mem.u32(map + 8).wrapping_add(bucket.wrapping_mul(4));
    let first = e.mem.u32(head);
    e.mem.set_u32(item, first);
    let head = e.mem.u32(map + 8).wrapping_add(bucket.wrapping_mul(4));
    e.mem.set_u32(head, item);
    let count = e.mem.u32(map + 0x0c).wrapping_add(1);
    e.mem.set_u32(map + 0x0c, count);
}

// Typed from 00a820e0
pub fn normalize_weights(e: &mut Engine, this: Ptr) {
    if float_precision() || directed_rounding() {
        normalize_weights_in::<Main24>(e, this);
    } else {
        normalize_weights_in::<f64>(e, this);
    }
}

// Typed from 00a82190
pub fn bone_set_is_subset(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (mine, theirs) = (this.addr(), other.addr());
    let mut at = 0u32;
    let mut index = 0u32;
    if e.mem.u32(theirs + 8) == 0 {
        return true;
    }
    let count = e.mem.u32(mine + 8);
    loop {
        if at < count {
            while set_u16(e, theirs, index) > set_u16(e, mine, at) {
                at += 1;
                if at >= count {
                    break;
                }
            }
        }
        if at == count {
            return false;
        }
        if set_u16(e, mine, at) != set_u16(e, theirs, index) {
            return false;
        }
        index += 1;
        at += 1;
        if index >= e.mem.u32(theirs + 8) {
            return true;
        }
    }
}

// Typed from 00a821f0
pub fn bone_set_contains_list(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (mine, theirs) = (this.addr(), other.addr());
    let count = e.mem.u32(theirs + 8);
    e.with_stack(4, |e, key| {
        let mut index = 0u32;
        while index < count {
            let items = e.mem.u32(theirs);
            let value = u16_at(
                e,
                items.wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE)),
            );
            e.mem.set_u32(key.addr(), value);
            let base = e.mem.u32(mine);
            let size = e.mem.u32(mine + 8);
            let found = typed_call!(
                crate::dispatch::FAMILY,
                0x00ec_716d,
                crate::dispatch::tile::bsearch(e, key.addr(), base, size, 2, COMPARE_U16)
            );
            if found == 0 {
                return false;
            }
            index += 1;
        }
        true
    })
}

// Typed from 00a82250
pub fn merge_iterator_step(e: &mut Engine, this: Ptr) -> u16 {
    let iterator = this.addr();
    let first = e.mem.u16(iterator + 8);
    let second = e.mem.u16(iterator + 0x0a);
    if second < first {
        merge_step(e, iterator, 4, 0x0a, 0x10);
        return second;
    }
    if second == first {
        merge_step(e, iterator, 4, 0x0a, 0x10);
    }
    merge_step(e, iterator, 0, 8, 0x0c);
    first
}

// Typed from 00a822d0
pub fn partition_build_vertex_map(e: &mut Engine, this: Ptr, triangles: Ptr, data: Ptr) -> Ptr {
    let base = this.addr();
    let vertices = u16_at(e, data.addr() + GEOM_VERTEX_COUNT);
    let table = ni_alloc(e, vertices * 2);
    for index in 0..vertices {
        e.mem.set_u16(table.wrapping_add(index * 2), MERGE_SENTINEL);
    }
    let mut next = 0u32;
    e.with_stack(8, |e, corners| {
        let corners = corners.addr();
        let mut triangle = 0u32;
        while triangle < u16_at(e, base + PART_TRIANGLES) {
            let index = set_u16(e, triangles.addr(), triangle);
            e.vcall(
                data.addr(),
                GET_TRIANGLE_SLOT,
                &args![index, corners, corners + 2, corners + 4],
            );
            for corner in 0..3u32 {
                let vertex = u16_at(e, corners.wrapping_add(corner * 2));
                if e.mem.u16(table.wrapping_add(vertex * 2)) == MERGE_SENTINEL {
                    e.mem.set_u16(table.wrapping_add(vertex * 2), low_u16(next));
                    next += 1;
                }
            }
            triangle += 1;
        }
    });
    let map = ni_alloc(e, next.wrapping_mul(2));
    e.mem.set_u16(base + PART_VERTICES, low_u16(next));
    e.mem.set_u32(base + PART_VERTEX_MAP, map);
    for vertex in 0..vertices {
        let new_index = e.mem.u16(table.wrapping_add(vertex * 2));
        if new_index != MERGE_SENTINEL {
            let map = e.mem.u32(base + PART_VERTEX_MAP);
            e.mem
                .set_u16(map.wrapping_add(u32::from(new_index) * 2), low_u16(vertex));
        }
    }
    Ptr::new(table)
}

// Typed from 00a82400
pub fn partition_build_tri_list(e: &mut Engine, this: Ptr, triangles: Ptr, data: Ptr, table: Ptr) {
    let base = this.addr();
    let list = ni_alloc(e, u16_at(e, base + PART_TRIANGLES) * 6);
    e.mem.set_u32(base + PART_TRI_LIST, list);
    e.with_stack(8, |e, corners| {
        let corners = corners.addr();
        let mut triangle = 0u32;
        let mut offset = 0u32;
        while triangle < u16_at(e, base + PART_TRIANGLES) {
            let index = set_u16(e, triangles.addr(), triangle);
            e.vcall(
                data.addr(),
                GET_TRIANGLE_SLOT,
                &args![index, corners, corners + 2, corners + 4],
            );
            let out = e.mem.u32(base + PART_TRI_LIST).wrapping_add(offset);
            for corner in 0..3u32 {
                let vertex = u16_at(e, corners.wrapping_add(corner * 2));
                let mapped = e.mem.u16(table.addr().wrapping_add(vertex * 2));
                e.mem.set_u16(out.wrapping_add(corner * 2), mapped);
            }
            triangle += 1;
            offset = offset.wrapping_add(6);
        }
    });
}

// Typed from 00a82530
pub fn collect_triangle_weights(e: &mut Engine, _this: Ptr, map: Ptr, corners: Ptr, lists: Ptr) {
    let m = map.addr();
    for corner in 0..3u32 {
        let vertex = u16_at(e, corners.addr().wrapping_add(corner * 2));
        let list = lists
            .addr()
            .wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
        let count = e.mem.u32(list + 8);
        let mut index = 0u32;
        while index < count {
            let pair = e
                .mem
                .u32(list)
                .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE));
            let key = e.mem.u32(pair);
            let bucket = e.vcall(m, MAP_KEY_TO_HASH_INDEX_SLOT, &args![key]).u32();
            let mut item = e
                .mem
                .u32(e.mem.u32(m + 8).wrapping_add(bucket.wrapping_mul(4)));
            let mut keep = false;
            while item != 0 {
                let item_key = e.mem.u32(item + 4);
                if e.vcall(m, MAP_IS_KEYS_EQUAL_SLOT, &args![key, item_key])
                    .bool()
                {
                    // Kept when weight is not greater (unordered NaN comparisons also keep).
                    let held = x87_load32(e.mem.u32(item + 8));
                    let pair = e
                        .mem
                        .u32(list)
                        .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE));
                    let weight = x87_load32(e.mem.u32(pair + 4));
                    keep = !PartialOrd::gt(&weight, &held);
                    break;
                }
                item = e.mem.u32(item);
            }
            if !keep {
                let pair = e
                    .mem
                    .u32(list)
                    .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE));
                let weight = f32::from_bits(x87_quiet_bits(e.mem.u32(pair + 4)));
                typed_call!(
                    super::FAMILY,
                    0x00a8_2050,
                    bone_weight_map_set_at(e, map, key, weight)
                );
            }
            index += 1;
        }
    }
}

// Typed from 00a82600
pub fn bone_weight_map_set_value(e: &mut Engine, _this: Ptr, item: Ptr, key: u32, value: f32) {
    e.mem
        .set_u32(item.addr() + 8, x87_quiet_bits(value.to_bits()));
    e.mem.set_u32(item.addr() + 4, key);
}

// Typed from 00a82620
pub fn bone_weight_map_delete_item(e: &mut Engine, _this: Ptr, item: Ptr) {
    let item = item.addr();
    e.mem.set_u32(item + 8, 0);
    enter_spin_lock(e, POOL_LOCK);
    e.mem.set_u32(item + 4, 0);
    let free = e.mem.u32(POOL_FREE_LIST);
    e.mem.set_u32(item, free);
    let count = e.mem.u32(POOL_LOCK_COUNT).wrapping_sub(1);
    e.mem.set_u32(POOL_LOCK_COUNT, count);
    e.mem.set_u32(POOL_FREE_LIST, item);
    if count == 0 {
        e.mem.set_u32_release(POOL_LOCK, 0);
    }
}

// Typed from 00a82670
pub fn bone_weight_map_base_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
    map_remove_all(e, this);
    let buckets = e.mem.u32(this.addr() + 8);
    ni_free(e, buckets);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a826b0
pub fn influence_set_realloc(e: &mut Engine, this: Ptr, size: u32) {
    set_realloc(e, this.addr(), size, INFLUENCE_PAIR_STRIDE);
}

// Typed from 00a82710
pub fn u16_set_realloc(e: &mut Engine, this: Ptr, size: u32) {
    set_realloc(e, this.addr(), size, 2);
}

// Typed from 00a82770
pub fn bone_set_union_size(e: &mut Engine, this: Ptr, other: Ptr) -> u32 {
    e.with_stack(0x14, |e, iterator| {
        let it = iterator.addr();
        init_merge_iterator(e, it, this.addr(), other.addr());
        let mut count = 0u32;
        while e.mem.u16(it + 8) != MERGE_SENTINEL || e.mem.u16(it + 0x0a) != MERGE_SENTINEL {
            typed_call!(super::FAMILY, 0x00a8_2250, merge_iterator_step(e, iterator));
            count += 1;
        }
        count
    })
}

// Typed from 00a827f0
pub fn bone_set_union_into(e: &mut Engine, this: Ptr, other: Ptr) {
    let set = this.addr();
    e.with_stack(0x14, |e, iterator| {
        let it = iterator.addr();
        let capacity = e.mem.u32(other.addr() + 8).wrapping_add(e.mem.u32(set + 8));
        init_merge_iterator(e, it, set, other.addr());
        let array = ni_alloc(e, capacity.wrapping_mul(2));
        let mut count = 0u32;
        while e.mem.u16(it + 8) != MERGE_SENTINEL || e.mem.u16(it + 0x0a) != MERGE_SENTINEL {
            let value = typed_call!(super::FAMILY, 0x00a8_2250, merge_iterator_step(e, iterator));
            e.mem
                .set_u16(array.wrapping_add(count.wrapping_mul(2)), value);
            count += 1;
        }
        let old = e.mem.u32(set);
        ni_free(e, old);
        e.mem.set_u32(set + 4, capacity);
        e.mem.set_u32(set, array);
        e.mem.set_u32(set + 8, count);
    });
}

// Typed from 00a82890
pub fn bone_set_contains_triangle(e: &mut Engine, this: Ptr, corners: Ptr, lists: Ptr) -> bool {
    for corner in 0..3u32 {
        let vertex = u16_at(e, corners.addr().wrapping_add(corner * 2));
        let list = lists
            .addr()
            .wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
        if !typed_call!(
            super::FAMILY,
            0x00a8_21f0,
            bone_set_contains_list(e, this, Ptr::new(list))
        ) {
            return false;
        }
    }
    true
}

// Typed from 00a82c90
pub fn find_matching_bone_set(
    e: &mut Engine,
    sets: Ptr,
    corners: Ptr,
    lists: Ptr,
    used: Ptr,
    flag: u8,
) -> i32 {
    let mut index = 0u32;
    while index < e.mem.u32(sets.addr() + 8) {
        let at = used.addr().wrapping_add(index);
        if e.mem.u8(at) == flag {
            let set = e
                .mem
                .u32(e.mem.u32(sets.addr()).wrapping_add(index.wrapping_mul(4)));
            if typed_call!(
                super::FAMILY,
                0x00a8_2890,
                bone_set_contains_triangle(e, Ptr::new(set), corners, lists)
            ) {
                e.mem.set_u8(at, 1);
                return i32::from_ne_bytes(index.to_ne_bytes());
            }
        }
        index += 1;
    }
    -1
}

// Typed from 00a82cf0
pub fn bone_weight_map_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_T_POINTER_MAP_VTABLE);
    map_remove_all(e, this);
    e.mem.set_u32(this.addr(), NI_T_MAP_BASE_VTABLE);
    map_remove_all(e, this);
    let buckets = e.mem.u32(this.addr() + 8);
    ni_free(e, buckets);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00a82d30
pub fn add_matching_indices(e: &mut Engine, this: Ptr, value: u32, words: Ptr, count: u32) {
    let mut index = 0u32;
    while index < count {
        if e.mem.u32(words.addr().wrapping_add(index.wrapping_mul(4))) == value {
            set_add_u16(e, this.addr(), low_u16(index));
        }
        index += 1;
    }
}

// Typed from 00a828d0
#[allow(clippy::too_many_arguments)]
pub fn partition_fill(
    e: &mut Engine,
    this: Ptr,
    triangles: Ptr,
    bones: Ptr,
    data: Ptr,
    lists: Ptr,
    limited: u8,
    palette: u8,
    bones_per_vertex: u8,
    bone_count: u32,
) {
    let base = this.addr();
    let set_count = e.mem.u32(bones.addr() + 8);
    let most = u32::from(bones_per_vertex);
    let count = if i32::from_ne_bytes(set_count.to_ne_bytes()) > i32::from(bones_per_vertex) {
        set_count
    } else {
        most
    };
    e.mem.set_u16(base + PART_BONE_COUNT, low_u16(count));
    let triangle_count = e.mem.u16(triangles.addr() + 8);
    e.mem.set_u16(base + PART_TRIANGLES, triangle_count);
    let array = ni_alloc(e, (count & 0xffff) * 2);
    e.mem.set_u32(base + PART_BONES, array);
    let mut index = 0u32;
    while index < u16_at(e, base + PART_BONE_COUNT) {
        let bone = if index < e.mem.u32(bones.addr() + 8) {
            low_u16(set_u16(e, bones.addr(), index))
        } else {
            0
        };
        let array = e.mem.u32(base + PART_BONES);
        e.mem.set_u16(array.wrapping_add(index * 2), bone);
        index += 1;
    }
    let table = typed_call!(
        super::FAMILY,
        0x00a8_22d0,
        partition_build_vertex_map(e, this, triangles, data)
    );
    typed_call!(
        super::FAMILY,
        0x00a8_2400,
        partition_build_tri_list(e, this, triangles, data, table)
    );
    ni_free(e, table.addr());
    let list_of = |e: &Engine, vertex: u32| {
        let map = e.mem.u32(base + PART_VERTEX_MAP);
        lists.addr().wrapping_add(
            u16_at(e, map.wrapping_add(vertex * 2)).wrapping_mul(INFLUENCE_LIST_STRIDE),
        )
    };
    if limited != 0 {
        e.mem
            .set_u16(base + PART_BONES_PER_VERTEX, u16::from(bones_per_vertex));
        let weight_count = most.wrapping_mul(u16_at(e, base + PART_VERTICES));
        let weights = ni_alloc(e, weight_count.wrapping_mul(4));
        e.mem.set_u32(base + PART_WEIGHTS, weights);
        let palette_bytes = ni_alloc(e, weight_count);
        e.mem.set_u32(base + PART_BONE_PALETTE, palette_bytes);
        let local = ni_alloc(e, bone_count.wrapping_mul(4));
        let mut index = 0u32;
        while index < e.mem.u32(bones.addr() + 8) {
            let bone = set_u16(e, base + PART_BONES, index);
            e.mem
                .set_u32(local.wrapping_add(bone.wrapping_mul(4)), index);
            index += 1;
        }
        let mut weight_at = e.mem.u32(base + PART_WEIGHTS);
        let mut palette_at = e.mem.u32(base + PART_BONE_PALETTE);
        let held_weights = ni_alloc(e, u16_at(e, base + PART_BONES_PER_VERTEX) * 4);
        let held_bones = ni_alloc(e, u16_at(e, base + PART_BONES_PER_VERTEX));
        if u16_at(e, base + PART_VERTICES) != 0 {
            let taken = x87_store32(x87_load32(e.mem.u32(NEGATIVE_FLOAT_MAX)));
            let mut vertex = 0u32;
            loop {
                let list = list_of(e, vertex);
                let mut slot = 0u32;
                while slot < e.mem.u32(list + 8) {
                    let pair = e
                        .mem
                        .u32(list)
                        .wrapping_add(slot.wrapping_mul(INFLUENCE_PAIR_STRIDE));
                    let weight = x87_quiet_bits(e.mem.u32(pair + 4));
                    e.mem
                        .set_u32(held_weights.wrapping_add(slot.wrapping_mul(4)), weight);
                    let bone = e.mem.u32(pair);
                    let partition_bone = e.mem.u8(local.wrapping_add(bone.wrapping_mul(4)));
                    e.mem.set_u8(held_bones.wrapping_add(slot), partition_bone);
                    slot += 1;
                }
                while slot < u16_at(e, base + PART_BONES_PER_VERTEX) {
                    e.mem
                        .set_u32(held_weights.wrapping_add(slot.wrapping_mul(4)), 0);
                    e.mem.set_u8(held_bones.wrapping_add(slot), 0);
                    slot += 1;
                }
                let mut pass = 0u32;
                while pass < u16_at(e, base + PART_BONES_PER_VERTEX) {
                    let width = u16_at(e, base + PART_BONES_PER_VERTEX);
                    let mut best = x87_quiet_bits(e.mem.u32(held_weights));
                    let mut pick = 0u32;
                    let mut at = 1u32;
                    while at < width {
                        let candidate = e.mem.u32(held_weights.wrapping_add(at.wrapping_mul(4)));
                        if x87_load32(best) < x87_load32(candidate) {
                            best = x87_quiet_bits(candidate);
                            pick = at;
                        }
                        at += 1;
                    }
                    let chosen = e.mem.u32(held_weights.wrapping_add(pick.wrapping_mul(4)));
                    e.mem.set_u32(weight_at, x87_quiet_bits(chosen));
                    weight_at = weight_at.wrapping_add(4);
                    let bone = e.mem.u8(held_bones.wrapping_add(pick));
                    e.mem.set_u8(palette_at, bone);
                    e.mem
                        .set_u32(held_weights.wrapping_add(pick.wrapping_mul(4)), taken);
                    palette_at = palette_at.wrapping_add(1);
                    pass += 1;
                }
                vertex += 1;
                if vertex >= u16_at(e, base + PART_VERTICES) {
                    break;
                }
            }
        }
        ni_free(e, held_weights);
        ni_free(e, held_bones);
        ni_free(e, local);
        return;
    }
    let bone_total = e.mem.u16(base + PART_BONE_COUNT);
    e.mem.set_u16(base + PART_BONES_PER_VERTEX, bone_total);
    let weight_count = u32::from(bone_total).wrapping_mul(u16_at(e, base + PART_VERTICES));
    let weights = ni_alloc(e, weight_count.wrapping_mul(4));
    e.mem.set_u32(base + PART_WEIGHTS, weights);
    let mut weight_at = weights;
    if u16_at(e, base + PART_VERTICES) != 0 {
        let mut vertex = 0u32;
        loop {
            let list = list_of(e, vertex);
            let mut index = 0u32;
            while index < e.mem.u32(bones.addr() + 8) {
                let influences = e.mem.u32(list + 8);
                let bone = set_u16(e, bones.addr(), index);
                let pairs = e.mem.u32(list);
                let mut weight = 0u32;
                let mut slot = 0u32;
                while slot < influences {
                    let pair = pairs.wrapping_add(slot.wrapping_mul(INFLUENCE_PAIR_STRIDE));
                    if e.mem.u32(pair) == bone {
                        weight = x87_quiet_bits(e.mem.u32(pair + 4));
                        break;
                    }
                    slot += 1;
                }
                e.mem.set_u32(weight_at, weight);
                weight_at = weight_at.wrapping_add(4);
                index += 1;
            }
            while index < u16_at(e, base + PART_BONE_COUNT) {
                e.mem.set_u32(weight_at, 0);
                weight_at = weight_at.wrapping_add(4);
                index += 1;
            }
            vertex += 1;
            if vertex >= u16_at(e, base + PART_VERTICES) {
                break;
            }
        }
    }
    if palette != 0 {
        let bytes = ni_alloc(e, weight_count);
        e.mem.set_u32(base + PART_BONE_PALETTE, bytes);
        let mut at = bytes;
        let mut vertex = 0u32;
        while vertex < u16_at(e, base + PART_VERTICES) {
            let mut bone = 0u32;
            while bone < u16_at(e, base + PART_BONE_COUNT) {
                e.mem.set_u8(at, low_u8(bone));
                at = at.wrapping_add(1);
                bone += 1;
            }
            vertex += 1;
        }
    }
}

// Typed from 00a839d0
pub fn merge_bone_sets(e: &mut Engine, _this: Ptr, most: u8, sets: Ptr) {
    let s = sets.addr();
    let element = |e: &Engine, index: u32| e.mem.u32(e.mem.u32(s).wrapping_add(index * 4));
    loop {
        let mut best_i = 0u32;
        let mut best_j = 0u32;
        let mut best = -1i32;
        let mut i = 0u32;
        while i < e.mem.u32(s + 8) {
            let a = element(e, i);
            let mut j = i + 1;
            while j < e.mem.u32(s + 8) {
                let b = element(e, j);
                let union = typed_call!(
                    super::FAMILY,
                    0x00a8_2770,
                    bone_set_union_size(e, Ptr::new(a), Ptr::new(b))
                );
                if union <= u32::from(most) {
                    let b_count = e.mem.u32(b + 8);
                    let a_count = e.mem.u32(a + 8);
                    let mut shared = a_count.wrapping_sub(union).wrapping_add(b_count);
                    if a_count == b_count {
                        shared = u32::MAX;
                    }
                    let signed = i32::from_ne_bytes(shared.to_ne_bytes());
                    if signed > best {
                        best_i = i;
                        best_j = j;
                        best = signed;
                    }
                }
                j += 1;
            }
            i += 1;
        }
        if best < 0 {
            break;
        }
        let a = element(e, best_i);
        let b = element(e, best_j);
        typed_call!(
            super::FAMILY,
            0x00a8_27f0,
            bone_set_union_into(e, Ptr::new(a), Ptr::new(b))
        );
        let b = element(e, best_j);
        let a = element(e, best_i);
        if e.mem.u32(a + 0x0c) != e.mem.u32(b + 0x0c) {
            typed_call!(
                super::FAMILY,
                0x00a8_27f0,
                bone_set_union_into(e, Ptr::new(b), Ptr::new(a))
            );
            continue;
        }
        delete_bone_set(e, b);
        set_remove_word(e, s, best_j);
        let merged = element(e, best_i);
        let mut k = 0u32;
        while k < e.mem.u32(s + 8) {
            let other = element(e, k);
            if other != merged
                && typed_call!(
                    super::FAMILY,
                    0x00a8_2190,
                    bone_set_is_subset(e, Ptr::new(merged), Ptr::new(other))
                )
            {
                delete_bone_set(e, other);
                set_remove_word(e, s, k);
            } else {
                k += 1;
            }
        }
    }
    let count = e.mem.u32(s + 8);
    // Exe allocates a fixed 50-word stack array for group indices; >50 sets would overrun it.
    e.with_stack(MERGE_GROUP_TABLE_BYTES, |e, table| {
        let table = table.addr();
        let slot = |index: u32| table.wrapping_add(index.wrapping_mul(4));
        let mut next = 0u32;
        let mut index = 0u32;
        if count != 0 {
            loop {
                if index == 0 {
                    e.mem.set_u32(slot(0), next);
                    next += 1;
                } else {
                    let array = e.mem.u32(s);
                    let mine = e.mem.u32(array.wrapping_add(index.wrapping_mul(4)));
                    let mut k = 0u32;
                    while k < index {
                        let other = e.mem.u32(array.wrapping_add(k.wrapping_mul(4)));
                        if typed_call!(
                            super::FAMILY,
                            0x00a8_2190,
                            bone_set_is_subset(e, Ptr::new(mine), Ptr::new(other))
                        ) && typed_call!(
                            super::FAMILY,
                            0x00a8_2190,
                            bone_set_is_subset(e, Ptr::new(other), Ptr::new(mine))
                        ) {
                            let group = e.mem.u32(slot(k));
                            e.mem.set_u32(slot(index), group);
                            break;
                        }
                        k += 1;
                    }
                    if k == index {
                        e.mem.set_u32(slot(index), next);
                        next += 1;
                    }
                }
                index += 1;
                if index >= e.mem.u32(s + 8) {
                    break;
                }
            }
        }
        let mut a = 0u32;
        while a < count {
            let mut b = 0u32;
            while b < a {
                let first = e.mem.u32(slot(a));
                let second = e.mem.u32(slot(b));
                if i32::from_ne_bytes(first.to_ne_bytes())
                    > i32::from_ne_bytes(second.to_ne_bytes())
                {
                    e.mem.set_u32(slot(a), second);
                    e.mem.set_u32(slot(b), first);
                    let array = e.mem.u32(s);
                    let moved = e.mem.u32(array.wrapping_add(a.wrapping_mul(4)));
                    if a < e.mem.u32(s + 8) {
                        let other = e.mem.u32(array.wrapping_add(b.wrapping_mul(4)));
                        e.mem.set_u32(array.wrapping_add(a.wrapping_mul(4)), other);
                    }
                    if b < e.mem.u32(s + 8) {
                        let array = e.mem.u32(s);
                        e.mem.set_u32(array.wrapping_add(b.wrapping_mul(4)), moved);
                    }
                }
                b += 1;
            }
            a += 1;
        }
    });
}

// Typed from 00a846e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let strings_addr = strings.addr();
    typed_call!(
        super::FAMILY,
        0x00a5_d6e0,
        object::get_viewer_strings(e, this, strings.cast())
    );
    let class_name = e.global::<u32>(NI_SKIN_PARTITION_RTTI);
    let text = viewer_class_name(e, Ptr::new(class_name));
    let size = u32::from(e.mem.u16(strings_addr + 0x0a));
    if size >= u32::from(e.mem.u16(strings_addr + 8)) {
        let grow_by = u32::from(e.mem.u16(strings_addr + 0x0e));
        e.call(
            STRING_ARRAY_SET_SIZE,
            &args![strings_addr, grow_by.wrapping_add(size)],
        );
    }
    e.with_stack(0x24, |e, frame| {
        let element = frame.addr();
        let buffer = element + 4;
        e.mem.set_u32(element, text);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(e, strings, size, frame)
        );
        let mut index = 0u32;
        while index < e.mem.u32(this.addr() + FIELD_PARTITIONS) {
            let parts = e.mem.u32(this.addr() + FIELD_PARTITION_ARRAY);
            let bones = u16_at(
                e,
                parts.wrapping_add(index.wrapping_mul(PARTITION_SIZE) + PART_BONE_COUNT),
            );
            e.call(
                FORMAT_PRINTF,
                &args![buffer, 0x20u32, PARTITION_FORMAT, index, bones],
            );
            let text = viewer_class_name(e, Ptr::new(buffer));
            store_viewer_string_inline(e, strings_addr, text);
            index += 1;
        }
    });
}

// Typed from 00a833b0
pub fn reduce_influences(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    most: u8,
    keep: u8,
    lists: Ptr,
) -> bool {
    let geometry = data.addr();
    let lists_addr = lists.addr();
    let triangles = u16_at(e, geometry + GEOM_TRIANGLE_COUNT);
    let vertex_count = u16_at(e, geometry + GEOM_VERTEX_COUNT);
    e.with_stack(0x20, |e, frame| {
        let map = frame.addr();
        let sorted_at = map + 0x10;
        let positions_at = map + 0x14;
        let corners = map + 0x18;
        init_stack_hash_map(e, map, NI_T_MAP_BASE_VTABLE, NI_T_POINTER_MAP_VTABLE);
        let mut touched = WordSet {
            array: 0,
            capacity: 0,
            count: 0,
        };
        typed_call!(
            super::FAMILY,
            0x00a6_8820,
            geometry_data::sort_vertices(e, data, Ptr::new(sorted_at), Ptr::new(positions_at), 1)
        );
        let mut triangle = 0u32;
        while triangle < triangles {
            e.vcall(
                geometry,
                GET_TRIANGLE_SLOT,
                &args![triangle, corners, corners + 2, corners + 4],
            );
            let (c0, c1, c2) = (
                e.mem.u16(corners),
                e.mem.u16(corners + 2),
                e.mem.u16(corners + 4),
            );
            if c0 == c1 || c1 == c2 || c2 == c0 {
                triangle += 1;
                continue;
            }
            typed_call!(
                super::FAMILY,
                0x00a8_2530,
                collect_triangle_weights(e, this, Ptr::new(map), Ptr::new(corners), lists)
            );
            let allowed = u32::from(most);
            let mut remaining = e.mem.u32(map + 0x0c);
            if remaining > allowed {
                loop {
                    let mut item = 0u32;
                    let mut bucket = 0u32;
                    while bucket < e.mem.u32(map + 4) {
                        let head = e.mem.u32(e.mem.u32(map + 8).wrapping_add(bucket * 4));
                        if head != 0 {
                            item = head;
                            break;
                        }
                        bucket += 1;
                    }
                    let mut minimum = x87_store32(x87_load32(e.mem.u32(POSITIVE_FLOAT_MAX)));
                    let mut minimum_bone = 0u32;
                    loop {
                        let value = x87_quiet_bits(e.mem.u32(item + 8));
                        let bone = e.mem.u32(item + 4);
                        let mut next = e.mem.u32(item);
                        if next == 0 {
                            let hash = e.vcall(map, MAP_KEY_TO_HASH_INDEX_SLOT, &args![bone]).u32();
                            let mut bucket = hash.wrapping_add(1);
                            while bucket < e.mem.u32(map + 4) {
                                let head = e.mem.u32(e.mem.u32(map + 8).wrapping_add(bucket * 4));
                                if head != 0 {
                                    next = head;
                                    break;
                                }
                                bucket += 1;
                            }
                        }
                        if x87_load32(minimum) > x87_load32(value) {
                            minimum = value;
                            minimum_bone = bone;
                        }
                        item = next;
                        if item == 0 {
                            break;
                        }
                    }
                    for corner in 0..3u32 {
                        let vertex = u16_at(e, corners + 2 * corner);
                        if touched.capacity == 0 {
                            let array = ni_alloc(e, 4);
                            ni_free(e, touched.array);
                            touched.array = array;
                            touched.capacity = 1;
                        }
                        e.mem.set_u32(touched.array, vertex);
                        let list =
                            lists_addr.wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
                        let positions = e.mem.u32(positions_at);
                        let mut position = u16_at(e, positions.wrapping_add(vertex * 2));
                        touched.count = 1;
                        let mut back = position;
                        while back != 0 {
                            let sorted = e.mem.u32(sorted_at);
                            let other = u16_at(e, sorted.wrapping_add(back * 2 - 2));
                            if typed_call!(
                                super::FAMILY,
                                0x00a6_6db0,
                                geometry_data::compare_vertices(e, data, other, vertex, 1)
                            ) != 0
                            {
                                break;
                            }
                            let other_list =
                                lists_addr.wrapping_add(other.wrapping_mul(INFLUENCE_LIST_STRIDE));
                            if same_bones(e, list, other_list) {
                                touched.add(e, other);
                            }
                            back -= 1;
                        }
                        while position < vertex_count.wrapping_sub(1) {
                            let sorted = e.mem.u32(sorted_at);
                            let other = u16_at(e, sorted.wrapping_add(position * 2 + 2));
                            if typed_call!(
                                super::FAMILY,
                                0x00a6_6db0,
                                geometry_data::compare_vertices(e, data, other, vertex, 1)
                            ) != 0
                            {
                                break;
                            }
                            let other_list =
                                lists_addr.wrapping_add(other.wrapping_mul(INFLUENCE_LIST_STRIDE));
                            if same_bones(e, list, other_list) {
                                touched.add(e, other);
                            }
                            position += 1;
                        }
                        let mut index = 0u32;
                        while index < touched.count {
                            let vertex = e.mem.u32(touched.array.wrapping_add(index * 4));
                            let list =
                                lists_addr.wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
                            let count = e.mem.u32(list + 8);
                            let pairs = e.mem.u32(list);
                            let found = (0..count).find(|&slot| {
                                e.mem.u32(pairs.wrapping_add(slot * INFLUENCE_PAIR_STRIDE))
                                    == minimum_bone
                            });
                            if let Some(slot) = found {
                                let mut at = slot;
                                while at < e.mem.u32(list + 8).wrapping_sub(1) {
                                    let pairs = e.mem.u32(list);
                                    let pair = pairs.wrapping_add(at * INFLUENCE_PAIR_STRIDE);
                                    let next_bone = e.mem.u32(pair + 8);
                                    e.mem.set_u32(pair, next_bone);
                                    let next_weight = e.mem.u32(pair + 0x0c);
                                    e.mem.set_u32(pair + 4, next_weight);
                                    at += 1;
                                }
                                let left = e.mem.u32(list + 8).wrapping_sub(1);
                                e.mem.set_u32(list + 8, left);
                                if left == 0 {
                                    let sorted = e.mem.u32(sorted_at);
                                    let positions = e.mem.u32(positions_at);
                                    finish_reduce_influences(
                                        e,
                                        map,
                                        sorted,
                                        positions,
                                        touched.array,
                                    );
                                    return false;
                                }
                                typed_call!(
                                    super::FAMILY,
                                    0x00a8_20e0,
                                    normalize_weights(e, Ptr::new(list))
                                );
                            }
                            index += 1;
                        }
                    }
                    remaining = remaining.wrapping_sub(1);
                    if remaining == allowed {
                        break;
                    }
                    map_remove_all(e, Ptr::new(map));
                    typed_call!(
                        super::FAMILY,
                        0x00a8_2530,
                        collect_triangle_weights(e, this, Ptr::new(map), Ptr::new(corners), lists)
                    );
                }
            }
            map_remove_all(e, Ptr::new(map));
            triangle += 1;
        }
        let limit = u32::from(keep);
        for vertex in 0..vertex_count {
            let list = lists_addr.wrapping_add(vertex * INFLUENCE_LIST_STRIDE);
            let count = e.mem.u32(list + 8);
            if count > limit {
                let pairs = e.mem.u32(list);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6f20,
                    crate::crt::sort::qsort(
                        e,
                        pairs,
                        count,
                        INFLUENCE_PAIR_STRIDE,
                        COMPARE_INFLUENCES
                    )
                );
                e.mem.set_u32(list + 8, limit);
                typed_call!(
                    super::FAMILY,
                    0x00a8_20e0,
                    normalize_weights(e, Ptr::new(list))
                );
            }
        }
        let sorted = e.mem.u32(sorted_at);
        let positions = e.mem.u32(positions_at);
        finish_reduce_influences(e, map, sorted, positions, touched.array);
        true
    })
}

// Typed from 00a83d40
pub fn build_bone_sets(e: &mut Engine, _this: Ptr, data: Ptr, lists: Ptr, sets: Ptr, words: Ptr) {
    let geometry = data.addr();
    let (lists_addr, out) = (lists.addr(), sets.addr());
    e.with_stack(8, |e, corners| {
        let corners = corners.addr();
        let triangles = u16_at(e, geometry + GEOM_TRIANGLE_COUNT);
        if !words.is_null() {
            let mut triangle = 0u32;
            while triangle < triangles {
                e.vcall(
                    geometry,
                    GET_TRIANGLE_SLOT,
                    &args![triangle, corners, corners + 2, corners + 4],
                );
                let word_of = |e: &Engine, corner: u32| {
                    let vertex = u16_at(e, corners + 2 * corner);
                    e.mem.u32(words.addr().wrapping_add(vertex * 4))
                };
                let tags = [word_of(e, 0), word_of(e, 1), word_of(e, 2)];
                for tag in tags {
                    let mut found = false;
                    let mut index = 0u32;
                    while index < e.mem.u32(out + 8) {
                        let set = e.mem.u32(e.mem.u32(out).wrapping_add(index * 4));
                        if e.mem.u32(set + 0x0c) == tag {
                            found = true;
                            add_triangle_bones(e, set, corners, lists_addr);
                        }
                        index += 1;
                    }
                    if found {
                        continue;
                    }
                    let set = new_bone_set(e);
                    e.mem.set_u32(set + 0x0c, tag);
                    add_triangle_bones(e, set, corners, lists_addr);
                    let capacity = e.mem.u32(out + 4);
                    if e.mem.u32(out + 8) == capacity {
                        let size = if capacity != 0 {
                            capacity.wrapping_mul(2)
                        } else {
                            1
                        };
                        set_realloc(e, out, size, 4);
                    }
                    let count = e.mem.u32(out + 8);
                    e.mem.set_u32(e.mem.u32(out).wrapping_add(count * 4), set);
                    e.mem.set_u32(out + 8, count.wrapping_add(1));
                }
                triangle += 1;
                if triangle >= u16_at(e, geometry + GEOM_TRIANGLE_COUNT) {
                    break;
                }
            }
            return;
        }
        let mut triangle = 0u32;
        while triangle < triangles {
            e.vcall(
                geometry,
                GET_TRIANGLE_SLOT,
                &args![triangle, corners, corners + 2, corners + 4],
            );
            let (c0, c1, c2) = (
                e.mem.u16(corners),
                e.mem.u16(corners + 2),
                e.mem.u16(corners + 4),
            );
            if c0 != c1 && c1 != c2 && c2 != c0 {
                let set = new_bone_set(e);
                for corner in 0..3u32 {
                    let vertex = u16_at(e, corners + 2 * corner);
                    let list = lists_addr.wrapping_add(vertex.wrapping_mul(INFLUENCE_LIST_STRIDE));
                    let count = e.mem.u32(list + 8);
                    for index in 0..count {
                        let bone = u16_at(
                            e,
                            e.mem
                                .u32(list)
                                .wrapping_add(index.wrapping_mul(INFLUENCE_PAIR_STRIDE)),
                        );
                        add_bone(e, set, bone);
                    }
                }
                let array = e.mem.u32(set);
                let count = e.mem.u32(set + 8);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6f20,
                    crate::crt::sort::qsort(e, array, count, 2, COMPARE_U16)
                );
                let mut index = 0u32;
                while index < e.mem.u32(out + 8) {
                    let other = e.mem.u32(e.mem.u32(out).wrapping_add(index * 4));
                    if typed_call!(
                        super::FAMILY,
                        0x00a8_2190,
                        bone_set_is_subset(e, Ptr::new(other), Ptr::new(set))
                    ) {
                        delete_bone_set(e, set);
                        break;
                    }
                    if typed_call!(
                        super::FAMILY,
                        0x00a8_2190,
                        bone_set_is_subset(e, Ptr::new(set), Ptr::new(other))
                    ) {
                        delete_bone_set(e, other);
                        set_remove_word(e, out, index);
                    } else {
                        index += 1;
                    }
                }
                let count = e.mem.u32(out + 8);
                if index == count {
                    let capacity = e.mem.u32(out + 4);
                    if count == capacity {
                        let size = if capacity != 0 {
                            capacity.wrapping_mul(2)
                        } else {
                            1
                        };
                        e.call(WORD_SET_REALLOC, &args![out, size]);
                    }
                    let count = e.mem.u32(out + 8);
                    e.mem.set_u32(e.mem.u32(out).wrapping_add(count * 4), set);
                    e.mem.set_u32(out + 8, count.wrapping_add(1));
                }
            }
            triangle += 1;
        }
    });
}

// Typed from 00a84310
#[allow(clippy::too_many_arguments)]
pub fn assign_partitions(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    _unused: u32,
    most: u8,
    lists: Ptr,
    sets: Ptr,
    partitions_at: Ptr,
    words: Ptr,
) -> bool {
    let geometry = data.addr();
    let s = sets.addr();
    let triangles = u16_at(e, geometry + GEOM_TRIANGLE_COUNT);
    typed_call!(
        super::FAMILY,
        0x00a8_3d40,
        build_bone_sets(e, this, data, lists, sets, words)
    );
    typed_call!(
        super::FAMILY,
        0x00a8_39d0,
        merge_bone_sets(e, this, most, sets)
    );
    let partitions = ni_alloc(e, triangles * 4);
    e.mem.set_u32(partitions_at.addr(), partitions);
    let used = ni_alloc(e, e.mem.u32(s + 8));
    let partition_of = |e: &mut Engine, triangle: u32, value: u32| {
        let array = e.mem.u32(partitions_at.addr());
        e.mem.set_u32(array.wrapping_add(triangle * 4), value);
    };
    let ok = e.with_stack(0x1c, |e, frame| {
        let map = frame.addr();
        let found = map + 0x10;
        let corners = map + 0x14;
        let word_of = |e: &Engine, corner: u32| {
            let vertex = u16_at(e, corners + 2 * corner);
            e.mem.u32(words.addr().wrapping_add(vertex * 4))
        };
        if !words.is_null() {
            init_stack_hash_map(e, map, INT_MAP_BASE_VTABLE, INT_MAP_VTABLE);
            let mut index = 0u32;
            while index < e.mem.u32(s + 8) {
                let set = e.mem.u32(e.mem.u32(s).wrapping_add(index * 4));
                let tag = e.mem.u32(set + 0x0c);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00b5_7ea0,
                    crate::dispatch::object_callbacks::set_at_initialize_slot(
                        e,
                        Ptr::new(map),
                        tag,
                        index
                    )
                );
                index += 1;
            }
            let mut triangle = 0u32;
            while triangle < triangles {
                e.vcall(
                    geometry,
                    GET_TRIANGLE_SLOT,
                    &args![triangle, corners, corners + 2, corners + 4],
                );
                e.mem.set_u32(found, u32::MAX);
                let (w1, w0) = (word_of(e, 1), word_of(e, 0));
                let w2 = word_of(e, 2);
                if w0 == w1 && w1 == w2 && w0 == w2 {
                    engine_core::typed_call!(
                        crate::animation::FAMILY,
                        0x00a5_3c30,
                        crate::animation::sequence_map::pointer_map_get_at(
                            e,
                            crate::word_as(map),
                            crate::word_as(w0),
                            crate::word_as(found)
                        )
                    );
                    let value = e.mem.u32(found);
                    if value != u32::MAX {
                        partition_of(e, triangle, value);
                    }
                } else {
                    let s0 = i32::from_ne_bytes(w0.to_ne_bytes());
                    let s1 = i32::from_ne_bytes(w1.to_ne_bytes());
                    let s2 = i32::from_ne_bytes(w2.to_ne_bytes());
                    let low = if s1 < s2 { s1 } else { s2 };
                    let mut key = if s0 < low {
                        w0
                    } else {
                        u32::from_ne_bytes(low.to_ne_bytes())
                    };
                    let high = if s1 > s2 { s1 } else { s2 };
                    let high = if s0 > high { s0 } else { high };
                    if high > 100 {
                        key = u32::from_ne_bytes(high.to_ne_bytes());
                    }
                    let bucket = e.vcall(map, MAP_KEY_TO_HASH_INDEX_SLOT, &args![key]).u32();
                    let mut item = e.mem.u32(e.mem.u32(map + 8).wrapping_add(bucket * 4));
                    while item != 0 {
                        let item_key = e.mem.u32(item + 4);
                        if e.vcall(map, MAP_IS_KEYS_EQUAL_SLOT, &args![key, item_key])
                            .bool()
                        {
                            let value = e.mem.u32(item + 8);
                            if value != u32::MAX {
                                partition_of(e, triangle, value);
                            }
                            break;
                        }
                        item = e.mem.u32(item);
                    }
                }
                let (w1, w0) = (word_of(e, 1), word_of(e, 0));
                if w0 != w1 {
                    let w2 = word_of(e, 2);
                    if w1 != w2 && w0 != w2 {
                        destroy_int_map(e, map);
                        return false;
                    }
                }
                triangle += 1;
            }
            destroy_int_map(e, map);
            return true;
        }
        let mut index = 0u32;
        while index < e.mem.u32(s + 8) {
            e.mem.set_u8(used.wrapping_add(index), 0);
            index += 1;
        }
        for triangle in 0..triangles {
            e.vcall(
                geometry,
                GET_TRIANGLE_SLOT,
                &args![triangle, corners, corners + 2, corners + 4],
            );
            let (c0, c1, c2) = (
                e.mem.u16(corners),
                e.mem.u16(corners + 2),
                e.mem.u16(corners + 4),
            );
            if c0 == c1 || c1 == c2 || c2 == c0 {
                partition_of(e, triangle, u32::MAX);
                continue;
            }
            let mut set = typed_call!(
                super::FAMILY,
                0x00a8_2c90,
                find_matching_bone_set(e, sets, Ptr::new(corners), lists, Ptr::new(used), 1)
            );
            if set < 0 {
                set = typed_call!(
                    super::FAMILY,
                    0x00a8_2c90,
                    find_matching_bone_set(e, sets, Ptr::new(corners), lists, Ptr::new(used), 0)
                );
            }
            partition_of(e, triangle, u32::from_ne_bytes(set.to_ne_bytes()));
        }
        let mut index = 0u32;
        while index < e.mem.u32(s + 8) {
            if e.mem.u8(used.wrapping_add(index)) != 0 {
                index += 1;
                continue;
            }
            set_remove_word(e, s, index);
            let last = e.mem.u32(s + 8);
            for triangle in 0..triangles {
                let array = e.mem.u32(partitions_at.addr());
                let at = array.wrapping_add(triangle * 4);
                if e.mem.u32(at) == last {
                    e.mem.set_u32(at, index);
                }
            }
        }
        true
    });
    if !ok {
        return false;
    }
    let count = e.mem.u32(s + 8);
    e.mem.set_u32(this.addr() + FIELD_PARTITIONS, count);
    ni_free(e, used);
    true
}

// Typed from 00a833a0
pub fn set_init(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0u32, 4, 8] {
        e.mem.set_u32(this.addr() + offset, 0);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_1c20, partition_strip_index_count(Ptr) -> u32),
        entry!(0x00a8_1c90, partition_is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_1f90, construct(Ptr) -> Ptr),
        entry!(0x00a8_1fb0, create_object() -> Ptr),
        entry!(0x00a8_1fe0, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a8_1ff0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a8_2050, bone_weight_map_set_at(Ptr, u32, f32)),
        entry!(0x00a8_20d0, get_rtti() -> Ptr),
        entry!(0x00a8_20e0, normalize_weights(Ptr)),
        entry!(0x00a8_2190, bone_set_is_subset(Ptr, Ptr) -> bool),
        entry!(0x00a8_21f0, bone_set_contains_list(Ptr, Ptr) -> bool),
        entry!(0x00a8_2250, merge_iterator_step(Ptr) -> u16),
        entry!(0x00a8_22d0, partition_build_vertex_map(Ptr, Ptr, Ptr) -> Ptr),
        entry!(0x00a8_2400, partition_build_tri_list(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a8_24d0, destruct(Ptr)),
        entry!(0x00a8_2530, collect_triangle_weights(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a8_2600, bone_weight_map_set_value(Ptr, Ptr, u32, f32)),
        entry!(0x00a8_2620, bone_weight_map_delete_item(Ptr, Ptr)),
        entry!(0x00a8_2670, bone_weight_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_26b0, influence_set_realloc(Ptr, u32)),
        entry!(0x00a8_2710, u16_set_realloc(Ptr, u32)),
        entry!(0x00a8_2770, bone_set_union_size(Ptr, Ptr) -> u32),
        entry!(0x00a8_27f0, bone_set_union_into(Ptr, Ptr)),
        entry!(0x00a8_2890, bone_set_contains_triangle(Ptr, Ptr, Ptr) -> bool),
        entry!(
            0x00a8_28d0,
            partition_fill(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u8, u8, u32)
        ),
        entry!(0x00a8_2c70, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_2c90, find_matching_bone_set(Ptr, Ptr, Ptr, Ptr, u8) -> i32),
        entry!(0x00a8_2cf0, bone_weight_map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00a8_2d30, add_matching_indices(Ptr, u32, Ptr, u32)),
        entry!(0x00a8_2d90, partition_load_binary(Ptr, Ptr)),
        entry!(0x00a8_30d0, partition_save_binary(Ptr, Ptr)),
        entry!(0x00a8_33a0, set_init(Ptr) -> Ptr),
        entry!(0x00a8_33b0, reduce_influences(Ptr, Ptr, u8, u8, Ptr) -> bool),
        entry!(0x00a8_39d0, merge_bone_sets(Ptr, u8, Ptr)),
        entry!(0x00a8_3c30, load_binary(Ptr, Ptr)),
        entry!(0x00a8_3ce0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_3d40, build_bone_sets(Ptr, Ptr, Ptr, Ptr, Ptr)),
        entry!(0x00a8_4310, assign_partitions(Ptr, Ptr, u32, u8, Ptr, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00a8_46e0, get_viewer_strings(Ptr, Ptr)),
    ]
}
