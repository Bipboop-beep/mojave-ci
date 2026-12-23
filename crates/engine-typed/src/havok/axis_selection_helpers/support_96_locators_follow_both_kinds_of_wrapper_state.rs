use engine_core::prelude::*;

use crate::havok::axis_selection_helpers::support_96_locators_follow_both_kinds_of_wrapper_sdk::locate_part;

// Typed from 00d84d30
pub fn locators_follow_both_kinds_of_wrapper(e: &mut Engine, data: u32) -> u32 {
    locate_part(e, data, 0x30, 0x90)
}
