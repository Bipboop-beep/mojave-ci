//! Pathing message free-list operations, path smoother constructor, and
//! `BSScrapArray<PathingLocation, 1024>` helpers from batch `unplaced-a-012`.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use super::layout::{PathingLocation, SimpleArray};
use super::{
    arrays, location, manager_result, obstacle_cutter, pathbuilder, placement_new, search, FAMILY,
};
use crate::{crt, dispatch, draw_f, misc_arrays, scene};

const STATIC_FREE_LIST_VTABLE: u32 = 0x0106_d798;
const FREE_LIST_VTABLE: u32 = 0x0106_d7a0;
const FREE_LIST_LOCK: u32 = 0x4;
const FREE_LIST_HEAD: u32 = 0x8;
const FREE_LIST_ELEMENTS: u32 = 0xc;
const MESSAGE_ELEMENT_SIZE: u32 = 0xc;
const MESSAGE_ELEMENT_NEXT: u32 = 0x8;
const STATIC_FREE_LIST_COUNT: u32 = 0x100;

const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const ELEMENT_DESTRUCTOR: u32 = 0x0048_3710;
const ELEMENT_CONSTRUCTOR: u32 = 0x006e_d0e0;

const SMOOTHER_FLOAT_GLOBAL: u32 = 0x0101_e340;
const MEMBER_CONSTRUCT_F2630: u32 = 0x006f_2630;
const MEMBER_CONSTRUCT_F2750: u32 = 0x006f_2750;
const MEMBER_CONSTRUCT_F2510: u32 = 0x006f_2510;

const LOCATION_ELEMENT_SIZE: u32 = 0x28;
const LOCATION_SCRAP_ARRAY_VTABLE: u32 = 0x0106_d864;
const SCRAP_HEAP_OFFSET: u32 = 0x10;
const SLOT_ALLOCATE: u32 = 0x04;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;

fn acquire_free_list_lock(e: &mut Engine, base: u32) {
    let lock = Ptr::new(base.wrapping_add(FREE_LIST_LOCK));
    while typed_call!(
        dispatch::FAMILY,
        0x0043_b460,
        dispatch::refs::compare_exchange(e, lock, 0, 1)
    ) != 0
    {}
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
}

fn release_free_list_lock(e: &mut Engine, base: u32) {
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    let lock = Ptr::new(base.wrapping_add(FREE_LIST_LOCK));
    typed_call!(
        dispatch::FAMILY,
        0x0043_b460,
        dispatch::refs::compare_exchange(e, lock, 1, 0)
    );
}

#[inline]
fn location_element(base: u32, index: u32) -> u32 {
    base.wrapping_add(index.wrapping_mul(LOCATION_ELEMENT_SIZE))
}

// Typed from 006ecd60
/// Pops the head element from `BSTFreeList<ActorPathingMessage>` into `out` under its spinlock.
pub fn free_list_pop(e: &mut Engine, this: Ptr, out: Ptr) -> bool {
    let base = this.addr();
    acquire_free_list_lock(e, base);
    let taken = if e.mem.u32(base.wrapping_add(FREE_LIST_HEAD)) != 0 {
        let head = e.mem.u32(base.wrapping_add(FREE_LIST_HEAD));
        e.mem.set_u32(out.addr(), head);
        let elem = e.mem.u32(out.addr());
        let next = e.mem.u32(elem.wrapping_add(MESSAGE_ELEMENT_NEXT));
        e.mem.set_u32(base.wrapping_add(FREE_LIST_HEAD), next);
        let elem = e.mem.u32(out.addr());
        e.mem.set_u32(elem.wrapping_add(MESSAGE_ELEMENT_NEXT), 0);
        true
    } else {
        e.mem.set_u32(out.addr(), 0);
        false
    };
    release_free_list_lock(e, base);
    taken
}

// Typed from 006ece00
/// Destroys and placement-copies an 8-byte pathing message from `source` into `this`.
pub fn message_replace(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, this.addr())
    );
    let place = typed_call!(
        FAMILY,
        0x006e_6da0,
        placement_new::placement_new(e, 8, this.addr())
    );
    if place != 0 {
        typed_call!(
            FAMILY,
            0x006e_aa00,
            manager_result::completion_copy(e, Ptr::new(place), source)
        )
    } else {
        Ptr::NULL
    }
}

// Typed from 006ece90
/// Constructs `BSTStaticFreeList<ActorPathingMessage, 256>` and chains its 256 elements.
pub fn static_free_list_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x006e_d010, free_list_ctor(e, this));
    e.mem.set_u32(this.addr(), STATIC_FREE_LIST_VTABLE);
    let elements = this.addr().wrapping_add(FREE_LIST_ELEMENTS);
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![
            elements,
            MESSAGE_ELEMENT_SIZE,
            STATIC_FREE_LIST_COUNT,
            ELEMENT_CONSTRUCTOR,
            ELEMENT_DESTRUCTOR
        ],
    );
    typed_call!(
        FAMILY,
        0x006e_d040,
        free_list_chain_elements(e, this, STATIC_FREE_LIST_COUNT, elements)
    );
    this
}

// Typed from 006ecf20
/// Destructor body of `BSTFreeList<ActorPathingMessage>`: restores its vtable.
pub fn free_list_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FREE_LIST_VTABLE);
}

// Typed from 006ecf40
/// Scalar deleting destructor of `BSTFreeList<ActorPathingMessage>`.
pub fn free_list_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_cf20, free_list_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 006ecf70
/// Scalar deleting destructor of `BSTStaticFreeList<ActorPathingMessage, 256>`.
pub fn static_free_list_scalar_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x006e_cfa0, static_free_list_dtor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            draw_f::FAMILY,
            0x0040_1030,
            draw_f::memory::operator_delete(e, this)
        );
    }
    this
}

// Typed from 006ecfa0
/// Destructor body of `BSTStaticFreeList<ActorPathingMessage, 256>`.
pub fn static_free_list_dtor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), STATIC_FREE_LIST_VTABLE);
    typed_call!(
        crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(this.addr().wrapping_add(FREE_LIST_ELEMENTS)),
            MESSAGE_ELEMENT_SIZE,
            STATIC_FREE_LIST_COUNT as i32,
            ELEMENT_DESTRUCTOR,
        )
    );
    typed_call!(FAMILY, 0x006e_cf20, free_list_dtor(e, this));
}

// Typed from 006ed010
/// Constructs `BSTFreeList<ActorPathingMessage>` with zeroed lock and head.
pub fn free_list_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, FREE_LIST_VTABLE);
    e.mem.set_u32(base.wrapping_add(FREE_LIST_LOCK), 0);
    e.mem.set_u32(base.wrapping_add(FREE_LIST_HEAD), 0);
    this
}

// Typed from 006ed040
/// Links `count` contiguous 12-byte nodes starting at `elements` onto the free list under its lock.
pub fn free_list_chain_elements(e: &mut Engine, this: Ptr, count: u32, elements: u32) {
    let base = this.addr();
    e.mem.set_u32(base.wrapping_add(FREE_LIST_HEAD), elements);
    acquire_free_list_lock(e, base);
    let mut index = 0u32;
    let mut elem = elements;
    while index < count.wrapping_sub(1) {
        e.mem.set_u32(
            elem.wrapping_add(MESSAGE_ELEMENT_NEXT),
            elem.wrapping_add(MESSAGE_ELEMENT_SIZE),
        );
        index = index.wrapping_add(1);
        elem = elem.wrapping_add(MESSAGE_ELEMENT_SIZE);
    }
    e.mem.set_u32(elem.wrapping_add(MESSAGE_ELEMENT_NEXT), 0);
    release_free_list_lock(e, base);
}

// Typed from 006ed0e0
/// Element constructor for `BSTStaticFreeList<ActorPathingMessage, 256>`: clears the next link.
pub fn free_list_element_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem
        .set_u32(this.addr().wrapping_add(MESSAGE_ELEMENT_NEXT), 0);
    this
}

// Typed from 006ed100
/// Constructs the path smoother helper object: points, float limit, scrap heap, and member arrays.
pub fn smoother_state_ctor(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x8));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x14));
    let limit = x87_quiet_bits(e.mem.u32(SMOOTHER_FLOAT_GLOBAL));
    e.mem.set_u32(base + 0x2c, limit);
    typed_call!(
        FAMILY,
        0x006b_bc30,
        obstacle_cutter::scrap_heap_ctor(e, Ptr::new(base + 0x30))
    );
    for (offset, ctor) in [
        (0x40u32, MEMBER_CONSTRUCT_F2630),
        (0x54, MEMBER_CONSTRUCT_F2630),
        (0x68, MEMBER_CONSTRUCT_F2750),
        (0x7c, MEMBER_CONSTRUCT_F2750),
        (0x90, MEMBER_CONSTRUCT_F2510),
    ] {
        let heap = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x30));
        crate::call_one_of!(e, ctor, (base + offset, 0u32, 0u32, heap); (crate::ai::FAMILY, 0x006f_2510, crate::ai::ai_059::fn_006f2510), (crate::ai::FAMILY, 0x006f_2630, crate::ai::ai_059::fn_006f2630), (crate::ai::FAMILY, 0x006f_2750, crate::ai::ai_059::fn_006f2750));
    }
    typed_call!(
        FAMILY,
        0x006f_2b30,
        location_scrap_array_ctor(e, Ptr::new(base + 0xa4))
    );
    this
}

// Typed from 006f28a0
/// Inserts a `PathingLocation` copy into a `BSSimpleArray<PathingLocation>` at `index`.
pub fn location_array_insert(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, item: Ptr) {
    let size = e.get(this, SimpleArray::size);
    if index == size {
        typed_call!(
            FAMILY,
            0x006c_f1b0,
            pathbuilder::location_array_add(e, this, item)
        );
        return;
    }
    if typed_call!(
        scene::FAMILY,
        0x0043_8b90,
        scene::helpers::array_is_full(e, this.cast())
    ) {
        let capacity = typed_call!(
            scene::FAMILY,
            0x009a_3910,
            scene::helpers::array_next_capacity(e, this.cast())
        );
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(e, this, buffer, old, index)
        );
        typed_call!(
            FAMILY,
            0x006d_00a0,
            arrays::construct_d00a0(e, this.cast(), location_element(buffer, index), 1)
        );
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(
                e,
                this,
                location_element(buffer, index).wrapping_add(LOCATION_ELEMENT_SIZE),
                location_element(old, index),
                size.wrapping_sub(index),
            )
        );
        typed_call!(FAMILY, 0x006a_8500, search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else {
        let size = e.get(this, SimpleArray::size);
        let source = e.get(this, SimpleArray::data);
        let destination = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(
                e,
                this,
                location_element(destination, index).wrapping_add(LOCATION_ELEMENT_SIZE),
                location_element(source, index),
                size.wrapping_sub(index),
            )
        );
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006d_00a0,
            arrays::construct_d00a0(e, this.cast(), location_element(old, index), 1)
        );
    }
    let size = e.get(this, SimpleArray::size);
    e.set(this, SimpleArray::size, size.wrapping_add(1));
    let buffer = e.get(this, SimpleArray::data);
    typed_call!(
        FAMILY,
        0x006d_cce0,
        location::assign(
            e,
            Ptr::<PathingLocation>::new(location_element(buffer, index)),
            item.cast(),
        )
    );
}

// Typed from 006f29e0
/// Removes `count` `PathingLocation` elements starting at `index`, optionally shrinking storage.
pub fn location_array_remove(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    index: u32,
    count: u32,
    shrink: u8,
) {
    let size = e.get(this, SimpleArray::size);
    if count >= size {
        typed_call!(
            FAMILY,
            0x006a_c010,
            search::array_clear_sized(e, this, shrink)
        );
        return;
    }
    if shrink != 0
        && typed_call!(
            FAMILY,
            0x006f_3170,
            search::smoother_array_should_shrink(e, this)
        )
    {
        let capacity = typed_call!(
            misc_arrays::FAMILY,
            0x0086_9600,
            misc_arrays::arrays::fn_00869600(e, this.cast())
        );
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(e, this, buffer, old, index)
        );
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006a_c070,
            search::destruct_elements_28(e, this.cast(), location_element(old, index), count)
        );
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(
                e,
                this,
                location_element(buffer, index),
                location_element(location_element(old, index), count),
                size.wrapping_sub(count),
            )
        );
        typed_call!(FAMILY, 0x006a_8500, search::free_data(e, this));
        e.set(this, SimpleArray::data, buffer);
        e.set(this, SimpleArray::capacity, capacity);
    } else {
        let old = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x006a_c070,
            search::destruct_elements_28(e, this.cast(), location_element(old, index), count)
        );
        let size = e.get(this, SimpleArray::size);
        let source = e.get(this, SimpleArray::data);
        let destination = e.get(this, SimpleArray::data);
        typed_call!(
            FAMILY,
            0x0069_28a0,
            search::move_elements_40(
                e,
                this,
                location_element(destination, index),
                location_element(location_element(source, index), count),
                size.wrapping_sub(index).wrapping_sub(count),
            )
        );
    }
    let size = e.get(this, SimpleArray::size);
    e.set(this, SimpleArray::size, size.wrapping_sub(count));
}

// Typed from 006f2b30
/// Constructs `BSScrapArray<PathingLocation, 1024>` bound to the current thread's scrap heap.
pub fn location_scrap_array_ctor(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    typed_call!(
        FAMILY,
        0x006c_f180,
        pathbuilder::location_array_new(e, this)
    );
    e.mem.set_u32(this.addr(), LOCATION_SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        draw_f::FAMILY,
        0x0040_1020,
        draw_f::memory::memory_manager(e)
    );
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem
        .set_u32(this.addr().wrapping_add(SCRAP_HEAP_OFFSET), heap);
    typed_call!(FAMILY, 0x006d_0140, arrays::init_d0140(e, this, 0, 0));
    this
}

// Typed from 006f2bb0
/// Destructor body of `BSScrapArray<PathingLocation, 1024>`.
pub fn location_scrap_array_dtor(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.mem.set_u32(this.addr(), LOCATION_SCRAP_ARRAY_VTABLE);
    typed_call!(FAMILY, 0x006a_c010, search::array_clear_sized(e, this, 1));
    typed_call!(FAMILY, 0x006a_bfc0, search::location_array_drop(e, this));
}

/// Registered native entries for this batch's pathing functions.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_cd60, free_list_pop(Ptr, Ptr) -> bool),
        entry!(0x006e_ce00, message_replace(Ptr, Ptr) -> Ptr),
        entry!(0x006e_ce90, static_free_list_ctor(Ptr) -> Ptr),
        entry!(0x006e_cf20, free_list_dtor(Ptr)),
        entry!(0x006e_cf40, free_list_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_cf70, static_free_list_scalar_delete(Ptr, u32) -> Ptr),
        entry!(0x006e_cfa0, static_free_list_dtor(Ptr)),
        entry!(0x006e_d010, free_list_ctor(Ptr) -> Ptr),
        entry!(0x006e_d040, free_list_chain_elements(Ptr, u32, u32)),
        entry!(0x006e_d0e0, free_list_element_ctor(Ptr) -> Ptr),
        entry!(0x006e_d100, smoother_state_ctor(Ptr) -> Ptr),
        entry!(
            0x006f_28a0,
            location_array_insert(Ptr<SimpleArray>, u32, Ptr)
        ),
        entry!(
            0x006f_29e0,
            location_array_remove(Ptr<SimpleArray>, u32, u32, u8)
        ),
        entry!(
            0x006f_2b30,
            location_scrap_array_ctor(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_2bb0, location_scrap_array_dtor(Ptr<SimpleArray>)),
    ]
}
