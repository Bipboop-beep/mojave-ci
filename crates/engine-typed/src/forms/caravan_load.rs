//! Caravan card, currency and deck record loading.
use super::{
    bgs_constructible_object::read_chunk_word, components, form_components, inventory_updates,
    lifecycle, operations, plugin_loading, records, tesform, FAMILY,
};
use crate::crt::low_byte;
use crate::{ai, cell_refs, interface, magic};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0059_a800,load_card(Ptr,Ptr)->bool),
        entry!(0x0059_b290,load_money(Ptr,Ptr)->bool),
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
    if low_byte(typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    )) != kind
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
                let name = component(
                    form,
                    if matches!(kind, 0x73 | 0x74) {
                        0x30
                    } else {
                        0x18
                    },
                );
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
        TX00 | TX01 => {
            let texture = match tag {
                TX00 => card.addr() + 0x9c,
                _ => card.addr() + 0xa8,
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
        _ => load_currency_component(e, card, file, tag),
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
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(value)
                )
            );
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
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_3210,
                    crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(data))
                );
            }
        }
        CARD => append_card(e, deck, file),
        _ => {}
    })
}

fn load_currency_component(e: &mut Engine, form: Ptr, file: Ptr, tag: u32) {
    match tag {
        MODL | MODD | MOSD | MODT => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(
                    e,
                    crate::word_as(component(form, 0x3c)),
                    crate::word_as(file)
                )
            );
        }
        MODS => read_buffer(e, file, form, false),
        DATA => {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), 0u32, 0u16)
            );
        }
        MICO => {
            let icon = Ptr::new(component(form, 0x68));
            typed_call!(
                FAMILY,
                0x0047_a290,
                lifecycle::bgsmessageicon_load_texture_chunk(e, icon, file)
            );
        }

        ICON => {
            let icon = Ptr::new(component(form, 0x5c));
            typed_call!(
                FAMILY,
                0x0048_e3d0,
                super::record_loaders::load_texture(e, icon, file)
            );
        }
        _ => {}
    }
}

// Typed from 0059b290
pub fn load_money(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    const MOD2: u32 = u32::from_le_bytes(*b"MOD2");
    const MOD3: u32 = u32::from_le_bytes(*b"MOD3");
    load_record(e, form, file, 0x74, |e, tag| match tag {
        MOD2 | MOD3 => {
            let model = form.addr() + if tag == MOD2 { 0x8c } else { 0xac };
            let size = super::record_loaders::size_of_chunk(e, file);
            e.with_stack(size, |e, buffer| {
                super::record_loaders::read_sized(e, file, buffer, 0);
                e.vcall(model, 0x18, &args![buffer]);
            });
            typed_call!(
                FAMILY,
                0x0048_93e0,
                components::tes_model_load_model_texture_chunk(e, model, file.addr())
            );
        }
        YNAM | ZNAM => {
            let id = read_chunk_word(e, file);
            let sound = form.byte_add(0x80);
            if tag == YNAM {
                typed_call!(
                    ai::FAMILY,
                    0x006e_cd40,
                    ai::fields::combatprocedureattackmelee_write_u32_at_4(e, sound, id)
                );
            } else {
                typed_call!(
                    cell_refs::FAMILY,
                    0x0040_3550,
                    cell_refs::extra_list::set_next(e, sound.addr(), id)
                );
            }
        }
        _ => load_currency_component(e, form, file, tag),
    })
}
