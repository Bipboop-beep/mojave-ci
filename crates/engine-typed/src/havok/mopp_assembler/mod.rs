//! MOPP split commands in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkpmoppdefaultassembler_callback;
pub mod hkpmoppdefaultassembler_monitoring;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e0_6f20,hkpmoppdefaultassembler_callback::hkp_mopp_default_assembler_get_split_code(Ptr, Ptr) -> u32),
        entry!(
            0x00e0_7680,
            hkpmoppdefaultassembler_callback::split_command(Ptr, i32, i32, i32, i32, i32)
        ),
        entry!(
            0x00e0_7880,
            hkpmoppdefaultassembler_monitoring::hkp_mopp_default_assembler_find_planes(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ),
    ]
}
