use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SUB_OBJECT_1C: u32 = 0x1c;

const FRAME_INFO: u32 = 0xb00;

const MEMORY_ROUTER: u32 = 0xb0c;

const SOLVER_ALLOCATOR: u32 = 0xb30;

const CRITICAL_SECTION_B: u32 = 0x336c;

const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

const THREAD_MEMORIES: u32 = 0xc6c;

const THREAD_MEMORY_COUNT: u32 = 32;

const THREAD_MEMORY_SIZE: u32 = 0x138;

const CRITICAL_SECTION_A: u32 = 0xad0;

const SUB_OBJECT_8: u32 = 0x08;

const SYSTEM_ALLOCATOR_GLOBAL: u32 = 0x0126_86cc;

const VTABLE: u32 = 0x010c_ad74;

const VTABLE_AT_0AB8: u32 = 0x010c_ad3c;

// Typed from 00cd0830
pub fn hk_free_list_memory_system_thread_init(
    e: &mut Engine,
    this: Ptr,
    router: u32,
    name: u32,
    flags: u32,
) {
    let base = this.addr();
    let mut index = 0u32;
    if flags & 1 != 0 {
        e.call(ENTER_CRITICAL_SECTION, &args![base + CRITICAL_SECTION_B]);
        let mut flag = base + THREAD_MEMORIES + 0x12c;
        while e.mem.u8(flag) != 0 {
            index += 1;
            flag += THREAD_MEMORY_SIZE;
            if index >= THREAD_MEMORY_COUNT {
                break;
            }
        }
        if index < THREAD_MEMORY_COUNT {
            e.mem.set_u8(flag, 1);
        }
        e.call(LEAVE_CRITICAL_SECTION, &args![base + CRITICAL_SECTION_B]);
        let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
        e.mem.set_u32(record + 0x128, name);
        let word = e.mem.u32(base + 0xb08);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_c3a0,
            crate::havok::methods::hkthreadmemory_initialize_offset(
                e,
                crate::word_as(record),
                crate::word_as(word),
                crate::word_as(8u32)
            )
        );
        e.mem.set_u32(router + 0xc, 0);
        e.mem.set_u32(router + 0x10, record);
        e.mem.set_u32(router + 0x1c, word);
        let allocator = e.mem.u32(base + 4);
        e.mem.set_u32(router + 0x14, allocator);
        e.mem.set_u32(router + 0x18, 0);
        e.mem.set_u32(router + 0x20, index);
        e.mem.set_u32(router + 4, 0);
        e.mem.set_u32(router, 0);
        e.mem.set_u32(router + 8, 0);
    }
    if flags & 2 != 0 {
        let record_index = e.mem.u32(router + 0x20);
        let size = e.mem.u32(base + 0xb00);
        let record = base + THREAD_MEMORIES + record_index.wrapping_mul(THREAD_MEMORY_SIZE);
        if size != 0 {
            let buffer = e.vcall(base + SUB_OBJECT_1C, 4, &args![size]).u32();
            e.mem.set_u32(router + 4, buffer);
            e.mem.set_u32(router, buffer);
            e.mem.set_u32(router + 8, buffer.wrapping_add(size));
            e.mem.set_u32(record + 0x130, size);
            e.mem.set_u32(record + 0x134, router);
        }
        e.mem.set_u32(router + 0xc, record);
        e.mem.set_u32(router + 0x18, base + SOLVER_ALLOCATOR);
    }
}

// Typed from 00cd0a60
pub fn hk_free_list_memory_system_hk_free_list_memory_system(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + 4, 0);
    typed_call!(
        FAMILY,
        0x00d6_0500,
        crate::havok::methods::hkfreelistmemorysystem_construct(
            e,
            Ptr::new(base + SUB_OBJECT_8),
            0u32,
            0u32
        )
    );
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_0270, crate::havok::geometry_and_allocators::hkfreelistallocator_service::hk_free_list_allocator_hk_free_list_allocator(e,crate::word_as(base + SUB_OBJECT_1C),crate::word_as(base + SUB_OBJECT_8)));
    e.mem.set_u32(base + 0xab8, VTABLE_AT_0AB8);
    e.mem.set_u32(base + 0xac0, 0);
    e.mem.set_u32(base + 0xac4, 0);
    e.mem.set_u32(base + 0xac8, 0x8000_0000);
    e.mem.set_u32(base + 0xacc, 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            crate::word_as(base + CRITICAL_SECTION_A),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_bfa0,
        crate::havok::lifecycle::hk_memory_system_frame_info_frame_info(
            e,
            crate::word_as(base + FRAME_INFO)
        )
    );
    typed_call!(
        FAMILY,
        0x00c8_5770,
        crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
            e,
            Ptr::new(base + MEMORY_ROUTER)
        )
    );
    typed_call!(
        FAMILY,
        0x00d5_e900,
        crate::havok::collision_agents::hk_solver_allocator_hk_solver_allocator(
            e,
            Ptr::new(base + SOLVER_ALLOCATOR)
        )
    );
    for index in 0..THREAD_MEMORY_COUNT {
        let record = base + THREAD_MEMORIES + index * THREAD_MEMORY_SIZE;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_c720, crate::havok::strings_and_transforms::hkthreadmemory_service::hk_thread_memory_hk_thread_memory(e,crate::word_as(record)));
        e.mem.set_u32(record + 0x128, 0);
        e.mem.set_u8(record + 0x12c, 0);
        e.mem.set_u32(record + 0x130, 0);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            crate::word_as(base + CRITICAL_SECTION_B),
            crate::word_as(0u32)
        )
    );
    e.set_global(SYSTEM_ALLOCATOR_GLOBAL, base + SUB_OBJECT_1C);
    e.mem.set_u32(base + 0xb08, base + SUB_OBJECT_1C);
    this
}
