use crate::havok::bhk_constraint::enter_scope;
use crate::havok::bhk_constraint::leave_scope;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DEFAULT_FIRST_FLOAT: u32 = 0x0101_e2bc;

const DEFAULT_SECOND_FLOAT: u32 = 0x0101_3ea4;

const POOL: u32 = 0x011f_6238;

const POOL_ALLOCATE: u32 = 0x00aa_3e40;

const CLASS_TEXT: u32 = 0x0126_85c8;

fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    let index = e.mem.u16(list + 0xa) as u32;
    let capacity = e.mem.u16(list + 8) as u32;
    if index >= capacity {
        let grow_by = e.mem.u16(list + 0xe) as u32;
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(list),
                crate::word_as(grow_by + index)
            )
        );
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        engine_core::typed_call!(crate::process::FAMILY, 0x0096_ae90, crate::process::array::set_element(e, crate::word_as(list), crate::word_as(index), crate::word_as(value)); words list, index, value);
    });
}

const ARRAY_GROW: u32 = 0x0096_ad30;

// Typed from 00cc3e50
pub fn bhk_dashpot_action_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let raw = e.call(POOL_ALLOCATE, &args![POOL, 0x50u32]).u32();
        let adjust = 0x10 - (raw.to_le_bytes()[0] & 0xf);
        let cinfo = raw.wrapping_add(adjust as u32);
        e.mem.set_u8(cinfo.wrapping_sub(1), adjust);
        for offset in [0, 4, 8] {
            e.mem.set_u32(cinfo + offset, 0);
        }
        for offset in (0x10..0x30).step_by(4) {
            e.mem.set_u32(cinfo + offset, 0);
        }
        let first = x87_quiet_bits(e.mem.u32(DEFAULT_FIRST_FLOAT));
        e.mem.set_u32(cinfo + 0x30, first);
        let second = x87_quiet_bits(e.mem.u32(DEFAULT_SECOND_FLOAT));
        e.mem.set_u32(cinfo + 0x34, second);
        let has_action = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_action {
            typed_call!(
                FAMILY,
                0x00cc_3a50,
                crate::havok::constraints_and_entities::bhkdashpotaction_dispatch::bhk_dashpot_action_copy_cinfo(
                    e, this, cinfo
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00cc4070
pub fn bhk_dashpot_action_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_ad40, crate::havok::actions::bhk_binary_action_get_viewer_strings(e, crate::word_as(this), crate::word_as(list)); words this, list);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_text)); registers class_text).u32();
    add_viewer_string(e, list, text);
    e.with_stack(0x3c, |e, local| {
        let cinfo = local.addr();
        let first = x87_quiet_bits(e.mem.u32(DEFAULT_FIRST_FLOAT));
        let second = x87_quiet_bits(e.mem.u32(DEFAULT_SECOND_FLOAT));
        for offset in [0, 4, 8] {
            e.mem.set_u32(cinfo + offset, 0);
        }
        for offset in (0x10..=0x2c).step_by(4) {
            e.mem.set_u32(cinfo + offset, 0);
        }
        e.mem.set_u32(cinfo + 0x30, first);
        e.mem.set_u32(cinfo + 0x34, second);
        typed_call!(
            FAMILY,
            0x00cc_3a50,
            crate::havok::constraints_and_entities::bhkdashpotaction_dispatch::bhk_dashpot_action_copy_cinfo(
                e, this, cinfo
            )
        );
    });
    leave_scope(e, old);
}
