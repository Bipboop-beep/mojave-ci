//! The queue of counted objects released at frame end.
use super::{deferred, FAMILY};
use crate::nimain::helpers::{add_ref, release_ref as release};
use crate::{crt, dispatch, interface, scene};
use engine_core::prelude::*;
use engine_core::types::NiTArray;
const GLOBAL_ARRAY: u32 = 0x0120_2e20;
const GUARD: u32 = 0x0120_2e40;
const GUARD_COUNT: u32 = GUARD + 4;
const NULL_POINTER_VALUE: u32 = 0x0120_2e14;
const NULL_POINTER_GUARD: u32 = 0x0120_2e18;
const TIME_BUDGET: u32 = 0x011a_f758;
const CRITICAL_SECTION: u32 = 0x011f_4380;
const GET_TICK_COUNT: u32 = 0x00fd_f060;
const SMART_POINTER_DESTRUCTOR: u32 = 0x00ae_9290;
const VTABLE: u32 = 0x010c_1c5c;

fn lock(e: &mut Engine) {
    typed_call!(
        dispatch::FAMILY,
        0x0040_fbf0,
        dispatch::refs::lock(e, Ptr::new(GUARD), 0)
    );
}
fn guard_leave(e: &mut Engine) {
    let nesting = e.mem.u32(GUARD_COUNT).wrapping_sub(1);
    e.mem.set_u32(GUARD_COUNT, nesting);
    if nesting == 0 {
        e.mem.set_u32(GUARD, 0);
    }
}
fn slot_address(e: &Engine, array: Ptr<NiTArray>, index: u32) -> u32 {
    e.get(array, NiTArray::m_pBase)
        .wrapping_add(index.wrapping_mul(4))
}
fn assign(e: &mut Engine, slot: u32, source: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00c4_6270,
        scene::frame::pointer_assign_from(e, Ptr::new(slot), source)
    );
}
fn clear_slot(e: &mut Engine, array: Ptr<NiTArray>, index: u32) {
    let slot = slot_address(e, array, index);
    e.with_stack(4, |e, zero| assign(e, slot, zero));
}

// Typed from 00c457e0
pub fn delete_node(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        scene::FAMILY,
        0x00c5_faa0,
        scene::bsninode::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0xb0)
        );
    }
    this
}

// Typed from 00c45830
pub fn enqueue(e: &mut Engine, object: Ptr) {
    lock(e);
    e.with_stack(4, |e, holder| {
        e.mem.set_u32(holder.addr(), object.addr());
        if !object.is_null() {
            add_ref(e, object.addr());
        }
        typed_call!(
            FAMILY,
            0x00c4_5e00,
            append(e, Ptr::new(GLOBAL_ARRAY), holder)
        );
        let held = e.mem.u32(holder.addr());
        if held != 0 {
            release(e, held);
        }
    });
    guard_leave(e);
}

// Typed from 00c458f0
pub fn trim(e: &mut Engine) {
    lock(e);
    let array = Ptr::new(GLOBAL_ARRAY);
    let start = e.call(GET_TICK_COUNT, &args![]).u32();
    let mut deadline = start.wrapping_add(e.mem.u32(TIME_BUDGET));
    let mut now = 0u32;
    let mut remaining = u32::from(e.get(array, NiTArray::m_usESize));
    if remaining > 200 {
        deadline = deadline.wrapping_add(1000);
    }
    while remaining != 0 && now < deadline {
        e.with_stack(4, |e, removed| {
            typed_call!(
                FAMILY,
                0x00c4_5e50,
                remove(e, array, removed, remaining - 1)
            );
            let object = e.mem.u32(removed.addr());
            if object != 0 {
                release(e, object);
            }
        });
        now = e.call(GET_TICK_COUNT, &args![]).u32();
        remaining -= 1;
    }
    if remaining == 0 {
        typed_call!(FAMILY, 0x00c4_5a80, shrink(e));
    }
    guard_leave(e);
}

// Typed from 00c459d0
pub fn flush(e: &mut Engine, try_only: bool) {
    let held = if try_only {
        typed_call!(
            interface::FAMILY,
            0x0078_d200,
            interface::methods::loadingmenu_test_current_thread_id(e, Ptr::new(GUARD))
        )
    } else {
        lock(e);
        true
    };
    if held {
        let entered = e.call(0x00fd_f1b0, &args![CRITICAL_SECTION]).u32() != 0;
        if entered {
            typed_call!(FAMILY, 0x00c4_6080, clear(e, Ptr::new(GLOBAL_ARRAY)));
            typed_call!(FAMILY, 0x00c4_5a80, shrink(e));
            e.call(0x00fd_f100, &args![CRITICAL_SECTION]);
        }
        guard_leave(e);
    }
}

// Typed from 00c45a80
pub fn shrink(e: &mut Engine) {
    let array = Ptr::new(GLOBAL_ARRAY);
    if e.get(array, NiTArray::m_usSize) > 100 {
        typed_call!(FAMILY, 0x00c4_5b20, resize(e, array, 100));
    }
}

// Typed from 00c45ab0
pub fn empty(e: &mut Engine) -> bool {
    e.get(Ptr::<NiTArray>::new(GLOBAL_ARRAY), NiTArray::m_usESize) == 0
}

// Typed from 00c45ad0
pub fn count(e: &mut Engine) -> u16 {
    e.get(Ptr::<NiTArray>::new(GLOBAL_ARRAY), NiTArray::m_usESize)
}

// Typed from 00c45ae0
pub fn reserve(e: &mut Engine, size: u32) {
    let array = Ptr::new(GLOBAL_ARRAY);
    if u32::from(e.get(array, NiTArray::m_usSize)) < size {
        typed_call!(FAMILY, 0x00c4_5b20, resize(e, array, size));
    }
}

// Typed from 00c45b10
pub fn set_growth(e: &mut Engine, grow_by: u16) {
    e.set(
        Ptr::<NiTArray>::new(GLOBAL_ARRAY),
        NiTArray::m_usGrowBy,
        grow_by,
    );
}

// Typed from 00c45b20
pub fn resize(e: &mut Engine, this: Ptr<NiTArray>, new_max: u32) {
    if new_max == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    if new_max < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = crt::low_half(new_max);
        while index < e.get(this, NiTArray::m_usSize) {
            let slot = slot_address(e, this, u32::from(index));
            if e.mem.u32(slot) != 0 {
                clear_slot(e, this, u32::from(index));
                let count = e.get(this, NiTArray::m_usESize).wrapping_sub(1);
                e.set(this, NiTArray::m_usESize, count);
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, crt::low_half(new_max));
    }
    let old_base = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, crt::low_half(new_max));
    if new_max != 0 {
        let capacity = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let fresh = typed_call!(FAMILY, 0x00c4_6170, allocate_slots(e, capacity));
        e.set(this, NiTArray::m_pBase, fresh.addr());
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let destination = slot_address(e, this, u32::from(index));
            let source = old_base.wrapping_add((u32::from(index)).wrapping_mul(4));
            assign(e, destination, Ptr::new(source));
            index = index.wrapping_add(1);
        }
        index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            clear_slot(e, this, u32::from(index));
            index = index.wrapping_add(1);
        }
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    if old_base != 0 {
        typed_call!(FAMILY, 0x00c4_6420, destroy_slots(e, Ptr::new(old_base), 3));
    }
}

// Typed from 00c45e00
pub fn append(e: &mut Engine, this: Ptr<NiTArray>, holder: Ptr) -> u32 {
    let index = u32::from(e.get(this, NiTArray::m_usSize));
    if index >= u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x00c4_5b20,
            resize(e, this, grow_by.wrapping_add(index))
        );
    }
    typed_call!(FAMILY, 0x00c4_62f0, set_at(e, this, index, holder));
    index
}

// Typed from 00c45e50
pub fn remove(e: &mut Engine, this: Ptr<NiTArray>, out: Ptr, index: u32) -> Ptr {
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.mem.set_u32(out.addr(), 0);
        return out;
    }
    let element = e.mem.u32(slot_address(e, this, index));
    if element != 0 {
        add_ref(e, element);
    }
    clear_slot(e, this, index);
    if element != 0 {
        let count = e.get(this, NiTArray::m_usESize).wrapping_sub(1);
        e.set(this, NiTArray::m_usESize, count);
    }
    let size = e.get(this, NiTArray::m_usSize);
    if index == u32::from(size.wrapping_sub(1)) {
        e.set(this, NiTArray::m_usSize, size.wrapping_sub(1));
    }
    e.mem.set_u32(out.addr(), element);
    let result = e.mem.u32(out.addr());
    if result != 0 {
        add_ref(e, result);
    }
    if element != 0 {
        release(e, element);
    }
    out
}

// Typed from 00c46080
pub fn clear(e: &mut Engine, this: Ptr<NiTArray>) {
    let mut index = 0u16;
    while index < e.get(this, NiTArray::m_usSize) {
        clear_slot(e, this, u32::from(index));
        index = index.wrapping_add(1);
    }
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

// Typed from 00c46170
pub fn allocate_slots(e: &mut Engine, count: u32) -> Ptr {
    let size = count.saturating_mul(4).saturating_add(4);
    let block = dispatch::tile::allocate(e, size);
    if block == 0 {
        return Ptr::NULL;
    }
    e.mem.set_u32(block, count);
    e.call(
        0x00ec_782f,
        &args![
            block + 4,
            4u32,
            count,
            0x00c4_6230u32,
            SMART_POINTER_DESTRUCTOR
        ],
    );
    Ptr::new(block + 4)
}

// Typed from 00c462f0
pub fn set_at(e: &mut Engine, this: Ptr<NiTArray>, index: u32, holder: Ptr) {
    if e.mem.u32(NULL_POINTER_GUARD) & 1 == 0 {
        let guard = e.mem.u32(NULL_POINTER_GUARD) | 1;
        e.mem.set_u32(NULL_POINTER_GUARD, guard);
        e.mem.set_u32(NULL_POINTER_VALUE, 0);
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(0x00fd_d690))
        );
    }
    let null_value = e.mem.u32(NULL_POINTER_VALUE);
    let new_is_set = e.mem.u32(holder.addr()) != null_value;
    if index < u32::from(e.get(this, NiTArray::m_usSize)) {
        let old_is_set = e.mem.u32(slot_address(e, this, index)) != null_value;
        if !new_is_set {
            if old_is_set {
                let count = e.get(this, NiTArray::m_usESize).wrapping_sub(1);
                e.set(this, NiTArray::m_usESize, count);
            }
        } else if !old_is_set {
            let count = e.get(this, NiTArray::m_usESize).wrapping_add(1);
            e.set(this, NiTArray::m_usESize, count);
        }
    } else {
        e.set(
            this,
            NiTArray::m_usSize,
            crt::low_half(index.wrapping_add(1)),
        );
        if new_is_set {
            let count = e.get(this, NiTArray::m_usESize).wrapping_add(1);
            e.set(this, NiTArray::m_usESize, count);
        }
    }
    let slot = slot_address(e, this, index);
    assign(e, slot, holder);
}

// Typed from 00c46420
pub fn destroy_slots(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let block = if flags & 2 != 0 {
        let base = this.addr().wrapping_sub(4);
        let size = e.mem.i32(base);
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(e, this, 4, size, SMART_POINTER_DESTRUCTOR)
        );
        base
    } else {
        let object = e.mem.u32(this.addr());
        release(e, object);
        this.addr()
    };
    if flags & 1 != 0 {
        dispatch::tile::deallocate(e, block);
    }
    Ptr::new(block)
}

// Typed from 00c464c0
pub fn delete_array(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    let base = e.mem.u32(this.addr().wrapping_add(4));
    if base != 0 {
        typed_call!(FAMILY, 0x00c4_6420, destroy_slots(e, Ptr::new(base), 3));
    }
    crate::shader::program_factory::free_mm_if_deleting(e, this, flags)
}

// Typed from 00c46530
pub fn construct(e: &mut Engine, this: Ptr, max_size: u16, grow_by: u16) -> Ptr {
    crate::misc_arrays::arrays::construct_array(
        e,
        this.cast(),
        u32::from(max_size),
        u32::from(grow_by),
        VTABLE,
        |e, n| typed_call!(FAMILY, 0x00c4_6170, allocate_slots(e, n)).addr(),
    )
    .cast()
}

// Typed from 00c44e20
pub fn destroy_temp_nodes(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0101_78bc);
    typed_call!(scene::FAMILY, 0x00a5_e930, scene::node::node_drop(e, this));
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_4e20, deferred::destroy_temp_nodes(Ptr)),
        entry!(0x00c4_57e0, deferred::delete_node(Ptr, u32) -> Ptr),
        entry!(0x00c4_5830, deferred::enqueue(Ptr)),
        entry!(0x00c4_58f0, deferred::trim()),
        entry!(0x00c4_59d0, deferred::flush(bool)),
        entry!(0x00c4_5a80, deferred::shrink()),
        entry!(0x00c4_5ab0, deferred::empty() -> bool),
        entry!(0x00c4_5ad0, deferred::count() -> u16),
        entry!(0x00c4_5ae0, deferred::reserve(u32)),
        entry!(0x00c4_5b10, deferred::set_growth(u16)),
        entry!(0x00c4_5b20, deferred::resize(Ptr<NiTArray>, u32)),
        entry!(0x00c4_5e00, deferred::append(Ptr<NiTArray>, Ptr) -> u32),
        entry!(
            0x00c4_5e50,
            deferred::remove(Ptr<NiTArray>, Ptr, u32) -> Ptr
        ),
        entry!(0x00c4_6080, deferred::clear(Ptr<NiTArray>)),
        entry!(0x00c4_6170, deferred::allocate_slots(u32) -> Ptr),
        entry!(0x00c4_62f0, deferred::set_at(Ptr<NiTArray>, u32, Ptr)),
        entry!(0x00c4_6420, deferred::destroy_slots(Ptr, u32) -> Ptr),
        entry!(0x00c4_64c0, deferred::delete_array(Ptr, u32) -> Ptr),
        entry!(0x00c4_6530, deferred::construct(Ptr, u16, u16) -> Ptr),
    ]
}
