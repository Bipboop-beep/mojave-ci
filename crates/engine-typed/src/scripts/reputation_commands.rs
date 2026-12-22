//! The commands that read and change one of an object's two values (index 0 or 1) and the pointer
//! array clear that sits beside them.

use engine_core::prelude::*;
use engine_core::types::NiTArray;
use engine_core::x87::x87_quiet_bits;
use engine_core::{entry, typed_call, AbiFn};

use super::commands::parse_params;
use super::conditions::set_result;
use super::script_args::ScriptArgs;

/// The parsed object and its index, when the index is 0 or 1.
fn object_and_index(e: &mut Engine, a: ScriptArgs) -> Option<(u32, i32)> {
    let [object, index] = parse_params(e, a, [0, 0])?;
    (index <= 1).then_some((object, crate::word_as(index)))
}

/// The parsed object, its index and the value word, when the index is 0 or 1.
fn object_index_value(e: &mut Engine, a: ScriptArgs) -> Option<[u32; 3]> {
    parse_params(e, a, [0, 0, 0]).filter(|&[_, index, _]| index <= 1)
}

// Typed from 005ddbb0
/// The result is the object's value at the index (`006155c0`). False when the parameters do not
/// parse or the index is neither 0 nor 1.
pub fn get_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((object, index)) = object_and_index(e, a) else {
        return false;
    };
    let value: f64 = typed_call!(
        crate::forms::FAMILY,
        0x0061_55c0,
        crate::forms::component_queries::get_f64(e, crate::word_as(object), index)
    );
    set_result(e, a.result, value);
    true
}

// Typed from 005ddc20
/// [`get_value`] with the getter `00616a60`.
pub fn get_scaled_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some((object, index)) = object_and_index(e, a) else {
        return false;
    };
    let value: f32 = typed_call!(
        crate::forms::FAMILY,
        0x0061_6a60,
        crate::forms::operations::query_in_order_7(e, crate::word_as(object), index)
    );
    set_result(e, a.result, f64::from(value));
    true
}

// Typed from 005ddd10
/// `00615c90(object, index, value)` with an integer. False when the parameters do not parse or the
/// index is neither 0 nor 1.
pub fn change_integer(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, index, value]) = object_index_value(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0061_5c90,
        crate::forms::reputation::raise_by_level(
            e,
            crate::word_as(object),
            crate::word_as(index),
            crate::word_as(value)
        )
    );
    true
}

// Typed from 005ddd90
/// `00615730(object, index, value)` with a `float`; else as [`change_integer`].
pub fn change_float(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, index, value]) = object_index_value(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0061_5730,
        crate::forms::reputation::raise_points(
            e,
            crate::word_as(object),
            crate::word_as(index),
            crate::word_as(x87_quiet_bits(value))
        )
    );
    true
}

// Typed from 005dde10
/// `00615fa0(object, index, value)` with an integer; else as [`change_integer`].
pub fn change_integer_other_way(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, index, value]) = object_index_value(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0061_5fa0,
        crate::forms::reputation::lower_by_level(
            e,
            crate::word_as(object),
            crate::word_as(index),
            crate::word_as(value)
        )
    );
    true
}

// Typed from 005dde90
/// `00615a00(object, index, value)` with a `float`; else as [`change_integer`].
pub fn change_float_other_way(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, index, value]) = object_index_value(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0061_5a00,
        crate::forms::reputation::lower_points(
            e,
            crate::word_as(object),
            crate::word_as(index),
            crate::word_as(x87_quiet_bits(value))
        )
    );
    true
}

// Typed from 005ddf10
/// Stores the `float` at the index (`00615580`); else as [`change_integer`].
pub fn set_value(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([object, index, value]) = object_index_value(e, a) else {
        return false;
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0061_5580,
        crate::forms::component_queries::object_set(
            e,
            crate::word_as(object),
            crate::word_as(index),
            f32::from_bits(x87_quiet_bits(value))
        )
    );
    true
}

// Typed from 005e03d0
/// Empties an `NiTArray` of plain pointers (`thiscall`): nulls the first `m_usSize` slots, then
/// zeroes `m_usSize` and `m_usESize`. The storage stays.
pub fn clear_pointer_array(e: &mut Engine, this: Ptr<NiTArray>) {
    let mut index: u16 = 0;
    while index < e.get(this, NiTArray::m_usSize) {
        let base = e.get(this, NiTArray::m_pBase);
        e.mem.set_u32(base.wrapping_add(u32::from(index) * 4), 0);
        index = index.wrapping_add(1);
    }
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005d_dbb0, get_value(ScriptArgs) -> bool),
        entry!(0x005d_dc20, get_scaled_value(ScriptArgs) -> bool),
        entry!(0x005d_dd10, change_integer(ScriptArgs) -> bool),
        entry!(0x005d_dd90, change_float(ScriptArgs) -> bool),
        entry!(0x005d_de10, change_integer_other_way(ScriptArgs) -> bool),
        entry!(0x005d_de90, change_float_other_way(ScriptArgs) -> bool),
        entry!(0x005d_df10, set_value(ScriptArgs) -> bool),
        entry!(0x005e_03d0, clear_pointer_array(Ptr<NiTArray>)),
    ]
}
