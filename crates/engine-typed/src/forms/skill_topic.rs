//! Skill component operations and dialogue topic lifetime.
use super::{destroy, fallout_shared, shared_queries, tesform, FAMILY};
use crate::{crt, dispatch, magic, scene, sky};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_8390, copy_skill(Ptr, Ptr)),
        entry!(0x0061_8430, skills_differ(Ptr, Ptr) -> bool),
        entry!(0x0061_84f0, set_editor_id(Ptr, Ptr) -> bool),
        entry!(0x0061_86d0, destroy_topic(Ptr)),
        entry!(0x0061_8aa0, load_topic(Ptr, Ptr) -> bool),
    ]
}

fn as_skill(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, form.addr(), 0u32, 0x0118_3028u32, 0x0118_6518u32, 0u32)
    )
}

// Typed from 00618390
pub fn copy_skill(e: &mut Engine, skill: Ptr, source: Ptr) {
    let other = as_skill(e, source);
    if other == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, skill.addr(), source.addr())
    );
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, skill.byte_add(0x2c), Ptr::new(other + 0x2c), 0x14u32)
    );
    for offset in [0x40, 0x48, 0x50, 0x58] {
        e.vcall(skill.addr() + offset, 8, &args![other + offset]);
    }
}

// Typed from 00618430
pub fn skills_differ(e: &mut Engine, skill: Ptr, source: Ptr) -> bool {
    let other = as_skill(e, source);
    if other == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, skill.addr(), other)
        ) != 0
    {
        return true;
    }
    let payload = e.call(0x005d_8a70, &args![other]).u32();
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, skill.addr() + 0x2c, payload, 0x14u32)
    ) != 0
    {
        return true;
    }
    [0x40, 0x48, 0x50, 0x58].into_iter().any(|offset| {
        e.vcall(skill.addr() + offset, 0xc, &args![other + offset])
            .u8()
            != 0
    })
}

// Typed from 006184f0
pub fn set_editor_id(e: &mut Engine, topic: Ptr, id: Ptr) -> bool {
    shared_queries::replace_text_buffer(e, topic.byte_add(0x40), id.addr(), false)
}

fn delete_infos(e: &mut Engine, entry: u32) {
    let array = e.call(0x0071_7e50, &args![entry]).u32();
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    for index in 0..count {
        let info = e.call(0x0061_9f20, &args![entry, index]).u32();
        if info == 0 {
            continue;
        }
        e.with_stack(4, |e, out| {
            let array = e.call(0x0071_7e50, &args![entry]).u32();
            e.call(0x0061_bd20, &args![array, index, out]);
        });
        e.call(0x0061_f340, &args![info, 0xffffu32]);
        e.vcall(info, 0x10, &args![1u32]);
    }
}

// Typed from 006186d0
pub fn destroy_topic(e: &mut Engine, topic: Ptr) {
    let base = topic.addr();
    e.mem.set_u32(base, 0x0104_d19c);
    e.mem.set_u32(base + 0x18, 0x0104_d188);
    let list = e.call(0x005d_8a70, &args![topic]).u32();
    if list != 0 {
        // Removing the first item keeps the head node in place.
        loop {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let entry = e.mem.u32(item);
            delete_infos(e, entry);
            if entry != 0 {
                typed_call!(
                    FAMILY,
                    0x0061_8890,
                    destroy::run_scalar_deleting_destructor_6(e, Ptr::new(entry), 1u32)
                );
            }
            typed_call!(
                sky::FAMILY,
                0x0063_f7b0,
                sky::runs::pop_first_node(e, Ptr::new(list))
            );
        }
    }
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, base)
    );
    for offset in [0x40, 0x34] {
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, topic.byte_add(offset))
        );
    }
    typed_call!(
        scene::FAMILY,
        0x0046_ffb0,
        scene::containers::list_destruct(e, topic.byte_add(0x2c))
    );
    typed_call!(
        FAMILY,
        0x0059_1300,
        fallout_shared::destruct_music_component(e, base + 0x18)
    );
    typed_call!(FAMILY, 0x0048_3630, tesform::destructor(e, base));
}

fn read_word(e: &mut Engine, file: Ptr, dest: Ptr) {
    typed_call!(
        FAMILY,
        0x0047_27f0,
        super::operations::tes_file_get_chunk_data(e, file, dest)
    );
}

fn read_data(e: &mut Engine, file: Ptr, dest: Ptr, size: u32) {
    typed_call!(
        FAMILY,
        0x0047_2890,
        super::plugin_loading::read_sized_chunk(e, file.cast(), dest, size)
    );
}

fn read_id(e: &mut Engine, topic: Ptr, file: Ptr) -> u32 {
    e.with_stack(4, |e, id| {
        read_word(e, file, id);
        let source = typed_call!(
            FAMILY,
            0x0048_4e60,
            tesform::get_file(e, topic.addr(), -1i32)
        );
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, id.addr(), source)
        );
        e.mem.u32(id.addr())
    })
}

fn info_record(e: &mut Engine, list: Ptr, index: u32) -> u32 {
    typed_call!(
        crate::pathing::FAMILY,
        0x006a_7af0,
        crate::pathing::navmesh::entry_12_of(e, list.cast(), index)
    )
}

fn apply_info_index(e: &mut Engine, list: Ptr, value: u32) {
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
    let last = count.wrapping_sub(1);
    if (last as i32) < 0 {
        return;
    }
    let record = info_record(e, list, last);
    e.mem.set_u32(record + 8, value);
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list));
    for index in 0..last {
        let earlier = info_record(e, list, index);
        let newest = info_record(e, list, last);
        if e.mem.u32(earlier) == e.mem.u32(newest) {
            let dest = info_record(e, list, index);
            e.mem.set_u32(dest + 8, value);
            typed_call!(
                crate::pathing::FAMILY,
                0x0061_bf70,
                crate::pathing::obstacle_cutter::edge_handle_array_remove(e, list, last, 1u8)
            );
            break;
        }
    }
}

fn default_topic(e: &mut Engine, topic: Ptr) {
    if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, topic)) > 0x7ff {
        return;
    }
    for kind in 0..8u8 {
        let offset = 4 * u32::from(kind);
        let mut i = 0u32;
        while i < e.mem.u32(0x0119_a41c + offset) {
            let position = i.wrapping_mul(12);
            let table = 0x0119_a43c + offset;
            let row = e.mem.u32(table).wrapping_add(position);
            if e.mem.u32(row) == topic.addr() {
                e.mem.set_u8(topic.addr() + 0x24, kind);
                let row = e.mem.u32(table).wrapping_add(position);
                let name = e.mem.u32(row + 8);
                e.vcall(topic.addr(), 0x134, &args![name]);
            }
            i += 1;
        }
    }
}

fn clear_topic_entries(e: &mut Engine, topic: Ptr) {
    let mut node = e.call(0x005d_8a70, &args![topic]).u32();
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            break;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item);
        if entry != 0 {
            typed_call!(
                dispatch::FAMILY,
                0x0084_54f0,
                dispatch::refs::array_clear(e, Ptr::new(entry + 0x1c), 1u8)
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00618aa0
pub fn load_topic(e: &mut Engine, topic: Ptr, file: Ptr) -> bool {
    let record = typed_call!(
        FAMILY,
        0x0047_2660,
        super::operations::tes_file_get_tes_form(e, file)
    );
    if record & 0xff != 0x45 {
        return false;
    }
    let base = topic.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    clear_topic_entries(e, topic);
    let mut current = 0u32;
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"EDID" => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    super::records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack(size, |e, buf| {
                    read_data(e, file, buf, 0x200);
                    e.vcall(base, 0x134, &args![buf]);
                });
            }
            b"OBND" => {
                e.vcall(base, 0xe0, &args![file]);
            }
            b"FULL" => {
                let name = if topic.is_null() { 0 } else { base + 0x18 };
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    super::form_components::load_full_name(e, name, file.addr())
                );
            }
            b"QSTI" => {
                let quest = read_id(e, topic, file);
                let entry = e.call(0x0061_95d0, &args![topic, quest, 0u32]).u32();
                if entry != 0 {
                    current = entry;
                    let array = e.call(0x0071_7e50, &args![entry]).u32();
                    let n = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                    let array = e.call(0x0071_7e50, &args![entry]).u32();
                    e.call(0x0086_4280, &args![array, n.wrapping_add(100)]);
                    let array = e.call(0x0071_7e50, &args![entry]).u32();
                    e.call(0x0060_0ab0, &args![array, 10u32]);
                }
            }
            b"INFC" => {
                let id = read_id(e, topic, file);
                if current != 0 {
                    e.with_stack(12, |e, info| {
                        e.mem.set_u32(info.addr() + 4, 0);
                        e.mem.set_u32(info.addr(), id);
                        e.mem.set_u32(info.addr() + 8, u32::MAX);
                        typed_call!(
                            crate::pathing::FAMILY,
                            0x006c_f4c0,
                            crate::pathing::path_arrays::append_12(
                                e,
                                Ptr::new(current + 0x1c),
                                info
                            )
                        );
                    });
                }
            }
            b"INFX" => {
                let value = e.with_stack(4, |e, out| {
                    e.mem.set_u32(out.addr(), u32::MAX);
                    read_word(e, file, out);
                    e.mem.u32(out.addr())
                });
                if current != 0 {
                    apply_info_index(e, Ptr::new(current + 0x1c), value);
                }
            }
            b"PNAM" => read_word(e, file, topic.byte_add(0x28)),
            b"XIDX" => read_word(e, file, topic.byte_add(0x3c)),
            b"DATA" => read_data(e, file, topic.byte_add(0x24), 2),
            b"TDUM" => e.with_stack(0x100, |e, buf| {
                read_data(e, file, buf, 0x100);
                typed_call!(
                    dispatch::FAMILY,
                    0x0061_9010,
                    dispatch::forward::run_forward_to_member_string_set(e, topic, buf)
                );
            }),
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    default_topic(e, topic);
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    e.set_global::<u32>(0x011c_beb0, base);
    true
}
