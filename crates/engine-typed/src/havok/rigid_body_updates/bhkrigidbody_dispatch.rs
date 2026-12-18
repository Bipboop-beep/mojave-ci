use super::BhkRigidBody;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const HK_UFLOAT8_ASSIGN: u32 = 0x00ca_9360;

const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;

const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

const STRINGS_GROW: u32 = 0x0096_ad30;

// Typed from 00c8cd20
pub fn bhk_rigid_body_get_max_angular_velocity(e: &mut Engine, this: Ptr<BhkRigidBody>) -> f32 {
    if this.is_null() {
        return 0.0;
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return 0.0;
    }
    let motion = typed_call!(
        FAMILY,
        0x00ca_86c0,
        crate::havok::bodies::keyframed_word(e, body)
    );
    let index = if motion != 0 {
        e.mem.u8(motion + 0xbd)
    } else {
        let quantised = e.mem.u8(body.addr() + 0x19d);
        let bits = x87_quiet_bits(e.mem.u32(QUANTISED_FLOAT_TABLE + 4 * quantised as u32));
        e.with_stack(8, |e, scratch| {
            let value = scratch.addr();
            let byte = value + 4;
            e.mem.set_u32(value, bits);
            e.call(HK_UFLOAT8_ASSIGN, &args![byte, value]);
            e.mem.u8(byte)
        })
    };
    f32::from_bits(x87_quiet_bits(
        e.mem.u32(QUANTISED_FLOAT_TABLE + 4 * index as u32),
    ))
}

// Typed from 00c8ee20
pub fn bhk_rigid_body_add_motion_type(e: &mut Engine, strings: Ptr, motion: i32) {
    let value = match motion {
        1 => 0x010c_60d0,
        2 => 0x010c_60c0,
        3 => 0x010c_60bc,
        4 => 0x010c_60b0,
        5 => 0x010c_60a8,
        6 => 0x010c_609c,
        _ => 0x010c_6094,
    };
    let text = e
        .call(NI_GET_VIEWER_STRING_TEXT, &args![0x010c_60c8u32, value])
        .u32();
    if (1..=6).contains(&motion) {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), text);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(strings),
                    crate::word_as(slot)
                )
            );
        });
    } else {
        push_viewer_string(e, strings.addr(), text);
    }
}
