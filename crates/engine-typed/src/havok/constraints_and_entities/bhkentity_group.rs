use super::BhkEntity;
use crate::havok::actions::enter_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const ACTIVE_NAME: u32 = 0x0109_c938;

const ENTITY_RTTI: u32 = 0x0126_8200;

const FIXED_NAME: u32 = 0x010c_6084;

const FORMAT_TEXT: u32 = 0x0040_6d00;

const NI_GET_VIEWER_STRING_BOOL: u32 = 0x00a7_d370;

const POINTER_FORMAT: u32 = 0x010c_54b0;

const SIM_ISLAND_NAME: u32 = 0x010c_6f94;

pub(in crate::havok) fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(strings), crate::word_as(size), crate::word_as(slot)); words strings, size, slot);
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

// Typed from 00c9d4f0
pub fn bhk_entity_load_binary(e: &mut Engine, this: Ptr<BhkEntity>, stream: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5f20, crate::havok::world_object::load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = e
            .with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), stream);
                e.vcall(this.addr(), 0xb4, &args![slot])
            })
            .u32();
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
}

// Typed from 00c9d530
pub fn bhk_entity_save_binary(e: &mut Engine, this: Ptr<BhkEntity>, stream: u32) {
    let cinfo = e
        .with_stack(4, |e, slot| {
            e.vcall(this.addr(), 0xb4, &args![slot.addr() + 3])
        })
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6060, crate::havok::world_object::save_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let value = e.mem.u16(cinfo + 0x1a);
        e.mem.set_u16(cinfo + 0x1a, value.swap_bytes());
    }
}

// Typed from 00c9d6b0
pub fn bhk_entity_get_viewer_strings(e: &mut Engine, this: Ptr<BhkEntity>, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6190, crate::havok::world_object::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(ENTITY_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);

    let entity = if this.addr() != 0 {
        e.get(this, BhkEntity::phkObject).addr()
    } else {
        0
    };
    let active = if entity != 0 {
        e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x00c9_bff0,
                crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(
                    e,
                    Ptr::new(entity),
                    out
                )
            );
            e.mem.u8(out.addr()) != 0
        })
    } else {
        false
    };
    let text = e
        .call(NI_GET_VIEWER_STRING_BOOL, &args![ACTIVE_NAME, active])
        .u32();
    push_viewer_string(e, strings, text);

    let fixed = entity != 0 && e.mem.u8(entity + 0xe8) == 5;
    let text = e
        .call(NI_GET_VIEWER_STRING_BOOL, &args![FIXED_NAME, fixed])
        .u32();
    push_viewer_string(e, strings, text);

    let island = if entity != 0 {
        e.mem.u32(entity + 0xcc)
    } else {
        0
    };
    let buffer = e.with_stack(0x40, |e, buffer| {
        e.call(FORMAT_TEXT, &args![buffer, 0x40u32, POINTER_FORMAT, island]);
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d5e0, crate::nimain::viewer_strings::str_value(e, crate::word_as(SIM_ISLAND_NAME), crate::word_as(buffer)); registers SIM_ISLAND_NAME, buffer)
            .u32()
    });
    push_viewer_string(e, strings, buffer);
    e.mem.set_u32(word, saved);
}
