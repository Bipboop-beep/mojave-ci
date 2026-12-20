use crate::havok::actions::enter_scope;
use crate::havok::ragdoll_motion::push_viewer_string;
use engine_core::prelude::*;

const SPRING_ACTION_RTTI: u32 = 0x0126_85b0;

// Typed from 00cc31c0
pub fn bhk_spring_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_ad40,
        crate::havok::actions::bhk_binary_action_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(SPRING_ACTION_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
