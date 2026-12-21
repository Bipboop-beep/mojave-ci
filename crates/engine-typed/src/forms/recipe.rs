//! Resolve recipe categories and both ingredient lists after plugins load.
use super::{
    actor_base_data::{node_item, node_next},
    ammunition::cast_form,
    record_loaders::{location_id, set_id},
    tesform, FAMILY,
};
use crate::{ai, dispatch, extra_data, multibound, scripts};
use engine_core::prelude::*;
fn data(e: &mut Engine, recipe: Ptr) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0043_0830,
        extra_data::objects::angles_of(e, recipe.addr())
    )
}
fn category(e: &mut Engine, recipe: Ptr, offset: u32, warning: u32) {
    let base = data(e, recipe);
    let raw = e.mem.u32(base.wrapping_add(offset));
    if raw == 0 {
        return;
    }
    let id = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), raw);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, recipe.addr(), -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, slot.addr(), file)
        );
        e.mem.u32(slot.addr())
    });
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    let category = cast_form(e, form, 0x0118_6490);
    if category == 0 {
        let name = e.vcall(recipe.addr(), 0x130, &[]).u32();
        let recipe_id = location_id(e, recipe.addr());
        e.call(0x005b_5e40, &args![warning, id, recipe_id, name]);
    } else if offset == 8 {
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x005a_8040,
            crate::io_tasks::fn_005a8040(e, crate::word_as(recipe), crate::word_as(category))
        );
    } else {
        typed_call!(
            ai::FAMILY,
            0x005a_8060,
            ai::lifecycle::low_process_set_number_of_items_activated(e, recipe, category as i32)
        );
    }
}
fn resolve_items(e: &mut Engine, mut node: u32) {
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        node = node_next(e, node);
        let id = node_next(e, item);
        let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        set_id(e, Ptr::new(item), form);
    }
}
// Typed from 005a7e00
pub fn init_recipe(e: &mut Engine, recipe: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, recipe)
    ) {
        return;
    }
    typed_call!(
        scripts::FAMILY,
        0x0068_0a20,
        scripts::condition::condition_init_item(e, recipe.byte_add(0x34), recipe.addr())
    );
    let block = data(e, recipe);
    let _skill = e.mem.u32(block);
    category(e, recipe, 8, 0x0103_6cc0);
    category(e, recipe, 12, 0x0103_6c68);
    let inputs = typed_call!(
        multibound::FAMILY,
        0x005a_8080,
        multibound::getters::address_3c(e, recipe)
    );
    resolve_items(e, inputs);
    let outputs = typed_call!(
        scripts::FAMILY,
        0x005d_43c0,
        scripts::fields::tesscriptfunctions_member_address_at_44(e, recipe.addr())
    );
    resolve_items(e, outputs);
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, recipe.addr(), true)
    );
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005a_7e00, init_recipe(Ptr))]
}
