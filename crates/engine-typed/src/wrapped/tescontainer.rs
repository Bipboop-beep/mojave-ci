use crate::ai::actor_update::list_next;
use crate::forms::tesform::list_item;
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESContainer` (Xbox PDB), 0x0C bytes: the `BaseFormComponent`
    /// vtable and the item list.
    pub struct TESContainer: 0x0C {
        /// `objectList` (Xbox PDB): `BSSimpleList<ContainerObject *>`.
        0x04 objectList: Inline<BSSimpleList>,
    }
}

layout! {
    /// `ContainerObject` (Xbox PDB), 0x0C bytes on both builds.
    pub struct ContainerObject: 0x0C {
        /// `i_count` (Xbox PDB).
        0x00 i_count: i32,
        /// `pObj` (Xbox PDB): `TESBoundObject *` (a form id before
        /// `InitItem`).
        0x04 pObj: u32,
        /// `pItemExtra` (Xbox PDB): `ContainerItemExtra *`.
        0x08 pItemExtra: u32,
    }
}

/// The first node of the container's list (`00717e50`).
fn list_head(e: &mut Engine, container: u32) -> u32 {
    typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, container)
    )
}

fn node_is_empty(e: &mut Engine, node: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}

/// `new ContainerItemExtra` (0x0C bytes), or 0.
fn new_item_extra(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x0cu32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0040_e690,
            crate::forms::container_item_extra::construct(e, crate::word_as(block))
        )
        .into_ret()
        .u32()
    }
}

// Typed from 00482090
/// Sets the health of every item, giving extra data to those that have none.
pub fn fn_00482090(e: &mut Engine, this: Ptr<TESContainer>, health: f32) {
    let mut node = list_head(e, this.addr());
    while node != 0 && !node_is_empty(e, node) {
        let item: Ptr<ContainerObject> = Ptr::new(list_item(e, node));
        if e.get(item, ContainerObject::pItemExtra) == 0 {
            let extra = new_item_extra(e);
            e.set(item, ContainerObject::pItemExtra, extra);
        }
        let extra = e.get(item, ContainerObject::pItemExtra);
        typed_call!(
            crate::forms::FAMILY,
            0x0040_eb90,
            crate::forms::inventory_updates::container_item_extra_update_float_larger(
                e,
                crate::word_as(extra),
                crate::word_as(x87_quiet_bits(health.to_bits()))
            )
        );
        let extra = e.get(item, ContainerObject::pItemExtra);
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_e9c0,
            crate::forms::inventory_updates::get_offset_2(e, crate::word_as(extra))
        )
        .into_ret()
        .bool()
        {
            let extra = e.get(item, ContainerObject::pItemExtra);
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(extra))
            );
            e.set(item, ContainerObject::pItemExtra, 0);
        }
        node = list_next(e, node);
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0048_2090, fn_00482090(Ptr<TESContainer>, f32))]
}
