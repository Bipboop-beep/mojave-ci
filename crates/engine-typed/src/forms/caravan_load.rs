//! Caravan card and deck record loading.
use super::{
    bgs_constructible_object::read_chunk_word, components, form_components, inventory_updates,
    lifecycle, operations, plugin_loading, records, tesform, FAMILY,
};
use crate::{ai, cell_refs, interface, magic};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0059_a800,load_card(Ptr,Ptr)->bool),
        entry!(0x0059_bb50,load_deck(Ptr,Ptr)->bool),
    ]
}

const EDID: u32 = 0x4449_4445;
const OBND: u32 = 0x444e_424f;
const FULL: u32 = 0x4c4c_5546;
const MODL: u32 = 0x4c44_4f4d;
const MODT: u32 = 0x5444_4f4d;
const MODD: u32 = 0x4444_4f4d;
const MOSD: u32 = 0x4453_4f4d;
const MODS: u32 = 0x5344_4f4d;
const ICON: u32 = 0x4e4f_4349;
const MICO: u32 = 0x4f43_494d;
const SCRI: u32 = 0x4952_4353;
const YNAM: u32 = 0x4d41_4e59;
const ZNAM: u32 = 0x4d41_4e5a;
const DATA: u32 = 0x4154_4144;
const TX00: u32 = 0x3030_5854;
const TX01: u32 = 0x3130_5854;
const INTV: u32 = 0x5654_4e49;
const CARD: u32 = 0x4452_4143;

pub(super) fn component(form: Ptr, offset: u32) -> u32 {
    if form.is_null() {
        0
    } else {
        form.addr() + offset
    }
}

fn read_buffer(e: &mut Engine, file: Ptr, form: Ptr, editor: bool) {
    let size = typed_call!(
        FAMILY,
        0x0040_1660,
        records::get_tes_file_m_actual_chunk_size(e, file)
    );
    e.with_stack(size, |e, data| {
        let limit = if editor { 0x200 } else { size };
        typed_call!(
            FAMILY,
            0x0047_2890,
            plugin_loading::read_sized_chunk(e, Ptr::new(file.addr()), data, limit)
        );
        if editor {
            e.vcall(form.addr(), 0x134, &args![data]);
        } else {
            let count = typed_call!(
                magic::FAMILY,
                0x0040_3570,
                magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_a7b0,
                crate::forms::texture_swaps::unpack(
                    e,
                    crate::word_as(form.byte_add(0x3c)),
                    crate::word_as(data),
                    crate::word_as(size),
                    crate::word_as(count)
                )
            );
        }
    });
}

fn load_record(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    kind: u8,
    mut handle_chunk: impl FnMut(&mut Engine, u32),
) -> bool {
    if typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    ) as u8
        != kind
    {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, form.addr(), file.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, form.addr(), false)
    );
    loop {
        let chunk = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        match chunk {
            0 => break,
            OBND => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            EDID => read_buffer(e, file, form, true),
            FULL => {
                let name = component(form, if kind == 0x73 { 0x30 } else { 0x18 });
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    form_components::load_full_name(e, name, file.addr())
                );
            }
            _ => handle_chunk(e, chunk),
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}

// Typed from 0059a800
pub fn load_card(e: &mut Engine, card: Ptr, file: Ptr) -> bool {
    let mut value_offset = 0xb8;
    load_record(e, card, file, 0x73, |e, tag| match tag {
        MODL | MODD | MOSD | MODT => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(
                    e,
                    crate::word_as(component(card, 0x3c)),
                    crate::word_as(file)
                )
            );
        }
        MODS => read_buffer(e, file, card, false),
        DATA => {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, card.addr(), file.addr(), 0u32, 0u16)
            );
        }
        TX00 | TX01 | ICON => {
            let texture = match tag {
                TX00 => card.addr() + 0x9c,
                TX01 => card.addr() + 0xa8,
                _ => component(card, 0x5c),
            };
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(texture),
                    crate::word_as(file)
                )
            );
        }
        SCRI | YNAM => {
            let id = read_chunk_word(e, file);
            let field = card.byte_add(if tag == SCRI { 0x80 } else { 0x8c });
            typed_call!(
                ai::FAMILY,
                0x006e_cd40,
                ai::fields::combatprocedureattackmelee_write_u32_at_4(e, field, id)
            );
            if tag == SCRI {
                typed_call!(
                    FAMILY,
                    0x0048_cd90,
                    inventory_updates::tes_scriptable_form_init_item(e, field, card)
                );
            }
        }
        MICO => {
            let icon = Ptr::new(component(card, 0x68));
            typed_call!(
                FAMILY,
                0x0047_a290,
                lifecycle::bgsmessageicon_load_texture_chunk(e, icon, file)
            );
        }
        ZNAM => {
            let id = read_chunk_word(e, file);
            typed_call!(
                cell_refs::FAMILY,
                0x0040_3550,
                cell_refs::extra_list::set_next(e, card.addr() + 0x8c, id)
            );
        }
        INTV => {
            typed_call!(
                FAMILY,
                0x0047_27f0,
                operations::tes_file_get_chunk_data(e, file, card.byte_add(value_offset))
            );
            value_offset = 0xb4;
        }
        _ => {}
    })
}

fn append_card(e: &mut Engine, deck: Ptr, file: Ptr) {
    e.with_stack(8, |e, slots| {
        typed_call!(
            FAMILY,
            0x0047_27f0,
            operations::tes_file_get_chunk_data(e, file, slots)
        );
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, slots.addr(), file.addr())
        );
        let id = e.mem.u32(slots.addr());
        let card = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
        let value = slots.addr() + 4;
        e.mem.set_u32(value, card);
        let list = e.mem.u32(deck.addr() + 0x24);
        if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            typed_call!(
                interface::FAMILY,
                0x0072_6c60,
                interface::small_units::fn_00726c60(e, Ptr::new(list), value)
            );
        } else {
            e.call(0x005a_e3d0, &args![list, value]);
        }
    });
}

// Typed from 0059bb50
pub fn load_deck(e: &mut Engine, deck: Ptr, file: Ptr) -> bool {
    load_record(e, deck, file, 0x75, |e, tag| match tag {
        DATA => {
            let data = deck.addr() + 0x28;
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, deck.addr(), file.addr(), data, 4u16)
            );
            if typed_call!(
                FAMILY,
                0x0040_1680,
                lifecycle::tes_file_get_b_must_endian_convert(e, file)
            ) != 0
            {
                e.call(0x0050_3210, &args![data]);
            }
        }
        CARD => append_card(e, deck, file),
        _ => {}
    })
}
