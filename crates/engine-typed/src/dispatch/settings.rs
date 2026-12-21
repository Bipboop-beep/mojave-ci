//! Registry and INI settings, diagnostic strings and warnings.
use super::FAMILY;
use super::{fields, object_callbacks, runtime_objects, settings};
use crate::nimain::helpers::{
    viewer_bool_raw, viewer_class_name, viewer_f32_bits, viewer_i32_word, viewer_str, viewer_u32,
};
use crate::{crt, nimain};
use engine_core::prelude::*;

fn append_slot_viewer_text(e: &mut Engine, strings: Ptr, slot: u32, text: u32) {
    e.mem.set_u32(slot, text);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a610,
        crate::ai::playercharacter_p4::fn_0096a610(e, strings, slot)
    );
}
fn append_viewer_text(e: &mut Engine, strings: Ptr, text: u32) {
    e.with_stack(4, |e, slot| {
        append_slot_viewer_text(e, strings, slot.addr(), text)
    });
}

layout! {
    /// `RegSettingCollection` (Xbox PDB), 0x114 bytes.
    pub struct RegSettingCollection: 0x114 {
        /// `pSettingFile` (Xbox PDB): the key path, `char[260]` (its first
        /// byte here).
        0x004 pSettingFile: u8,
        /// `pHandle` (Xbox PDB): the open `HKEY`, 0 when closed.
        0x108 pHandle: u32,
    }
}

const SETTING_VALUE: u32 = 0x04;
const SETTING_KEY: u32 = 0x08;
const REG_CREATE_KEY_EX_A: u32 = 0x00fd_f000;
const REG_CLOSE_KEY: u32 = 0x00fd_f004;
const REG_QUERY_VALUE_EX_A: u32 = 0x00fd_f008;
const REG_OPEN_KEY_EX_A: u32 = 0x00fd_f00c;
const REG_SET_VALUE_EX_A: u32 = 0x00fd_f010;
const HKEY_LOCAL_MACHINE: u32 = 0x8000_0002;
const KEY_ALL_ACCESS: u32 = 0xf003f;
const REG_SZ: u32 = 1;
const REG_BINARY: u32 = 3;
const REG_DWORD: u32 = 4;
const REG_SETTINGS_TEXT: u32 = 0x010c_2f98;

fn key_type(e: &mut Engine, key: u32) -> u32 {
    typed_call!(FAMILY, 0x00c3_3090, runtime_objects::get_u32_4(e, key))
}
fn copy_name(e: &mut Engine, dest: Ptr, key: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, dest, 0x40, Ptr::new(key))
    );
}
fn colon(e: &mut Engine, key: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x00ec_7690, crt::string::strchr(e, key, 0x3a))
}

fn open_if_closed(e: &mut Engine, this: Ptr<RegSettingCollection>, create: bool) -> bool {
    let opened = e.get(this, RegSettingCollection::pHandle) == 0;
    if opened {
        e.vcall(this.addr(), 0x18, &args![create]);
    }
    opened
}

fn string_value_name(e: &mut Engine, buffer: Ptr, key: u32) -> u32 {
    copy_name(e, buffer, key);
    e.mem.set_u8(buffer.addr(), b's');
    buffer.addr()
}

// Typed from 00c5d670
pub fn write(e: &mut Engine, this: Ptr<RegSettingCollection>, setting: u32) -> bool {
    let mut written = false;
    let mut name = e.mem.u32(setting.wrapping_add(SETTING_KEY));
    if name == 0 {
        return written;
    }
    let opened = open_if_closed(e, this, true);
    if e.get(this, RegSettingCollection::pHandle) != 0 {
        let size = typed_call!(
            FAMILY,
            0x00c3_2fb0,
            super::unplaced_b_g4_b::fn_00c32fb0(e, Ptr::new(setting))
        );
        let kind = key_type(e, name);
        written = e.with_stack(0x40, |e, buffer| {
            if kind == REG_SZ {
                name = string_value_name(e, buffer, name);
            }
            let key = e.get(this, RegSettingCollection::pHandle);
            let status = e
                .call(
                    REG_SET_VALUE_EX_A,
                    &args![
                        key,
                        name,
                        0u32,
                        kind,
                        setting.wrapping_add(SETTING_VALUE),
                        size
                    ],
                )
                .u32();
            status == 0
        });
    }
    if opened {
        e.vcall(this.addr(), 0x1c, &[]);
    }
    written
}

// Typed from 00c5d780
pub fn read(e: &mut Engine, this: Ptr<RegSettingCollection>, setting: u32) -> bool {
    let mut read = false;
    let mut name = e.mem.u32(setting.wrapping_add(SETTING_KEY));
    if name == 0 {
        return read;
    }
    let opened = open_if_closed(e, this, false);
    if e.get(this, RegSettingCollection::pHandle) != 0 {
        // Locals: the size and type words, the 0x104-byte string buffer
        // (0x10F bytes in the frame) and the 64-byte value name.
        read = e.with_stack(0x160, |e, frame| {
            let size_slot = frame.addr();
            let type_slot = size_slot + 4;
            let text = size_slot + 8;
            let name_buffer = Ptr::new(size_slot + 0x118);
            let size = typed_call!(
                FAMILY,
                0x00c3_2fb0,
                super::unplaced_b_g4_b::fn_00c32fb0(e, Ptr::new(setting))
            );
            e.mem.set_u32(size_slot, size);
            let kind = typed_call!(FAMILY, 0x00c5_da10, value_type(e, setting));
            e.mem.set_u32(type_slot, kind);
            let data = if e.mem.u32(type_slot) == REG_SZ {
                name = string_value_name(e, name_buffer, name);
                e.mem.set_u8(text, 0);
                e.mem.set_u32(size_slot, 0x104);
                text
            } else {
                setting.wrapping_add(SETTING_VALUE)
            };
            let key = e.get(this, RegSettingCollection::pHandle);
            let status = e
                .call(
                    REG_QUERY_VALUE_EX_A,
                    &args![key, name, 0u32, type_slot, data, size_slot],
                )
                .u32();
            let ok = status == 0;
            if ok && e.mem.u32(type_slot) == REG_SZ {
                typed_call!(
                    FAMILY,
                    0x00c3_3170,
                    object_callbacks::initialize_setting_key(e, Ptr::new(setting), text)
                );
            }
            ok
        });
    }
    if opened {
        e.vcall(this.addr(), 0x1c, &[]);
    }
    read
}

// Typed from 00c5d920
pub fn open(e: &mut Engine, this: Ptr<RegSettingCollection>, create: bool) -> bool {
    let path = this.addr() + RegSettingCollection::pSettingFile.off;
    let handle = this.addr() + RegSettingCollection::pHandle.off;
    if create {
        e.with_stack(4, |e, disposition| {
            let status = e
                .call(
                    REG_CREATE_KEY_EX_A,
                    &args![
                        HKEY_LOCAL_MACHINE,
                        path,
                        0u32,
                        0u32,
                        0u32,
                        KEY_ALL_ACCESS,
                        0u32,
                        handle,
                        disposition
                    ],
                )
                .u32();
            status == 0
        })
    } else {
        let status = e
            .call(
                REG_OPEN_KEY_EX_A,
                &args![HKEY_LOCAL_MACHINE, path, 0u32, KEY_ALL_ACCESS, handle],
            )
            .u32();
        status == 0
    }
}

// Typed from 00c5d9b0
pub fn close(e: &mut Engine, this: Ptr<RegSettingCollection>) -> bool {
    let mut closed = true;
    if e.get(this, RegSettingCollection::pHandle) != 0 {
        let key = e.get(this, RegSettingCollection::pHandle);
        let status = e.call(REG_CLOSE_KEY, &args![key]).u32();
        closed = status == 0;
        e.set(this, RegSettingCollection::pHandle, 0);
    }
    closed
}

// Typed from 00c5da10
pub fn value_type(e: &mut Engine, setting: u32) -> u32 {
    let key = e.mem.u32(setting.wrapping_add(SETTING_KEY));
    match key_type(e, key) {
        0 => REG_BINARY,
        6 => REG_SZ,
        _ => REG_DWORD,
    }
}

// Typed from 00c43da0
pub fn ini_section(e: &mut Engine, setting: Ptr, section: u32) {
    let mut source = 0x010c_1a90;
    if section == 0 {
        return;
    }
    let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY));
    if key != 0 {
        let colon = colon(e, key);
        if colon != 0 {
            source = colon.wrapping_add(1);
        }
    }
    copy_name(e, Ptr::new(section), source);
}

// Typed from 00c43e00
pub fn ini_name(e: &mut Engine, setting: Ptr, name: u32) {
    if name == 0 {
        return;
    }
    e.mem.set_u8(name, 0);
    let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY));
    if key == 0 {
        return;
    }
    let colon = colon(e, key);
    let length = if colon != 0 {
        colon.wrapping_sub(key)
    } else {
        typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, key))
    };
    typed_call!(
        crt::FAMILY,
        0x00ec_8d5f,
        crt::string::strncpy_s(e, name, length.wrapping_add(1), key, length)
    );
    e.mem.set_u8(name.wrapping_add(length), 0);
}

// Typed from 00c5d610
pub fn registry_strings(e: &mut Engine, this: Ptr<RegSettingCollection>, list: u32) -> u32 {
    e.with_stack(8, |e, locals| {
        let title = viewer_class_name(e, Ptr::new(REG_SETTINGS_TEXT));
        append_slot_viewer_text(e, Ptr::new(list), locals.addr() + 4, title);
        let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_f890, crate::forms::record_values::setting_viewer_strings(e, crate::word_as(this), crate::word_as(list)); registers this, list).u32();
        let total = viewer_u32(e, 0x010c_2f84, count);
        append_slot_viewer_text(e, Ptr::new(list), locals.addr(), total);
        count
    })
}

// Typed from 00c43d00
pub fn ini_strings(e: &mut Engine, this: Ptr, strings: Ptr) -> u32 {
    let title = viewer_class_name(e, Ptr::new(0x010c_1a84));
    append_viewer_text(e, strings, title);
    let count = engine_core::typed_call!(crate::forms::FAMILY, 0x0044_f890, crate::forms::record_values::setting_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); registers this, strings).u32();
    let total = viewer_u32(e, 0x010c_1a70, count);
    append_viewer_text(e, strings, total);
    count
}

// Typed from 00c615a0
pub fn array_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a9_9b20,
        nimain::integers_extra_data::get_viewer_strings(e, this, strings)
    );
    let name = e.mem.u32(0x0120_43a4);
    let title = viewer_class_name(e, Ptr::new(name));
    append_viewer_text(e, strings, title);
    let size = e.mem.u32(this.addr().wrapping_add(0xc));
    let total = viewer_u32(e, 0x0109_df4c, size);
    append_viewer_text(e, strings, total);
}

// Typed from 00a99a50
pub fn delete_integers(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    let values = e.mem.u32(this.addr().wrapping_add(0x10));
    e.mem.set_u32(this.addr(), 0x010a_0c7c);
    typed_call!(
        FAMILY,
        0x00aa_10f0,
        object_callbacks::release(e, Ptr::new(values))
    );
    e.mem.set_u32(this.addr().wrapping_add(0x10), 0);
    typed_call!(
        nimain::FAMILY,
        0x00a7_b300,
        nimain::extra_data::destruct(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x14)
        );
    }
    this
}

const NULL_SETTING_VALUE: u32 = 0x0120_2800;
fn value_address(e: &mut Engine, this: u32, byte: bool) -> u32 {
    if this != 0 {
        return this.wrapping_add(4);
    }
    if byte {
        e.mem.set_u8(NULL_SETTING_VALUE, 0);
    } else {
        e.mem.set_u32(NULL_SETTING_VALUE, 0);
    }
    NULL_SETTING_VALUE
}

// Typed from 00c33280
pub fn setting_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    e.with_stack(0x100, |e, name| {
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, name, 0x100, Ptr::new(0x0108_0198))
        );
        let key = e.mem.u32(this.addr().wrapping_add(SETTING_KEY));
        typed_call!(
            crt::FAMILY,
            0x00ec_6bd2,
            crt::string::strcat_s(e, name.addr(), 0x100, key)
        );
        let key = e.mem.u32(this.addr().wrapping_add(SETTING_KEY));
        let kind = key_type(e, key);
        let text = match kind {
            0 => {
                let at = value_address(e, this.addr(), true);
                let raw = e.mem.u8(at);
                viewer_bool_raw(e, name.addr(), raw)
            }
            1..=3 => {
                if kind != 3 {
                    let at = value_address(e, this.addr(), true);
                    let raw = u32::from(e.mem.u8(at));
                    let ch = typed_call!(
                        nimain::FAMILY, 0x00a7_d3d0,
                        nimain::viewer_strings::char_value(e, name, crate::word_as(raw));
                        words name, raw
                    );
                    append_viewer_text(e, strings, ch.addr());
                }
                let at = value_address(e, this.addr(), false);
                let word = e.mem.u32(at);
                viewer_i32_word(e, name.addr(), word)
            }
            6 => {
                let word = if this.is_null() {
                    0
                } else {
                    e.mem.u32(this.addr().wrapping_add(SETTING_VALUE))
                };
                viewer_str(e, name.addr(), Ptr::new(word))
            }
            _ => {
                let at = value_address(e, this.addr(), false);
                let word = e.mem.u32(at);
                if kind == 5 {
                    viewer_f32_bits(e, name.addr(), x87_quiet_bits(word))
                } else {
                    viewer_u32(e, name.addr(), word)
                }
            }
        };
        append_viewer_text(e, strings, text);
    });
}

// Typed from 00c335a0
pub fn warning(e: &mut Engine, words: &[u32]) -> Ret {
    let args = &words[1..];
    e.with_stack(4 * crt::small(args.len().max(1)), |e, list| {
        for (i, &word) in args.iter().enumerate() {
            e.mem.set_u32(list.addr() + 4 * crt::small(i), word);
        }
        typed_call!(
            FAMILY,
            0x00c3_be40,
            fields::message_v_send(e, 1, words[0], list.addr())
        )
        .into_ret()
    })
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        (0x00c3_35a0, warning as AbiFn),
        entry!(
            0x00c5_d670,
            settings::write(Ptr<RegSettingCollection>, u32) -> bool
        ),
        entry!(
            0x00c5_d780,
            settings::read(Ptr<RegSettingCollection>, u32) -> bool
        ),
        entry!(
            0x00c5_d920,
            settings::open(Ptr<RegSettingCollection>, bool) -> bool
        ),
        entry!(
            0x00c5_d9b0,
            settings::close(Ptr<RegSettingCollection>) -> bool
        ),
        entry!(0x00c5_da10, settings::value_type(u32) -> u32),
        entry!(0x00c4_3da0, settings::ini_section(Ptr, u32)),
        entry!(0x00c4_3e00, settings::ini_name(Ptr, u32)),
        entry!(
            0x00c5_d610,
            settings::registry_strings(Ptr<RegSettingCollection>, u32) -> u32
        ),
        entry!(0x00c4_3d00, settings::ini_strings(Ptr, Ptr) -> u32),
        entry!(0x00c6_15a0, settings::array_strings(Ptr, Ptr)),
        entry!(0x00a9_9a50, settings::delete_integers(Ptr, u32) -> Ptr),
        entry!(0x00c3_3280, settings::setting_strings(Ptr, Ptr)),
    ]
}
