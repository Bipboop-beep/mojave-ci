//! `NiBackToFrontAccumulator` (and `NiAccumulator` constructor): lifecycle, depth-sort,
//! quicksort pivot/partition, rendering pass, object registration and cloning.

use super::helpers::{
    drain_pointer_list_to_pool, ni_alloc, ni_free, ni_new, ni_sized_delete, POOL_FREE_LIST,
    POOL_LOCK, POOL_LOCK_COUNT,
};
use super::layout::{NiBackToFrontAccumulator, NiTListItem, NiTPointerList};
use super::object;
use super::quaternion::ld;
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiBackToFrontAccumulator` RTTI, vtables, size and globals.
const NI_BACK_TO_FRONT_ACCUMULATOR_RTTI: u32 = 0x011f_6058;
const NI_BACK_TO_FRONT_ACCUMULATOR_VTABLE: u32 = 0x010a_23ac;
const NI_ACCUMULATOR_VTABLE: u32 = 0x010a_2304;
const NI_BACK_TO_FRONT_ACCUMULATOR_SIZE: u32 = 0x30;
const NI_ACCUMULATOR_CAMERA: u32 = 0x08;
pub(super) const DEFAULT_BOUND: u32 = 0x011f_4288;
pub(super) const RENDERER_OBJECT: u32 = 0x011f_4748;

/// Virtual slots on the accumulator (`Sort`) and geometry (`RenderImmediate`).
const SLOT_SORT: u32 = 0xa4;
pub(super) const SLOT_GEOMETRY_RENDER: u32 = 0xdc;

/// Camera world-direction offsets (`NiCamera`'s rotation column 0).
pub(super) const CAMERA_DIRECTION_OFFSETS: [u32; 3] = [0x68, 0x74, 0x80];

/// Grows `m_ppkItems` and `m_pfDepths` when `m_iNumItems > m_iMaxItems`.
pub(super) fn grow_sort_buffers(e: &mut Engine, this: Ptr<NiBackToFrontAccumulator>) {
    let items = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
    ni_free(e, items);
    let count = e.get(this, NiBackToFrontAccumulator::m_iNumItems);
    e.set(this, NiBackToFrontAccumulator::m_iMaxItems, count);
    let items = ni_alloc(e, (count as u32).wrapping_mul(4));
    let depths = e.get(this, NiBackToFrontAccumulator::m_pfDepths);
    e.set(this, NiBackToFrontAccumulator::m_ppkItems, items);
    ni_free(e, depths);
    let max = e.get(this, NiBackToFrontAccumulator::m_iMaxItems) as u32;
    let depths = ni_alloc(e, max.wrapping_mul(4));
    e.set(this, NiBackToFrontAccumulator::m_pfDepths, depths);
}

/// Computes `((y*dy + x*dx) + z*dz)` rounded to `f32` bits for a bound centre against `direction`.
pub(super) fn bound_dot_direction<R: Real>(e: &Engine, bound: u32, direction: [R; 3]) -> u32 {
    let y = ld::<R>(e, bound.wrapping_add(4)) * direction[1];
    let x = ld::<R>(e, bound) * direction[0];
    let sum = y + x;
    let z = ld::<R>(e, bound.wrapping_add(8)) * direction[2];
    (sum + z).store()
}

fn depth(e: &Engine, this: Ptr<NiBackToFrontAccumulator>, index: i32) -> f64 {
    let depths = e.get(this, NiBackToFrontAccumulator::m_pfDepths);
    let at = depths.wrapping_add((index as u32).wrapping_mul(4));
    x87_load32(e.mem.u32(at))
}

// Typed from 00aa0fc0
pub fn accumulator_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x00a5_d3a0,
        object::construct(e, this.cast())
    );
    e.mem.set_u32(this.addr(), NI_ACCUMULATOR_VTABLE);
    e.mem
        .set_u32(this.addr().wrapping_add(NI_ACCUMULATOR_CAMERA), 0);
    this
}

// Typed from 00aa0f00
pub fn construct(
    e: &mut Engine,
    this: Ptr<NiBackToFrontAccumulator>,
) -> Ptr<NiBackToFrontAccumulator> {
    typed_call!(
        super::FAMILY,
        0x00aa_0fc0,
        accumulator_construct(e, this.cast())
    );
    e.mem
        .set_u32(this.addr(), NI_BACK_TO_FRONT_ACCUMULATOR_VTABLE);
    let items: Ptr<NiTPointerList> = Ptr::new(this.addr().wrapping_add(0x0c));
    e.set(items, NiTPointerList::m_uiCount, 0);
    e.set(items, NiTPointerList::m_pkHead, 0);
    e.set(items, NiTPointerList::m_pkTail, 0);
    e.set(this, NiBackToFrontAccumulator::m_kItemsToSortAndRender, 0);
    e.set(this, NiBackToFrontAccumulator::m_iNumItems, 0);
    e.set(this, NiBackToFrontAccumulator::m_iMaxItems, 0);
    e.set(this, NiBackToFrontAccumulator::m_ppkItems, 0);
    e.set(this, NiBackToFrontAccumulator::m_pfDepths, 0);
    this
}

// Typed from 00aa0dc0
pub fn destruct(e: &mut Engine, this: Ptr<NiBackToFrontAccumulator>) {
    let items_array = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
    e.mem
        .set_u32(this.addr(), NI_BACK_TO_FRONT_ACCUMULATOR_VTABLE);
    ni_free(e, items_array);
    let depths = e.get(this, NiBackToFrontAccumulator::m_pfDepths);
    ni_free(e, depths);
    let list: Ptr<NiTPointerList> = Ptr::new(this.addr().wrapping_add(0x0c));
    drain_pointer_list_to_pool(e, list);
    typed_call!(
        crate::draw::FAMILY,
        0x00b7_1300,
        crate::draw::own::remove_all(e, list.addr())
    );
    e.mem.set_u32(this.addr(), NI_ACCUMULATOR_VTABLE);
    typed_call!(super::FAMILY, 0x00a5_d3d0, object::destruct(e, this.cast()));
}

// Typed from 00aa0e50
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_BACK_TO_FRONT_ACCUMULATOR_RTTI)
}

// Typed from 00aa0f30
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00aa_0dc0, destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_BACK_TO_FRONT_ACCUMULATOR_SIZE);
    }
    this
}

// Typed from 00aa0a20
pub fn choose_pivot(
    e: &mut Engine,
    this: Ptr<NiBackToFrontAccumulator>,
    left: i32,
    right: i32,
) -> f64 {
    let middle = left.wrapping_add(right) >> 1;
    let (l, m, r) = (
        depth(e, this, left),
        depth(e, this, middle),
        depth(e, this, right),
    );
    if m > l {
        if r > m {
            m
        } else if r > l {
            r
        } else {
            l
        }
    } else if r > l {
        l
    } else if r > m {
        r
    } else {
        m
    }
}

// Typed from 00aa0b40
pub fn sort_objects_by_depth(
    e: &mut Engine,
    this: Ptr<NiBackToFrontAccumulator>,
    mut left: i32,
    mut right: i32,
) {
    if right <= left {
        return;
    }
    loop {
        let pivot = typed_call!(
            super::FAMILY,
            0x00aa_0a20,
            choose_pivot(e, this, left, right)
        );
        let pivot = x87_load32(x87_store32(pivot));
        let mut low = left.wrapping_sub(1);
        let mut high = right.wrapping_add(1);
        loop {
            // Checked at `00aa0b84`: the high scan continues only while ordered `value > pivot`.
            loop {
                high = high.wrapping_sub(1);
                if depth(e, this, high) > pivot {
                    continue;
                }
                break;
            }
            // Checked at `00aa0b97`: the low scan continues only while ordered `value < pivot`.
            loop {
                low = low.wrapping_add(1);
                if depth(e, this, low) < pivot {
                    continue;
                }
                break;
            }
            if low >= high {
                break;
            }
            let items = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
            let low_at = items.wrapping_add((low as u32).wrapping_mul(4));
            let high_at = items.wrapping_add((high as u32).wrapping_mul(4));
            let low_item = e.mem.u32(low_at);
            let high_item = e.mem.u32(high_at);
            e.mem.set_u32(low_at, high_item);
            e.mem.set_u32(high_at, low_item);
            let depths = e.get(this, NiBackToFrontAccumulator::m_pfDepths);
            let low_at = depths.wrapping_add((low as u32).wrapping_mul(4));
            let high_at = depths.wrapping_add((high as u32).wrapping_mul(4));
            let saved = x87_quiet_bits(e.mem.u32(low_at));
            let moved = x87_quiet_bits(e.mem.u32(high_at));
            e.mem.set_u32(low_at, moved);
            e.mem.set_u32(high_at, saved);
        }
        if high == right {
            right = high.wrapping_sub(1);
        } else {
            typed_call!(
                super::FAMILY,
                0x00aa_0b40,
                sort_objects_by_depth(e, this, left, high)
            );
            left = high.wrapping_add(1);
        }
        if right <= left {
            return;
        }
    }
}

// Typed from 00aa0ae0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00ba_87d0,
        crate::dispatch::forward::forward_34(e, this, other)
    )
}

fn sort_in<R: Real>(e: &mut Engine, this: Ptr<NiBackToFrontAccumulator>) {
    let t = this.addr();
    if e.get(this, NiBackToFrontAccumulator::m_kItemsToSortAndRender) == 0 {
        e.set(
            this,
            NiBackToFrontAccumulator::m_kItemsToSortAndRender,
            t + 0xc,
        );
    }
    let list = e.get(this, NiBackToFrontAccumulator::m_kItemsToSortAndRender);
    let count = e.mem.u32(list + 8) as i32;
    e.set(this, NiBackToFrontAccumulator::m_iNumItems, count);
    if count == 0 {
        return;
    }
    if count > e.get(this, NiBackToFrontAccumulator::m_iMaxItems) {
        grow_sort_buffers(e, this);
    }
    let list = e.get(this, NiBackToFrontAccumulator::m_kItemsToSortAndRender);
    let mut node = e.mem.u32(list);
    let camera = e.mem.u32(t + NI_ACCUMULATOR_CAMERA);
    let direction = CAMERA_DIRECTION_OFFSETS.map(|offset| ld::<R>(e, camera + offset));
    let mut index = 0i32;
    if e.get(this, NiBackToFrontAccumulator::m_iNumItems) > 0 {
        loop {
            let items = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
            let element = e.mem.u32(node + 8);
            node = e.mem.u32(node);
            let slot = (index as u32).wrapping_mul(4);
            e.mem.set_u32(items + slot, element);
            let items = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
            let object = e.mem.u32(items + slot);
            let mut centre = e.mem.u32(object + 0x20);
            if centre == 0 {
                centre = DEFAULT_BOUND;
            }
            index += 1;
            let value = bound_dot_direction::<R>(e, centre, direction);
            let depths = e.get(this, NiBackToFrontAccumulator::m_pfDepths);
            e.mem.set_u32(depths + 4 * (index as u32 - 1), value);
            if index >= e.get(this, NiBackToFrontAccumulator::m_iNumItems) {
                break;
            }
        }
    }
    let last = e
        .get(this, NiBackToFrontAccumulator::m_iNumItems)
        .wrapping_sub(1);
    typed_call!(
        super::FAMILY,
        0x00aa_0b40,
        sort_objects_by_depth(e, this, 0, last)
    );
}

// Typed from 00aa0c00
pub fn sort(e: &mut Engine, this: Ptr<NiBackToFrontAccumulator>) {
    if float_precision() {
        sort_in::<Main24>(e, this);
    } else {
        sort_in::<f64>(e, this);
    }
}

// Typed from 00aa0d00
pub fn finish_accumulating(e: &mut Engine, this: Ptr<NiBackToFrontAccumulator>) {
    let renderer = e.global::<u32>(RENDERER_OBJECT);
    if renderer == 0 {
        return;
    }
    e.vcall(this.addr(), SLOT_SORT, &args![]);
    let mut current = e.get(this, NiBackToFrontAccumulator::m_iNumItems);
    e.set(this, NiBackToFrontAccumulator::m_iCurrItem, current);
    while current != 0 {
        current = current.wrapping_sub(1);
        e.set(this, NiBackToFrontAccumulator::m_iCurrItem, current);
        let items = e.get(this, NiBackToFrontAccumulator::m_ppkItems);
        let item = e
            .mem
            .u32(items.wrapping_add((current as u32).wrapping_mul(4)));
        if item == 0 {
            break;
        }
        e.vcall(item, SLOT_GEOMETRY_RENDER, &args![renderer]);
        current = e.get(this, NiBackToFrontAccumulator::m_iCurrItem);
    }
    let list: Ptr<NiTPointerList> = Ptr::new(this.addr() + 0xc);
    drain_pointer_list_to_pool(e, list);
    typed_call!(
        crate::draw::FAMILY,
        0x00aa_0fe0,
        crate::draw::packet::finish_accumulating(e, this.cast())
    );
}

// Typed from 00aa0e60
pub fn register_object_array(e: &mut Engine, this: Ptr, array: Ptr) {
    let count = e.mem.u32(array.addr() + 4);
    let list: Ptr<NiTPointerList> = Ptr::new(this.addr() + 0xc);
    let mut index = 0u32;
    while index < count {
        let object = e.mem.u32(e.mem.u32(array.addr()) + 4 * index);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fbf0,
            crate::dispatch::refs::lock(e, Ptr::new(POOL_LOCK), 0)
        );
        let mut node = e.mem.u32(POOL_FREE_LIST);
        if node == 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0043a080,
                crate::forms::forms_016::refill(e)
            );
            node = e.mem.u32(POOL_FREE_LIST);
        }
        let node: Ptr<NiTListItem> = Ptr::new(node);
        let next_free = e.get(node, NiTListItem::m_pkNext);
        e.mem.set_u32(POOL_FREE_LIST, next_free);
        e.set(node, NiTListItem::m_element, 0);
        e.set(node, NiTListItem::m_pkNext, 0);
        e.set(node, NiTListItem::m_pkPrev, 0);
        let lock_count = e.mem.u32(POOL_LOCK_COUNT).wrapping_sub(1);
        e.mem.set_u32(POOL_LOCK_COUNT, lock_count);
        if lock_count == 0 {
            e.mem.set_u32_release(POOL_LOCK, 0);
        }
        e.set(node, NiTListItem::m_element, object);
        e.set(node, NiTListItem::m_pkNext, 0);
        let tail = e.get(list, NiTPointerList::m_pkTail);
        e.set(node, NiTListItem::m_pkPrev, tail);
        let tail = e.get(list, NiTPointerList::m_pkTail);
        if tail != 0 {
            e.set(
                Ptr::<NiTListItem>::new(tail),
                NiTListItem::m_pkNext,
                node.addr(),
            );
        } else {
            e.set(list, NiTPointerList::m_pkHead, node.addr());
        }
        let total = e.get(list, NiTPointerList::m_uiCount).wrapping_add(1);
        e.set(list, NiTPointerList::m_uiCount, total);
        index += 1;
        e.set(list, NiTPointerList::m_pkTail, node.addr());
    }
}

// Typed from 00aa0f50
pub fn create_clone(e: &mut Engine, this: Ptr, cloning_process: Ptr) -> Ptr {
    let block = ni_new(e, NI_BACK_TO_FRONT_ACCUMULATOR_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00aa_0fc0,
            accumulator_construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, NI_BACK_TO_FRONT_ACCUMULATOR_VTABLE);
        for offset in [0x14u32, 0xc, 0x10, 0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(block + offset, 0);
        }
    }
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_1000,
        crate::animation::forwarding::ni_key_based_interpolator_copy_members(
            e,
            this,
            Ptr::new(block),
            cloning_process
        )
    );
    Ptr::new(block)
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00aa_0a20,
            choose_pivot(Ptr<NiBackToFrontAccumulator>, i32, i32) -> f64
        ),
        entry!(
            0x00aa_0b40,
            sort_objects_by_depth(Ptr<NiBackToFrontAccumulator>, i32, i32)
        ),
        entry!(0x00aa_0e50, get_rtti() -> Ptr),
        entry!(0x00aa_0f30, scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00aa_0fc0, accumulator_construct(Ptr) -> Ptr),
        entry!(
            0x00aa_0f00,
            construct(Ptr<NiBackToFrontAccumulator>) -> Ptr<NiBackToFrontAccumulator>
        ),
        entry!(0x00aa_0dc0, destruct(Ptr<NiBackToFrontAccumulator>)),
        entry!(0x00aa_0ae0, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00aa_0c00, sort(Ptr<NiBackToFrontAccumulator>)),
        entry!(
            0x00aa_0d00,
            finish_accumulating(Ptr<NiBackToFrontAccumulator>)
        ),
        entry!(0x00aa_0e60, register_object_array(Ptr, Ptr)),
        entry!(0x00aa_0f50, create_clone(Ptr, Ptr) -> Ptr),
    ]
}
