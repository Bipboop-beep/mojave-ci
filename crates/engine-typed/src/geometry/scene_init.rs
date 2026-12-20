//! Portal graph initialization and particle modifier constructors.
use engine_core::prelude::*;

const NI_REF_OBJECT_VTABLE: u32 = 0x0101_dce4;
const NI_REF_OBJECT_COUNT: u32 = 0x011f_4400;
const PORTAL_GRAPH_VTABLE: u32 = 0x010c_2d44;
const OBJECT_ARRAY_VTABLE: u32 = 0x0101_fbd4;
const SIMPLE_ARRAY_VTABLE: u32 = 0x0108_40e4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;
const FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const STRIP_UPDATE_MODIFIER_VTABLE: u32 = 0x010c_32c4;
const SIMPLE_COLOR_MODIFIER_VTABLE: u32 = 0x010c_3384;
const PARENT_VELOCITY_MODIFIER_VTABLE: u32 = 0x010c_37fc;
const ZERO_POINT: u32 = 0x011f_426c;

fn clear_list(e: &mut Engine, list: u32) {
    e.mem.set_u32(list + 8, 0);
    e.mem.set_u32(list, 0);
    e.mem.set_u32(list + 4, 0);
}

fn null_ni_pointer(e: &mut Engine, slot: u32) {
    e.mem.set_u32(slot, 0);
    let object = e.mem.u32(slot);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
    }
}

// Typed from 00c5a9d0
pub fn portal_graph(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, NI_REF_OBJECT_VTABLE);
    e.mem.set_u32(t + 4, 0);
    e.call(INTERLOCKED_INCREMENT, &args![NI_REF_OBJECT_COUNT]);
    e.mem.set_u32(t, PORTAL_GRAPH_VTABLE);
    clear_list(e, t + 0x08);
    clear_list(e, t + 0x14);
    clear_list(e, t + 0x20);
    null_ni_pointer(e, t + 0x2c);
    clear_list(e, t + 0x30);
    let array = t + 0x3c;
    typed_call!(crate::scene::FAMILY, 0x004b_0260, crate::scene::containers::object_array_new(e, crate::word_as(array), crate::word_as(0u32), crate::word_as(1u32)); words array, 0u32, 1u32);
    e.mem.set_u32(array, OBJECT_ARRAY_VTABLE);
    null_ni_pointer(e, t + 0x4c);
    clear_list(e, t + 0x50);
    clear_list(e, t + 0x5c);
    let unbound = t + 0x68;
    e.mem.set_u32(unbound, SIMPLE_ARRAY_VTABLE);
    typed_call!(
        crate::magic::FAMILY,
        0x0082_2860,
        crate::magic::arrays::array_object_construct(e, crate::word_as(unbound), 0, 0)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0x2c), Ptr::new(0))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0x4c), Ptr::new(0))
    );
    this
}

// Typed from 00c5bb10
pub fn destroy(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x004a_4650,
        crate::forms::record_values::update_free_node(e, crate::word_as(this))
    );
}

// Typed from 00c5edc0
pub fn append(e: &mut Engine, this: Ptr, value: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(this.addr() + 0xc),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00c5fc70
pub fn strip_update(e: &mut Engine, this: Ptr, name: u32, value: f32) -> Ptr {
    modifier_base(e, this, name, 0x9c4u32);
    e.mem.set_u32(this.addr(), STRIP_UPDATE_MODIFIER_VTABLE);
    e.mem
        .set_u32(this.addr() + 0x18, x87_quiet_bits(value.to_bits()));
    this
}

#[allow(clippy::too_many_arguments)]
// Typed from 00c60100
pub fn simple_color(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    first_color: Ptr,
    second_color: Ptr,
    third_color: Ptr,
    first: f32,
    second: f32,
    third: f32,
    fourth: f32,
    fifth: f32,
    sixth: f32,
) -> Ptr {
    modifier_base(e, this, name, 0xbb8u32);
    let address = this.addr();
    e.mem.set_u32(address, SIMPLE_COLOR_MODIFIER_VTABLE);
    for (offset, color) in [
        (0x18u32, first_color),
        (0x28, second_color),
        (0x38, third_color),
    ] {
        for k in 0..4u32 {
            let word = e.mem.u32(color.addr() + 4 * k);
            e.mem.set_u32(address + offset + 4 * k, word);
        }
    }
    for (k, value) in (0u32..).zip([first, second, third, fourth, fifth, sixth]) {
        e.mem
            .set_u32(address + 0x48 + 4 * k, x87_quiet_bits(value.to_bits()));
    }
    this
}

// Typed from 00c633b0
pub fn parent_velocity(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    modifier_base(e, this, name, 0xbb8u32);
    let address = this.addr();
    e.mem.set_u32(address, PARENT_VELOCITY_MODIFIER_VTABLE);
    for offset in [0x24u32, 0x30] {
        for k in 0..3u32 {
            let word = e.mem.u32(ZERO_POINT + 4 * k);
            e.mem.set_u32(address + offset + 4 * k, word);
        }
    }
    e.mem.set_f32(address + 0x20, 0.0);
    e.mem.set_f32(address + 0x18, 0.0);
    this
}

fn modifier_base(e: &mut Engine, this: Ptr, name: u32, priority: u32) {
    e.with_stack(4, |e, slot| {
        let handle = if name == 0 {
            e.mem.u32(FIXED_STRING_EMPTY)
        } else {
            e.call(FIXED_STRING_FROM_TEXT, &args![name]).u32()
        };
        e.mem.set_u32(slot.addr(), handle);
        typed_call!(
            crate::particles::FAMILY,
            0x00c3_16a0,
            crate::particles::modifier_base::construct_named(
                e,
                crate::word_as(this),
                crate::word_as(slot),
                crate::word_as(priority)
            )
        );
        let handle = e.mem.u32(slot.addr());
        if handle != e.mem.u32(FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
}
