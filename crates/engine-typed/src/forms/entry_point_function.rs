//! `BGSEntryPointFunction`'s unit (`005e5b80` to `005e7230`) but `005e6440`, the base data's scalar
//! deleting destructor (translated in `spellitem.rs`): `CheckFunctionArguments`, the entry point
//! functions it holds (set, add, multiply, a random add, a scaled count added, the absolute
//! value and its negation, a leveled list's items added, an activate choice), and the function
//! data classes: their maker, constructors, destructors, `Duplicate`, `Compare`, save and `Load`
//! (one value, two values, a leveled list, an activate choice), the leveled list's and the
//! activate choice's `InitItem`, and the activate choice's label setter and reset.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and so do its stack buffers.
//! Natives are called with `typed_call!`, the folded getters the unit borrows from other classes
//! too (`006b9130`, `00488d50`, `00413f40`, `00500940`) and `std::abs` (`00408840`). Called by
//! address: what has no native body and the overridable addresses (`005b5e40`, `00474cb0`,
//! `005ac1e0`). Virtual calls stay virtual. The one-line bodies are done in place: the file's chunk
//! size and byte-swap byte (`00401660`, `00401680`), the record writer's big-endian byte
//! (`00401500`) and a script's referenced objects and variables (`005d43c0`, `005d43e0`).
//!
//! **Which thread.** The loaders' threads (`Load`, `InitItem`) and main (the entry point
//! functions, `Duplicate`, `Compare`, the saves). The entry point functions' adds and multiplies
//! are the exe's x87 `FADD`/`FMUL` under the running thread's control word ([`x87_add`],
//! [`x87_mul`]), each result stored as the `f32` the exe stores; the scaled count's integer is the
//! exe's `FISTP qword` under the truncating control word it sets ([`x87_fistp64_chop`]). The
//! values the unit only moves go through `FLD`/`FSTP` as in the exe, which quiets a signalling NaN.

use super::{tesform, FAMILY};
use crate::{cell_refs, crt, extra_data, facegen, pathing, scripts};
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_fistp64_chop, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, X87Ext,
};
use engine_core::{args, typed_call, Engine, Ptr};

// ---- the argument check ----
/// The number of arguments of each entry point function type (`uint32[]`).
const ARGUMENT_COUNTS: u32 = 0x0119_7400;
/// The logger (cdecl: the format and its words; YUP and xNVSE may replace it).
const LOG_WARNING: u32 = 0x005b_5e40;
/// `"DEFAULT: Invalid function type %i passed to BGSEntryPointFunction::CheckFunctionArguments.
/// Expected %i."` and the argument count's, zero argument's and data type's warnings.
const BAD_TYPE_WARNING: u32 = 0x0104_6250;
const BAD_COUNT_WARNING: u32 = 0x0104_61e0;
const ZERO_ARGUMENT_WARNING: u32 = 0x0104_6158;
const BAD_DATA_TYPE_WARNING: u32 = 0x0104_60e8;
/// A function data's slot +4: its data type.
const SLOT_DATA_TYPE: u32 = 0x4;

// ---- the entry point functions ----
/// `RandomFloat` (cdecl: two floats; the result in `ST0`).
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// The object at `subject + 0xa4` and its slot +8 (an integer for an integer).
const SUBJECT_COUNTER: u32 = 0xa4;
const SLOT_COUNT: u32 = 0x8;
/// The stack `TESContainer`'s size, constructor and destructor; its fill from a leveled list
/// (`thiscall` on the list's +0x30: the subject, the container) and its entry list's head.
const CONTAINER_SIZE: u32 = 0xc;
const CONTAINER_CONSTRUCT: u32 = 0x0048_1610;
const CONTAINER_DESTRUCT: u32 = 0x0048_1680;
const LEVELED_LIST_FILL: u32 = 0x0048_8350;
const LEVELED_LIST_AT: u32 = 0x30;
const CONTAINER_ENTRIES: u32 = 0x0071_7e50;
/// The target's inventory changes (cdecl).
const INVENTORY_CHANGES: u32 = 0x004b_f220;
/// An item's slot +0xe4 (whether it is added) and the target's slot +0x190 (add an item: the
/// item, an extra data list, a count).
const SLOT_ITEM_ADDED: u32 = 0xe4;
const SLOT_ADD_ITEM: u32 = 0x190;
/// An `ExtraDataList`'s size, and the script's locals made for it (`005abf60`, `ECX` = the
/// script).
const EXTRA_LIST_SIZE: u32 = 0x20;
const SCRIPT_LOCALS: u32 = 0x005a_bf60;
/// The activate choice's test (`ECX` = the data), `Script::Run` (overridable) and the add of a
/// choice to the menu (`ECX` = the menu: the address of a word holding the data).
const RUNS_SCRIPT: u32 = 0x005f_5930;
const SCRIPT_RUN: u32 = 0x005a_c1e0;
const ADD_CHOICE: u32 = 0x005a_e3d0;
/// The sizes `create_data` and the duplicates allocate.
const ONE_VALUE_SIZE: u32 = 8;
const TWO_VALUE_SIZE: u32 = 0xc;
const LEVELED_LIST_SIZE: u32 = 8;
const ACTIVATE_CHOICE_SIZE: u32 = 0x60;
/// The fields: a value (+4) and a second value (+8); a leveled list (+4); an activate choice's
/// label (+4), result script (+8) and word (+0x5c).
const VALUE: u32 = 4;
const SECOND_VALUE: u32 = 8;
const LIST: u32 = 4;
const LABEL: u32 = 4;
const RESULT_SCRIPT: u32 = 8;
const CHOICE_WORD: u32 = 0x5c;
const SCRIPT_COPY: u32 = 0x005a_a420;
const SET_COMPILE_DATA: u32 = 0x005a_ae70;
/// The RTTI type descriptors: `TESForm`, the target of the leveled list's cast, and the function
/// data classes (`.?AVBGSEntryPointFunctionData...@@`), the source of the `Compare` casts and
/// their targets.
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_LEVELED_LIST_TARGET: u32 = 0x0118_6f7c;
const TYPE_DATA: u32 = 0x0119_7440;
const TYPE_ONE_VALUE: u32 = 0x0119_7410;
const TYPE_TWO_VALUE: u32 = 0x0119_7468;
const CHUNK_EPFD: u32 = 0x4446_5045;
const CHUNK_EPF2: u32 = 0x3246_5045;
const CHUNK_EPF3: u32 = 0x3346_5045;
const CHUNK_SCRO: u32 = 0x4f52_4353;
const CHUNK_SCRV: u32 = 0x5652_4353;
const CHUNK_SLSD: u32 = 0x4453_4c53;
const CHUNK_SCVR: u32 = 0x5256_4353;
const CHUNK_SCHR: u32 = 0x5248_4353;
const CHUNK_SCDA: u32 = 0x4144_4353;
/// Whether the record writer swaps what it saves (`00401500`'s byte, done in place).
const BIG_ENDIAN: u32 = 0x011c_54ba;
/// The file: the chunk's tag, one word of chunk data, two bytes (a half) into a place, chunk data
/// of at most a size (0: the whole chunk). Done in place: the chunk's size (`00401660`, +0x25c) and
/// whether its data needs swapping (`00401680`, the byte at +0x299).
const GET_TES_CHUNK: u32 = 0x0047_26b0;
const GET_CHUNK_WORD: u32 = 0x0047_27f0;
const GET_CHUNK_HALF: u32 = 0x0047_2840;
const GET_CHUNK_DATA: u32 = 0x0047_2890;
const FILE_CHUNK_SIZE_AT: u32 = 0x25c;
const FILE_SWAPPED_AT: u32 = 0x299;
/// The word swap (cdecl: the word's address, a byte the body never reads) and the two-word swap
/// (`ECX`).
const SWAP_WORD: u32 = 0x0040_1080;
const SWAP_TWO_WORDS: u32 = 0x0046_2230;
/// A script's referenced objects (+0x44, `005d43c0` in place) and its variables (+0x4c,
/// `005d43e0` in place).
const REFERENCED_OBJECTS: u32 = 0x44;
const VARIABLES: u32 = 0x4c;
/// A referenced object's size and its form id (+8) and variable index (+0xc).
const REFERENCED_OBJECT_SIZE: u32 = 0x10;
const REFERENCED_FORM: u32 = 8;
const REFERENCED_VARIABLE: u32 = 0xc;
/// A script variable's size, constructor, `Load` and name (+0x18); the variable `Load` fills
/// between its `SLSD` and `SCVR` chunks.
const VARIABLE_SIZE: u32 = 0x20;
const VARIABLE_CONSTRUCT: u32 = 0x005e_28b0;
const VARIABLE_LOAD: u32 = 0x005e_2a20;
const VARIABLE_NAME: u32 = 0x18;
const CURRENT_VARIABLE: u32 = 0x011c_b0fc;
/// The list's append (`ECX` = the list: the address of the word to append) and the string's set.
const LIST_ADD_TAIL: u32 = 0x0090_5820;
const STRING_SET: u32 = 0x0040_37f0;
/// A variable's name reads at most this many bytes.
const NAME_MAX: u32 = 0x200;
/// Whether the owner has an editor id (JohnnyGuitar NVSE may replace it), and its slot +0x130 (the
/// editor id).
const HAS_EDITOR_ID: u32 = 0x0047_4cb0;
const SLOT_EDITOR_ID: u32 = 0x130;
/// `"MASTERFILE: Unable to find leveled list (%08X) on owner object \"%s\"."`, the same with the
/// owner's id, and `"MASTERFILE: Errors were encountered during InitItem for result script for
/// perk '%s' (%08X)..."`.
const NO_LEVELED_LIST_NAMED: u32 = 0x0104_63a8;
const NO_LEVELED_LIST_ID: u32 = 0x0104_6360;

/// `operator new`.
fn operator_new(e: &mut Engine, size: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, size)).addr()
}

/// `__RTDynamicCast(object, 0, source, target, 0)`.
fn cast(e: &mut Engine, object: u32, source: u32, target: u32) -> u32 {
    typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, object, 0u32, source, target, 0u32)
    )
}

/// The float word at `at` as `FLD`/`FSTP` move it: a signalling NaN comes out quiet.
fn float_word(e: &Engine, at: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(at))
}

/// The chunk's size (`00401660`).
fn chunk_size(e: &Engine, file: u32) -> u32 {
    e.mem.u32(file.wrapping_add(FILE_CHUNK_SIZE_AT))
}

/// Whether `file` must swap what it reads (`00401680`).
fn file_swaps(e: &Engine, file: u32) -> bool {
    e.mem.u8(file.wrapping_add(FILE_SWAPPED_AT)) != 0
}

/// The `__alloca_probe_16` buffer for `size` bytes: the size rounded up to 16.
fn alloca_size(size: u32) -> u32 {
    size.wrapping_add(15) & !15
}

/// A data's value (`006b9130`: the float at +4, in `ST0`).
fn data_value(e: &mut Engine, data: u32) -> f64 {
    typed_call!(
        pathing::FAMILY,
        0x006b_9130,
        pathing::search::second_float(e, Ptr::new(data))
    )
}

/// A two-value data's second value (`00488d50`: the float at +8, in `ST0`).
fn data_second_value(e: &mut Engine, data: u32) -> f64 {
    typed_call!(
        facegen::FAMILY,
        0x0048_8d50,
        facegen::keyframe::get_time(e, Ptr::new(data))
    )
}

/// An activate choice's result script (`00413f40`: +8).
fn result_script(e: &mut Engine, data: u32) -> u32 {
    typed_call!(
        extra_data::FAMILY,
        0x0041_3f40,
        extra_data::records::plane_center(e, data)
    )
}

/// `CheckFunctionArguments(expected_type, expected_data_type, ...)` with the entry point
/// function's five words, the count's low byte zero-extended as the exe pushes it.
#[allow(clippy::too_many_arguments)] // The exe's argument words.
fn arguments_pass(
    e: &mut Engine,
    expected_type: u32,
    expected_data_type: u32,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) -> bool {
    typed_call!(
        FAMILY,
        0x005e_5b80,
        check_function_arguments(
            e,
            expected_type,
            expected_data_type,
            subject,
            function_type,
            u32::from(crt::low_byte(argument_count)),
            arguments,
            data
        )
    )
}

// Typed from 005e5b80
/// `BGSEntryPointFunction::CheckFunctionArguments` (Xbox PDB, cdecl, seven words): whether
/// `function_type` is `expected_type`, the low byte of `argument_count` is the type's count
/// (`01197400[expected_type]`), none of that many words at `arguments` is 0, and `data`, when
/// there is one, answers the low byte of `expected_data_type` from its slot +4 (asked again for
/// the warning). Each failure logs its warning and answers false. The third word is never read.
#[allow(clippy::too_many_arguments)] // The exe's argument words.
pub fn check_function_arguments(
    e: &mut Engine,
    expected_type: u32,
    expected_data_type: u32,
    _unread: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) -> bool {
    if expected_type != function_type {
        e.call(
            LOG_WARNING,
            &args![BAD_TYPE_WARNING, function_type, expected_type],
        );
        return false;
    }
    let count = u32::from(crt::low_byte(argument_count));
    let expected_count = e
        .mem
        .u32(ARGUMENT_COUNTS.wrapping_add(expected_type.wrapping_mul(4)));
    if expected_count != count {
        e.call(
            LOG_WARNING,
            &args![BAD_COUNT_WARNING, count, expected_count],
        );
        return false;
    }
    for index in 0..count {
        if e.mem.u32(arguments.wrapping_add(index * 4)) == 0 {
            e.call(LOG_WARNING, &args![ZERO_ARGUMENT_WARNING, index]);
            return false;
        }
    }
    if data != 0 {
        let expected = u32::from(crt::low_byte(expected_data_type));
        if e.vcall(data, SLOT_DATA_TYPE, &args![]).u32() != expected {
            let reported = e.vcall(data, SLOT_DATA_TYPE, &args![]).u32();
            e.call(
                LOG_WARNING,
                &args![BAD_DATA_TYPE_WARNING, reported, expected],
            );
            return false;
        }
    }
    true
}

// Typed from 005e5c70
/// The entry point function "set" (cdecl, five words: the subject, the function type, the
/// argument count, the arguments, a one-value data): when the arguments pass for type 0 with data
/// type 1, the float the first argument points at becomes the data's value (`FSTP dword`).
pub fn set_value(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        1,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let value = data_value(e, data);
    e.mem.set_u32(target, x87_store32(value));
}

// Typed from 005e5cc0
/// The entry point function "add" (cdecl, five words): when the arguments pass for type 0 with
/// data type 1, the data's value is added to the float the first argument points at (`FADD dword`,
/// `FSTP dword`).
pub fn add_value(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        1,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let value = data_value(e, data);
    let sum = x87_add(value, x87_m32(e.mem.u32(target)));
    e.mem.set_u32(target, x87_store32(sum));
}

// Typed from 005e5d20
/// The entry point function "multiply" (cdecl, five words): when the arguments pass for type 0
/// with data type 1, the float the first argument points at is multiplied by the data's value
/// (`FMUL dword`, `FSTP dword`).
pub fn multiply_value(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        1,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let value = data_value(e, data);
    let product = x87_mul(value, x87_m32(e.mem.u32(target)));
    e.mem.set_u32(target, x87_store32(product));
}

// Typed from 005e5d80
/// The entry point function "add a random value" (cdecl, five words): when the arguments pass for
/// type 0 with data type 2, `RandomFloat(value, second value)` (both pushed as floats, the second
/// read first) is added to the float the first argument points at.
pub fn add_random_value(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        2,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let second = x87_store32(data_second_value(e, data));
    let value = x87_store32(data_value(e, data));
    let random = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_6b70,
        crate::forms::operations::random_float(e, crate::word_as(value), crate::word_as(second))
    ))
    .f64();
    let sum = x87_add(random, x87_m32(e.mem.u32(target)));
    e.mem.set_u32(target, x87_store32(sum));
}

// Typed from 005e5df0
/// The entry point function "add a scaled count" (cdecl, five words): when the arguments pass for
/// type 0 with data type 2, the data's value (stored as a float) times what slot +8 of the object
/// at `subject + 0xa4` answers for the data's second value (truncated by `FISTP qword` under the
/// chop control word, its low word passed) is added to the float the first argument points at
/// (`FILD dword`, `FMUL dword`, `FADD dword`, `FSTP dword`).
pub fn add_scaled_count(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        2,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let scale = x87_store32(data_value(e, data));
    let second = data_second_value(e, data);
    let whole = pathing::low_word(x87_fistp64_chop(X87Ext::from(second)));
    let count = e
        .vcall(
            subject.wrapping_add(SUBJECT_COUNTER),
            SLOT_COUNT,
            &args![whole],
        )
        .i32();
    let product = x87_mul(f64::from(count), x87_m32(scale));
    let sum = x87_add(product, x87_m32(e.mem.u32(target)));
    e.mem.set_u32(target, x87_store32(sum));
}

/// The float the first argument points at, passed through `FLD`/`FSTP` to `std::abs`
/// (`00408840`): the result.
fn absolute_target(e: &mut Engine, target: u32) -> f64 {
    let value = f32::from_bits(float_word(e, target));
    let result = typed_call!(pathing::FAMILY, 0x0040_8840, pathing::point::abs(e, value));
    f64::from(result)
}

// Typed from 005e5ea0
/// The entry point function "absolute value" (cdecl, five words): when the arguments pass for
/// type 0 without data (data type 0), the float the first argument points at becomes its absolute
/// value (`00408840`).
pub fn set_absolute(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        0,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let result = absolute_target(e, target);
    e.mem.set_u32(target, x87_store32(result));
}

// Typed from 005e5ef0
/// As [`set_absolute`], with the absolute value negated (`FCHS`).
pub fn set_negative_absolute(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        0,
        0,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    let result = absolute_target(e, target);
    e.mem.set_u32(target, x87_store32(-result));
}

/// One container entry's item handed to the target: with a script, one new `ExtraDataList` per
/// count (counted 1, given the script and its locals when it has no script yet) and the last one
/// passed with a count of 1; without, no list and the entry's count.
fn add_entry_item(e: &mut Engine, target: u32, entry: u32, form: u32) {
    let item = e.mem.u32(entry.wrapping_add(4));
    let script = typed_call!(
        cell_refs::FAMILY,
        0x0048_26d0,
        cell_refs::script::form_script(e, item)
    );
    if script == 0 {
        let count = e.mem.u32(entry);
        e.vcall(target, SLOT_ADD_ITEM, &args![form, 0u32, count]);
        return;
    }
    let mut extra = 0u32;
    let mut index = 0i32;
    while index < e.mem.u32(entry) as i32 {
        let block = operator_new(e, EXTRA_LIST_SIZE);
        extra = if block == 0 {
            0
        } else {
            typed_call!(
                cell_refs::FAMILY,
                0x0041_0360,
                cell_refs::extra_list::data_list_new(e, block)
            )
        };
        typed_call!(
            extra_data::FAMILY,
            0x0041_9ad0,
            extra_data::access::set_count(e, extra, 1)
        );
        if extra != 0
            && typed_call!(
                extra_data::FAMILY,
                0x0041_8800,
                extra_data::access::script(e, extra)
            ) == 0
        {
            typed_call!(
                extra_data::FAMILY,
                0x0041_9ed0,
                extra_data::access::set_script(e, extra, script)
            );
            let own = typed_call!(
                extra_data::FAMILY,
                0x0041_8800,
                extra_data::access::script(e, extra)
            );
            let locals = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005a_bf60,
                crate::scripts::tesscript::fn_005abf60(e, crate::word_as(own))
            )
            .addr();
            typed_call!(
                extra_data::FAMILY,
                0x0041_9f80,
                extra_data::access::set_script_locals(e, extra, locals)
            );
        }
        index += 1;
    }
    e.vcall(target, SLOT_ADD_ITEM, &args![form, extra, 1u32]);
}

// Typed from 005e5f50
/// The entry point function "add leveled items" (cdecl, five words): when the arguments pass for
/// type 1 with data type 3, a stack `TESContainer` is filled from the data's leveled list (its
/// +0x30, with the subject). When the first argument (the target) has inventory changes, each
/// entry of the container's list, until a node is empty or holds no entry, whose item answers
/// true to slot +0xe4 is added to the target through its slot +0x190 ([`add_entry_item`]).
pub fn add_leveled_items(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        1,
        3,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let target = e.mem.u32(arguments);
    e.with_stack(CONTAINER_SIZE, |e, container| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_1610,
            crate::forms::lifecycle::tes_container_tes_container(e, crate::word_as(container))
        );
        let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_8350,
            crate::forms::leveled_list::add_for_reference(
                e,
                crate::word_as(list.wrapping_add(LEVELED_LIST_AT)),
                crate::word_as(subject),
                crate::word_as(container)
            )
        );
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(target)
            )
        );
        let mut node = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(container))
        );
        if changes != 0 {
            while node != 0 {
                if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                if e.mem.u32(slot) == 0 {
                    break;
                }
                let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let entry = e.mem.u32(slot);
                let item = e.mem.u32(entry.wrapping_add(4));
                if item != 0 && e.vcall(item, SLOT_ITEM_ADDED, &args![]).bool() {
                    let form = e.mem.u32(entry.wrapping_add(4));
                    if form != 0 {
                        add_entry_item(e, target, entry, form);
                    }
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_1680,
            crate::forms::operations::tescontainer_destruct(e, crate::word_as(container))
        );
    });
}

// Typed from 005e61b0
/// `BGSEntryPointFunction::AddActivateChoiceFunction` (engine map, cdecl, five words): when the
/// arguments pass for type 2 with data type 4 and the first argument and the data are not null:
/// when `005f5930` of the data is true, its result script, when not null, runs (`Script::Run` with
/// the second argument and three zeros); otherwise the first argument gets `005ae3d0` with the
/// address of a stack word holding the data.
pub fn add_activate_choice(
    e: &mut Engine,
    subject: u32,
    function_type: u32,
    argument_count: u32,
    arguments: u32,
    data: u32,
) {
    if !arguments_pass(
        e,
        2,
        4,
        subject,
        function_type,
        argument_count,
        arguments,
        data,
    ) {
        return;
    }
    let first = e.mem.u32(arguments);
    let second = e.mem.u32(arguments.wrapping_add(4));
    if first == 0 || data == 0 {
        return;
    }
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5930,
        crate::forms::methods::get_offset_13(e, crate::word_as(data))
    ))
    .bool()
    {
        let script = result_script(e, data);
        if script != 0 {
            e.call(SCRIPT_RUN, &args![script, second, 0u32, 0u32, 0u32]);
        }
    } else {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), data);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(first),
                    crate::word_as(slot)
                )
            );
        });
    }
}

// Typed from 005e6280
/// Makes the function data of a data type (cdecl): 1 a one-value data, 2 a two-value data, 3 a
/// leveled-list data, 4 an activate-choice data; 0 for any other type or when the allocation
/// fails.
pub fn create_data(e: &mut Engine, data_type: u32) -> u32 {
    let size = match data_type {
        1 => ONE_VALUE_SIZE,
        2 => TWO_VALUE_SIZE,
        3 => LEVELED_LIST_SIZE,
        4 => ACTIVATE_CHOICE_SIZE,
        _ => return 0,
    };
    let block = operator_new(e, size);
    if block == 0 {
        return 0;
    }
    match data_type {
        1 => typed_call!(
            crate::forms::FAMILY,
            0x005e_63f0,
            crate::forms::lifecycle::bgsentrypointfunction_construct(e, Ptr::new(block))
        )
        .addr(),
        2 => typed_call!(
            crate::forms::FAMILY,
            0x005e_64b0,
            crate::forms::lifecycle::bgsentrypointfunction_construct_2(e, Ptr::new(block))
        )
        .addr(),
        3 => typed_call!(
            crate::forms::FAMILY,
            0x005e_6510,
            crate::forms::lifecycle::bgsentrypointfunction_construct_3(e, Ptr::new(block))
        )
        .addr(),
        _ => typed_call!(
            crate::forms::FAMILY,
            0x005e_6540,
            crate::forms::operations::bgsentrypointfunction_construct(e, Ptr::new(block))
        )
        .addr(),
    }
}

// Typed from 005e6670
/// `BGSEntryPointFunctionDataOneValue::Duplicate` (engine map, `thiscall`): a new one-value data
/// (null when the allocation fails) given this one's value, stored without a null test as the exe
/// does. Answers the copy.
pub fn one_value_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ONE_VALUE_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_63f0,
            crate::forms::lifecycle::bgsentrypointfunction_construct(e, Ptr::new(block))
        )
        .addr()
    };
    let value = float_word(e, this.wrapping_add(VALUE));
    e.mem.set_u32(copy.wrapping_add(VALUE), value);
    copy
}

// Typed from 005e6700
/// `BGSEntryPointFunctionDataOneValue::Compare` (engine map, `thiscall`, `RET 4`): true (they
/// differ) when `other` is not a one-value data or its value is not equal (`FUCOMPP`; a NaN
/// differs).
pub fn one_value_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_DATA, TYPE_ONE_VALUE);
    if theirs == 0 {
        return true;
    }
    let mine = x87_load32(e.mem.u32(this.wrapping_add(VALUE)));
    x87_load32(e.mem.u32(theirs.wrapping_add(VALUE))) != mine
}

// Typed from 005e67f0
/// `BGSEntryPointFunctionDataTwoValue::Duplicate` (engine map, `thiscall`): a new two-value data
/// (null when the allocation fails) given this one's values, stored without a null test. Answers
/// the copy.
pub fn two_value_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, TWO_VALUE_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_64b0,
            crate::forms::lifecycle::bgsentrypointfunction_construct_2(e, Ptr::new(block))
        )
        .addr()
    };
    for at in [VALUE, SECOND_VALUE] {
        let value = float_word(e, this.wrapping_add(at));
        e.mem.set_u32(copy.wrapping_add(at), value);
    }
    copy
}

// Typed from 005e6890
/// `BGSEntryPointFunctionDataTwoValue::Compare` (engine map, `thiscall`, `RET 4`): true when
/// `other` is not a two-value data or either value, the first then the second, is not equal
/// (`FUCOMPP`; a NaN differs).
pub fn two_value_compare(e: &mut Engine, this: u32, other: u32) -> bool {
    let theirs = cast(e, other, TYPE_DATA, TYPE_TWO_VALUE);
    if theirs == 0 {
        return true;
    }
    for at in [VALUE, SECOND_VALUE] {
        let mine = x87_load32(e.mem.u32(this.wrapping_add(at)));
        if x87_load32(e.mem.u32(theirs.wrapping_add(at))) != mine {
            return true;
        }
    }
    false
}

// Typed from 005e6900
/// `BGSEntryPointFunctionDataTwoValue::Save` (engine map, `thiscall`): the type, then both values
/// copied to an 8-byte stack buffer (`FLD`/`FSTP`), swapped when the record writer swaps, saved
/// as chunk `EPFD`, and swapped back the same way.
pub fn two_value_save(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x005e_6250,
        crate::forms::methods::bgsentrypointfunction_invoke_add_byte_chunk(e, Ptr::new(this))
    );
    e.with_stack(8, |e, buffer| {
        let buffer = buffer.addr();
        let first = float_word(e, this.wrapping_add(VALUE));
        e.mem.set_u32(buffer, first);
        let second = float_word(e, this.wrapping_add(SECOND_VALUE));
        e.mem.set_u32(buffer.wrapping_add(4), second);
        if e.mem.u8(BIG_ENDIAN) != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(buffer))
            );
        }
        typed_call!(
            FAMILY,
            0x0048_5990,
            tesform::add_chunk_data(e, CHUNK_EPFD, buffer, 8)
        );
        if e.mem.u8(BIG_ENDIAN) != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(buffer))
            );
        }
    });
}

// Typed from 005e6970
/// `BGSEntryPointFunctionDataTwoValue::Load` (engine map, `thiscall`, `RET 4`: the file): false
/// unless the chunk is 8 bytes; else the chunk read into a stack buffer, swapped when the file
/// needs it, its two floats copied to the values (`FLD`/`FSTP`), and true.
pub fn two_value_load(e: &mut Engine, this: u32, file: u32) -> bool {
    let size = chunk_size(e, file);
    if size != 8 {
        return false;
    }
    e.with_stack(8, |e, buffer| {
        let buffer = buffer.addr();
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        );
        if file_swaps(e, file) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(buffer))
            );
        }
        let first = float_word(e, buffer);
        e.mem.set_u32(this.wrapping_add(VALUE), first);
        let second = float_word(e, buffer.wrapping_add(4));
        e.mem.set_u32(this.wrapping_add(SECOND_VALUE), second);
    });
    true
}

// Typed from 005e69d0
/// `BGSEntryPointFunctionDataLeveledList::Duplicate` (engine map, `thiscall`): a new leveled-list
/// data (null when the allocation fails) given this one's list, stored without a null test.
/// Answers the copy.
pub fn leveled_list_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, LEVELED_LIST_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_6510,
            crate::forms::lifecycle::bgsentrypointfunction_construct_3(e, Ptr::new(block))
        )
        .addr()
    };
    let list = e.mem.u32(this.wrapping_add(LIST));
    e.mem.set_u32(copy.wrapping_add(LIST), list);
    copy
}

// Typed from 005e6b00
/// `BGSEntryPointFunctionDataLeveledList::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): false
/// unless the chunk is 4 bytes; else the form id read into a stack word zeroed first (swapped when
/// the file needs it) and stored as the list, and true.
pub fn leveled_list_load(e: &mut Engine, this: u32, file: u32) -> bool {
    if chunk_size(e, file) != 4 {
        return false;
    }
    let id = e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, 0);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_2890,
            crate::forms::plugin_loading::read_sized_chunk(
                e,
                crate::word_as(file),
                crate::word_as(local),
                crate::word_as(0u32)
            )
        );
        if file_swaps(e, file) {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1080,
                crate::crt::game_wrappers::swap_word_in_place(
                    e,
                    crate::word_as(local),
                    crate::word_as(0u32)
                )
            );
        }
        e.mem.u32(local)
    });
    e.mem.set_u32(this.wrapping_add(LIST), id);
    true
}

// Typed from 005e6b70
/// `BGSEntryPointFunctionDataLeveledList::InitItem` (Xbox PDB, `thiscall`, `RET 4`: the owner):
/// nothing without a form id. Else the id is resolved against the owner's file (`GetFile(-1)`,
/// `AddCompileIndex`, on a stack word), looked up and cast from `TESForm` to the type at
/// `01186f7c` into the list. When that gives null it warns with the id and the owner's editor id
/// (slot +0x130) when `00474cb0` says it has one, else with the owner's form id.
pub fn leveled_list_init_item(e: &mut Engine, this: u32, owner: u32) {
    let at = this.wrapping_add(LIST);
    if e.mem.u32(at) == 0 {
        return;
    }
    let id = e.with_stack(4, |e, local| {
        let local = local.addr();
        let id = e.mem.u32(at);
        e.mem.set_u32(local, id);
        let file = typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner, -1));
        typed_call!(
            FAMILY,
            0x0048_5d50,
            tesform::add_compile_index(e, local, file)
        );
        e.mem.u32(local)
    });
    let form = typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id));
    let list = cast(e, form, TYPE_TES_FORM, TYPE_LEVELED_LIST_TARGET);
    e.mem.set_u32(at, list);
    if list != 0 {
        return;
    }
    if e.call(HAS_EDITOR_ID, &args![owner]).u32() != 0 {
        let editor_id = e.vcall(owner, SLOT_EDITOR_ID, &args![]).u32();
        e.call(LOG_WARNING, &args![NO_LEVELED_LIST_NAMED, id, editor_id]);
    } else {
        let owner_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        e.call(LOG_WARNING, &args![NO_LEVELED_LIST_ID, id, owner_id]);
    }
}

// Typed from 005e6cd0
/// `BGSEntryPointFunctionDataActivateChoice::Duplicate` (engine map, `thiscall`): a new
/// activate-choice data (null when the allocation fails) given this one's label, a copy of its
/// result script (this one's read first) and its word +0x5c, used without a null test. Answers the
/// copy.
pub fn activate_choice_duplicate(e: &mut Engine, this: u32) -> u32 {
    let block = operator_new(e, ACTIVATE_CHOICE_SIZE);
    let copy = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005e_6540,
            crate::forms::operations::bgsentrypointfunction_construct(e, Ptr::new(block))
        )
        .addr()
    };
    let label = e.mem.u32(this.wrapping_add(LABEL));
    typed_call!(
        crate::forms::FAMILY,
        0x005e_6c60,
        crate::forms::methods::bgs_entry_point_function_data_activate_choice_set_label(
            e,
            Ptr::new(copy),
            Ptr::new(label)
        )
    );
    let source = result_script(e, this);
    let destination = result_script(e, copy);
    engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x005a_a420,
        crate::scripts::tesscript::script_copy_result_script(
            e,
            crate::word_as(destination),
            crate::word_as(source)
        )
    );
    let word = e.mem.u16(this.wrapping_add(CHOICE_WORD));
    e.mem.set_u16(copy.wrapping_add(CHOICE_WORD), word);
    copy
}

/// `SCRO`/`SCRV`: a new referenced object (null when the allocation fails) in a stack word, the
/// chunk's word read into the word after it and stored at the object's `field`, then the stack
/// word's address appended to the script's referenced objects.
fn load_referenced_object(e: &mut Engine, file: u32, script: u32, field: u32) {
    let block = operator_new(e, REFERENCED_OBJECT_SIZE);
    let object = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0050_0910,
            crate::forms::lifecycle::script_referenced_object_initialize(e, Ptr::new(block))
        )
        .addr()
    };
    e.with_stack(8, |e, locals| {
        let object_at = locals.addr();
        let value_at = object_at.wrapping_add(4);
        e.mem.set_u32(object_at, object);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_27f0,
            crate::forms::operations::tes_file_get_chunk_data(
                e,
                crate::word_as(file),
                crate::word_as(value_at)
            )
        );
        let value = e.mem.u32(value_at);
        e.mem.set_u32(object.wrapping_add(field), value);
        let list = script.wrapping_add(REFERENCED_OBJECTS);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(
                e,
                crate::word_as(list),
                crate::word_as(object_at)
            )
        );
    });
}

// Typed from 005e6ee0
/// `BGSEntryPointFunctionDataActivateChoice::Load` (Xbox PDB, `thiscall`, `RET 4`: the file): the
/// current chunk into the result script or the label, then true: `SCRO`/`SCRV` a referenced
/// object (its form id or variable index); `SLSD`/`SCVR` the current chunk's tag read again: an
/// `SLSD` makes a new script variable (kept in `011cb0fc`, loaded, appended to the script's
/// variables), an `SCVR` names the current variable (at most 0x200 bytes read), when there is one;
/// `SCHR` the script header, swapped when the file needs it; `SCDA` the compiled data from a
/// zeroed stack buffer (`Script::SetCompileData`); `EPF2` the label; `EPF3` two bytes into +0x5c.
/// The stack buffers are the chunk's size rounded up to 16 bytes (`__alloca_probe_16`).
pub fn activate_choice_load(e: &mut Engine, this: u32, file: u32) -> bool {
    let script = this.wrapping_add(RESULT_SCRIPT);
    let chunk = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_26b0,
        crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
    );
    match chunk {
        CHUNK_SCRO => load_referenced_object(e, file, script, REFERENCED_FORM),
        CHUNK_SCRV => load_referenced_object(e, file, script, REFERENCED_VARIABLE),
        CHUNK_SLSD | CHUNK_SCVR => {
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_26b0,
                crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
            ) == CHUNK_SLSD
            {
                let block = operator_new(e, VARIABLE_SIZE);
                let variable = if block == 0 {
                    0
                } else {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x005e_28b0,
                        crate::forms::run_005e::construct_script_variable(e, crate::word_as(block))
                    )
                    .addr()
                };
                e.mem.set_u32(CURRENT_VARIABLE, variable);
                let variable = e.mem.u32(CURRENT_VARIABLE);
                engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005e_2a20,
                    crate::scripts::run_manager::script_variable_load(
                        e,
                        crate::word_as(variable),
                        crate::word_as(file)
                    )
                );
                let list = script.wrapping_add(VARIABLES);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5820,
                    crate::ai::actor_state::highprocess_update_operator_new(
                        e,
                        crate::word_as(list),
                        crate::word_as(CURRENT_VARIABLE)
                    )
                );
            } else if e.mem.u32(CURRENT_VARIABLE) != 0 {
                let size = chunk_size(e, file);
                e.with_stack(alloca_size(size), |e, buffer| {
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0047_2890,
                        crate::forms::plugin_loading::read_sized_chunk(
                            e,
                            crate::word_as(file),
                            crate::word_as(buffer),
                            crate::word_as(NAME_MAX)
                        )
                    );
                    let name = e.mem.u32(CURRENT_VARIABLE).wrapping_add(VARIABLE_NAME);
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            crate::word_as(name),
                            crate::word_as(buffer),
                            crate::word_as(0u32)
                        )
                    );
                });
            }
        }
        CHUNK_SCHR => {
            let header = typed_call!(
                scripts::FAMILY,
                0x0050_0940,
                scripts::run::plus_18(e, Ptr::new(script))
            );
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2890,
                crate::forms::plugin_loading::read_sized_chunk(
                    e,
                    crate::word_as(file),
                    crate::word_as(header),
                    crate::word_as(0u32)
                )
            );
            if file_swaps(e, file) {
                let header = typed_call!(
                    scripts::FAMILY,
                    0x0050_0940,
                    scripts::run::plus_18(e, Ptr::new(script))
                );
                typed_call!(
                    extra_data::FAMILY,
                    0x0041_4220,
                    extra_data::records::swap_four_words(e, header)
                );
            }
        }
        CHUNK_SCDA => {
            let size = chunk_size(e, file);
            e.with_stack(alloca_size(size), |e, buffer| {
                typed_call!(
                    crt::FAMILY,
                    0x0040_3d30,
                    crt::mem::memset_wrapper(e, buffer, 0, size)
                );
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
                engine_core::typed_call!(
                    crate::scripts::FAMILY,
                    0x005a_ae70,
                    crate::scripts::tesscript::script_set_compile_data(
                        e,
                        crate::word_as(script),
                        crate::word_as(size),
                        crate::word_as(buffer)
                    )
                );
            });
        }
        CHUNK_EPF2 => {
            let size = chunk_size(e, file);
            e.with_stack(alloca_size(size), |e, buffer| {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_2890,
                    crate::forms::plugin_loading::read_sized_chunk(
                        e,
                        crate::word_as(file),
                        crate::word_as(buffer),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x005e_6c60,
                    crate::forms::methods::bgs_entry_point_function_data_activate_choice_set_label(
                        e,
                        Ptr::new(this),
                        Ptr::new(buffer.addr())
                    )
                );
            });
        }
        CHUNK_EPF3 => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_2840,
                crate::forms::operations::tes_file_get_chunk_data_ov2(
                    e,
                    crate::word_as(file),
                    crate::word_as(this.wrapping_add(CHOICE_WORD))
                )
            );
        }
        _ => {}
    }
    true
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x005e_5b80, check_function_arguments(u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x005e_5c70, set_value(u32, u32, u32, u32, u32)),
        entry!(0x005e_5cc0, add_value(u32, u32, u32, u32, u32)),
        entry!(0x005e_5d20, multiply_value(u32, u32, u32, u32, u32)),
        entry!(0x005e_5d80, add_random_value(u32, u32, u32, u32, u32)),
        entry!(0x005e_5df0, add_scaled_count(u32, u32, u32, u32, u32)),
        entry!(0x005e_5ea0, set_absolute(u32, u32, u32, u32, u32)),
        entry!(0x005e_5ef0, set_negative_absolute(u32, u32, u32, u32, u32)),
        entry!(0x005e_5f50, add_leveled_items(u32, u32, u32, u32, u32)),
        entry!(0x005e_61b0, add_activate_choice(u32, u32, u32, u32, u32)),
        entry!(0x005e_6280, create_data(u32) -> u32),
        entry!(0x005e_6670, one_value_duplicate(u32) -> u32),
        entry!(0x005e_6700, one_value_compare(u32, u32) -> bool),
        entry!(0x005e_67f0, two_value_duplicate(u32) -> u32),
        entry!(0x005e_6890, two_value_compare(u32, u32) -> bool),
        entry!(0x005e_6900, two_value_save(u32)),
        entry!(0x005e_6970, two_value_load(u32, u32) -> bool),
        entry!(0x005e_69d0, leveled_list_duplicate(u32) -> u32),
        entry!(0x005e_6b00, leveled_list_load(u32, u32) -> bool),
        entry!(0x005e_6b70, leveled_list_init_item(u32, u32)),
        entry!(0x005e_6cd0, activate_choice_duplicate(u32) -> u32),
        entry!(0x005e_6ee0, activate_choice_load(u32, u32) -> bool),
    ]
}
