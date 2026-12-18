use engine_core::prelude::*;
const MOTOR_ACTION_RTTI: u32 = 0x0126_85bc;

const NAME_GAIN: u32 = 0x0109_7d24;

const NAME_SPIN_RATE: u32 = 0x010c_96fc;

const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

const UNARY_GET_VIEWER_STRINGS: u32 = 0x00c8_6b80;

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
    e.call(UNARY_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(MOTOR_ACTION_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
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
    let text = e.call(VIEWER_STRING_FLOAT, &args![NAME_GAIN, gain]).u32();
    push_viewer_string(e, strings, text);
    e.mem.set_u32(word, saved);
}

const SCOPE_WORD: u32 = 0x2b4;

const STRINGS_GROW: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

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
