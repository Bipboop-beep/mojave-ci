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
        entry!(0x0048_e3d0, load_texture(Ptr, Ptr)),
        entry!(0x0061_6290,load_reputation(Ptr,Ptr)->bool),
        entry!(0x0061_65f0,reputation_size(Ptr,u32)->u16),
        entry!(0x0061_6710,reputation_title(Ptr)->u32),
        entry!(0x0048_cca0, save_script(Ptr)),
        entry!(0x0061_80a0, swap_skill(Ptr)),
        entry!(0x0061_8130,load_skill(Ptr,Ptr)->bool),
        entry!(0x0050_caf0,load_light(Ptr,Ptr)->bool),
        entry!(0x005a_68d0, load_screen_record(Ptr,Ptr) -> bool),
        entry!(0x005a_6ec0, can_display_screen(Ptr,Ptr) -> bool),
        entry!(0x005a_72f0, load_screen_type(Ptr,Ptr) -> bool),
        entry!(0x0050_9450, marker_enabled(Ptr,u32) -> bool),
        entry!(0x0048_72e0, health_component(Ptr) -> u32),
        entry!(0x005f_dcb0, load_hair(Ptr,Ptr) -> bool),
        entry!(0x005f_e810, load_idle(Ptr,Ptr) -> bool),
        entry!(0x0052_b440, load_image_space(Ptr,Ptr) -> bool),
        entry!(0x0050_8fd0, load_furniture(Ptr,Ptr) -> bool),
        entry!(0x0050_8610,load_flora(Ptr,Ptr)->bool),
        entry!(0x0048_2f40, load_description(Ptr, Ptr, u32)),
        entry!(0x0052_ac90,load_climate(Ptr,Ptr)->bool),
        entry!(0x0050_3ef0,load_chips(Ptr,Ptr)->bool),
        entry!(0x0050_48d0,load_casino(Ptr,Ptr)->bool),
        entry!(0x005f_51a0,load_challenge(Ptr,Ptr)->bool),
        entry!(0x005f_6930,load_class(Ptr,Ptr)->bool),
    ]
}

pub(super) fn form_type(e: &mut Engine, file: Ptr) -> u32 {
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
    Aligned,
    Screen,
    Flora,
}
fn read_components(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    name_offset: u32,
    layout: Layout,
    handle: impl FnMut(&mut Engine, &[u8; 4]),
) {
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, form.addr(), file.addr())
    );
    if !matches!(layout, Layout::Aligned) {
        typed_call!(
            FAMILY,
            0x0048_4ab0,
            tesform::set_flag_8(e, form.addr(), false)
        );
    }
    component_chunks(e, form, file, name_offset, layout, handle)
}
fn component_chunks(
    e: &mut Engine,
    form: Ptr,
    file: Ptr,
    name_offset: u32,
    layout: Layout,
    mut handle: impl FnMut(&mut Engine, &[u8; 4]),
) {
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
                if matches!(layout, Layout::Aligned | Layout::Screen) {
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
            b"FULL" if name_offset != 0 => {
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

pub(super) fn set_id(e: &mut Engine, field: Ptr, id: u32) {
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
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x5c)),
                    crate::word_as(file)
                )
            );
        }
        b"MODS" => aligned_chunk(e, file, 16, None, |e, buf, size| {
            let version = typed_call!(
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
                    crate::word_as(buf),
                    crate::word_as(size),
                    crate::word_as(version)
                )
            );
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
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(*icon),
                    crate::word_as(file)
                )
            );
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
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x38)),
                    crate::word_as(file)
                )
            );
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
    read_components(e, form, file, 0x18, Layout::Aligned, |e, tag| match tag {
        b"DATA" => class_data(e, form, file),
        b"DESC" => description(e, form, file),
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x2c)),
                    crate::word_as(file)
                )
            );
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
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0058_2940,
        crate::forms::weather_lists::load_list(
            e,
            form.byte_add(0x30),
            crate::word_as(file),
            crate::word_as(form)
        )
    );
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
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(form.byte_add(offset)),
                        crate::word_as(file)
                    )
                );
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
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_92d0,
                    crate::forms::models::load_model(
                        e,
                        crate::word_as(form.byte_add(0x18)),
                        crate::word_as(file)
                    )
                );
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
        b"MODS" => {
            let size = size_of_chunk(e, file);
            e.with_stack(size, |e, buf| {
                read_sized(e, file, buf, size);
                let version = typed_call!(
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
                        crate::word_as(buf),
                        crate::word_as(size),
                        crate::word_as(version)
                    )
                );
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

// Typed from 00509450
pub fn marker_enabled(e: &mut Engine, form: Ptr, index: u32) -> bool {
    index < 32 && e.mem.u32(form.addr() + 0x90) & (1u32 << index) != 0
}
// Typed from 004872e0
pub fn health_component(e: &mut Engine, form: Ptr) -> u32 {
    if form.is_null() {
        return 0;
    }
    let kind=typed_call!(crate::dispatch::FAMILY,0x0040_1170,crate::dispatch::form_words::byte_at_4(e,form); registers form).u32();
    match kind {
        0x18 => form.addr() + 0x68,
        0x28 => form.addr() + 0x94,
        0x2a | 0x2b => form.addr() + 0xb0,
        _ => 0,
    }
}
// Typed from 005fdcb0
pub fn load_hair(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file) != 10 {
        return false;
    }
    read_components(e, form, file, 0x18, Layout::Aligned, |e, tag| match tag {
        b"MODL" | b"MODT" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(
                    e,
                    crate::word_as(component(form, 0x24)),
                    crate::word_as(file)
                )
            );
        }
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x3c)),
                    crate::word_as(file)
                )
            );
        }
        b"DATA" => read_sized(e, file, form.byte_add(0x48), 1),
        _ => {}
    });
    true
}
fn idle_links(e: &mut Engine, form: Ptr, file: Ptr) {
    e.with_stack(8, |e, pair| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(e, pair, 0i32, 8u32)
        );
        read_sized(e, file, pair, 8);
        if convert_endian(e, file) {
            typed_call!(
                FAMILY,
                0x0046_2230,
                lifecycle::tesdatahandler_invoke_swap_word(e, pair)
            );
        }
        let parent = e.mem.u32(pair.addr());
        let previous = e.mem.u32(pair.addr() + 4);
        e.mem.set_u32(form.addr() + 0x44, parent);
        e.mem.set_u32(form.addr() + 0x48, previous);
    });
    let manager = e.mem.u32(0x011c_b6a0);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_fbf0,
        crate::forms::idle_manager::add_loaded_idle(
            e,
            crate::word_as(manager),
            crate::word_as(form)
        )
    );
}
// Typed from 005fe810
pub fn load_idle(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file) != 0x48 {
        return false;
    }
    read_components(e, form, file, 0, Layout::Aligned, |e, tag| match tag {
        b"MODL" | b"MODT" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_92d0,
                crate::forms::models::load_model(
                    e,
                    crate::word_as(component(form, 0x18)),
                    crate::word_as(file)
                )
            );
        }
        b"CTDA" => {
            let conditions = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, form)
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x0068_0960,
                crate::scripts::condition::condition_load(e, conditions, file)
            );
        }
        b"DATA" => {
            let data = form.byte_add(0x38);
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), data.addr(), 8u16)
            );
            if convert_endian(e, file) {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x005f_ea20,
                    crate::dispatch::forward::tesidleform_forward_to_member_swap_short(e, data)
                );
            }
        }
        b"ANAM" => idle_links(e, form, file),
        _ => {}
    });
    true
}
fn parameter_block(e: &mut Engine, to: Ptr, capacity: u32, from: Ptr, bytes: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004b_7580,
        crate::dispatch::forward::globalfunc_forward_crt_memcpy_s(e, to, capacity, from, bytes)
    );
}
// Typed from 0052b440
pub fn load_image_space(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file).to_le_bytes()[0] != 0x53 {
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
    e.with_stack(0x98, |e, buf| loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"EDID" => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, name| {
                    read_sized(e, file, name, 0x200);
                    e.vcall(form.addr(), 0x134, &args![name]);
                });
            }
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"DNAM" => {
                let data = form.byte_add(0x18);
                read_sized(e, file, buf, 0x98);
                if size_of_chunk(e, file) < 0x98 {
                    parameter_block(e, data, 0x3c, buf, 0x38);
                    e.mem.set_f32(form.addr() + 0x50, 1.0);
                    parameter_block(e, form.byte_add(0x54), 0x5c, buf.byte_add(0x38), 0x5c);
                } else {
                    parameter_block(e, data, 0x98, buf, 0x98);
                }
                if convert_endian(e, file) {
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00b8_ad00, crate::shader::image_manager::endian(e, crate::word_as(data)); words data);
                }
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
    true
}

// Typed from 00508fd0
pub fn load_furniture(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    // These temporaries stay live across chunk boundaries and are released in allocation order.
    let mut buffers = Vec::new();
    let mut reserve = |e: &mut Engine, bytes| {
        let block = e.mem.alloc(bytes);
        buffers.push(block);
        Ptr::<()>::new(block)
    };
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
            b"EDID" | b"MODS" => {
                let size = size_of_chunk(e, file);
                let buf = reserve(e, size);
                if tag == u32::from_le_bytes(*b"EDID") {
                    read_sized(e, file, buf, 0x200);
                    e.vcall(form.addr(), 0x134, &args![buf]);
                } else {
                    read_sized(e, file, buf, size);
                    let version = typed_call!(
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
                            crate::word_as(buf),
                            crate::word_as(size),
                            crate::word_as(version)
                        )
                    );
                }
            }
            b"OBND" => {
                e.vcall(form.addr(), 0xe0, &args![file]);
            }
            b"FULL" => {
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    form_components::load_full_name(e, component(form, 0x30), file.addr())
                );
            }
            b"MOSD" | b"MODD" | b"MODL" | b"MODT" => {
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
            b"SCRI" => {
                let word = reserve(e, 4);
                e.mem.set_u32(word.addr(), 0);
                typed_call!(
                    FAMILY,
                    0x0047_27f0,
                    operations::tes_file_get_chunk_data(e, file, word)
                );
                let script = form.byte_add(0x5c);
                let value = e.mem.u32(word.addr());
                set_id(e, script, value);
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
            b"MNAM" => {
                typed_call!(
                    FAMILY,
                    0x0047_27f0,
                    operations::tes_file_get_chunk_data(e, file, form.byte_add(0x90))
                );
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
    for block in buffers {
        e.mem.free(block);
    }
    true
}

use crate::{ai_queries, game_update};
use engine_core::typed::leaf;

// Typed from 005a72f0
pub fn load_screen_type(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    let data = form.byte_add(0x18);
    read_components(e, form, file, 0, Layout::Standard, |e, tag| {
        if tag == b"DATA" {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), data.addr(), 0x58u16)
            );
        }
    });
    if convert_endian(e, file) {
        typed_call!(
            FAMILY,
            0x005a_7400,
            super::load_screen::swap_load_screen_data(e, data)
        );
    }
    true
}
// Typed from 005a68d0
pub fn load_screen_record(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    read_components(e, form, file, 0, Layout::Screen, |e, tag| match tag {
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x18)),
                    crate::word_as(file)
                )
            );
        }
        b"DESC" => aligned_chunk(e, file, 0, Some(0), |e, text, _| {
            typed_call!(
                magic::FAMILY,
                0x0040_37f0,
                magic::effect_processing::bs_string_set(e, form.byte_add(0x38), text, 0u32)
            );
        }),
        b"LNAM" => {
            let location = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 12u32)
            );
            e.with_stack(4,|e,slot|{
          e.mem.set_u32(slot.addr(),location.addr());
          read_sized(e,file,location,12);
          if convert_endian(e,file){typed_call!(FAMILY,0x005a_6b10,actor_forms::tesloadscreen_call_member_swap_word_in_place(e,location); inline);}
          engine_core::typed_call!(crate::forms::FAMILY, 0x005a_e3d0, crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(e, crate::word_as(form.byte_add(0x2c)), crate::word_as(slot)));
       });
        }
        b"FNAM" => {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let editor = e.vcall(form.addr(), 0x130, &[]).u32();
            let filename = typed_call!(
                crate::scene::FAMILY,
                0x0089_1170,
                crate::scene::frame::member_at_20(e, file)
            );
            e.call(0x005b_5e40, &args![0x0103_6808u32, filename, editor, id]);
        }
        b"WMI1" => {
            let value = e.with_stack(4, |e, word| {
                typed_call!(
                    FAMILY,
                    0x0047_27f0,
                    operations::tes_file_get_chunk_data(e, file, word)
                );
                e.mem.u32(word.addr())
            });
            if value != 0 {
                e.mem.set_u32(form.addr() + 0x34, value);
            }
        }
        _ => {}
    });
    true
}
enum Location {
    Interior(u32),
    Exterior { world: u32, key: u32 },
}
pub(super) fn location_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}
fn location(e: &mut Engine, form: Ptr) -> Option<Location> {
    let kind=typed_call!(crate::dispatch::FAMILY,0x0040_1170,crate::dispatch::form_words::byte_at_4(e,form); registers form).u32();
    let interior = |e: &mut Engine, cell: u32| {
        typed_call!(
            game_update::FAMILY,
            0x0042_5fd0,
            game_update::frame::cell_is_interior(e, cell)
        )
    };
    match kind {
        0x39 => {
            if interior(e, form.addr()) {
                return Some(Location::Interior(location_id(e, form.addr())));
            }
            let world = typed_call!(
                cell_refs::FAMILY,
                0x0054_ddd0,
                cell_refs::cell_members::world_space(e, form.addr())
            );
            if world == 0 {
                return None;
            }
            let world = location_id(e, world);
            let y = typed_call!(
                game_update::FAMILY,
                0x0054_4c60,
                game_update::frame::cell_grid_y(e, form.addr())
            );
            let x = typed_call!(
                game_update::FAMILY,
                0x0054_4c30,
                game_update::frame::cell_grid_x(e, form.addr())
            );
            let key = typed_call!(cell_refs::FAMILY,0x0058_7410,cell_refs::methods::tesworldspace_get_shift(e,crate::word_as(x),crate::word_as(y)); words x,y);
            Some(Location::Exterior { world, key })
        }
        0x3a..=0x40 | 0x69 => {
            let cell = typed_call!(
                ai_queries::FAMILY,
                0x008d_6f30,
                ai_queries::queries::word_at_40(e, form.addr())
            );
            if cell != 0 && interior(e, cell) {
                return Some(Location::Interior(location_id(e, cell)));
            }
            let world = typed_call!(
                cell_refs::FAMILY,
                0x0057_5d70,
                cell_refs::reference_streams::tes_object_refr_get_world_space(e, form)
            );
            if world == 0 {
                return None;
            }
            let world = location_id(e, world);
            let pos = e.vcall(form.addr(), 0x1f4, &[]).u32();
            let key = typed_call!(
                cell_refs::FAMILY,
                0x0058_7440,
                cell_refs::reference_updates::tes_world_space_get_key_for_world_coord(
                    e,
                    Ptr::new(pos)
                )
            );
            Some(Location::Exterior { world, key })
        }
        0x41 => Some(Location::Interior(location_id(e, form.addr()))),
        _ => None,
    }
}
// Typed from 005a6ec0
pub fn can_display_screen(e: &mut Engine, screen: Ptr, form: Ptr) -> bool {
    let Some(location) = location(e, form) else {
        return false;
    };
    let mut node = screen.addr() + 0x2c;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = super::unplaced_members::item(e, node);
        let matches = match location {
            Location::Interior(id) => id != 0 && e.mem.u32(item) == id,
            Location::Exterior { world, key } => {
                world != 0 && e.mem.u32(item + 4) == world && e.mem.u32(item + 8) == key
            }
        };
        if matches {
            return true;
        }
        node = super::actor_base_data::node_next(e, node);
    }
    false
}

pub(super) fn read_id_into(e: &mut Engine, file: Ptr, word: Ptr) -> u32 {
    e.mem.set_u32(word.addr(), 0);
    typed_call!(
        FAMILY,
        0x0047_27f0,
        operations::tes_file_get_chunk_data(e, file, word)
    );
    e.mem.u32(word.addr())
}
fn light_data(e: &mut Engine, form: Ptr, file: Ptr) {
    use engine_core::x87::{x87_load32, x87_quiet_bits};
    let data = form.byte_add(0x9c);
    typed_call!(
        FAMILY,
        0x0048_61f0,
        tesform::load_data(e, form.addr(), file.addr(), data.addr(), 0x18u16)
    );
    if convert_endian(e, file) {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_3dc0,
            crate::pathing::navmesh_loadsave::data_chunk_byte_swap(e, data)
        );
    }
    let zero = e.global::<f64>(0x0101_2060);
    if x87_load32(e.mem.u32(form.addr() + 0xb0)) == zero {
        let default = x87_quiet_bits(e.global::<u32>(0x0102_49d8));
        e.mem.set_u32(form.addr() + 0xb0, default);
    }
    if x87_load32(e.mem.u32(form.addr() + 0xac)) == zero {
        e.mem.set_u32(form.addr() + 0xac, 1.0f32.to_bits());
    }
}
// Typed from 0050caf0
pub fn load_light(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file) & 0xff != 0x1e {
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
    e.mem.set_u32(form.addr() + 0xb0, 0);
    e.mem.set_u32(form.addr() + 0xac, 0);
    e.with_stack(4, |e, word| {
        component_chunks(e, form, file, 0x30, Layout::Flora, |e, tag| match tag {
            b"MOSD" | b"MODD" | b"MODL" | b"MODT" => {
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
            b"MODS" => {
                let size = size_of_chunk(e, file);
                e.with_stack(size, |e, buf| {
                    read_sized(e, file, buf, size);
                    let version = typed_call!(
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
                            crate::word_as(buf),
                            crate::word_as(size),
                            crate::word_as(version)
                        )
                    );
                });
            }
            b"SCRI" => {
                let script = form.byte_add(0x78);
                let id = read_id_into(e, file, word);
                set_id(e, script, id);
                typed_call!(
                    FAMILY,
                    0x0048_cd90,
                    inventory_updates::tes_scriptable_form_init_item(e, script, form)
                );
            }
            b"DEST" | b"DSTD" => {
                let part = Ptr::new(component(form, 0x94));
                typed_call!(
                    FAMILY,
                    0x0047_81e0,
                    super::impact_records::bgs_destructible_object_form_load_chunk(e, part, file)
                );
            }

            b"ICON" => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(form, 0x5c)),
                        crate::word_as(file)
                    )
                );
            }
            b"MICO" => message_icon(e, form, 0x68, file),
            b"DATA" => light_data(e, form, file),
            b"FNAM" => {
                typed_call!(
                    FAMILY,
                    0x0047_27f0,
                    operations::tes_file_get_chunk_data(e, file, form.byte_add(0xb4))
                );
            }
            b"SNAM" => {
                let id = read_id_into(e, file, word);
                e.mem.set_u32(form.addr() + 0xb8, id);
            }
            _ => {}
        })
    });
    true
}

const REPUTATION_TITLES: [u32; 16] = [
    0x011c_bce4,
    0x011c_bd28,
    0x011c_bbb0,
    0x011c_bc08,
    0x011c_bd74,
    0x011c_bbf0,
    0x011c_bc60,
    0x011c_bb2c,
    0x011c_bc40,
    0x011c_ba88,
    0x011c_bb58,
    0x011c_bbd8,
    0x011c_bcfc,
    0x011c_bd84,
    0x011c_bb04,
    0x011c_ba0c,
];
// Typed from 00616290
pub fn load_reputation(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    read_components(e, form, file, 0x18, Layout::Standard, |e, tag| match tag {
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(form, 0x24)),
                    crate::word_as(file)
                )
            );
        }
        b"MICO" => message_icon(e, form, 0x30, file),
        b"DATA" => {
            let amount = form.addr() + 0x40;
            typed_call!(
                FAMILY,
                0x0048_61f0,
                tesform::load_data(e, form.addr(), file.addr(), amount, 4u16)
            );
            if convert_endian(e, file) {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_3210,
                    crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(amount))
                );
            }
        }
        _ => {}
    });
    true
}
// Typed from 006165f0
pub fn reputation_size(e: &mut Engine, form: Ptr, flags: u32) -> u16 {
    typed_call!(
        FAMILY,
        0x0048_4bf0,
        tesform::flags_save_size(e, form.addr(), flags)
    )
    .wrapping_add(8)
}
// Typed from 00616710
pub fn reputation_title(e: &mut Engine, form: Ptr) -> u32 {
    e.with_stack(0x48, |e, frame| {
        let base = frame.addr();
        let table = base + 8;
        e.mem.set_u32(base, form.addr());
        for (offset, setting) in (0..64).step_by(4).zip(REPUTATION_TITLES) {
            e.mem.set_u32(table + offset, setting);
        }
        e.mem.set_u8(base + 6, 0);
        e.mem.set_u8(base + 7, 0);
        for (offset, positive) in [(6, 1i32), (7, 0i32)] {
            let level = typed_call!(
                FAMILY,
                0x0061_6950,
                component_queries::tes_reputation_query_in_order(e, form, positive)
            );
            e.mem.set_u8(base + offset, level);
        }
        // Signed indices can reach the saved frame preceding the title table.
        let row = i32::from(e.mem.i8(base + 7));
        let column = i32::from(e.mem.i8(base + 6));
        let setting = e.mem.u32(table.wrapping_add_signed(row * 16 + column * 4));
        typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, setting)
        )
    })
}

// Typed from 0048cca0
pub fn save_script(e: &mut Engine, component: Ptr) {
    let script = e.mem.u32(component.addr() + 4);
    if script != 0 {
        let id = location_id(e, script);
        typed_call!(
            FAMILY,
            0x0048_5910,
            tesform::add_chunk_word(e, u32::from_le_bytes(*b"SCRI"), id)
        );
    }
}
// Typed from 006180a0
pub fn swap_skill(e: &mut Engine, data: Ptr) {
    for offset in (0..20).step_by(4) {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(
                e,
                Ptr::new(data.addr().wrapping_add(offset)),
                0u32
            )
        );
    }
}
// Typed from 00618130
pub fn load_skill(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    if form_type(e, file) != 0xf {
        return false;
    }
    read_components(e, form, file, 0, Layout::Aligned, |e, tag| {
        let data = form.addr().wrapping_add(0x2c);
        let description = match tag {
            b"DESC" => component(form, 0x18),
            b"ANAM" => form.addr().wrapping_add(0x40),
            b"JNAM" => form.addr().wrapping_add(0x48),
            b"ENAM" => form.addr().wrapping_add(0x50),
            b"MNAM" => form.addr().wrapping_add(0x58),
            b"ICON" => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(form, 0x20)),
                        crate::word_as(file)
                    )
                );
                return;
            }
            b"DATA" => {
                typed_call!(
                    FAMILY,
                    0x0048_61f0,
                    tesform::load_data(e, form.addr(), file.addr(), data, 20u16)
                );
                if convert_endian(e, file) {
                    typed_call!(FAMILY, 0x0061_80a0, swap_skill(e, Ptr::new(data)); inline);
                }
                return;
            }
            _ => return,
        };
        typed_call!(
            FAMILY,
            0x0048_2d50,
            methods::tes_description_load_description_data(e, Ptr::new(description), file)
        );
    });
    true
}

// Typed from 0048e3d0
/// Load a texture path, stripping one initial backslash including for a root-only path.
pub fn load_texture(e: &mut Engine, texture: Ptr, file: Ptr) {
    if texture.addr() == 0 || file.addr() == 0 {
        return;
    }
    let assign = |e: &mut Engine, text: Ptr| {
        typed_call!(
            FAMILY,
            0x0048_9100,
            lifecycle::tessoundfile_set_sound_file(e, texture, text)
        );
    };
    if size_of_chunk(e, file) == 0 {
        assign(e, Ptr::new(0));
        return;
    }
    aligned_chunk(e, file, 0, Some(0), |e, text, _| {
        let start = text.addr();
        let length = |e: &mut Engine| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_6130,
                crate::crt::string::strlen(e, start)
            )
        };
        if length(e) != 0 && e.mem.u8(start) == b'\\' {
            // The original remeasures the shifting string on each step, including the terminator.
            let mut index = 0u32;
            while index < length(e) {
                let at = start.wrapping_add(index);
                let next = e.mem.u8(at.wrapping_add(1));
                e.mem.set_u8(at, next);
                index = index.wrapping_add(1);
            }
        }
        assign(e, text);
    });
}
