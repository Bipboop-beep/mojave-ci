use super::BhkOrientHingedBodyAction;
use engine_core::prelude::*;
fn enter_context(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + THREAD_CONTEXT;
    let previous = e.mem.u32(word);
    e.mem.set_u32(word, THREAD_CONTEXT_VALUE);
    (word, previous)
}

const THREAD_CONTEXT: u32 = 0x2b4;

const THREAD_CONTEXT_VALUE: u32 = 0x10;

const BASE_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

const CLASS_RTTI: u32 = 0x0126_83ec;

const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

// Typed from 00cb89c0
pub fn bhk_orient_hinged_body_action_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    e.call(BASE_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
