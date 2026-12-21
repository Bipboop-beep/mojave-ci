//! Location array insertion and removal, plus the smoother's scratch storage.
//! As in the translations, only normal completion is modeled.
use super::{layout::SimpleArray, FAMILY};
use engine_core::prelude::*;
const ELEMENT_SIZE: u32 = 0x28;
const SCRAP_ARRAY_VTABLE: u32 = 0x0106_d864;
const SCRAP_HEAP_OFFSET: u32 = 0x10;
const SLOT_ALLOCATE: u32 = 4;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;

fn move_locations(e: &mut Engine, array: Ptr<SimpleArray>, dst: u32, src: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x0069_28a0,
        super::search::move_elements_40(e, array, dst, src, count)
    );
}
fn construct_slot(e: &mut Engine, array: Ptr<SimpleArray>, slot: u32) {
    typed_call!(
        FAMILY,
        0x006d_00a0,
        super::arrays::construct_d00a0(e, Ptr::new(array.addr()), slot, 1u32)
    );
}
fn discard_slots(e: &mut Engine, array: Ptr<SimpleArray>, slot: u32, count: u32) {
    typed_call!(
        FAMILY,
        0x006a_c070,
        super::search::destruct_elements_28(e, Ptr::new(array.addr()), slot, count)
    );
}
fn replace_storage(e: &mut Engine, array: Ptr<SimpleArray>, buffer: u32, capacity: u32) {
    typed_call!(FAMILY, 0x006a_8500, super::search::free_data(e, array));
    e.set(array, SimpleArray::data, buffer);
    e.set(array, SimpleArray::capacity, capacity);
}
fn element(base: u32, index: u32) -> u32 {
    base.wrapping_add(index.wrapping_mul(ELEMENT_SIZE))
}

// Typed from 006f28a0
pub fn insert_location(e: &mut Engine, this: Ptr<SimpleArray>, index: u32, item: Ptr) {
    let size = e.get(this, SimpleArray::size);
    if index == size {
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_f1b0,
            crate::pathing::pathbuilder::location_array_add(e, this, item)
        );
        return;
    }
    if typed_call!(
        crate::scene::FAMILY,
        0x0043_8b90,
        crate::scene::helpers::array_is_full(e, Ptr::new(this.addr()))
    ) {
        let capacity = typed_call!(
            crate::scene::FAMILY,
            0x009a_3910,
            crate::scene::helpers::array_next_capacity(e, Ptr::new(this.addr()))
        );
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        move_locations(e, this, buffer, old, index);
        construct_slot(e, this, element(buffer, index));
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        move_locations(
            e,
            this,
            element(buffer, index).wrapping_add(ELEMENT_SIZE),
            element(old, index),
            size.wrapping_sub(index),
        );
        replace_storage(e, this, buffer, capacity);
    } else {
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        move_locations(
            e,
            this,
            element(old, index).wrapping_add(ELEMENT_SIZE),
            element(old, index),
            size.wrapping_sub(index),
        );
        let old = e.get(this, SimpleArray::data);
        construct_slot(e, this, element(old, index));
    }
    let size = e.get(this, SimpleArray::size);
    e.set(this, SimpleArray::size, size.wrapping_add(1));
    let buffer = e.get(this, SimpleArray::data);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_cce0,
        crate::pathing::location::assign(
            e,
            Ptr::new(element(buffer, index)),
            Ptr::new(item.addr())
        )
    );
}

// Typed from 006f29e0
pub fn remove_locations(
    e: &mut Engine,
    this: Ptr<SimpleArray>,
    index: u32,
    count: u32,
    shrink: u8,
) {
    let size = e.get(this, SimpleArray::size);
    if count >= size {
        typed_call!(
            crate::pathing::FAMILY,
            0x006a_c010,
            crate::pathing::search::array_clear_sized(e, this, shrink)
        );
        return;
    }
    if shrink != 0
        && typed_call!(
            crate::pathing::FAMILY,
            0x006f_3170,
            crate::pathing::search::smoother_array_should_shrink(e, this)
        )
    {
        // Reallocation moves size - count, including the prefix already copied.
        let capacity = typed_call!(
            crate::misc_arrays::FAMILY,
            0x0086_9600,
            crate::misc_arrays::arrays::fn_00869600(e, Ptr::new(this.addr()))
        );
        let buffer = e.vcall(this.addr(), SLOT_ALLOCATE, &args![capacity]).u32();
        let old = e.get(this, SimpleArray::data);
        move_locations(e, this, buffer, old, index);
        let old = e.get(this, SimpleArray::data);
        discard_slots(e, this, element(old, index), count);
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        move_locations(
            e,
            this,
            element(buffer, index),
            element(element(old, index), count),
            size.wrapping_sub(count),
        );
        replace_storage(e, this, buffer, capacity);
    } else {
        let old = e.get(this, SimpleArray::data);
        discard_slots(e, this, element(old, index), count);
        let size = e.get(this, SimpleArray::size);
        let old = e.get(this, SimpleArray::data);
        move_locations(
            e,
            this,
            element(old, index),
            element(element(old, index), count),
            size.wrapping_sub(index).wrapping_sub(count),
        );
    }
    let size = e.get(this, SimpleArray::size);
    e.set(this, SimpleArray::size, size.wrapping_sub(count));
}

// Typed from 006f2b30
pub fn construct_scratch(e: &mut Engine, this: Ptr<SimpleArray>) -> Ptr<SimpleArray> {
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_f180,
        crate::pathing::pathbuilder::location_array_new(e, this)
    );
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    let manager = typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e,)
    )
    .addr();
    let heap = e.call(GET_THREAD_SCRAP_HEAP, &args![manager]).u32();
    e.mem.set_u32(this.addr() + SCRAP_HEAP_OFFSET, heap);
    typed_call!(
        crate::pathing::FAMILY,
        0x006d_0140,
        crate::pathing::arrays::init_d0140(e, this, 0u32, 0u32)
    );
    this
}

// Typed from 006f2bb0
pub fn destroy_scratch(e: &mut Engine, this: Ptr<SimpleArray>) {
    e.mem.set_u32(this.addr(), SCRAP_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_c010,
        crate::pathing::search::array_clear_sized(e, this, 1u8)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_bfc0,
        crate::pathing::search::location_array_drop(e, this)
    );
}

/// This unit's translated functions, by exe address.

// Typed from 006ed100
pub fn construct_smoother(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 8));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x14));
    let initial = x87_quiet_bits(e.mem.u32(0x0101_e340));
    e.mem.set_u32(base + 0x2c, initial);
    typed_call!(
        FAMILY,
        0x006b_bc30,
        super::obstacle_cutter::scrap_heap_ctor(e, Ptr::new(base + 0x30))
    );
    // Each array receives its own copy of the scratch allocator argument.
    for (offset, constructor) in [
        (0x40u32, 0x006f_2630u32),
        (0x54, 0x006f_2630),
        (0x68, 0x006f_2750),
        (0x7c, 0x006f_2750),
        (0x90, 0x006f_2510),
    ] {
        let allocator = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x30));
        e.call(constructor, &args![base + offset, 0u32, 0u32, allocator]);
    }
    typed_call!(
        FAMILY,
        0x006f_2b30,
        construct_scratch(e, Ptr::new(base + 0xa4))
    );
    this
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x006e_d100,construct_smoother(Ptr)->Ptr),
        entry!(0x006f_28a0, insert_location(Ptr<SimpleArray>, u32, Ptr)),
        entry!(
            0x006f_29e0,
            remove_locations(Ptr<SimpleArray>, u32, u32, u8)
        ),
        entry!(
            0x006f_2b30,
            construct_scratch(Ptr<SimpleArray>) -> Ptr<SimpleArray>
        ),
        entry!(0x006f_2bb0, destroy_scratch(Ptr<SimpleArray>)),
    ]
}
