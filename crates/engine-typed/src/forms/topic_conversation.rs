//! Dialogue construction and selection of follow-up topics.
use super::{
    actor_base_data::{node_item, node_next},
    FAMILY,
};
use crate::{ai, cell_refs, crt, dispatch, extra_data, interface, scripts, sky};
use engine_core::{prelude::*, typed::leaf};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0061_b440,create_conversation(u32,u32,u32,u32)->u32)]
}

// The game passes the item slot by address. Keep the 500 choice flags and
// their neighbours together so an oversized link list aliases the same words.
const COUNT: u32 = 0x30;
const CHOICES: u32 = 0x34;
const USED: u32 = 0x38;
const NEXT: u32 = 0x80c;
const DONE: u32 = 0x813;
const TOPIC: u32 = 0x814;
const PICK: u32 = 0x818;
const TARGET: u32 = 0x81c;
const PREVIOUS: u32 = 0x824;
const ITEM: u32 = 0x828;
const SPEAKER: u32 = 0x82c;
const INITIAL_SPEAKER: u32 = 0x838;
const INITIAL_TARGET: u32 = 0x83c;
const LIST: u32 = 0x840;
const INITIAL_TOPIC: u32 = 0x844;

struct Conversation(u32);
fn list_count(e: &mut Engine, list: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32()
}
fn info_of(e: &mut Engine, item: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item))
}
fn kind(e: &mut Engine, form: u32) -> i32 {
    typed_call!(
        FAMILY,
        0x0061_b9f0,
        super::methods::testopic_get_offset_4(e, Ptr::new(form))
    )
}
fn default_topic(e: &mut Engine, id: u32) -> u32 {
    let handler = Ptr::new(e.mem.u32(0x011c_3f2c));
    typed_call!(
        FAMILY,
        0x0046_1690,
        super::components::tes_data_handler_get_topic(e, handler, id)
    )
    .addr()
}
fn random(e: &mut Engine) -> i32 {
    typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e))
}

impl Conversation {
    fn read(&self, e: &Engine, offset: u32) -> u32 {
        e.mem.u32(self.0.wrapping_add(offset))
    }
    fn write(&self, e: &mut Engine, offset: u32, value: u32) {
        e.mem.set_u32(self.0.wrapping_add(offset), value);
    }
    fn make_item(&self, e: &mut Engine) -> u32 {
        let topic = Ptr::new(self.read(e, TOPIC));
        let speaker = self.read(e, SPEAKER);
        let target = self.read(e, TARGET);
        let previous = self.read(e, PREVIOUS);
        let list = self.read(e, LIST);
        typed_call!(FAMILY,0x0061_b320,super::record_values::tes_topic_create_dialogue_item(e,topic,speaker,target,previous,list,0u8); inline)
    }
    fn run_results(&self, e: &mut Engine, item: u32) {
        if info_of(e, item) == 0 {
            return;
        }
        let info = Ptr::new(info_of(e, item));
        if typed_call!(
            cell_refs::FAMILY,
            0x0057_9200,
            cell_refs::fields::tesobjectrefr_test_bit_3_at_25(e, info)
        ) {
            for stage in [0u32, 1] {
                let speaker = self.read(e, INITIAL_SPEAKER);
                let current = info_of(e, item);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0061_f170,
                    crate::forms::topic_info::run_result(
                        e,
                        crate::word_as(current),
                        crate::word_as(stage),
                        crate::word_as(speaker)
                    )
                );
            }
            let current = Ptr::new(info_of(e, item));
            typed_call!(
                FAMILY,
                0x0061_f150,
                super::lifecycle::tes_topic_info_add_topic_list(e, current)
            );
        }
    }
    fn mark_choice(&self, e: &mut Engine, count: u32) {
        if count != 0 {
            let first = self.read(e, PICK) == u32::MAX;
            while self.read(e, PICK) == u32::MAX
                || self.read(e, CHOICES.wrapping_add(self.read(e, PICK).wrapping_mul(4))) != 0
            {
                let value = random(e)
                    .wrapping_rem(self.read(e, COUNT) as i32)
                    .wrapping_add(1);
                self.write(e, PICK, value as u32);
                if first {
                    break;
                }
            }
        }
        let pick = self.read(e, PICK);
        if pick as i32 > 0 {
            self.write(e, CHOICES.wrapping_add(pick.wrapping_mul(4)), 1);
        }
        let mut step = 0;
        while step < (self.read(e, PICK) as i32) {
            let node = self.read(e, CHOICES);
            if node == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                break;
            }
            let topic = node_item(e, node);
            self.write(e, TOPIC, topic);
            let next = node_next(e, node);
            self.write(e, CHOICES, next);
            step += 1;
        }
    }
    fn choose_next(&self, e: &mut Engine) {
        let item = self.read(e, ITEM);
        if info_of(e, item) == 0 {
            e.mem.set_u8(self.0 + DONE, 1);
            return;
        }
        let info = info_of(e, item);
        if super::dialogue_selection::links_of(e, info) == 0 {
            e.mem.set_u8(self.0 + DONE, 1);
            return;
        }
        let info = info_of(e, item);
        let links = super::dialogue_selection::links_of(e, info);
        let head = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, links)
        );
        self.write(e, CHOICES, head);
        let count = list_count(e, head);
        self.write(e, COUNT, count);
        self.mark_choice(e, count);
        let current = info_of(e, self.read(e, ITEM));
        let swap = match kind(e, current) {
            0 => true,
            2 => random(e) % 2 == 0,
            _ => false,
        };
        if swap {
            let speaker = self.read(e, SPEAKER);
            self.write(e, SPEAKER, self.read(e, TARGET));
            self.write(e, TARGET, speaker);
        }
        e.mem.set_u8(self.0 + DONE, 1);
        for i in 0..self.read(e, COUNT) {
            if self.read(e, USED.wrapping_add(i.wrapping_mul(4))) == 0 {
                e.mem.set_u8(self.0 + DONE, 0);
                break;
            }
        }
        let next = self.make_item(e);
        self.write(e, NEXT, next);
    }
}

fn print_lines(e: &mut Engine, mut node: u32) {
    const PRINT: u32 = 0x0070_3c00;
    e.call(PRINT, &args![0x0104_d410u32]);
    let mut index = 1u32;
    while node != 0 && node_item(e, node) != 0 {
        let item = node_item(e, node);
        node = node_next(e, node);
        if item != 0 {
            let has_text = typed_call!(
                interface::FAMILY,
                0x0083_c7b0,
                interface::dialogue_item::dialogue_item_first_response(e, Ptr::new(item))
            );
            let speaker = typed_call!(
                ai::FAMILY,
                0x0096_11e0,
                ai::actor_frame::word_at_18(e, Ptr::new(item))
            );
            if has_text {
                let response = typed_call!(
                    interface::FAMILY,
                    0x0083_c820,
                    interface::dialogue_item::dialogue_item_get_current_response(e, Ptr::new(item))
                );
                let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, response));
                let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, at));
                let name = e.vcall(speaker, 0x130, &[]).u32();
                e.call(PRINT, &args![0x0104_d3f8u32, index, name, text]);
            } else {
                let name = e.vcall(speaker, 0x130, &[]).u32();
                e.call(PRINT, &args![0x0104_d3d8u32, index, name]);
            }
        }
        index = index.wrapping_add(1);
    }
}
impl Conversation {
    fn build(&self, e: &mut Engine) -> u32 {
        self.write(e, SPEAKER, self.read(e, INITIAL_SPEAKER));
        self.write(e, TARGET, self.read(e, INITIAL_TARGET));
        self.write(e, TOPIC, 0);
        self.write(e, PREVIOUS, 0);
        let speaker = self.read(e, SPEAKER);
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, speaker));
        if form != 0
            && typed_call!(
                dispatch::FAMILY,
                0x0040_1170,
                dispatch::form_words::byte_at_4(e, Ptr::new(form)); registers form
            )
            .u32()
                == 0x2b
            && e.vcall(form + 0x30, 0x68, &[]).u32() == 0
        {
            return 0;
        }
        self.write(e, TOPIC, self.read(e, INITIAL_TOPIC));
        if self.read(e, TOPIC) == 0 {
            let fallback = default_topic(e, 0xd2);
            self.write(e, TOPIC, fallback);
        }
        self.write(e, ITEM, 0);
        self.write(e, PICK, u32::MAX);
        let seed = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0061_b9d0,
            crate::forms::unplaced_a_006::time64_wrapper(e, crate::word_as(0u32))
        ))
        .u32();
        typed_call!(crt::FAMILY, 0x00ec_ada6, crt::math::srand(e, seed));
        while self.read(e, TOPIC) != 0 && list_count(e, self.read(e, LIST)) < 100 {
            let item = self.make_item(e);
            self.write(e, ITEM, item);
            if item == 0 {
                let initial = self.read(e, INITIAL_TOPIC);
                if initial != 0 && kind(e, initial) != 1 {
                    break;
                }
                let fallback = default_topic(e, 0xd4);
                self.write(e, TOPIC, fallback);
                let replacement = self.make_item(e);
                self.write(e, ITEM, replacement);
                if replacement == 0 {
                    break;
                }
            }
            self.run_results(e, self.read(e, ITEM));
            let list = Ptr::new(self.read(e, LIST));
            typed_call!(
                ai::FAMILY,
                0x0090_5820,
                ai::actor_state::highprocess_update_operator_new(e, list, Ptr::new(self.0 + ITEM))
            );
            self.write(e, PREVIOUS, self.read(e, TOPIC));
            self.write(e, TOPIC, 0);
            self.write(e, NEXT, 0);
            e.mem.set_u8(self.0 + DONE, 0);
            typed_call!(
                crt::FAMILY,
                0x0040_3d30,
                crt::mem::memset_wrapper(e, Ptr::new(self.0 + USED), 0i32, 2000u32)
            );
            self.write(e, PICK, u32::MAX);
            while self.read(e, NEXT) == 0 && e.mem.u8(self.0 + DONE) == 0 {
                self.choose_next(e);
            }
        }
        if e.global::<u8>(0x011c_beac) != 0 {
            print_lines(e, self.read(e, LIST));
        }
        list_count(e, self.read(e, LIST))
    }
}

// Typed from 0061b440
pub fn create_conversation(
    e: &mut Engine,
    speaker: u32,
    target: u32,
    list: u32,
    topic: u32,
) -> u32 {
    if list == 0 {
        return 0;
    }
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let item = node_item(e, list);
        if item != 0 {
            typed_call!(
                scripts::FAMILY,
                0x005c_90d0,
                scripts::dialogue::dialogue_item_scalar_deleting_destructor(
                    e,
                    Ptr::new(item),
                    1u32
                )
            );
        }
        typed_call!(
            sky::FAMILY,
            0x0063_f7b0,
            sky::runs::pop_first_node(e, Ptr::new(list))
        );
    }
    if speaker == 0 || target == 0 {
        return 0;
    }
    e.with_stack(0x848, |e, block| {
        let conversation = Conversation(block.addr());
        conversation.write(e, INITIAL_SPEAKER, speaker);
        conversation.write(e, INITIAL_TARGET, target);
        conversation.write(e, LIST, list);
        conversation.write(e, INITIAL_TOPIC, topic);
        conversation.build(e)
    })
}
