//! `NiCullingProperty` (`gamebryo-024`, 9 functions):
//! RTTI, SDM default initialization/shutdown, creation, cloning, binary streaming, viewer strings,
//! and equality.

use super::helpers::{
    append_slot_viewer_text, assign_ref_counted, ni_new, release_ref, stream_io_stack,
    viewer_class_name,
};
use super::{object_net, property, viewer_strings};
use engine_core::ptr::Ptr;
use engine_core::{entry, typed_call, AbiFn, Engine};

const NI_CULLING_PROPERTY_RTTI: u32 = 0x011f_5d20;
const CULLING_PROPERTY_DEFAULT_SLOT: u32 = 0x011f_5d28;
const NI_CULLING_PROPERTY_VTABLE: u32 = 0x0109_f68c;
const NI_CULLING_PROPERTY_SIZE: u32 = 0x1c;
const FIELD_FLAGS: u32 = 0x18;
const LABEL_CULL_FLAG: u32 = 0x0109_f720;

fn new_culling_property(e: &mut Engine) -> u32 {
    let block = ni_new(e, NI_CULLING_PROPERTY_SIZE);
    if block == 0 {
        return 0;
    }
    typed_call!(
        super::FAMILY,
        0x00a5_c200,
        object_net::construct(e, Ptr::new(block))
    );
    let flags = e.mem.u16(block + FIELD_FLAGS);
    e.mem.set_u16(block + FIELD_FLAGS, flags & 0xfffe);
    e.mem.set_u32(block, NI_CULLING_PROPERTY_VTABLE);
    block
}

// Typed from 00a815c0
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::animation::FAMILY,
        0x00a5_d7b0,
        crate::animation::forwarding::ni_sequence_stream_helper_save_binary(e, this, stream)
    );
    stream_io_stack(e, stream, true, this.addr() + FIELD_FLAGS, 2);
}

// Typed from 00a8f520
pub fn get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(NI_CULLING_PROPERTY_RTTI)
}

// Typed from 00a8f530
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_culling_property(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a5_d7a0,
        crate::dispatch::forward::forward_29(e, this, Ptr::new(clone), cloning)
    );
    let flags = e.mem.u16(this.addr() + FIELD_FLAGS);
    e.mem.set_u16(clone.wrapping_add(FIELD_FLAGS), flags);
    Ptr::new(clone)
}

// Typed from 00a8f580
pub fn create_object(e: &mut Engine) -> Ptr {
    Ptr::new(new_culling_property(e))
}

// Typed from 00a8f5b0
pub fn sdm_init(e: &mut Engine) {
    let object = new_culling_property(e);
    assign_ref_counted(e, CULLING_PROPERTY_DEFAULT_SLOT, object);
}

// Typed from 00a8f620
pub fn sdm_shutdown(e: &mut Engine) {
    let object = e.mem.u32(CULLING_PROPERTY_DEFAULT_SLOT);
    if object != 0 {
        release_ref(e, object);
        e.mem.set_u32(CULLING_PROPERTY_DEFAULT_SLOT, 0);
    }
}

// Typed from 00a8f650
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d7f0,
        property::load_binary(e, this, stream)
    );
    stream_io_stack(e, stream, false, this.addr() + FIELD_FLAGS, 2);
}

// Typed from 00a8f690
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        super::FAMILY,
        0x00a5_d850,
        property::get_viewer_strings(e, this, strings)
    );
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        let class_name = e.global::<u32>(NI_CULLING_PROPERTY_RTTI);
        let text = viewer_class_name(e, Ptr::new(class_name));
        append_slot_viewer_text(e, strings, slot, text);
        let flag = e.mem.u8(this.addr() + FIELD_FLAGS) & 1;
        e.mem.set_u8(slot, flag);
        let word = e.mem.u32(slot);
        let text = typed_call!(
            super::FAMILY,
            0x00a7_d370,
            viewer_strings::bool_value(e, Ptr::new(LABEL_CULL_FLAG), crate::word_as(word));
            words LABEL_CULL_FLAG, word
        )
        .addr();
        append_slot_viewer_text(e, strings, slot, text);
    });
}

// Typed from 00a9a5b0
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !typed_call!(
        crate::animation::FAMILY,
        0x00a6_2140,
        crate::animation::forwarding::ni_sequence_stream_helper_is_equal(e, this, other)
    ) {
        return false;
    }
    (!e.mem.u8(other.addr() + FIELD_FLAGS) ^ e.mem.u8(this.addr() + FIELD_FLAGS)) & 1 != 0
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a8_15c0, save_binary(Ptr, Ptr)),
        entry!(0x00a8_f520, get_rtti() -> Ptr),
        entry!(0x00a8_f530, create_clone(Ptr, Ptr) -> Ptr),
        entry!(0x00a8_f580, create_object() -> Ptr),
        entry!(0x00a8_f5b0, sdm_init()),
        entry!(0x00a8_f620, sdm_shutdown()),
        entry!(0x00a8_f650, load_binary(Ptr, Ptr)),
        entry!(0x00a8_f690, get_viewer_strings(Ptr, Ptr)),
        entry!(0x00a9_a5b0, is_equal(Ptr, Ptr) -> bool),
    ]
}
