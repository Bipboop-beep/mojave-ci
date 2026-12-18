use crate::havok::actions::enter_scope;
use crate::havok::constraints_and_entities::bhkentity_group::push_viewer_string;
use engine_core::prelude::*;

const NAME_STRENGTH: u32 = 0x0106_78ac;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

// Typed from 00caa010
pub fn hk_malleable_constraint_cinfo_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a560, crate::havok::bhk_constraint::hk_constraint_cinfo_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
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
        let cinfo = engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_4840, crate::havok::constraint_manager::bhk_constraint_manager_get_info(e, crate::word_as(kind)); registers kind).u32();
        if cinfo != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_9ac0, crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(e, crate::word_as(cinfo), crate::word_as(wrapped)); words cinfo, wrapped);
            e.vcall(cinfo, 0x14, &args![strings]);
            e.vcall(cinfo, 0, &args![1u32]);
        }
    }
    e.mem.set_u32(word, saved);
}
