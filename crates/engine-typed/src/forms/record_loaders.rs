//! Shared record iteration and aligned chunk buffers for component loaders.
use super::{
    actor_forms, bgs_constructible_object::read_chunk_word, caravan_load::component,
    component_queries, components, fields, file_records, form_components, inventory_updates,
    lifecycle, methods, operations, plugin_loading, records, tesform, FAMILY,
};
use crate::{ai, cell_refs, magic};
use engine_core::prelude::*;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_8610,load_flora(Ptr,Ptr)->bool),
        entry!(0x0048_2f40, load_description(Ptr, Ptr, u32)),
        entry!(0x0052_ac90,load_climate(Ptr,Ptr)->bool),
        entry!(0x0050_3ef0,load_chips(Ptr,Ptr)->bool),
        entry!(0x0050_48d0,load_casino(Ptr,Ptr)->bool),
        entry!(0x005f_51a0,load_challenge(Ptr,Ptr)->bool),
        entry!(0x005f_6930,load_class(Ptr,Ptr)->bool),
    ]
}

fn form_type(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    )
}
pub(super) fn size_of_chunk(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0040_1660,
        records::get_tes_file_m_actual_chunk_size(e, file)
    )
}
pub(super) fn convert_endian(e: &mut Engine, file: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x0040_1680,
        lifecycle::tes_file_get_b_must_endian_convert(e, file)
    ) != 0
}
pub(super) fn read_sized(e: &mut Engine, file: Ptr, buffer: Ptr, limit: u32) {
    typed_call!(
        FAMILY,
        0x0047_2890,
        plugin_loading::read_sized_chunk(e, Ptr::new(file.addr()), buffer, limit)
    );
}
fn aligned_chunk(
    e: &mut Engine,
    file: Ptr,
    min: u32,
    limit: Option<u32>,
    consume: impl FnOnce(&mut Engine, Ptr, u32),
) {
    let size = size_of_chunk(e, file);
    e.with_stack((size.wrapping_add(15) & !15).max(min), |e, buf| {
        read_sized(e, file, buf, limit.unwrap_or(size));
        consume(e, buf, size);
    });
}
enum Layout {
    Standard,
    Class,
    Flora,
}
fn read_components(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    name_offset: u32,
    layout: Layout,
    mut handle: impl FnMut(&mut Engine, &[u8; 4]),
) {
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, form.addr(), file.addr())
    );
    if !matches!(layout, Layout::Class) {
        typed_call!(
            FAMILY,
            0x0048_4ab0,
            tesform::set_flag_8(e, form.addr(), false)
        );
    }
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"EDID" if matches!(layout, Layout::Flora) => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, name| {
                    read_sized(e, file, name, 0x200);
                    e.vcall(form.addr(), 0x134, &args![name]);
                });
            }
            b"EDID" => aligned_chunk(
                e,
                file,
                if matches!(layout, Layout::Class) {
                    0
                } else {
                    16
                },
                Some(0x200),
                |e, text, _| {
                    e.vcall(form.addr(), 0x134, &args![text]);
                },
            ),
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"FULL" => {
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    form_components::load_full_name(e, component(form, name_offset), file.addr())
                );
            }
            tag => handle(e, tag),
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
}

fn message_icon(e: &mut Engine, form: Ptr, offset: u32, file: Ptr) {
    let icon = Ptr::new(component(form, offset));
    typed_call!(
        FAMILY,
        0x0047_a290,
        lifecycle::bgsmessageicon_load_texture_chunk(e, icon, file)
    );
}

fn set_id(e: &mut Engine, field: Ptr, id: u32) {
    typed_call!(
        ai::FAMILY,
        0x006e_cd40,
        ai::fields::combatprocedureattackmelee_write_u32_at_4(e, field, id)
    );
}

// Typed from 00503ef0
pub fn load_chips(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file).to_le_bytes()[0] != 0x6c {
        return false;
    }
    read_components(e, form, file, 0x30, Layout::Standard, |e, tag| match tag {
        b"ONAM" => aligned_chunk(e, file, 16, Some(0), |e, text, _| {
            typed_call!(
                magic::FAMILY,
                0x0040_37f0,
                magic::effect_processing::bs_string_set(e, form.byte_add(0x94), text, 0u32)
            );
        }),
        b"MOSD" | b"MODD" | b"MODL" | b"MODT" => {
            e.call(0x0048_92d0, &args![component(form, 0x3c), file]);
        }
        b"DEST" | b"DSTD" => {
            let part = Ptr::new(component(form, 0x80));
            typed_call!(
                FAMILY,
                0x0047_81e0,
                super::impact_records::bgs_destructible_object_form_load_chunk(e, part, file)
            );
        }
        b"MICO" => message_icon(e, form, 0x68, file),
        b"YNAM" => {
            let id = read_chunk_word(e, file);
            set_id(e, form.byte_add(0x88), id);
        }
        b"ZNAM" => {
            let id = read_chunk_word(e, file);
            typed_call!(
                cell_refs::FAMILY,
                0x0040_3550,
                cell_refs::extra_list::set_next(e, form.addr() + 0x88, id)
            );
        }
        b"ICON" => {
            e.call(0x0048_e3d0, &args![component(form, 0x5c), file]);
        }
        b"MODS" => aligned_chunk(e, file, 16, None, |e, buf, size| {
            let version = typed_call!(
                magic::FAMILY,
                0x0040_3570,
                magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
            );
            e.call(0x0048_a7b0, &args![form.byte_add(0x3c), buf, size, version]);
        }),
        _ => {}
    });
    true
}

fn casino_model(e: &mut Engine, file: Ptr, model: u32) {
    aligned_chunk(e, file, 16, Some(0), |e, text, _| {
        e.vcall(model, 0x18, &args![text]);
    });
    typed_call!(
        FAMILY,
        0x0048_93e0,
        components::tes_model_load_model_texture_chunk(e, model, file.addr())
    );
}

// Typed from 005048d0
pub fn load_casino(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file).to_le_bytes()[0] != 0x6d {
        return false;
    }
    let base = form.addr();
    let mut model = base.wrapping_add(0x24);
    let mut icons = [base.wrapping_add(0x164), base.wrapping_add(0x1b8)];
    read_components(e, form, file, 0x18, Layout::Standard, |e, tag| match tag {
        b"MOD2" => casino_model(e, file, base + 0x104),
        b"MOD3" => casino_model(e, file, base + 0x124),
        b"MOD4" => casino_model(e, file, base + 0x144),
        b"MODL" => {
            casino_model(e, file, model);
            model = model.wrapping_add(32);
        }
        b"ICON" | b"ICO2" => {
            let icon = &mut icons[usize::from(tag == b"ICO2")];
            e.call(0x0048_e3d0, &args![*icon, file]);
            *icon = icon.wrapping_add(12);
        }
        b"DATA" => {
            let data = form.byte_add(0x1e8);
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, base, file.addr(), data.addr(), 0x38u16)
            );
            if convert_endian(e, file) {
                typed_call!(
                    FAMILY,
                    0x004f_aaa0,
                    file_records::casino_data_endian(e, data)
                );
            }
        }
        _ => {}
    });
    true
}

fn description(e: &mut Engine, form: Ptr, file: Ptr) {
    let desc = Ptr::new(component(form, 0x24));
    typed_call!(
        FAMILY,
        0x0048_2d50,
        methods::tes_description_load_description_data(e, desc, file)
    );
}

// Typed from 005f51a0
pub fn load_challenge(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    read_components(e, form, file, 0x18, Layout::Standard, |e, tag| match tag {
        b"DATA" => {
            let data = form.byte_add(0x54);
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), data.addr(), 0x18u16)
            );
            if convert_endian(e, file) {
                typed_call!(
                    FAMILY,
                    0x005f_5480,
                    component_queries::teschallenge_invoke_offset(e, data)
                );
            }
        }
        b"DESC" => description(e, form, file),
        b"SCRI" => {
            let script = form.byte_add(0x2c);
            let id = read_chunk_word(e, file);
            set_id(e, script, id);
            typed_call!(
                FAMILY,
                0x0048_cd90,
                inventory_updates::tes_scriptable_form_init_item(e, script, form)
            );
        }
        b"ICON" => {
            e.call(0x0048_e3d0, &args![component(form, 0x38), file]);
        }
        b"SNAM" => {
            let id = read_chunk_word(e, file);
            typed_call!(
                FAMILY,
                0x004f_ebb0,
                fields::bgstalkingactivator_write_u32_at_74(e, form, id)
            );
        }
        b"XNAM" => {
            let id = read_chunk_word(e, file);
            typed_call!(
                cell_refs::FAMILY,
                0x0044_2a80,
                cell_refs::fields::modelloader_write_u32_at_78(e, form, id)
            );
        }
        b"MICO" => message_icon(e, form, 0x44, file),
        _ => {}
    });
    true
}

fn includes_components(e: &mut Engine, form: Ptr, file: Ptr, bytes: u32) -> bool {
    let size = size_of_chunk(e, file);
    let extra = typed_call!(
        FAMILY,
        0x0048_6620,
        tesform::components_data_size(e, form.addr())
    );
    size == extra.wrapping_add(bytes)
}
fn class_data(e: &mut Engine, form: Ptr, file: Ptr) {
    let data = form.byte_add(0x44);
    if includes_components(e, form, file, 0x1c) {
        typed_call!(
            FAMILY,
            0x0048_61f0,
            tesform::load_data(e, form.addr(), file.addr(), data.addr(), 0x1cu16)
        );
    } else if size_of_chunk(e, file) == 0x18 || includes_components(e, form, file, 0x18) {
        e.with_stack(0x18, |e, old| {
            if includes_components(e, form, file, 0x18) {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, form.addr(), file.addr(), old.addr(), 0x18u16)
                );
            } else {
                read_sized(e, file, old, 0x18);
            }
            if convert_endian(e, file) {
                typed_call!(
                    FAMILY,
                    0x005f_6c90,
                    actor_forms::tesclass_invoke_swap_word_2(e, old)
                );
            }
            let base = form.addr();
            let old = old.addr();
            let flags = e.mem.u8(old + 12);
            e.mem.set_u8(base + 0x54, flags);
            let services = e.mem.i32(old + 16);
            e.mem.set_i32(base + 0x58, services);
            for (from, to) in [(0x15, 0x5d), (0x14, 0x5c)] {
                let byte = e.mem.u8(old + from);
                e.mem.set_u8(base + to, byte);
            }
            for offset in [0, 4, 8] {
                let tag = e.mem.u32(old + offset);
                e.mem.set_u32(data.addr() + offset, tag);
            }
        });
        return;
    } else {
        read_sized(e, file, data, 0x1c);
    }
    if convert_endian(e, file) {
        typed_call!(
            FAMILY,
            0x005f_68d0,
            actor_forms::tesclass_invoke_swap_word(e, data)
        );
    }
}

// Typed from 005f6930
pub fn load_class(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file) != 7 {
        return false;
    }
    read_components(e, form, file, 0x18, Layout::Class, |e, tag| match tag {
        b"DATA" => class_data(e, form, file),
        b"DESC" => description(e, form, file),
        b"ICON" => {
            e.call(0x0048_e3d0, &args![component(form, 0x2c), file]);
        }
        b"ATTR" => e.with_stack(8, |e, buf| {
            read_sized(e, file, buf, 7);
            typed_call!(
                FAMILY,
                0x0048_0130,
                super::attributes::load_data(e, form.addr() + 0x38, buf.addr())
            );
        }),
        _ => {}
    });
    if !typed_call!(
        FAMILY,
        0x005f_6e20,
        operations::tesclass_test_is_valid_skill(e, form)
    ) {
        let name = e.vcall(form.addr(), 0x130, &args![]).u32();
        e.call(0x005b_5e40, &args![0x0104_8cf0u32, name]);
    }
    true
}

fn warning_count(e: &mut Engine) -> i32 {
    typed_call!(
        FAMILY,
        0x0046_e8a0,
        inventory_updates::tesdatahandler_get_offset(e)
    ) as i32
}
fn weather_list(e: &mut Engine, form: Ptr, file: Ptr) {
    let before = warning_count(e);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_b2b0,
        cell_refs::methods::message_handler_inc_disable_warning_count(e, 1u8)
    );
    e.call(0x0058_2940, &args![form.byte_add(0x30), file, form]);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_b2b0,
        cell_refs::methods::message_handler_inc_disable_warning_count(e, 0u8)
    );
    if warning_count(e) > before {
        let name = e.vcall(form.addr(), 0x130, &args![]).u32();
        e.call(0x005b_5e40, &args![0x0102_d700u32, name]);
    }
}

// Typed from 0052ac90
pub fn load_climate(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file).to_le_bytes()[0] != 0x36 {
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
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"TNAM" => read_sized(e, file, form.byte_add(0x50), 6),
            b"WLST" => weather_list(e, form, file),
            b"FNAM" | b"GNAM" => {
                let offset = if tag == u32::from_le_bytes(*b"FNAM") {
                    0x38
                } else {
                    0x44
                };
                e.call(0x0048_e3d0, &args![form.byte_add(offset), file]);
            }
            b"EDID" => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, text| {
                    read_sized(e, file, text, 0x200);
                    e.vcall(form.addr(), 0x134, &args![text]);
                });
            }
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"MODL" => {
                e.call(0x0048_92d0, &args![form.byte_add(0x18), file]);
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
    }
    true
}

// Typed from 00482f40
pub fn load_description(e: &mut Engine, description: Ptr, form: Ptr, wanted: u32) {
    const OWNER: u32 = 0x011c_5490;
    const TEXT: Ptr = Ptr::new(0x011c_5498);
    if form.is_null() {
        return;
    }
    if e.mem.u32(OWNER) == description.addr()
        && typed_call!(
            magic::FAMILY,
            0x0040_48e0,
            magic::methods::effectitem_query_offset(e, TEXT)
        ) != 0
    {
        return;
    }
    e.mem.set_u32(OWNER, description.addr());
    if e.hook_users(engine_core::extend::Hook::GetDescription) != 0
        && e.site(0x0048_2f7f, &[description.addr()]).is_some()
    {
        return;
    }
    typed_call!(
        magic::FAMILY,
        0x0040_37f0,
        magic::effect_processing::bs_string_set(e, TEXT, Ptr::NULL, 0u32)
    );
    let source = typed_call!(
        FAMILY,
        0x0048_4e60,
        tesform::get_file(e, form.addr(), -1i32)
    );
    let location = description.addr().wrapping_add(4);
    if source == 0 || e.mem.u32(location) == 0 {
        return;
    }
    let file = typed_call!(
        FAMILY,
        0x0047_39b0,
        file_records::tes_file_get_thread_safe_file(e, Ptr::new(source))
    );
    let offset = e.mem.u32(location);
    if !typed_call!(
        FAMILY,
        0x0047_23a0,
        plugin_loading::set_offset(e, file.cast(), offset)
    ) {
        return;
    }
    let actual = form_type(e, file).to_le_bytes()[0];
    let kind=typed_call!(crate::dispatch::FAMILY,0x0040_1170,crate::dispatch::form_words::byte_at_4(e,form); registers form).u32();
    let expected = e.mem.u8(0x0118_7000u32.wrapping_add(kind.wrapping_mul(12)));
    if expected != actual {
        return;
    }
    loop {
        if typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        ) == wanted
        {
            let size = size_of_chunk(e, file);
            e.with_stack(size, |e, buf| {
                read_sized(e, file, buf, 0);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0048_3080,
                    crate::dispatch::forward::tesdescription_forward_string_set(
                        e,
                        description,
                        buf
                    )
                );
            });
            break;
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
}

// Typed from 00508610
pub fn load_flora(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    let produce = Ptr::new(form.addr().wrapping_sub(0xc));
    read_components(e, form, file, 0x30, Layout::Flora, |e, tag| match tag {
        b"MOSD" | b"MODD" | b"MODL" | b"MODT" => {
            e.call(0x0048_92d0, &args![component(form, 0x3c), file]);
        }
        b"MODS" => {
            let size = size_of_chunk(e, file);
            e.with_stack(size, |e, buf| {
                read_sized(e, file, buf, size);
                let version = typed_call!(
                    magic::FAMILY,
                    0x0040_3570,
                    magic::alchemy_item::form_version(e, Ptr::new(file.addr()))
                );
                e.call(0x0048_a7b0, &args![form.byte_add(0x3c), buf, size, version]);
            });
        }
        b"SCRI" => {
            let script = form.byte_add(0x5c);
            let id = read_chunk_word(e, file);
            set_id(e, script, id);
            typed_call!(
                FAMILY,
                0x0048_cd90,
                inventory_updates::tes_scriptable_form_init_item(e, script, form)
            );
        }
        b"DEST" | b"DSTD" => {
            let part = Ptr::new(component(form, 0x68));
            typed_call!(
                FAMILY,
                0x0047_81e0,
                super::impact_records::bgs_destructible_object_form_load_chunk(e, part, file)
            );
        }
        b"PFIG" => {
            let id = read_chunk_word(e, file);
            set_id(e, produce, id);
        }
        b"PFPC" => e.with_stack(4, |e, chances| {
            read_sized(e, file, chances, 4);
            typed_call!(
                FAMILY,
                0x0048_b670,
                methods::tesproduceform_invoke_memcpy(e, produce, chances.addr())
            );
        }),
        _ => {}
    });
    true
}
