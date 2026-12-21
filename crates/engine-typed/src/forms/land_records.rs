//! Land texture records, grass associations and leveled item references.
use super::{
    actor_base_data::node_next,
    ammunition::cast_form,
    components, methods, operations,
    record_loaders::{read_sized, size_of_chunk},
    record_values::component_cast_land_texture,
    tesform,
    unplaced_members::item,
    FAMILY,
};
use crate::{ai, crt, dispatch, interface, scene, sky};
use engine_core::prelude::*;
use engine_core::typed::leaf;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0054_0ec0,different_land(Ptr,Ptr)->bool),
        entry!(0x0054_0fe0, resolve_land(Ptr)),
        entry!(0x0054_12a0,load_land(Ptr,Ptr)->bool),
        entry!(0x0048_8570, resolve_leveled(Ptr, Ptr)),
    ]
}
fn grass_list(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0089_1170,
        scene::frame::member_at_20(e, form)
    )
}
// Typed from 00540ec0
pub fn different_land(e: &mut Engine, form: Ptr, other: Ptr) -> bool {
    let source = component_cast_land_texture(e, other);
    let base = form.addr();
    if source == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, base, source)
        ) != 0
    {
        return true;
    }
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, base + 0x1c, source + 0x1c, 3u32)
    ) != 0
        || e.mem.u8(base + 0x1f) != e.mem.u8(source + 0x1f)
    {
        return true;
    }
    let set = typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, Ptr::new(source))
    );
    if e.mem.u32(base + 0x18) != set {
        return true;
    }
    let mut mine = grass_list(e, form);
    let mut theirs = grass_list(e, Ptr::new(source));
    while mine != 0 && theirs != 0 {
        let a = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        let b = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        if e.mem.u32(a) != e.mem.u32(b) {
            return true;
        }
        theirs = node_next(e, theirs);
        mine = node_next(e, mine);
    }
    mine != theirs
}
pub(super) fn compiled_form(e: &mut Engine, slot: Ptr, file: u32) -> (u32, u32) {
    typed_call!(
        FAMILY,
        0x0048_5d50,
        tesform::add_compile_index(e, slot.addr(), file)
    );
    let id = e.mem.u32(slot.addr());
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    (id, form)
}
fn resolve_part(e: &mut Engine, land: Ptr, slot: Ptr, target: u32) -> u32 {
    let file = typed_call!(
        FAMILY,
        0x0048_4e60,
        tesform::get_file(e, land.addr(), -1i32)
    );
    let (_, form) = compiled_form(e, slot, file);
    cast_form(e, form, target)
}
fn missing(e: &mut Engine, land: Ptr, message: u32, slot: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, land));
    let name = e.vcall(land.addr(), 0x130, &[]).u32();
    let missing_id = e.mem.u32(slot.addr());
    e.call(0x005b_5e40, &args![message, missing_id, name, id]);
}
pub(super) fn remove_head(e: &mut Engine, node: u32) {
    typed_call!(
        sky::FAMILY,
        0x0063_f7b0,
        sky::runs::pop_first_node(e, Ptr::new(node))
    );
}
fn resolve_grasses(e: &mut Engine, land: Ptr, slot: Ptr) {
    let result = slot.byte_add(4);
    let copy = slot.byte_add(8);
    let mut node = grass_list(e, land);
    let mut previous = 0;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let value = item(e, node);
        e.mem.set_u32(slot.addr(), value);
        let grass = resolve_part(e, land, slot, 0x0118_a260);
        e.mem.set_u32(result.addr(), grass);
        if grass == 0 {
            missing(e, land, 0x0102_e910, slot);
            if previous == 0 {
                remove_head(e, node);
            } else {
                let id = e.mem.u32(slot.addr());
                e.mem.set_u32(copy.addr(), id);
                typed_call!(
                    ai::FAMILY,
                    0x0090_5330,
                    ai::combat_behavior::remove_list_item_by_pointer(e, Ptr::new(previous), copy)
                );
                node = node_next(e, previous);
            }
        } else {
            typed_call!(
                interface::FAMILY,
                0x0072_6c60,
                interface::small_units::fn_00726c60(e, Ptr::new(node), result.addr())
            );
            previous = node;
            node = node_next(e, node);
        }
    }
}
// Typed from 00540fe0
pub fn resolve_land(e: &mut Engine, form: Ptr) {
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, form)
    ) {
        return;
    }
    let field = form.addr() + 0x18;
    e.with_stack(16, |e, frame| {
        resolve_grasses(e, form, frame);
        let id = e.mem.u32(field);
        if id == 0 {
            return;
        }
        let slot = frame.byte_add(12);
        e.mem.set_u32(slot.addr(), id);
        let set = resolve_part(e, form, slot, 0x0118_7788);
        e.mem.set_u32(field, set);
        if set == 0 {
            missing(e, form, 0x0102_e8c0, slot);
        }
        if e.mem.u32(field) == 0 {
            return;
        }
        for (index, message) in [(0u32, 0x0102_e860u32), (1, 0x0102_e800)] {
            let set = e.mem.u32(field);
            if e.vcall(set + 0x30, 0x8c, &args![index]).u32() == 0 {
                let set = e.mem.u32(field);
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, set));
                let set = e.mem.u32(field);
                let name = e.vcall(set, 0x130, &[]).u32();
                e.call(0x005b_5e40, &args![message, name, id]);
            }
        }
        let set = e.mem.u32(field);
        typed_call!(
            FAMILY,
            0x0054_1250,
            methods::teslandtexture_set_offset(e, Ptr::new(set), false)
        );
    });
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form.addr(), true)
    );
}

fn chunk_id(e: &mut Engine, file: Ptr, slot: Ptr) -> u32 {
    e.mem.set_u32(slot.addr(), 0);
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, slot)
    );
    e.mem.u32(slot.addr())
}
// Typed from 005412a0
pub fn load_land(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    let kind = typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    );
    if kind.to_le_bytes()[0] != 0x12 {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, form.addr(), file.addr())
    );
    e.with_stack(12, |e, frame| loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        match &tag.to_le_bytes() {
            b"HNAM" => read_sized(e, file, form.byte_add(0x1c), 3),
            b"SNAM" => read_sized(e, file, form.byte_add(0x1f), 1),
            b"EDID" => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, buf| {
                    read_sized(e, file, buf, 0x200);
                    e.vcall(form.addr(), 0x134, &args![buf]);
                });
            }
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"GNAM" => {
                let grass = chunk_id(e, file, frame.byte_add(4));
                if grass != 0 {
                    let copy = frame.byte_add(8);
                    e.mem.set_u32(copy.addr(), grass);
                    let list = grass_list(e, form);
                    typed_call!(
                        ai::FAMILY,
                        0x0090_5820,
                        ai::actor_state::highprocess_update_operator_new(e, Ptr::new(list), copy)
                    );
                }
            }
            b"TNAM" => {
                let set = chunk_id(e, file, frame);
                e.mem.set_u32(form.addr() + 0x18, set);
            }
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    });
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form.addr(), false)
    );
    true
}

fn absent_reference(e: &mut Engine, owner: Ptr, id: u32, formats: [u32; 3]) {
    let [anonymous, by_id, by_name] = formats;
    if owner.is_null() {
        e.call(0x005b_5e40, &args![anonymous, id]);
    } else if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
        let name = e.vcall(owner.addr(), 0x130, &[]).u32();
        e.call(0x005b_5e40, &args![by_name, id, name]);
    } else {
        let source = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        e.call(0x005b_5e40, &args![by_id, id, source]);
    }
}
// Typed from 00488570
pub fn resolve_leveled(e: &mut Engine, list: Ptr, owner: Ptr) {
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(list))
    );
    let file = if owner.is_null() {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0048_4e60,
            tesform::get_file(e, owner.addr(), -1i32)
        )
    };
    e.with_stack(4, |e, slot| {
        while node != 0 {
            let entry = item(e, node);
            if entry == 0 {
                break;
            }
            let id = e.mem.u32(entry);
            e.mem.set_u32(slot.addr(), id);
            let (id, form) = compiled_form(e, slot, file);
            e.mem.set_u32(entry, form);
            if form == 0 {
                remove_head(e, node);
                typed_call!(
                    FAMILY,
                    0x0048_1760,
                    methods::tescontainer_destruct(e, Ptr::new(entry), 1u32)
                );
                absent_reference(e, owner, id, [0x0101_ce18, 0x0101_ce68, 0x0101_ceb8]);
                continue;
            }
            node = node_next(e, node);
            let extra = e.mem.u32(entry + 8);
            if extra != 0 {
                typed_call!(
                    FAMILY,
                    0x0040_e7f0,
                    super::container_item_extra::init_item(e, extra, owner.addr())
                );
            }
        }
    });
    let chance = list.addr() + 0x10;
    if e.mem.u32(chance) != 0 {
        e.with_stack(4, |e, slot| {
            let id = e.mem.u32(chance);
            e.mem.set_u32(slot.addr(), id);
            let (id, form) = compiled_form(e, slot, file);
            let global = cast_form(e, form, 0x0118_3ad4);
            e.mem.set_u32(chance, global);
            if global == 0 {
                absent_reference(e, owner, id, [0x0101_cd20, 0x0101_cd70, 0x0101_cdc8]);
            }
        });
    }
}
