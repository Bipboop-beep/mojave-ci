use super::BhkPositionConstraintMotor;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use crate::havok::rigid_body_serialization::bhkprismaticconstraint_record::enter_context;
use engine_core::prelude::*;
const CLASS_RTTI: u32 = 0x0126_8730;

// Typed from 00cf4300
pub fn bhk_position_constraint_motor_get_viewer_strings(
    e: &mut Engine,
    _this: Ptr<BhkPositionConstraintMotor>,
    strings: Ptr,
) {
    let (word, saved) = enter_context(e);
    let class_name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings.addr(), text);
    e.mem.set_u32(word, saved);
}
