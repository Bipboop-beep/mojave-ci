//! `NiAlphaAccumulator`: RTTI, streaming thunks, equality, deleting destructor, cloning,
//! object registration and depth sorting.

use super::back_to_front_accumulator::{
    self, bound_dot_direction, grow_sort_buffers, CAMERA_DIRECTION_OFFSETS, DEFAULT_BOUND,
    RENDERER_OBJECT, SLOT_GEOMETRY_RENDER,
};
use super::helpers::{ni_new, ni_sized_delete};
use super::layout::NiBackToFrontAccumulator;
use super::quaternion::ld;
use crate::native::{float_precision, Main24, Real};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiAlphaAccumulator` RTTI, vtable, size and field offsets.
const NI_ALPHA_ACCUMULATOR_RTTI: u32 = 0x011f_5f74;
const NI_ALPHA_ACCUMULATOR_VTABLE: u32 = 0x010a_13ac;
const NI_ALPHA_ACCUMULATOR_SIZE: u32 = 0x34;
const CAMERA: u32 = 0x08;
const ITEMS: u32 = 0x0c;
const ITEMS_TO_SORT: u32 = 0x18;
const NUM_ITEMS: u32 = 0x1c;
const MAX_ITEMS: u32 = 0x20;
const ITEM_ARRAY: u32 = 0x24;
const DEPTHS: u32 = 0x28;
const OBSERVE_NO_SORT_HINT: u32 = 0x30;
const SORT_BY_CLOSEST_POINT: u32 = 0x31;
const INTERFACE_SORT: u32 = 0x32;

/// `NiGeometry` offsets checked during registration and depth sorting.
const GEOMETRY_BOUND: u32 = 0x20;
const GEOMETRY_FLAGS: u32 = 0x30;
const GEOMETRY_INTERFACE_DEPTH: u32 = 0x90;
const GEOMETRY_SORT_FLAGS_OWNER: u32 = 0x9c;

fn sorts(e: &Engine, this: u32, geometry: u32) -> bool {
    let owner = e.mem.u32(geometry.wrapping_add(GEOMETRY_SORT_FLAGS_OWNER));
    if e.mem.u8(owner.wrapping_add(0x18)) & 1 == 0 {
        return false;
    }
    if e.mem.u8(this.wrapping_add(OBSERVE_NO_SORT_HINT)) != 0
        && (e.mem.u16(owner.wrapping_add(0x18)) >> 13) & 1 != 0
    {
        return false;
    }
    (e.mem.u32(geometry.wrapping_add(GEOMETRY_FLAGS)) >> 6) & 1 == 0
}

// Typed from 00a9b480
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x00aa_0f00,
        back_to_front_accumulator::construct(e, this.cast())
    );
    e.mem.set_u8(base + SORT_BY_CLOSEST_POINT, 0);
    e.mem.set_u8(base + INTERFACE_SORT, 0);
    e.mem.set_u32(base, NI_ALPHA_ACCUMULATOR_VTABLE);
    e.mem.set_u8(base + OBSERVE_NO_SORT_HINT, 1);
    this
}

// Typed from 00a9b4a0
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), NI_ALPHA_ACCUMULATOR_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00aa_0dc0,
        back_to_front_accumulator::destruct(e, this.cast())
    );
}

// Typed from 00a9b4b0
pub fn create_object(e: &mut Engine) -> Ptr {
    let block = ni_new(e, NI_ALPHA_ACCUMULATOR_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        super::FAMILY,
        0x00aa_0f00,
        back_to_front_accumulator::construct(e, Ptr::new(block))
    );
    e.mem.set_u32(block, NI_ALPHA_ACCUMULATOR_VTABLE);
    e.mem.set_u8(block + OBSERVE_NO_SORT_HINT, 1);
    e.mem.set_u8(block + SORT_BY_CLOSEST_POINT, 0);
    e.mem.set_u8(block + INTERFACE_SORT, 0);
    Ptr::new(block)
}

// Typed from 00a9b530
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_ALPHA_ACCUMULATOR_RTTI)
}

// Typed from 00a9b4f0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00aa_0ac0,
        crate::animation::forwarding::ni_key_based_interpolator_load_binary(e, this, stream)
    );
}

// Typed from 00a9b500
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0ad0,
        crate::dispatch::forward::forward_31(e, this, stream)
    )
}

// Typed from 00a9b510
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    typed_call!(
        super::FAMILY,
        0x00aa_0ae0,
        back_to_front_accumulator::is_equal(e, this, other)
    )
}

// Typed from 00a9b540
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    e.mem.set_u32(this.addr(), NI_ALPHA_ACCUMULATOR_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00aa_0dc0,
        back_to_front_accumulator::destruct(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), NI_ALPHA_ACCUMULATOR_SIZE);
    }
    this
}

// Typed from 00a9b730
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, NI_ALPHA_ACCUMULATOR_SIZE);
    if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00aa_0f00,
            back_to_front_accumulator::construct(e, Ptr::new(block))
        );
        e.mem.set_u32(block, NI_ALPHA_ACCUMULATOR_VTABLE);
        e.mem.set_u8(block + OBSERVE_NO_SORT_HINT, 1);
        e.mem.set_u8(block + SORT_BY_CLOSEST_POINT, 0);
        e.mem.set_u8(block + INTERFACE_SORT, 0);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_0ab0,
        crate::dispatch::forward::forward_30(e, this, Ptr::new(block), cloning)
    );
    let hint = e.mem.u8(this.addr() + OBSERVE_NO_SORT_HINT);
    e.mem.set_u8(block.wrapping_add(OBSERVE_NO_SORT_HINT), hint);
    let closest = e.mem.u8(this.addr() + SORT_BY_CLOSEST_POINT);
    e.mem
        .set_u8(block.wrapping_add(SORT_BY_CLOSEST_POINT), closest);
    Ptr::new(block)
}

// Typed from 00a9b790
pub fn register_object_array(e: &mut Engine, this: Ptr, array: Ptr) {
    let base = this.addr();
    let renderer = e.mem.u32(RENDERER_OBJECT);
    let count = e.mem.u32(array.addr() + 4);
    let mut index = 0u32;
    while index < count {
        let elements = e.mem.u32(array.addr());
        let geometry = e.mem.u32(elements.wrapping_add(index.wrapping_mul(4)));
        if sorts(e, base, geometry) {
            let count_word = base + ITEMS + 8;
            let node = typed_call!(
                crate::draw_f::FAMILY,
                0x0043_a010,
                crate::draw_f::helpers::allocate_node(e, Ptr::new(count_word))
            )
            .addr();
            e.mem.set_u32(node + 8, geometry);
            e.mem.set_u32(node, 0);
            let tail = e.mem.u32(base + ITEMS + 4);
            e.mem.set_u32(node + 4, tail);
            let tail = e.mem.u32(base + ITEMS + 4);
            let total = e.mem.u32(count_word).wrapping_add(1);
            if tail != 0 {
                e.mem.set_u32(tail, node);
                e.mem.set_u32(count_word, total);
                e.mem.set_u32(base + ITEMS + 4, node);
            } else {
                e.mem.set_u32(count_word, total);
                e.mem.set_u32(base + ITEMS, node);
                e.mem.set_u32(base + ITEMS + 4, node);
            }
        } else {
            e.vcall(geometry, SLOT_GEOMETRY_RENDER, &args![renderer]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00a9b850
pub fn register_object(e: &mut Engine, this: Ptr, geometry: Ptr) -> bool {
    let renderer = e.mem.u32(RENDERER_OBJECT);
    if sorts(e, this.addr(), geometry.addr()) {
        e.with_stack(4, |e, argument| {
            e.mem.set_u32(argument.addr(), geometry.addr());
            typed_call!(
                crate::scene_node::FAMILY,
                0x00b5_8570,
                crate::scene_node::pointer_list::add_tail(
                    e,
                    Ptr::new(this.addr() + ITEMS),
                    argument
                )
            );
        });
        return true;
    }
    e.vcall(geometry.addr(), SLOT_GEOMETRY_RENDER, &args![renderer]);
    true
}

fn sort_in<R: Real>(e: &mut Engine, this: Ptr) {
    let at = |offset: u32| this.addr().wrapping_add(offset);
    if e.mem.u32(at(ITEMS_TO_SORT)) == 0 {
        e.mem.set_u32(at(ITEMS_TO_SORT), at(ITEMS));
    }
    let list = e.mem.u32(at(ITEMS_TO_SORT));
    let count = e.mem.i32(list.wrapping_add(8));
    e.mem.set_i32(at(NUM_ITEMS), count);
    if count == 0 {
        return;
    }
    if count > e.mem.i32(at(MAX_ITEMS)) {
        grow_sort_buffers(e, this.cast::<NiBackToFrontAccumulator>());
    }
    let camera = e.mem.u32(at(CAMERA));
    let direction = CAMERA_DIRECTION_OFFSETS.map(|offset| ld::<R>(e, camera.wrapping_add(offset)));
    let mut node = e.mem.u32(e.mem.u32(at(ITEMS_TO_SORT)));
    let interface_sort = e.mem.u8(at(INTERFACE_SORT)) != 0;
    let closest_point = e.mem.u8(at(SORT_BY_CLOSEST_POINT)) != 0;
    let mut index = 0i32;
    while index < e.mem.i32(at(NUM_ITEMS)) {
        let slot = (index as u32).wrapping_mul(4);
        let element = e.mem.u32(node.wrapping_add(8));
        node = e.mem.u32(node);
        let items = e.mem.u32(at(ITEM_ARRAY));
        e.mem.set_u32(items.wrapping_add(slot), element);
        let geometry = e.mem.u32(e.mem.u32(at(ITEM_ARRAY)).wrapping_add(slot));
        let depth = if interface_sort {
            x87_quiet_bits(e.mem.u32(geometry.wrapping_add(GEOMETRY_INTERFACE_DEPTH)))
        } else {
            let mut bound = e.mem.u32(geometry.wrapping_add(GEOMETRY_BOUND));
            if bound == 0 {
                bound = DEFAULT_BOUND;
            }
            let dot = bound_dot_direction::<R>(e, bound, direction);
            if closest_point {
                (R::load(dot) - ld::<R>(e, bound.wrapping_add(0xc))).store()
            } else {
                dot
            }
        };
        let depths = e.mem.u32(at(DEPTHS));
        e.mem.set_u32(depths.wrapping_add(slot), depth);
        index += 1;
    }
    let last = e.mem.i32(at(NUM_ITEMS)).wrapping_sub(1);
    typed_call!(
        super::FAMILY,
        0x00aa_0b40,
        back_to_front_accumulator::sort_objects_by_depth(e, this.cast(), 0, last)
    );
}

// Typed from 00a9b570
pub fn sort(e: &mut Engine, this: Ptr) {
    if float_precision() {
        sort_in::<Main24>(e, this);
    } else {
        sort_in::<f64>(e, this);
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_b480, construct(Ptr) -> Ptr),
        entry!(0x00a9_b4a0, destruct(Ptr)),
        entry!(0x00a9_b4b0, create_object() -> Ptr),
        entry!(0x00a9_b530, get_rtti() -> Ptr),
        entry!(0x00a9_b4f0, load_binary(Ptr, Ptr)),
        entry!(0x00a9_b500, register_streamables(Ptr, Ptr) -> bool),
        entry!(0x00a9_b570, sort(Ptr)),
        entry!(0x00a9_b510, is_equal(Ptr, Ptr) -> bool),
        entry!(0x00a9_b540, scalar_deleting_destructor(Ptr, u8) -> Ptr),
        entry!(0x00a9_b730, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a9_b790, register_object_array(Ptr, Ptr)),
        entry!(0x00a9_b850, register_object(Ptr, Ptr) -> bool),
    ]
}
