//! `NiPSysModifier` base methods: constructors, destructors, cloning, equality, streaming and
//! viewer strings (`gamebryo-046`: 13 functions).

use super::shared::{
    load_fixed_string, push_viewer_class_name, push_viewer_string, stream_read, stream_write,
};
use super::NiPSysModifier;
use crate::nimain::helpers::{
    assign_fixed_string, empty_fixed_string, name_release, ni_sized_delete, viewer_bool_raw,
    viewer_str, viewer_u32,
};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `NiPSysModifier` vtable, size, RTTI record and viewer string labels.
const VTABLE: u32 = 0x010c_09cc;
const OBJECT_SIZE: u32 = 0x18;
const RTTI: u32 = 0x0120_27d0;
const LABEL_NAME: u32 = 0x0105_ac4c;
const LABEL_ORDER: u32 = 0x010c_0a70;
const LABEL_ACTIVE: u32 = 0x0109_c938;

/// `NiStream` vtable slots.
const STREAM_REGISTER_FIXED_STRING: u32 = 0x20;
const STREAM_SAVE_LINK_ID: u32 = 0x30;

// Typed from 00c31710
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c31640
pub fn set_system_pointer(e: &mut Engine, this: Ptr<NiPSysModifier>, system: u32) {
    e.set(this, NiPSysModifier::m_pkTarget, system);
}

// Typed from 00c31650
pub fn link_object(e: &mut Engine, this: Ptr<NiPSysModifier>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3430,
        crate::nimain::stream::get_object_from_link_id(e, stream.cast())
    );
}

// Typed from 00c31670
pub fn register_streamables(e: &mut Engine, this: Ptr<NiPSysModifier>, stream: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d2f0,
        crate::nimain::object::register_streamables(e, Ptr::new(this.addr()), stream)
    ) {
        return false;
    }
    e.vcall(
        stream.addr(),
        STREAM_REGISTER_FIXED_STRING,
        &args![this.addr().wrapping_add(NiPSysModifier::m_kName.off)],
    );
    true
}

// Typed from 00c316a0
pub fn construct_named(
    e: &mut Engine,
    this: Ptr<NiPSysModifier>,
    name: Ptr,
    order: u32,
) -> Ptr<NiPSysModifier> {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, Ptr::new(this.addr()))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    let null = empty_fixed_string(e);
    e.set(this, NiPSysModifier::m_kName, null);
    e.set(this, NiPSysModifier::m_uiOrder, order);
    e.set(this, NiPSysModifier::m_pkTarget, 0);
    e.set(this, NiPSysModifier::m_bActive, 1);
    let handle = e.mem.u32(name.addr());
    assign_fixed_string(
        e,
        this.addr().wrapping_add(NiPSysModifier::m_kName.off),
        handle,
    );
    this
}

// Typed from 00c31720
pub fn construct(e: &mut Engine, this: Ptr<NiPSysModifier>) -> Ptr<NiPSysModifier> {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, Ptr::new(this.addr()))
    );
    e.mem.set_u32(this.addr(), VTABLE);
    let null = empty_fixed_string(e);
    e.set(this, NiPSysModifier::m_kName, null);
    e.set(this, NiPSysModifier::m_uiOrder, 0);
    e.set(this, NiPSysModifier::m_pkTarget, 0);
    e.set(this, NiPSysModifier::m_bActive, 1);
    this
}

// Typed from 00c31750
pub fn destruct(e: &mut Engine, this: Ptr<NiPSysModifier>) {
    e.mem.set_u32(this.addr(), VTABLE);
    let handle = e.get(this, NiPSysModifier::m_kName);
    name_release(e, handle);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, Ptr::new(this.addr()))
    );
}

// Typed from 00c31780
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiPSysModifier>,
    dest: Ptr<NiPSysModifier>,
    process: Ptr,
) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d450,
        crate::nimain::object::copy_members(
            e,
            Ptr::new(this.addr()),
            Ptr::new(dest.addr()),
            process
        )
    );
    let name = e.get(this, NiPSysModifier::m_kName);
    assign_fixed_string(
        e,
        dest.addr().wrapping_add(NiPSysModifier::m_kName.off),
        name,
    );
    let order = e.get(this, NiPSysModifier::m_uiOrder);
    e.set(dest, NiPSysModifier::m_uiOrder, order);
    let active = e.get(this, NiPSysModifier::m_bActive);
    e.set(dest, NiPSysModifier::m_bActive, active);
}

// Typed from 00c317e0
pub fn process_clone(e: &mut Engine, this: Ptr<NiPSysModifier>, process: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d430,
        crate::nimain::object::process_clone(e, Ptr::new(this.addr()), process)
    );
    e.with_stack(4, |e, slot| {
        let map = e.mem.u32(process.addr());
        e.mem.set_u32(slot.addr(), 0);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
        let clone = e.mem.u32(slot.addr());
        let target = e.get(this, NiPSysModifier::m_pkTarget);
        let map = e.mem.u32(process.addr());
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(target),
                crate::word_as(slot)
            )
        );
        let target_clone = e.mem.u32(slot.addr());
        e.mem.set_u32(
            clone.wrapping_add(NiPSysModifier::m_pkTarget.off),
            target_clone,
        );
    });
}

// Typed from 00c31830
pub fn is_equal(e: &mut Engine, this: Ptr<NiPSysModifier>, other: Ptr<NiPSysModifier>) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d470,
        crate::nimain::object::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    e.get(this, NiPSysModifier::m_kName) == e.get(other, NiPSysModifier::m_kName)
        && e.get(this, NiPSysModifier::m_uiOrder) == e.get(other, NiPSysModifier::m_uiOrder)
        && e.get(this, NiPSysModifier::m_bActive) == e.get(other, NiPSysModifier::m_bActive)
}

// Typed from 00c31870
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPSysModifier>,
    flags: u32,
) -> Ptr<NiPSysModifier> {
    e.mem.set_u32(this.addr(), VTABLE);
    let handle = e.get(this, NiPSysModifier::m_kName);
    name_release(e, handle);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3d0,
        crate::nimain::object::destruct(e, Ptr::new(this.addr()))
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c318b0
pub fn load_binary(e: &mut Engine, this: Ptr<NiPSysModifier>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, Ptr::new(this.addr()), stream)
    );
    load_fixed_string(
        e,
        stream.addr(),
        this.addr().wrapping_add(NiPSysModifier::m_kName.off),
    );
    e.with_stack(8, |e, frame| {
        let size_slot = frame.addr();
        let argument_slot = frame.addr() + 4;
        stream_read(
            e,
            stream.addr(),
            this.addr().wrapping_add(NiPSysModifier::m_uiOrder.off),
            4,
            4,
            size_slot,
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a6_45b0,
            crate::nimain::stream::read_link_id(e, stream.cast())
        );
        e.mem.set_u32(argument_slot, stream.addr());
        stream_read(e, stream.addr(), argument_slot, 1, 1, size_slot);
        let active = u8::from(e.mem.u8(argument_slot) != 0);
        e.set(this, NiPSysModifier::m_bActive, active);
    });
}

// Typed from 00c31950
pub fn save_binary(e: &mut Engine, this: Ptr<NiPSysModifier>, stream: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_41f0,
        crate::nimain::stream::save_fixed_string(
            e,
            stream.cast(),
            Ptr::new(this.addr().wrapping_add(NiPSysModifier::m_kName.off))
        )
    );
    e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = frame.addr() + 4;
        e.mem.set_u32(argument_slot, stream.addr());
        stream_write(
            e,
            stream.addr(),
            this.addr().wrapping_add(NiPSysModifier::m_uiOrder.off),
            4,
            argument_slot,
        );
        let target = e.get(this, NiPSysModifier::m_pkTarget);
        e.vcall(stream.addr(), STREAM_SAVE_LINK_ID, &args![target]);
        let active = e.get(this, NiPSysModifier::m_bActive);
        e.mem.set_u8(argument_slot, active);
        stream_write(e, stream.addr(), argument_slot, 1, local);
    });
}

// Typed from 00c319e0
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPSysModifier>, strings: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d6e0,
        crate::nimain::object::get_viewer_strings(e, Ptr::new(this.addr()), strings.cast())
    );
    push_viewer_class_name(e, strings, RTTI);
    let name = e.get(this, NiPSysModifier::m_kName);
    let text = viewer_str(e, LABEL_NAME, Ptr::new(name));
    push_viewer_string(e, strings, text);
    let order = e.get(this, NiPSysModifier::m_uiOrder);
    let text = viewer_u32(e, LABEL_ORDER, order);
    push_viewer_string(e, strings, text);
    let active = e.get(this, NiPSysModifier::m_bActive);
    let text = viewer_bool_raw(e, LABEL_ACTIVE, active);
    push_viewer_string(e, strings, text);
}
