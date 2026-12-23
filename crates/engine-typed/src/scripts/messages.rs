//! The message-box script commands and their helpers: `ShowMessage` (the box built from a
//! message form's text and the script's arguments), the quick text box, the formatter of a
//! message's arguments, the box's answer callback and its reset, and the command that reads the
//! answer back.

use super::script_args::ScriptArgs;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The message-box answer, a byte (`0xff` when no button has been pressed).
const MESSAGE_ANSWER: u32 = 0x0118_c684;
/// The reference or script a message box's answer belongs to.
const MESSAGE_OWNER: u32 = 0x011c_ac64;
/// The player character pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The empty text used for a condition that is false (`""`).
const EMPTY_TEXT: u32 = 0x0102_0770;
/// The text used when no condition gave one.
const NO_TEXT: u32 = 0x0103_934c;
/// `'DESC'` as a little-endian four-character code.
const DESCRIPTION_CHUNK: u32 = 0x4353_4544;

/// `TESCondition::IsTrue_ov2` (`00680c60`, `RET 0x10`): conditions at `this`, (reference, 0, out
/// flag, 0).
const CONDITIONS_ARE_TRUE: u32 = 0x0068_0c60;
/// One value of the script's data (`005ac7a0`).
const READ_NUMBER: u32 = 0x005a_c7a0;
/// The printf-style formatter (`00406f60`: string, format, arguments).
const FORMAT_INTO_STRING: u32 = 0x0040_6f60;
/// The box (`00703e80`) and the plain message (`007052f0`) display functions.
const SHOW_BOX: u32 = 0x0070_3e80;
const SHOW_PLAIN: u32 = 0x0070_52f0;
/// `-1.0` (`double`), the result when there is no answer for the caller.
const NO_ANSWER: u32 = 0x0101_a6b0;

const CALLBACK_HOLDER: u32 = 0x011d_e45c;
const CALLBACK_ON: u32 = 0x0095_ee60;
const CALLBACK_OFF: u32 = 0x0095_ee70;
/// The holder of the box's extra word (`004c69f0` on `011d38b8`).
const EXTRA_WORD_HOLDER: u32 = 0x011d_38b8;

// Typed from 005b4550
/// A script command body (the eight words of [`ScriptArgs`], answer in `AL`): parses its
/// parameters into a 0x204-byte stack buffer (false when they do not parse), then shows that text
/// with `00703e80(text, 0, 0, callback, 1, 0, 0.0, 0.0, <004c69f0 on 011d38b8>, 0)`, the callback
/// `0095ee60` when `005a9460` on `011de45c` answers non-zero and `0095ee70` otherwise. True.
pub fn show_text_box(e: &mut Engine, a: ScriptArgs) -> bool {
    e.with_stack(0x204, |e, text| {
        if !a.parse(e, &[text.addr()]) {
            return false;
        }
        let holder = e.global::<u32>(CALLBACK_HOLDER);
        let callback = if typed_call!(
            crate::scripts::FAMILY,
            0x005a_9460,
            crate::scripts::tesscript::fn_005a9460(e, crate::word_as(holder))
        ) != 0
        {
            CALLBACK_ON
        } else {
            CALLBACK_OFF
        };
        let word = typed_call!(
            crate::dispatch::FAMILY,
            0x004c_69f0,
            crate::dispatch::forward::inventorychanges_forward_string_object_to_chars(
                e,
                crate::word_as(EXTRA_WORD_HOLDER)
            )
        );
        e.call(
            SHOW_BOX,
            &args![text, 0u32, 0u32, callback, 1u32, 0u32, 0.0f32, 0.0f32, word, 0u32],
        );
        true
    })
}

// Typed from 005b4630
/// The `ShowMessage` script command. Parses the message form from the script (false when it does
/// not parse or the form is missing), builds the text of the message from the form's description
/// and the script's arguments ([`format_message_text`], false when an argument cannot be read),
/// resets the answer ([`reset_message_answer`]) and picks who the answer belongs to: the running
/// reference (its id, `0084e3a0`) when there is one that is not temporary (flag `0x4000`),
/// otherwise the running script, and false when there is neither. It then collects up to ten
/// texts, one for each item of the form's list whose conditions hold (the empty text `01020770`
/// for an item whose conditions do not, and `0103934c` for the first when none held). A message
/// form that is a box (`00590d00`) is shown with `00703e80` (the answer callback is `005b4a70`);
/// a plain message is shown with `007052f0` when it has any text, with the form's name and
/// display time. True once shown.
pub fn show_message(e: &mut Engine, a: ScriptArgs) -> bool {
    let Some([form, _]) = a.parse_into(e, [0, 0]) else {
        return false;
    };
    if form == 0 {
        return false;
    }
    // The seam after the message is read (`0x5B46AA`, ADR-0016): JIP LN NVSE's MessageDisabled
    // hook answers true without showing a message a script disabled. While the hook has no user:
    // one load.
    if e.hook_users(engine_core::extend::Hook::MessageDisabled) != 0
        && e.site(0x005b_46aa, &[form]).is_some()
    {
        return true;
    }
    let string = e.mem.alloc(8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(string))
    );
    let shown = show_message_part(e, a, form, string);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(string))
    );
    e.mem.free(string);
    shown
}

/// The part of [`show_message`] between building and destroying the text string.
fn show_message_part(e: &mut Engine, a: ScriptArgs, form: u32, string: u32) -> bool {
    // `TESDescription::GetDescription` of the part at +0x24: (0, 'DESC').
    let description = e
        .vcall(form + 0x24, 0x10, &args![0u32, DESCRIPTION_CHUNK])
        .u32();
    if !typed_call!(
        FAMILY,
        0x005b_4960,
        format_message_text(
            e,
            a.param_info,
            a.script_data,
            a.this_obj.addr(),
            a.containing_obj.addr(),
            a.script_obj.addr(),
            a.event_list,
            a.result.addr(),
            Ptr::new(a.opcode_offset),
            description,
            string,
        )
    ) {
        return false;
    }
    typed_call!(FAMILY, 0x005b_4940, reset_message_answer(e));

    let running_reference = a.this_obj.addr();
    let owner_source = if running_reference != 0
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(running_reference))
        ) {
        running_reference
    } else if a.script_obj.addr() != 0 {
        a.script_obj.addr()
    } else {
        return false;
    };
    let owner = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner_source));
    e.set_global(MESSAGE_OWNER, owner);

    // Up to ten texts, one for each item of the form's list.
    let texts = e.mem.alloc(0x28);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(texts), crate::word_as(0u32), 0x28u32)
    );
    let flag = e.mem.alloc(4);
    let mut count = 0u32;
    let mut all_empty = true;
    let mut node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(form))
    )
    .addr();
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 || count >= 10 {
            break;
        }
        let player = e.global::<u32>(PLAYER_POINTER);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        let holds = e
            .call(
                CONDITIONS_ARE_TRUE,
                &args![item + 8, player, 0u32, flag, 0u32],
            )
            .bool();
        let text = if holds {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let item = e.mem.u32(slot);
            all_empty = false;
            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, item))
        } else {
            EMPTY_TEXT
        };
        e.mem.set_u32(texts + 4 * count, text);
        count += 1;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if all_empty {
        e.mem.set_u32(texts, NO_TEXT);
    }

    if typed_call!(
        crate::forms::FAMILY,
        0x0059_0d00,
        crate::forms::fallout_shared::message_flag_0(e, crate::word_as(form))
    ) {
        let title = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(form + 0x18))
        );
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        let text = typed_call!(
            crate::forms::FAMILY,
            0x0046_4f30,
            crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text))
        );
        // Nineteen words: text, 0, title, the answer callback, 0, 0x17, two 0.0 floats, the ten
        // texts, 0.
        let mut words = args![
            text,
            0u32,
            title,
            0x005b_4a70u32,
            0u32,
            0x17u32,
            0.0f32,
            0.0f32
        ];
        for i in 0..10 {
            words.push(e.mem.u32(texts + 4 * i));
        }
        words.push(0);
        e.call(SHOW_BOX, &words);
    } else if typed_call!(
        crate::magic::FAMILY,
        0x0040_48e0,
        crate::magic::methods::effectitem_query_offset(e, crate::word_as(string))
    ) != 0
    {
        let part = typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(form))
        );
        let name = if part == 0 {
            0
        } else {
            let part = typed_call!(
                crate::ai_queries::FAMILY,
                0x0055_b980,
                crate::ai_queries::queries::word_at_2c(e, crate::word_as(form))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(part + 0x18))
            )
        };
        // The value is an unsigned word shown as a `float`.
        let time = crate::native::to_float(f64::from(typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(form))
        )));
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, string));
        let text = typed_call!(
            crate::forms::FAMILY,
            0x0046_4f30,
            crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text))
        );
        e.call(SHOW_PLAIN, &args![text, 0u32, name, 0u32, time, 0u32]);
    }
    e.mem.free(flag);
    e.mem.free(texts);
    true
}

// Typed from 005b4940
pub fn reset_message_answer(e: &mut Engine) {
    e.set_global(MESSAGE_ANSWER, 0xffu8);
    e.set_global(MESSAGE_OWNER, 0u32);
}

// Typed from 005b4960
#[allow(clippy::too_many_arguments)]
pub fn format_message_text(
    e: &mut Engine,
    _unused_0: u32,
    script_data: u32,
    reference: u32,
    container: u32,
    script: u32,
    locals: u32,
    _unused_6: u32,
    offset: Ptr,
    format: u32,
    string: u32,
) -> bool {
    let position = e.mem.u32(offset.addr());
    let count = e.mem.i16(script_data + position);
    e.mem.set_u32(offset.addr(), position + 2);

    // Ten `double`s (0x50 bytes) in the game; any count fits here.
    let size = 8u32
        .wrapping_mul(u32::from(count.max(0).unsigned_abs()))
        .max(0x50);
    let values = e.mem.alloc(size);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(values), crate::word_as(0u32), 0x50u32)
    );
    let mut index: i16 = 0;
    while index < count {
        let slot = values + 8 * u32::from(index.unsigned_abs());
        e.mem.set_f64(slot, 0.0);
        let read = e
            .call(
                READ_NUMBER,
                &args![
                    slot,
                    script_data,
                    offset,
                    reference,
                    container,
                    script,
                    locals,
                    1u32
                ],
            )
            .bool();
        if !read {
            e.mem.free(values);
            return false;
        }
        index += 1;
    }
    let mut words = args![string, format];
    for i in 0..10 {
        words.push(e.mem.u32(values + 8 * i));
        words.push(e.mem.u32(values + 8 * i + 4));
    }
    e.call(FORMAT_INTO_STRING, &words);
    e.mem.free(values);
    true
}

// Typed from 005b4a70
pub fn message_answer_callback(e: &mut Engine) {
    let answer = typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    );
    e.set_global(MESSAGE_ANSWER, answer);
}

// Typed from 005b4a80
/// A script command body (the eight words of [`ScriptArgs`], answer in `AL`) that reads the
/// message-box answer: the caller is the running reference's owner id (`0084e3a0`) when there is a
/// reference that is not temporary (`004077c0`), otherwise the running script's, and false when
/// there is neither. When an answer is waiting (the signed answer byte above -1) for that caller,
/// the result is the answer and the answer and its owner are reset (0xff, 0); otherwise the result
/// is the `double` at `0101a6b0` (-1.0). True.
pub fn message_answer(e: &mut Engine, a: ScriptArgs) -> bool {
    let caller = if !a.this_obj.is_null()
        && !typed_call!(
            crate::game_update::FAMILY,
            0x0040_77c0,
            crate::game_update::changes::form_temporary(e, crate::word_as(a.this_obj))
        ) {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.this_obj))
    } else if !a.script_obj.is_null() {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, a.script_obj))
    } else {
        return false;
    };
    let answer = e.global::<i8>(MESSAGE_ANSWER);
    if i32::from(answer) > -1 && caller == e.global::<u32>(MESSAGE_OWNER) {
        let answer = e.global::<i8>(MESSAGE_ANSWER);
        e.mem.set_f64(a.result.addr(), f64::from(answer));
        e.set_global(MESSAGE_ANSWER, 0xffu8);
        e.set_global(MESSAGE_OWNER, 0u32);
    } else {
        let no_answer = engine_core::x87::x87_load64(e.global::<u64>(NO_ANSWER));
        e.mem.set_u64(a.result.addr(), no_answer.to_bits());
    }
    true
}
