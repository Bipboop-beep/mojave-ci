use crate::scripts::script_args::ScriptArgs;
use engine_core::abi::RetVal;
use engine_core::{entry, typed_call, AbiFn, Engine};

// Typed from 005c67e0
/// The `GetDisease` condition as a script command.
pub fn get_disease_command(e: &mut Engine, a: ScriptArgs) -> u8 {
    typed_call!(
        crate::scripts::FAMILY,
        0x0059_d250,
        crate::scripts::conditions::script_get_disease_condition_function(
            e,
            a.this_obj,
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(a.result)
        )
    )
    .into_ret()
    .u8()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x005c_67e0, get_disease_command(ScriptArgs) -> u8)]
}
