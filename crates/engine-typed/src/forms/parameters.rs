//! Resolve script parameters against the script command table and owning file.
use super::{
    ammunition::cast_form, components, land_records::compiled_form, shared_queries, tesform, FAMILY,
};
use crate::{magic, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
/// The script command table: 0x28 bytes per command, the parameter count at +0x12 and the
/// parameter list at +0x14.
const SCRIPT_COMMANDS: u32 = 0x0119_0910;
fn command_entry(e: &Engine, data: Ptr) -> u32 {
    SCRIPT_COMMANDS + u32::from(e.mem.u16(data.addr())) * 0x28
}
pub(super) fn parameter_kind(e: &Engine, data: Ptr, index: u32) -> u32 {
    let list = e.mem.u32(command_entry(e, data).wrapping_add(0x14));
    e.mem
        .u32(list.wrapping_add(index.wrapping_mul(12)).wrapping_add(4))
}
fn type_entry(e: &Engine, data: Ptr, index: u32) -> u32 {
    0x0118_cdd0u32.wrapping_add(parameter_kind(e, data, index).wrapping_mul(8))
}
// Typed from 00682270
pub fn parameter_count(e: &mut Engine, data: Ptr) -> u32 {
    if data.is_null() {
        return 0;
    }
    u32::from(e.mem.u16(command_entry(e, data).wrapping_add(0x12)))
}
fn valid_index(e: &mut Engine, data: Ptr, index: u32) -> bool {
    !data.is_null() && index < typed_call!(FAMILY, 0x0068_2270, parameter_count(e, data))
}
// Typed from 006822a0
pub fn form_parameter(e: &mut Engine, data: Ptr, index: u32) -> u8 {
    if !data.is_null() && e.mem.u16(data.addr()) == 0x198 {
        return typed_call!(FAMILY,0x0059_4d60,shared_queries::accepts_form(e,data,index);registers data,index).u8();
    }
    if !valid_index(e, data, index) {
        return 0;
    }
    e.mem.u8(type_entry(e, data, index).wrapping_add(5))
}
// Typed from 00682380
pub fn variable_parameter(e: &mut Engine, data: Ptr, index: u32) -> u8 {
    u8::from(valid_index(e, data, index) && parameter_kind(e, data, index) == 0x16)
}
fn warning(e: &mut Engine, owner: Ptr, report: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(8, |e, text| {
        typed_call!(
            magic::FAMILY,
            0x0040_37b0,
            magic::lifecycle::calendar_get_date_string(e, text)
        );
        e.vcall(owner.addr(), 0x90, &args![text]);
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        report(e, chars);
        typed_call!(
            magic::FAMILY,
            0x0040_37d0,
            magic::lifecycle::destruct(e, text)
        );
    });
}
fn resolve_parameter(e: &mut Engine, owner: Ptr, data: Ptr, index: u32, slot: u32, file: u32) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), e.mem.u32(slot));
        if e.mem.u32(local.addr()) == 0 {
            return;
        }
        let (_, form) = compiled_form(e, local, file);
        e.mem.set_u32(slot, form);
        let format = if form == 0 {
            0x0106_9608u32
        } else {
            if e.mem.u32(type_entry(e, data, index)) != 0xb {
                return;
            }
            let value = e.mem.u32(slot);
            let magic = cast_form(e, value, 0x0118_3140);
            e.mem.set_u32(slot, magic);
            if magic != 0 {
                return;
            }
            0x0106_95a8
        };
        let id = e.mem.u32(local.addr());
        warning(e, owner, |e, chars| {
            e.call(0x005b_5e40, &args![format, id, chars]);
        });
    });
}
fn check_variable(e: &mut Engine, owner: Ptr, data: Ptr, index: u32, slot: u32) {
    let script = typed_call!(
        FAMILY,
        0x0068_23d0,
        components::script_for_parameter(e, index - 1, data)
    );
    if script.is_null() {
        return;
    }
    let variable = e.mem.u32(slot);
    if typed_call!(
        scripts::FAMILY,
        0x005a_bed0,
        scripts::tesscript::script_get_variable_name(e, script.cast(), variable)
    ) == 0
    {
        warning(e, owner, |e, chars| {
            let name = e.vcall(script.addr(), 0x130, &[]).u32();
            let variable = e.mem.u32(slot);
            e.call(0x005b_5e40, &args![0x0106_9540u32, variable, name, chars]);
        });
    }
}
// Typed from 00681fb0
pub fn init_parameters(e: &mut Engine, owner: Ptr, data: Ptr) {
    if owner.is_null() || data.is_null() {
        return;
    }
    let count = typed_call!(FAMILY, 0x0068_2270, parameter_count(e, data));
    let file = typed_call!(
        FAMILY,
        0x0048_4e60,
        tesform::get_file(e, owner.addr(), -1i32)
    );
    for index in 0..count {
        let slot = data
            .addr()
            .wrapping_add(4)
            .wrapping_add(index.wrapping_mul(4));
        if typed_call!(FAMILY, 0x0068_22a0, form_parameter(e, data, index)) != 0 {
            resolve_parameter(e, owner, data, index, slot, file);
        } else if typed_call!(FAMILY, 0x0068_2380, variable_parameter(e, data, index)) != 0
            && index != 0
        {
            check_variable(e, owner, data, index, slot);
        }
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0068_1fb0, init_parameters(Ptr, Ptr)),
        entry!(0x0068_2270,parameter_count(Ptr)->u32),
        entry!(0x0068_22a0,form_parameter(Ptr,u32)->u8),
        entry!(0x0068_2380,variable_parameter(Ptr,u32)->u8),
    ]
}
