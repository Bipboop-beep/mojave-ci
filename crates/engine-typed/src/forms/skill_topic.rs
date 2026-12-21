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
        entry!(0x0061_9030, initialize_topic(Ptr)),
        entry!(0x0061_95d0, quest_entry(Ptr,u32,u32) -> u32),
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
    let payload = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(other))
    );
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
    let array = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
    );
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    for index in 0..count {
        let info = e.call(0x0061_9f20, &args![entry, index]).u32();
        if info == 0 {
            continue;
        }
        e.with_stack(4, |e, out| {
            let array = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_bd20,
                crate::forms::unplaced_a_006::large_array_set_at(
                    e,
                    crate::word_as(array),
                    crate::word_as(index),
                    crate::word_as(out)
                )
            );
        });
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_f340,
            crate::forms::unplaced_a_006::topic_info_set_word_20(
                e,
                crate::word_as(info),
                crate::word_as(0xffffu32)
            )
        );
        e.vcall(info, 0x10, &args![1u32]);
    }
}

// Typed from 006186d0
pub fn destroy_topic(e: &mut Engine, topic: Ptr) {
    let base = topic.addr();
    e.mem.set_u32(base, 0x0104_d19c);
    e.mem.set_u32(base + 0x18, 0x0104_d188);
    let list = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
    );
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

pub(super) fn info_record(e: &mut Engine, list: Ptr, index: u32) -> u32 {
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
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
    );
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
                let entry = typed_call!(FAMILY, 0x0061_95d0, quest_entry(e, topic, quest, 0u32));
                if entry != 0 {
                    current = entry;
                    let array = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
                    );
                    let n = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array));
                    let array = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
                    );
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0086_4280,
                        crate::dispatch::unplaced_b_g2::large_array_set_size(
                            e,
                            crate::word_as(array),
                            crate::word_as(n.wrapping_add(100))
                        )
                    );
                    let array = engine_core::typed_call!(
                        engine_core::typed::shared::FAMILY,
                        0x0071_7e50,
                        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
                    );
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0060_0ab0,
                        crate::forms::unplaced_a_006::set_word_14(
                            e,
                            crate::word_as(array),
                            crate::word_as(10u32)
                        )
                    );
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

const QUEST_TYPE: u32 = 0x0118_6500;
const INFO_TYPE: u32 = 0x0118_4738;

fn resolve_form(e: &mut Engine, id: u32, kind: u32) -> u32 {
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    super::ammunition::cast_form(e, form, kind)
}

pub(super) fn infos_of(e: &mut Engine, entry: u32) -> u32 {
    engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(entry))
    )
}

pub(super) fn info_count(e: &mut Engine, infos: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos))
}

pub(super) fn info_at(e: &mut Engine, infos: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, infos, index)
    );
    e.mem.u32(slot)
}

fn contains_info(e: &mut Engine, entry: u32, info: u32) -> bool {
    let mut index = 0;
    loop {
        let infos = infos_of(e, entry);
        if index >= info_count(e, infos) {
            return false;
        }
        let infos = infos_of(e, entry);
        if info_at(e, infos, index) == info {
            return true;
        }
        index += 1;
    }
}

fn resolve_links(e: &mut Engine, entry: u32) {
    let links = Ptr::new(entry + 0x1c);
    let mut remaining = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, links)) as i32;
    let mut index = 0;
    while remaining > 0 {
        let record = info_record(e, links, index);
        let id = e.mem.u32(record);
        let info = resolve_form(e, id, INFO_TYPE);
        let record = info_record(e, links, index);
        e.mem.set_u32(record + 4, info);
        let remove = if info == 0 {
            let quest_id = e.mem.u32(entry);
            resolve_form(e, quest_id, QUEST_TYPE);
            true
        } else {
            contains_info(e, entry, info)
        };
        if remove {
            typed_call!(
                crate::pathing::FAMILY,
                0x0061_bf70,
                crate::pathing::obstacle_cutter::edge_handle_array_remove(e, links, index, 1u8)
            );
        } else {
            index += 1;
        }
        remaining -= 1;
    }
}

fn warn_missing_quest(e: &mut Engine, topic: Ptr, entry: u32) {
    if infos_of(e, entry) == 0 {
        return;
    }
    let infos = infos_of(e, entry);
    let total = info_count(e, infos) as i32;
    let mut live = 0u32;
    for index in 0..total {
        let infos = infos_of(e, entry);
        let info = info_at(e, infos, index as u32);
        if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, info)) {
            live += 1;
        }
    }
    if live != 0 {
        let name = e.vcall(topic.addr(), 0x130, &[]).u32();
        e.call(0x005b_5e40, &args![0x0104_d2d8u32, name, live]);
    }
}

fn resolve_quest(e: &mut Engine, topic: Ptr, entry: u32) {
    resolve_links(e, entry);
    let id = e.mem.u32(entry);
    if id != 0 {
        let quest = resolve_form(e, id, QUEST_TYPE);
        e.mem.set_u32(entry, quest);
    } else if e.mem.u32(entry + 0x2c) != 0 {
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), e.mem.u32(entry + 0x2c));
            let file = typed_call!(
                FAMILY,
                0x0048_4e60,
                tesform::get_file(e, topic.addr(), -1i32)
            );
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            e.mem.u32(slot.addr())
        });
        let quest = resolve_form(e, id, QUEST_TYPE);
        e.mem.set_u32(entry + 0x2c, quest);
    } else {
        warn_missing_quest(e, topic, entry);
    }
    e.mem.set_u8(entry + 0x30, 1);
}

fn initialize_infos(e: &mut Engine, entry: u32) {
    let infos = infos_of(e, entry);
    if infos == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0061_bdc0,
        crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(infos))
    );
    let count = info_count(e, infos);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0086_4280,
        crate::dispatch::unplaced_b_g2::large_array_set_size(
            e,
            crate::word_as(infos),
            crate::word_as(count)
        )
    );
    for index in 0..info_count(e, infos) {
        let info = info_at(e, infos, index);
        if info != 0 {
            let quest = e.mem.u32(entry);
            typed_call!(
                crate::ai::FAMILY,
                0x0067_3400,
                crate::ai::fields::low_process_set_second_generic_location(
                    e,
                    Ptr::new(info),
                    Ptr::new(quest)
                )
            );
            e.vcall(info, 0x88, &[]);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0061_f340,
                crate::forms::unplaced_a_006::topic_info_set_word_20(
                    e,
                    crate::word_as(info),
                    crate::word_as(index & 0xffff)
                )
            );
        }
    }
}

// Typed from 00619030
pub fn initialize_topic(e: &mut Engine, topic: Ptr) {
    use super::actor_base_data::{node_item, node_next};
    if typed_call!(
        dispatch::FAMILY,
        0x0040_13e0,
        dispatch::form_words::flag_8(e, topic)
    ) {
        return;
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
    );
    while node != 0 && node_item(e, node) != 0 {
        let entry = node_item(e, node);
        if entry != 0 {
            if e.mem.u8(entry + 0x30) == 0 {
                resolve_quest(e, topic, entry);
            }
            initialize_infos(e, entry);
        }
        node = node_next(e, node);
    }
    if typed_call!(
        FAMILY,
        0x0061_9410,
        super::methods::testopic_get_offset(e, topic)
    ) {
        let player: Ptr = e.global(0x011d_ea3c);
        typed_call!(
            crate::ai::FAMILY,
            0x0095_2830,
            crate::ai::actor_state::playercharacter_test_frame_bytes(
                e,
                player,
                topic.addr(),
                0u8,
                0u32
            )
        );
    }
    typed_call!(
        FAMILY,
        0x0048_4ab0,
        tesform::set_flag_8(e, topic.addr(), true)
    );
}

fn quest_matches(e: &mut Engine, entry: u32, quest: u32) -> bool {
    let resolved = e.mem.u8(entry + 0x30) != 0;
    [0, 0x2c].into_iter().any(|offset| {
        let value = e.mem.u32(entry + offset);
        if resolved {
            value != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, value)) == quest
        } else {
            value == quest
        }
    })
}

// Typed from 006195d0
/// Find the topic's entry by either quest ID, creating an unresolved entry on a miss.
pub fn quest_entry(e: &mut Engine, topic: Ptr, quest: u32, _unused: u32) -> u32 {
    use super::actor_base_data::{node_item, node_next};
    if quest == 0 {
        return 0;
    }
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x005d_8a70,
        engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
    );
    let mut found = 0;
    while node != 0 && node_item(e, node) != 0 && found == 0 {
        let candidate = node_item(e, node);
        node = node_next(e, node);
        if candidate != 0 && quest_matches(e, candidate, quest) {
            found = candidate;
        }
    }
    if found != 0 {
        return found;
    }
    let block = super::models::allocate(e, 0x34);
    let entry = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0061_9740,
            super::operations::testopic_construct(e, Ptr::new(block))
        )
        .addr()
    };
    // The original still writes the ID and appends the null pointer on allocation failure.
    e.mem.set_u32(entry, quest);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x005d_8a70,
            engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
        ))
        .ptr();
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(e, list, slot)
        );
    });
    entry
}
