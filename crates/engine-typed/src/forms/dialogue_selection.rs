//! Dialogue selection for a topic and for the links on a previous response.
use super::{
    actor_base_data::{node_item, node_next},
    methods,
    skill_topic::{info_at, info_count, info_record, infos_of},
    tesform::list_node_empty,
    FAMILY,
};
use crate::{ai, dispatch, facegen, game_update, multibound, scene, scripts};
use engine_core::{prelude::*, typed::leaf};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_a7d0, pick_topic_info(Ptr, Ptr, u32, u32, u8, u32, u32) -> u32),
        entry!(0x0061_af30, pick_linked_info(Ptr, Ptr, u32, u32, u8, u32) -> u32),
    ]
}

pub(super) fn links_of(e: &mut Engine, info: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x009e_32d0,
        ai::fields::detailedactorpathhandler_read_u32_at_38(e, Ptr::new(info))
    )
}
fn ends_group(e: &mut Engine, info: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0061_aed0,
        methods::testopic_get_offset_2(e, Ptr::new(info))
    )
}
fn random_choice(e: &mut Engine, info: u32) -> bool {
    typed_call!(
        FAMILY,
        0x0061_9410,
        methods::testopic_get_offset(e, Ptr::new(info))
    )
}
struct Search {
    said: Ptr,
    speaker: u32,
    target: u32,
    random_only: bool,
    exclude: u32,
}
impl Search {
    fn accepts_quest(&self, e: &mut Engine, quest: u32) -> bool {
        if quest == 0
            || !typed_call!(
                game_update::FAMILY,
                0x0045_5620,
                game_update::scripts::quest_running(e, quest)
            )
        {
            return false;
        }
        let condition = typed_call!(
            FAMILY,
            0x005f_5760,
            super::fields::member_address_at_54(e, Ptr::new(quest))
        );
        typed_call!(
            scripts::FAMILY,
            0x0068_0c30,
            scripts::condition::condition_is_true(e, condition, self.speaker, self.target)
        )
    }
    fn accepts_info(&self, e: &mut Engine, info: u32, flag: u32) -> bool {
        e.mem.set_u8(flag, 0);
        if info == 0
            || (typed_call!(
                FAMILY,
                0x0061_aef0,
                methods::testopic_get_offset_3(e, Ptr::new(info))
            ) && e.vcall(self.speaker, 0xfc, &[]).bool()
                && typed_call!(
                    ai::FAMILY,
                    0x0093_5a40,
                    ai::mobile_object_dialogue::said_once_holds(e, Ptr::new(self.speaker), info)
                ))
        {
            return false;
        }
        let accepted = e
            .call(
                0x0061_e600,
                &args![info, flag, 0u32, self.speaker, self.target],
            )
            .bool();
        if accepted {
            e.mem.set_u8(self.said.addr(), 0);
        }
        accepted
    }
    fn excluded(&self, e: &mut Engine, info: u32, context: Option<(u32, u32)>) -> bool {
        let mut node = self.exclude;
        while node != 0 && !list_node_empty(e, node) {
            let item = node_item(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item)) == info {
                return true;
            }
            if let Some((entry, topic)) = context {
                let quest = e.mem.u32(entry);
                if !typed_call!(
                    FAMILY,
                    0x0061_af10,
                    methods::testopic_test_byte_3_c_address(e, Ptr::new(quest))
                ) && typed_call!(
                    scene::FAMILY,
                    0x0082_5c00,
                    scene::frame::word_at_14(e, Ptr::new(item))
                ) == e.mem.u32(entry)
                    && typed_call!(
                        facegen::FAMILY,
                        0x0044_edb0,
                        facegen::keyframe::word_at_10(e, Ptr::new(item))
                    ) == topic
                {
                    return true;
                }
            }
            node = node_next(e, node);
        }
        false
    }
    fn allows_links(&self, e: &mut Engine, info: u32, about: u32) -> bool {
        let links = links_of(e, info);
        if links == 0 {
            return true;
        }
        let mut node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, links));
        if about == 0 {
            let player: u32 = e.global(0x011d_ea3c);
            return list_node_empty(e, node) || self.target == player;
        }
        let mut matched = false;
        while node != 0 && !list_node_empty(e, node) {
            if node_item(e, node) == about {
                matched = true;
                break;
            }
            let form = node_item(e, node);
            if typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form)) == 0xd3 {
                matched = true;
                break;
            }
            node = node_next(e, node);
        }
        (!self.random_only && node != 0 && list_node_empty(e, node)) || matched
    }
}

struct Candidates {
    list: Ptr,
    count: u32,
    stopped: bool,
    fallback: u32,
}
enum Decision {
    Continue,
    Stop,
    Return(u32),
}
impl Candidates {
    fn new(e: &mut Engine, list: Ptr) -> Self {
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, list)
        );
        Self {
            list,
            count: 0,
            stopped: false,
            fallback: 0,
        }
    }
    fn slot(&self) -> u32 {
        self.list.addr() + 8
    }
    fn flag(&self) -> u32 {
        self.list.addr() + 12
    }
    fn remember(&mut self, e: &mut Engine, query: &Search, info: u32) {
        if !query.random_only && e.mem.u8(self.flag()) != 0 {
            self.fallback = info;
            e.mem.set_u8(query.said.addr(), 1);
        }
    }
    fn take(&mut self, e: &mut Engine) -> Decision {
        let info = e.mem.u32(self.slot());
        self.stopped |= ends_group(e, info);
        if list_node_empty(e, self.list.addr()) && !random_choice(e, info) {
            return Decision::Return(info);
        }
        if !random_choice(e, info) {
            self.stopped = true;
            return Decision::Stop;
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(self.list),
                crate::word_as(self.slot())
            )
        );
        self.count = self.count.wrapping_add(1);
        Decision::Continue
    }
    fn destroy(&self, e: &mut Engine) {
        typed_call!(
            scene::FAMILY,
            0x0046_ffb0,
            scene::containers::list_destruct(e, self.list)
        );
    }
    fn finish(self, e: &mut Engine, query: &Search) -> u32 {
        if list_node_empty(e, self.list.addr()) {
            self.destroy(e);
            return if query.random_only { 0 } else { self.fallback };
        }
        let mut remaining = if self.count == 0 {
            0
        } else {
            (typed_call!(FAMILY, 0x0048_7f50, super::leveled_list::random_number(e)) % self.count
                + 1) as i32
        };
        let mut node = self.list.addr();
        let mut chosen = 0;
        while remaining > 0 && node != 0 {
            let value = node_item(e, node);
            if value != 0 {
                chosen = value;
                remaining -= 1;
            }
            node = node_next(e, node);
        }
        typed_call!(
            scene::FAMILY,
            0x0047_0470,
            scene::containers::list_clear(e, self.list)
        );
        self.destroy(e);
        chosen
    }
}

// Typed from 0061af30
pub fn pick_linked_info(
    e: &mut Engine,
    info: Ptr,
    said: Ptr,
    speaker: u32,
    target: u32,
    random_only: u8,
    exclude: u32,
) -> u32 {
    e.mem.set_u8(said.addr(), 0);
    if info.is_null() || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, info)) {
        return 0;
    }
    let query = Search {
        said,
        speaker,
        target,
        random_only: random_only != 0,
        exclude,
    };
    e.with_stack(16, |e, list| {
        let mut candidates = Candidates::new(e, list);
        let mut node = if links_of(e, info.addr()) != 0 {
            let links = links_of(e, info.addr());
            typed_call!(
                dispatch::FAMILY,
                0x0046_0140,
                dispatch::refs::at_10(e, Ptr::new(links))
            )
            .addr()
        } else {
            0
        };
        while node != 0 && node_item(e, node) != 0 && !candidates.stopped {
            let item = node_item(e, node);
            e.mem.set_u32(candidates.slot(), item);
            let quest = typed_call!(
                multibound::FAMILY,
                0x0067_33e0,
                multibound::getters::word_at_48(e, Ptr::new(item))
            );
            node = node_next(e, node);
            if !query.accepts_quest(e, quest) || !query.accepts_info(e, item, candidates.flag()) {
                continue;
            }
            candidates.stopped |= ends_group(e, item);
            if !query.excluded(e, item, None) {
                match candidates.take(e) {
                    Decision::Return(result) => {
                        candidates.destroy(e);
                        return result;
                    }
                    Decision::Stop => break,
                    Decision::Continue => {}
                }
            }
            candidates.remember(e, &query, item);
            if candidates.stopped {
                break;
            }
        }
        candidates.finish(e, &query)
    })
}

fn collect_infos(e: &mut Engine, entry: u32, infos: Ptr) {
    typed_call!(
        FAMILY,
        0x0061_97c0,
        super::operations::testopic_construct_2(e, infos)
    );
    let source = infos_of(e, entry);
    for index in 0..info_count(e, source) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, source, index)
        );
        typed_call!(
            FAMILY,
            0x0086_3d90,
            super::lifecycle::tessaveloadgame_query_array_add_at(e, infos, slot)
        );
    }
    let links = Ptr::new(entry + 0x1c);
    let count = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, links));
    for index in 0..count {
        let record = info_record(e, links, index);
        if e.mem.u32(record + 4) == 0 {
            continue;
        }
        let record = info_record(e, links, index);
        let mut position = e.mem.u32(record + 8);
        if (position as i32) < 0 || position > info_count(e, infos.addr()) {
            position = info_count(e, infos.addr());
        }
        let record = info_record(e, links, index);
        let info = e.mem.u32(record + 4);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_bc10,
            crate::forms::unplaced_a_006::large_array_insert(
                e,
                crate::word_as(infos),
                crate::word_as(position),
                crate::word_as(info)
            )
        );
    }
}

struct TopicEntry {
    original: u32,
    entry: u32,
    about: u32,
}
impl TopicEntry {
    fn scan(
        &self,
        e: &mut Engine,
        query: &Search,
        candidates: &mut Candidates,
        infos: Ptr,
    ) -> Decision {
        let mut index = 0;
        loop {
            let info = if index < info_count(e, infos.addr()) {
                info_at(e, infos.addr(), index)
            } else {
                0
            };
            e.mem.set_u32(candidates.slot(), info);
            if info == 0 {
                break;
            }
            if query.accepts_info(e, info, candidates.flag()) {
                let check_links = query.random_only
                    || (self.about != 0
                        && typed_call!(
                            FAMILY,
                            0x0061_b9f0,
                            methods::testopic_get_offset_4(e, Ptr::new(self.about))
                        ) == 0);
                let take = if check_links && query.allows_links(e, info, self.about) {
                    candidates.stopped |= ends_group(e, info);
                    !query.excluded(e, info, Some((self.entry, self.original)))
                } else {
                    !check_links
                };
                if take {
                    match candidates.take(e) {
                        Decision::Continue => {}
                        outcome => return outcome,
                    }
                }
            }
            candidates.remember(e, query, info);
            if candidates.stopped {
                break;
            }
            index += 1;
        }
        Decision::Continue
    }
}

// Typed from 0061a7d0
#[allow(clippy::too_many_arguments)]
pub fn pick_topic_info(
    e: &mut Engine,
    topic: Ptr,
    said: Ptr,
    speaker: u32,
    target: u32,
    random_only: u8,
    about: u32,
    exclude: u32,
) -> u32 {
    let original = topic.addr();
    let topic = if !topic.is_null()
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_9df0,
            crate::forms::unplaced_a_006::topic_flag_bit_0(e, crate::word_as(topic))
        ) {
        typed_call!(FAMILY,0x0061_a2d0,super::record_values::tes_topic_get_topic(e,1u32,5i32); inline)
    } else {
        topic
    };
    e.mem.set_u8(said.addr(), 0);
    if topic.is_null() || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, topic)) {
        return 0;
    }
    let query = Search {
        said,
        speaker,
        target,
        random_only: random_only != 0,
        exclude,
    };
    e.with_stack(16, |e, list| {
        let mut candidates = Candidates::new(e, list);
        let mut node = engine_core::typed_call!(
            engine_core::typed::shared::FAMILY,
            0x005d_8a70,
            engine_core::typed::shared::address_plus_2c(e, crate::word_as(topic))
        );
        while node != 0 && node_item(e, node) != 0 && !candidates.stopped {
            let entry = node_item(e, node);
            let quest = e.mem.u32(entry);
            node = node_next(e, node);
            if !query.accepts_quest(e, quest) {
                continue;
            }
            let context = TopicEntry {
                original,
                entry,
                about,
            };
            let outcome = e.with_stack(0x18, |e, infos| {
                collect_infos(e, entry, infos);
                let result = context.scan(e, &query, &mut candidates, infos);
                typed_call!(FAMILY, 0x0061_8920, super::operations::invoke_2(e, infos));
                result
            });
            if let Decision::Return(info) = outcome {
                candidates.destroy(e);
                return info;
            }
        }
        candidates.finish(e, &query)
    })
}
