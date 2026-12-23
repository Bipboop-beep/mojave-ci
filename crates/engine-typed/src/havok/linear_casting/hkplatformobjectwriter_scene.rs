use crate::havok::collision_builders::hkpbroadphaseviewer_dispatch::allocator;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HOST_RULES: u32 = 0x011b_7b88;

const WRITER_VTABLE: u32 = 0x010e_a370;

const DEEP_COPY_TABLE: u32 = 0x0126_cae8;

// Typed from 00e02bb0
pub fn hk_platform_object_writer_construct(e: &mut Engine, this: Ptr, rules: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u16(me + 6, 1);
    e.mem.set_u32(me, WRITER_VTABLE);
    let pool = allocator(e);
    let converter = e.vcall(pool, 4, &args![0x18u32]).u32();
    e.mem.set_u16(converter + 4, 0x18);
    let made = e.with_stack(4, |e, copy| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00dc_1680,
            crate::havok::lifecycle::hk_structure_layout_hk_structure_layout_ov2(
                e,
                crate::word_as(copy),
                crate::word_as(HOST_RULES)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e0_3120, crate::havok::memory_and_packfiles::hkobjectcopier_scene::constructor_and_destructor(e,crate::word_as(Ptr::<()>::new(converter)),crate::word_as(copy),crate::word_as(rules),crate::word_as(2u32)); registers Ptr::<()>::new(converter), copy, rules, 2u32)
        .ptr::<()>()
        .addr()
    });
    e.mem.set_u32(me + 8, made);
    let layout = typed_call!(
        FAMILY,
        0x00e0_2a70,
        crate::havok::methods::hk_platform_object_writer_get_layout(e, this)
    );
    let same = (0..4).all(|byte| e.mem.u8(layout + byte) == e.mem.u8(HOST_RULES + byte));
    if same {
        e.mem.set_u32(me + 0xc, 0);
        return this;
    }
    let pool = allocator(e);
    let block = e.vcall(pool, 4, &args![0x24u32]).u32();
    if block == 0 {
        e.mem.set_u32(me + 0xc, 0);
        return this;
    }
    let cache = typed_call!(
        FAMILY,
        0x00e0_2de0,
        crate::havok::linear_casting::hkplatformobjectwriter_scene::hk_platform_object_writer_cache_construct(
            e,
            Ptr::new(block)
        )
    )
    .cast::<()>();
    e.mem.set_u32(me + 0xc, cache.addr());
    this
}

// Typed from 00e02cb0
pub fn hk_platform_object_writer_cache_get(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    layout: u32,
) -> u32 {
    let me = this.addr();
    let found = e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), key);
        let missing = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1980, crate::havok::components::hk_map_base_u32_get(e,crate::word_as(this),crate::word_as(key),crate::word_as(value)); registers this, key, value).u32();
        (missing == 0).then(|| e.mem.u32(value.addr()))
    });
    if let Some(copy) = found {
        return copy;
    }
    let copy = engine_core::typed_call!(crate::havok::FAMILY, 0x00e4_afe0, crate::havok::command_and_memory_ops::hkdeepcopier_object_copy::hk_deep_copier_deep_copy(e,crate::word_as(key),crate::word_as(DEEP_COPY_TABLE),crate::word_as(this),crate::word_as(0u32),crate::word_as(0u32),crate::word_as(0u32)); registers key, DEEP_COPY_TABLE, this, 0u32, 0u32, 0u32)
        .u32();
    let array = me + 0x18;
    let pool = allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(pool), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(4));
    e.mem.set_u32(slot, copy);
    e.mem
        .set_u32(array + 4, e.mem.u32(array + 4).wrapping_add(1));
    typed_call!(
        FAMILY,
        0x00dc_1bb0,
        crate::havok::methods::invoke_map_find_key(e, layout, copy, me + 0xc, 1u32)
    );
    copy
}

// Typed from 00e02d40
pub fn hk_platform_object_writer_cache_destruct(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut index = 0u32;
    if (e.mem.i32(me + 0x1c)) > 0 {
        loop {
            let copy = e
                .mem
                .u32(e.mem.u32(me + 0x18).wrapping_add(index.wrapping_mul(4)));
            let pool = allocator(e);
            typed_call!(
                FAMILY,
                0x00c8_56c0,
                crate::havok::world_shapes::hk_memory_router_easy_free(e, pool, copy)
            );
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(me + 0x1c) {
                break;
            }
        }
    }
    let pool = allocator(e);
    let capacity = e.mem.u32(me + 0x20);
    e.mem.set_u32(me + 0x1c, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(4);
        let data = e.mem.u32(me + 0x18);
        e.vcall(pool, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x20, 0x8000_0000);
    let second = me + 0xc;
    let pool = allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(second),
            crate::word_as(pool)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words second);
    let pool = allocator(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(this),
            crate::word_as(pool)
        )
    );
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

// Typed from 00e02de0
pub fn hk_platform_object_writer_cache_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let me = this.addr();
    for map in [me, me + 0xc] {
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let pool = allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1fe0,
            crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_reserve(
                e,
                crate::word_as(map),
                crate::word_as(pool),
                crate::word_as(0u32)
            )
        );
    }
    e.mem.set_u32(me + 0x18, 0);
    e.mem.set_u32(me + 0x1c, 0);
    e.mem.set_u32(me + 0x20, 0x8000_0000);
    this
}
