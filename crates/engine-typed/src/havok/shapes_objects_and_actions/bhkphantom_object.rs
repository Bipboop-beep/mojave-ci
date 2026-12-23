use super::BhkPhantom;
use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use engine_core::prelude::*;
const PHANTOM_RTTI: u32 = 0x0126_823c;

// Typed from 00c9f480
pub fn bhk_phantom_get_viewer_strings(e: &mut Engine, this: Ptr<BhkPhantom>, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6190, crate::havok::world_object::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(PHANTOM_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
