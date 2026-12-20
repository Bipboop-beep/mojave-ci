use crate::havok::actions::enter_scope;
use crate::havok::box_contacts::hkpallcdbodypaircollector_state::chain_end;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00cb9810
pub fn a_known_body_is_not_added(e: &mut Engine, this: u32, first: u32, second: u32) {
    let (word, saved) = enter_scope(e);
    let count = e.mem.i32(this + 0xc);
    let mut found = false;
    let mut index = 0i32;
    while index < count && !found {
        let root = chain_end(e, second);
        let records = e.mem.u32(this + 8);
        let record_word = e
            .mem
            .u32(records.wrapping_add(index as u32 * 16).wrapping_add(8));
        found = root == record_word;
        index += 1;
    }
    if !found {
        typed_call!(FAMILY,0x00cb_7550, crate::havok::box_contacts::hkpallcdbodypaircollector_state::hkp_all_cd_body_pair_collector_add_cd_body_pair(e, this, first, second));
    }
    e.mem.set_u32(word, saved);
}
