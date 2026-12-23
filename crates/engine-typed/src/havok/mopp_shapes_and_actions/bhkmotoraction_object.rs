use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use engine_core::prelude::*;
const MOTOR_ACTION_RTTI: u32 = 0x0126_85bc;

const NAME_GAIN: u32 = 0x0109_7d24;

const NAME_SPIN_RATE: u32 = 0x010c_96fc;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

fn havok_action(e: &Engine, this: Ptr) -> u32 {
    if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    }
}

// Typed from 00cc3840
pub fn bhk_motor_action_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6b80, crate::havok::unary_action::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(MOTOR_ACTION_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, strings, text);
    let havok = havok_action(e, this);
    let spin = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x30))
    } else {
        0
    };
    let text = e
        .call(VIEWER_STRING_FLOAT, &args![NAME_SPIN_RATE, spin])
        .u32();
    push_viewer_string(e, strings, text);
    let havok = havok_action(e, this);
    let gain = if havok != 0 {
        x87_quiet_bits(e.mem.u32(havok + 0x34))
    } else {
        0
    };
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e, crate::word_as(NAME_GAIN), crate::word_as(gain)); registers NAME_GAIN, gain).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}
