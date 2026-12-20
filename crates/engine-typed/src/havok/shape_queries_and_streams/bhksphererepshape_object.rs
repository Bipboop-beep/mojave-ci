use crate::havok::ragdoll_motion::push_viewer_string;
use crate::havok::rigid_body_serialization::bhkprismaticconstraint_record::enter_context;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_RTTI: u32 = 0x0126_8278;

// Typed from 00ca05b0
pub fn bhk_sphere_rep_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_context(e);
    typed_call!(
        FAMILY,
        0x00c8_51c0,
        crate::havok::shape_queries_and_streams::bhkshape_object::bhk_shape_get_viewer_strings(
            e, this, strings
        )
    );
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
