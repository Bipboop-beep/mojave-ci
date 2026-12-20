//! Console overlay visibility.
use super::FAMILY;
use engine_core::prelude::*;

const XUI_GLOBAL_011DAAC0: u32 = 0x011d_aac0;

// Typed from 0070edf0
pub fn xui_up(e: &mut Engine) -> bool {
    let object = e.mem.u32(XUI_GLOBAL_011DAAC0);
    if object == 0 {
        return false;
    }
    !typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4080,
        crate::cell_refs::methods::get_offset_2(e, crate::word_as(object), 1)
    )
}
