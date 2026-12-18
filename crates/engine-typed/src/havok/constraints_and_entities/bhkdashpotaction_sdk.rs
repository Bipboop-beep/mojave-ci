use crate::havok::constraints_and_entities::bhkdashpotaction_object::swap_cinfo_words;
use crate::havok::convex_shape::cinfo_of;
use engine_core::prelude::*;

// Typed from 00cc3c50
pub fn bhk_dashpot_action_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_aac0, crate::havok::actions::bhk_binary_action_save_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}
