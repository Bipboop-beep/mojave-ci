//! Lifetime and entity notifications of TESArrowTargetListener.
use crate::{cell_refs, dispatch, forms, process};
use engine_core::prelude::*;
use engine_core::typed::leaf;

// Typed from 0062a4e0
pub fn delete_listener(e: &mut Engine, listener: Ptr, flags: u32) -> Ptr {
    typed_call!(
        cell_refs::FAMILY,
        0x0055_45b0,
        cell_refs::operations::tesobjectcell_invoke(e, listener)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, listener)
        );
    }
    listener
}

// Typed from 0062a510
pub fn entity_removed(e: &mut Engine, _listener: Ptr, entity: u32) {
    release_arrows(e, entity, true);
}

// Typed from 0062a690
pub fn entity_deleted(e: &mut Engine, _listener: Ptr, entity: u32) {
    release_arrows(e, entity, false);
}

fn release_arrows(e: &mut Engine, entity: u32, check_flags: bool) {
    let key = typed_call!(
        forms::FAMILY,
        0x004b_5a80,
        forms::operations::globalfunc_query_3(e, Ptr::new(entity))
    );
    let reference = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, 0x0126_81c0, key)
    );
    if reference == 0 {
        return;
    }
    let reference = Ptr::<()>::new(reference);
    if typed_call!(
        cell_refs::FAMILY,
        0x0056_3200,
        cell_refs::methods::tesobjectrefr_get_offset(e, reference, 0x100)
    ) == 0
    {
        return;
    }
    let held = typed_call!(
        dispatch::FAMILY,
        0x004a_e750,
        dispatch::scene::character_proxy(e, reference)
    );
    let owner = typed_call!(
        forms::FAMILY,
        0x004b_5a20,
        forms::operations::cast_collision_property(e, Ptr::new(held))
    );
    let node = if owner == 0 {
        0
    } else {
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner))
    };
    // The lookup runs even when there is no owner. The listener ignores its return value.
    typed_call!(
        crate::scene::FAMILY,
        0x0056_f930,
        crate::scene::helpers::reference_for_3d(e, node)
    );
    let list = Ptr::<()>::new(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(0x011e_0e80u32))
    ));
    let mut index = 0u32;
    while index
        < typed_call!(
            process::FAMILY,
            0x005b_e5c0,
            process::array::level_tail(e, list, 0)
        )
    {
        let item = typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, list, index)
        );
        if item != 0 && matches_target(e, Ptr::new(item), entity, check_flags) {
            typed_call!(
                crate::ai::FAMILY,
                0x009b_c8f0,
                crate::ai::projectile::fn_009bc8f0(e, Ptr::new(item))
            );
        }
        index = index.wrapping_add(1);
    }
}

fn matches_target(e: &mut Engine, item: Ptr, entity: u32, check_flags: bool) -> bool {
    if !e.vcall(item.addr(), 0x224, &[]).bool()
        || !typed_call!(
            cell_refs::FAMILY,
            0x0044_4d00,
            cell_refs::methods::modelloader_get_offset_2(e, item, 0x80)
        )
        || typed_call!(
            dispatch::FAMILY,
            0x0040_1170,
            dispatch::form_words::byte_at_4(e, item)
        ) != 0x3d
        || (check_flags
            && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, item)) & 0x20 != 0)
    {
        return false;
    }
    let target = typed_call!(super::FAMILY,0x0062_a670,super::shape::arrow_target(e,item);inline);
    e.mem.u32(target.wrapping_add(0x1c)) == entity
        && typed_call!(
            forms::FAMILY,
            0x0047_2380,
            forms::fields::tesfile_read_u32_at_150(e, item)
        ) == 4
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_a4e0, delete_listener(Ptr, u32) -> Ptr),
        entry!(0x0062_a510, entity_removed(Ptr, u32)),
        entry!(0x0062_a690, entity_deleted(Ptr, u32)),
    ]
}
