//! The fixed-size free list used for pathing messages. The head and each
//! element's link are guest pointers, protected by the pool's exchange lock.
use super::FAMILY;
use engine_core::prelude::*;

const BASE_VTABLE: u32 = 0x0106_d7a0;
const POOL_VTABLE: u32 = 0x0106_d798;
const CAPACITY: u32 = 256;
const STRIDE: u32 = 12;
const LINK: u32 = 8;
const HEAD: u32 = 8;
const ELEMENT_CTOR: u32 = 0x006e_d0e0;
const ELEMENT_DTOR: u32 = 0x0048_3710;

fn exchange_lock(e: &mut Engine, pool: Ptr, expected: i32, desired: i32) -> i32 {
    let lock = Ptr::new(pool.addr().wrapping_add(4));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b460,
        crate::dispatch::refs::compare_exchange(e, lock, expected, desired)
    )
}

fn acquire_pool(e: &mut Engine, pool: Ptr) {
    while exchange_lock(e, pool, 0, 1) != 0 {}
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
}
fn release_pool(e: &mut Engine, pool: Ptr) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    exchange_lock(e, pool, 1, 0);
}

// Typed from 006ecd60
pub fn take_message(e: &mut Engine, pool: Ptr, out: Ptr) -> bool {
    acquire_pool(e, pool);
    let slot = pool.addr().wrapping_add(HEAD);
    let head = e.mem.u32(slot);
    e.mem.set_u32(out.addr(), head);
    if head != 0 {
        let next = e.mem.u32(head.wrapping_add(LINK));
        e.mem.set_u32(slot, next);
        // The destination may itself point at the pool head.
        let taken = e.mem.u32(out.addr());
        e.mem.set_u32(taken.wrapping_add(LINK), 0);
    }
    release_pool(e, pool);
    head != 0
}

// Typed from 006ece00
pub fn replace_message(e: &mut Engine, node: Ptr, source: Ptr) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, node.addr())
    );
    let address = typed_call!(
        FAMILY,
        0x006e_6da0,
        super::placement_new::placement_new(e, 8u32, node.addr())
    );
    if address == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x006e_aa00,
        super::manager_result::completion_copy(e, Ptr::new(address), source)
    )
}

// Typed from 006ece90
pub fn construct_pool(e: &mut Engine, pool: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006e_d010, construct_list(e, pool));
    e.mem.set_u32(pool.addr(), POOL_VTABLE);
    let elements = pool.addr() + 12;
    e.call(
        0x00ec_782f,
        &args![elements, STRIDE, CAPACITY, ELEMENT_CTOR, ELEMENT_DTOR],
    );
    typed_call!(
        FAMILY,
        0x006e_d040,
        link_elements(e, pool, CAPACITY, elements)
    );
    pool
}

// Typed from 006ecf20
pub fn destroy_list(e: &mut Engine, pool: Ptr) {
    e.mem.set_u32(pool.addr(), BASE_VTABLE);
}

fn free_if_owned(e: &mut Engine, pool: Ptr, flags: u32) -> Ptr {
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, pool)
        );
    }
    pool
}

// Typed from 006ecf40
pub fn delete_list(e: &mut Engine, pool: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x006e_cf20,destroy_list(e,pool); inline);
    free_if_owned(e, pool, flags)
}

// Typed from 006ecf70
pub fn delete_pool(e: &mut Engine, pool: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY,0x006e_cfa0,destroy_pool(e,pool); inline);
    free_if_owned(e, pool, flags)
}

// Typed from 006ecfa0
pub fn destroy_pool(e: &mut Engine, pool: Ptr) {
    e.mem.set_u32(pool.addr(), POOL_VTABLE);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(pool.addr().wrapping_add(12)),
            STRIDE,
            CAPACITY as i32,
            ELEMENT_DTOR
        )
    );
    typed_call!(FAMILY,0x006e_cf20,destroy_list(e,pool); inline);
}

// Typed from 006ed010
pub fn construct_list(e: &mut Engine, pool: Ptr) -> Ptr {
    e.mem.set_u32(pool.addr(), BASE_VTABLE);
    e.mem.set_u32(pool.addr().wrapping_add(4), 0);
    e.mem.set_u32(pool.addr().wrapping_add(HEAD), 0);
    pool
}

// Typed from 006ed040
pub fn link_elements(e: &mut Engine, pool: Ptr, count: u32, elements: u32) {
    e.mem.set_u32(pool.addr().wrapping_add(HEAD), elements);
    acquire_pool(e, pool);
    let mut current = elements;
    for _ in 0..count.wrapping_sub(1) {
        let next = current.wrapping_add(STRIDE);
        e.mem.set_u32(current.wrapping_add(LINK), next);
        current = next;
    }
    e.mem.set_u32(current.wrapping_add(LINK), 0);
    release_pool(e, pool);
}

// Typed from 006ed0e0
pub fn initialize_message(e: &mut Engine, node: Ptr) -> Ptr {
    e.mem.set_u32(node.addr().wrapping_add(LINK), 0);
    node
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_cd60, take_message(Ptr, Ptr) -> bool),
        entry!(0x006e_ce00, replace_message(Ptr, Ptr) -> Ptr),
        entry!(0x006e_ce90, construct_pool(Ptr) -> Ptr),
        entry!(0x006e_cf20, destroy_list(Ptr)),
        entry!(0x006e_cf40, delete_list(Ptr, u32) -> Ptr),
        entry!(0x006e_cf70, delete_pool(Ptr, u32) -> Ptr),
        entry!(0x006e_cfa0, destroy_pool(Ptr)),
        entry!(0x006e_d010, construct_list(Ptr) -> Ptr),
        entry!(0x006e_d040, link_elements(Ptr, u32, u32)),
        entry!(0x006e_d0e0, initialize_message(Ptr) -> Ptr),
    ]
}
