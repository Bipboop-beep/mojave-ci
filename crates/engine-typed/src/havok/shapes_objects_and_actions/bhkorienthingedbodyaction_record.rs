use super::BhkOrientHingedBodyAction;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::rigid_body_serialization::bhkprismaticconstraint_record::enter_context;
use engine_core::prelude::*;

const CLASS_RTTI: u32 = 0x0126_83ec;

// Typed from 00cb89c0
pub fn bhk_orient_hinged_body_action_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkOrientHingedBodyAction>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6b80, crate::havok::unary_action::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
