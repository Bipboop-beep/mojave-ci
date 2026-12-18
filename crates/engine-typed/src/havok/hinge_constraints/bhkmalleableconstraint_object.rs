use engine_core::prelude::*;
const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

const CINFO_SET_DATA: u32 = 0x00c8_9ac0;

const MANAGER_GET_INFO: u32 = 0x00cf_4840;

const NAME_STRENGTH: u32 = 0x0106_78ac;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

// Typed from 00caa010
pub fn hk_malleable_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    e.call(CINFO_GET_VIEWER_STRINGS, &args![this, strings]);
    let data = e.mem.u32(this.addr() + 4);
    let strength = if data != 0 {
        x87_quiet_bits(e.mem.u32(data + 0x1c))
    } else {
        0
    };
    let text = e
        .call(
            VIEWER_STRING_FLOAT,
            &args![NAME_STRENGTH, x87_quiet_bits(strength)],
        )
        .u32();
    push_viewer_string(e, strings, text);
    let data = e.mem.u32(this.addr() + 4);
    let wrapped = if data != 0 { e.mem.u32(data + 0xc) } else { 0 };
    if wrapped != 0 {
        let kind = e.vcall(wrapped, 0x20, &args![]).u32();
        let cinfo = e.call(MANAGER_GET_INFO, &args![kind]).u32();
        if cinfo != 0 {
            e.call(CINFO_SET_DATA, &args![cinfo, wrapped]);
            e.vcall(cinfo, 0x14, &args![strings]);
            e.vcall(cinfo, 0, &args![1u32]);
        }
    }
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
