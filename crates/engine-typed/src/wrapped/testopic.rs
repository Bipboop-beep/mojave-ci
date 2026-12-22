use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Whether one topic sorts before another (cdecl: the topics, by priority as a byte). It is native in the forms crate's
/// `topic_order` family, which this crate can't name.
const TOPIC_SORTS_BEFORE: u32 = 0x0061_a450;

/// `00619f20` (cdecl: per-quest entry, index): the info at that index.
const ENTRY_INFO: u32 = 0x0061_9f20;
/// `005b5e40` (`cdecl` format, ...): the log print.
const PRINT: u32 = 0x005b_5e40;
/// The global `TESTopic::Load` leaves the last loaded topic in.
const LAST_LOADED_TOPIC: u32 = 0x011c_beb0;
/// `"QUESTS: Could not find previous info (%08X) for TopicInfo (%08X) in
/// Topic \"%s\" (%08X)."`
const MISSING_PREVIOUS_INFO: u32 = 0x0104_d340;

/// `*006815c0(node)`.
fn item_of(e: &mut Engine, node: u32) -> u32 {
    let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(at)
}

// Typed from 00619820
/// `TESTopic::InsertInfo`: puts a response into the quest's part of the topic, after the one with this form ID.
pub fn tes_topic_insert_info(
    e: &mut Engine,
    this: Ptr,
    quest: u32,
    info: Ptr,
    previous: u32,
) -> bool {
    if quest == 0 || info.is_null() {
        return false;
    }
    let entry = typed_call!(
        crate::forms::FAMILY,
        0x0061_95d0,
        crate::forms::skill_topic::quest_entry(
            e,
            crate::word_as(this),
            crate::word_as(quest),
            crate::word_as(0u32)
        )
    )
    .into_ret()
    .u32();
    let array = |e: &mut Engine| {
        typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0071_7e50,
            engine_core::typed::shared::address_plus_4(e, entry)
        )
    };
    if previous == 0 {
        let infos = array(e);
        typed_call!(
            crate::forms::FAMILY,
            0x0061_bc10,
            crate::forms::unplaced_a_006::large_array_insert(
                e,
                crate::word_as(infos),
                crate::word_as(0u32),
                crate::word_as(info)
            )
        );
    } else {
        if previous != u32::MAX
            && typed_call!(
                crate::forms::FAMILY,
                0x0061_9a70,
                crate::forms::unplaced_a_006::topic_info_word_20(e, crate::word_as(info))
            )
            .into_ret()
            .u16()
                != 0xffff
        {
            e.with_stack(4, |e, out| {
                e.mem.set_u32(out.addr(), 0);
                let index = typed_call!(
                    crate::forms::FAMILY,
                    0x0061_9a70,
                    crate::forms::unplaced_a_006::topic_info_word_20(e, crate::word_as(info))
                )
                .into_ret()
                .u16();
                let infos = array(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_bd20,
                    crate::forms::unplaced_a_006::large_array_set_at(
                        e,
                        crate::word_as(infos),
                        crate::word_as(u32::from(index)),
                        crate::word_as(out)
                    )
                );
            });
        }
        if previous != u32::MAX {
            let found = e.call(0x0061_9e10, &args![this, previous, 1u8]).u32();
            if found != 0 && previous != 0 {
                let mut position = u32::MAX;
                if typed_call!(
                    crate::forms::FAMILY,
                    0x0061_9a70,
                    crate::forms::unplaced_a_006::topic_info_word_20(e, crate::word_as(found))
                )
                .into_ret()
                .u16()
                    == 0xffff
                {
                    let mut index = 0u32;
                    loop {
                        let infos = array(e);
                        let count =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos));
                        if index >= count {
                            break;
                        }
                        let infos = array(e);
                        let at = typed_call!(
                            leaf::FAMILY,
                            0x0087_7a30,
                            leaf::array_element(e, infos, index)
                        );
                        if e.mem.u32(at) == found {
                            position = index + 1;
                            break;
                        }
                        index += 1;
                    }
                } else {
                    let index = typed_call!(
                        crate::forms::FAMILY,
                        0x0061_9a70,
                        crate::forms::unplaced_a_006::topic_info_word_20(e, crate::word_as(found))
                    )
                    .into_ret()
                    .u16();
                    position = u32::from(index) + 1;
                }
                let infos = array(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_bc10,
                    crate::forms::unplaced_a_006::large_array_insert(
                        e,
                        crate::word_as(infos),
                        crate::word_as(position),
                        crate::word_as(info)
                    )
                );
            } else {
                let topic: u32 = e.global(LAST_LOADED_TOPIC);
                let topic_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, topic));
                let topic: u32 = e.global(LAST_LOADED_TOPIC);
                let name = e.vcall(topic, 0x130, &[]).u32();
                let info_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, info));
                e.call(
                    PRINT,
                    &args![MISSING_PREVIOUS_INFO, previous, info_id, name, topic_id],
                );
                let infos = array(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0061_bc10,
                    crate::forms::unplaced_a_006::large_array_insert(
                        e,
                        crate::word_as(infos),
                        crate::word_as(0u32),
                        crate::word_as(info)
                    )
                );
            }
        } else if typed_call!(
            crate::forms::FAMILY,
            0x0061_9a70,
            crate::forms::unplaced_a_006::topic_info_word_20(e, crate::word_as(info))
        )
        .into_ret()
        .u16()
            == 0xffff
        {
            let infos = array(e);
            let mut last = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos))
                .wrapping_sub(1) as i32;
            while last > 0 && e.call(ENTRY_INFO, &args![entry, last]).u32() == 0 {
                last -= 1;
            }
            last += 1;
            typed_call!(
                crate::forms::FAMILY,
                0x0061_f340,
                crate::forms::unplaced_a_006::topic_info_set_word_20(
                    e,
                    crate::word_as(info),
                    crate::word_as((last as u32) & 0xffff)
                )
            );
            e.with_stack(4, |e, info_at| {
                e.mem.set_u32(info_at.addr(), info.addr());
                let infos = array(e);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0086_4240,
                    crate::dispatch::operations::set_at_grow_query_array_set_at(
                        e,
                        crate::word_as(infos),
                        crate::word_as(last),
                        crate::word_as(info_at)
                    )
                );
            });
        }
    }
    let infos = array(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_bdc0,
        crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(infos))
    );
    let infos = array(e);
    typed_call!(
        crate::forms::FAMILY,
        0x0061_9fe0,
        crate::forms::unplaced_a_006::topic_index_infos(e, crate::word_as(infos))
    );
    true
}

// Typed from 0061a380
/// Puts a topic at its place in a sorted list, once.
pub fn fn_0061a380(e: &mut Engine, topic: u32, list: u32, by_priority: u8) {
    if topic == 0 || list == 0 {
        return;
    }
    e.with_stack(4, |e, topic_at| {
        e.mem.set_u32(topic_at.addr(), topic);
        if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(list),
                    crate::word_as(topic_at)
                )
            );
            return;
        }
        let mut node = list;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let current = item_of(e, node);
            let topic = e.mem.u32(topic_at.addr());
            if current == topic {
                return;
            }
            if e.call(TOPIC_SORTS_BEFORE, &args![current, topic, by_priority])
                .bool()
            {
                typed_call!(
                    crate::forms::FAMILY,
                    0x005a_e3d0,
                    crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                        e,
                        crate::word_as(node),
                        crate::word_as(topic_at)
                    )
                );
                return;
            }
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) == 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(node),
                        crate::word_as(topic_at)
                    )
                );
                return;
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
}

// Typed from 0061a5a0
/// Sorts a list of topics: takes out those that stand before a smaller one and puts them back in place.
pub fn fn_0061a5a0(e: &mut Engine, by_priority: u8, list: u32) {
    let head = if list == 0 {
        let handler = e.mem.u32(0x011c_3f2c);
        typed_call!(
            engine_core::typed::shared::FAMILY,
            0x0046_12e0,
            engine_core::typed::shared::address_plus_108(e, Ptr::<()>::new(handler))
        )
    } else {
        list
    };
    e.with_stack(0x10, |e, locals| {
        let temp = locals.addr();
        let moved_at = locals.addr() + 8;
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(temp))
        );
        let mut node = head;
        let mut previous = 0u32;
        while node != 0 && item_of(e, node) != 0 {
            let mut moved = false;
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node)) != 0 {
                let current = item_of(e, node);
                e.mem.set_u32(moved_at, current);
                let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                let following = item_of(e, next);
                if e.call(TOPIC_SORTS_BEFORE, &args![current, following, by_priority])
                    .bool()
                {
                    if previous != 0 {
                        typed_call!(
                            crate::ai::FAMILY,
                            0x0090_5330,
                            crate::ai::combat_behavior::remove_list_item_by_pointer(
                                e,
                                crate::word_as(previous),
                                crate::word_as(moved_at)
                            )
                        );
                        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
                    } else {
                        typed_call!(
                            crate::sky::FAMILY,
                            0x0063_f7b0,
                            crate::sky::runs::pop_first_node(e, crate::word_as(node))
                        );
                    }
                    typed_call!(
                        crate::forms::FAMILY,
                        0x005a_e3d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                            e,
                            crate::word_as(temp),
                            crate::word_as(moved_at)
                        )
                    );
                    moved = true;
                }
            }
            if !moved {
                previous = node;
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
        while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, temp)) {
            let topic = item_of(e, temp);
            typed_call!(
                crate::sky::FAMILY,
                0x0063_f7b0,
                crate::sky::runs::pop_first_node(e, crate::word_as(temp))
            );
            e.call(0x0061_a380, &args![topic, head, by_priority]);
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(temp))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_9820, tes_topic_insert_info(Ptr, u32, Ptr, u32) -> bool),
        entry!(0x0061_a380, fn_0061a380(u32, u32, u8)),
        entry!(0x0061_a5a0, fn_0061a5a0(u8, u32)),
    ]
}
