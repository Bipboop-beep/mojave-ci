use crate::havok::bhk_constraint::enter_scope;
use crate::havok::bhk_constraint::leave_scope;
use crate::havok::constraint_tools::hkpconstraintchainutil_conversion::allocate_sized as allocate_havok;
use crate::havok::convex_shape::cinfo_of;
use crate::havok::convex_transform_shape::copy_bytes;
use engine_core::prelude::*;

pub(in crate::havok) fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..=0x34).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}

const HK_DASHPOT_CONSTRUCT: u32 = 0x00d4_d980;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

// Typed from 00cc3bd0
pub fn bhk_dashpot_action_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a7a0, crate::havok::actions::bhk_binary_action_load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00cc3f40
pub fn bhk_dashpot_action_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    let block = allocate_havok(e, 0x60);
    let first = e.mem.u32(cinfo + 4);
    let second = e.mem.u32(cinfo + 8);
    let action = e
        .call(HK_DASHPOT_CONSTRUCT, &args![block, first, second, 0u32])
        .u32();
    copy_bytes(e, action + 0x30, cinfo + 0x20, 16);
    copy_bytes(e, action + 0x20, cinfo + 0x10, 16);
    let distance = x87_quiet_bits(e.mem.u32(cinfo + 0x30));
    e.mem.set_u32(action + 0x40, distance);
    let damping = x87_quiet_bits(e.mem.u32(cinfo + 0x34));
    e.mem.set_u32(action + 0x44, damping);
    e.vcall(this.addr(), 0x8c, &args![action]);
    e.call(REMOVE_REFERENCE, &args![action]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, old);
}
