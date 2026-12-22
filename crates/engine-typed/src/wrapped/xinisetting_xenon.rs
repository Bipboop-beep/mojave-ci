use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
const SSCANF: u32 = 0x00ec_a4a6;
const SPRINTF: u32 = 0x0040_6d00;
/// Import slots: `GetPrivateProfileIntA`, `WritePrivateProfileStringA`,
/// `GetPrivateProfileStringA`.
const GET_PRIVATE_PROFILE_INT: u32 = 0x00fd_f0c4;
const WRITE_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f0bc;
const GET_PRIVATE_PROFILE_STRING: u32 = 0x00fd_f164;
const FORMAT_INT: u32 = 0x0102_0764;
const FORMAT_UNSIGNED: u32 = 0x010c_1a98;
const FORMAT_FLOAT_WRITE: u32 = 0x010c_1ab4;
const FORMAT_RGB: u32 = 0x010c_1aa8;
const FORMAT_RGBA: u32 = 0x010c_1a9c;
const FORMAT_FLOAT_READ: u32 = 0x0109_4cf0;
const EMPTY_STRING: u32 = 0x0101_1584;
const LANGUAGE_SECTION: u32 = 0x010c_1ac8;
const GENERAL_SECTION: u32 = 0x0105_d548;
const LANGUAGE_KEY: u32 = 0x010c_1abc;
/// The language setting object whose string (`+4`) is the default of
/// `sLanguage:General`.
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
/// The scratch word a null setting's value is read from (zeroed first).
const NULL_SETTING_VALUE: u32 = 0x0120_2800;

/// `INISettingCollection` fields: the file name (`+4`) and the open handle
/// (`+0x108`); `Setting` fields: the value (`+4`) and the key (`+8`).
const FILE_NAME_OFFSET: u32 = 4;
const OPEN_HANDLE_OFFSET: u32 = 0x108;
const SETTING_VALUE_OFFSET: u32 = 4;
const SETTING_KEY_OFFSET: u32 = 8;

/// Opens the collection (vtable +0x18 with 1) when it isn't; returns whether
/// this call opened it.
fn open_if_closed(e: &mut Engine, this: Ptr) -> bool {
    let opened_here = e.mem.u32(this.addr().wrapping_add(OPEN_HANDLE_OFFSET)) == 0;
    if opened_here {
        e.vcall(this.addr(), 0x18, &args![1u32]);
    }
    opened_here
}

// Typed from 00c43e90
/// `INISettingCollection::WriteSetting`: writes one setting to the file, by the type its name starts with.
pub fn ini_setting_collection_write_setting(e: &mut Engine, this: Ptr, setting: Ptr) -> u8 {
    let mut written = 0u8;
    let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY_OFFSET));
    if key == 0 {
        return written;
    }
    let opened_here = open_if_closed(e, this);
    if e.mem.u32(this.addr().wrapping_add(OPEN_HANDLE_OFFSET)) != 0 {
        e.with_stack(0x1c8, |e, frame| {
            let value_text = frame.addr() + 0x38;
            let name = frame.addr() + 0x138;
            let section = frame.addr() + 0x180;
            let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY_OFFSET));
            let kind = typed_call!(
                crate::dispatch::FAMILY,
                0x00c3_3090,
                crate::dispatch::runtime_objects::get_u32_4(e, crate::word_as(key))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c4_3da0,
                crate::dispatch::settings::ini_section(
                    e,
                    crate::word_as(setting),
                    crate::word_as(section)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c4_3e00,
                crate::dispatch::settings::ini_name(
                    e,
                    crate::word_as(setting),
                    crate::word_as(name)
                )
            );
            let file = this.addr().wrapping_add(FILE_NAME_OFFSET);
            let value = e.mem.u32(setting.addr().wrapping_add(SETTING_VALUE_OFFSET));
            let text = match kind.wrapping_sub(1) {
                // Type 6: the string itself (null for a null setting).
                5 => {
                    if setting.is_null() {
                        0
                    } else {
                        value
                    }
                }
                0 | 2 => {
                    e.call(SPRINTF, &args![value_text, 0x100u32, FORMAT_INT, value]);
                    value_text
                }
                4 => {
                    let wide = x87_load32(value);
                    e.call(
                        SPRINTF,
                        &args![value_text, 0x100u32, FORMAT_FLOAT_WRITE, wide],
                    );
                    value_text
                }
                6 => {
                    let (red, green, blue) =
                        (value >> 24, (value >> 16) & 0xff, (value >> 8) & 0xff);
                    e.call(
                        SPRINTF,
                        &args![value_text, 0x100u32, FORMAT_RGB, red, green, blue],
                    );
                    value_text
                }
                7 => {
                    let (red, green, blue, alpha) = (
                        value >> 24,
                        (value >> 16) & 0xff,
                        (value >> 8) & 0xff,
                        value & 0xff,
                    );
                    e.call(
                        SPRINTF,
                        &args![value_text, 0x100u32, FORMAT_RGBA, red, green, blue, alpha],
                    );
                    value_text
                }
                _ => {
                    e.call(
                        SPRINTF,
                        &args![value_text, 0x100u32, FORMAT_UNSIGNED, value],
                    );
                    value_text
                }
            };
            let result = e
                .call(
                    WRITE_PRIVATE_PROFILE_STRING,
                    &args![section, name, text, file],
                )
                .u32();
            written = u8::from(result != 0);
        });
    }
    if opened_here {
        e.vcall(this.addr(), 0x1c, &[]);
    }
    written
}

/// The value address `GetPrivateProfileIntA` takes its default from: the
/// setting's `+4`, or for a null setting the scratch word at `01202800`
/// after zeroing it (a byte, or the whole word).
fn default_source(e: &mut Engine, setting: Ptr, byte_only: bool) -> u32 {
    if !setting.is_null() {
        setting.addr().wrapping_add(SETTING_VALUE_OFFSET)
    } else {
        if byte_only {
            e.mem.set_u8(NULL_SETTING_VALUE, 0);
        } else {
            e.mem.set_u32(NULL_SETTING_VALUE, 0);
        }
        NULL_SETTING_VALUE
    }
}

// Typed from 00c44280
/// `INISettingCollection::ReadSetting`: reads one setting from the file, by the type its name starts with.
pub fn ini_setting_collection_read_setting(e: &mut Engine, this: Ptr, setting: Ptr) -> u8 {
    let mut parsed = 0u8;
    let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY_OFFSET));
    if key == 0 {
        return parsed;
    }
    let opened_here = open_if_closed(e, this);
    if e.mem.u32(this.addr().wrapping_add(OPEN_HANDLE_OFFSET)) != 0 {
        e.with_stack(0xb08, |e, frame| {
            let at = |offset: u32| frame.addr() + 0xb08 - offset;
            let section = at(0x150);
            let name = at(0x198);
            let default_text = at(0x110);
            let read_text = at(0x298);
            let string_text = at(0x698);
            let language_text = at(0xa98);
            let file = this.addr().wrapping_add(FILE_NAME_OFFSET);
            let value_slot = setting.addr().wrapping_add(SETTING_VALUE_OFFSET);
            let key = e.mem.u32(setting.addr().wrapping_add(SETTING_KEY_OFFSET));
            let kind = typed_call!(
                crate::dispatch::FAMILY,
                0x00c3_3090,
                crate::dispatch::runtime_objects::get_u32_4(e, crate::word_as(key))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c4_3da0,
                crate::dispatch::settings::ini_section(
                    e,
                    crate::word_as(setting),
                    crate::word_as(section)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x00c4_3e00,
                crate::dispatch::settings::ini_name(
                    e,
                    crate::word_as(setting),
                    crate::word_as(name)
                )
            );
            match kind {
                6 => {
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6da0,
                        crate::crt::string::strcmp(
                            e,
                            crate::word_as(section),
                            crate::word_as(LANGUAGE_SECTION)
                        )
                    )
                    .into_ret()
                    .u32()
                        == 0
                    {
                        // The code tests the address of the language setting
                        // (a constant, never null) before reading its text.
                        let language = if LANGUAGE_SETTING != 0 {
                            e.mem.u32(LANGUAGE_SETTING + 4)
                        } else {
                            0
                        };
                        e.call(
                            GET_PRIVATE_PROFILE_STRING,
                            &args![
                                GENERAL_SECTION,
                                LANGUAGE_KEY,
                                language,
                                language_text,
                                0x100u32,
                                file
                            ],
                        );
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_6370,
                            crate::crt::string::strcpy(
                                e,
                                crate::word_as(section),
                                crate::word_as(language_text)
                            )
                        );
                    }
                    let current = if setting.is_null() {
                        0
                    } else {
                        e.mem.u32(value_slot)
                    };
                    // JIP LN NVSE's G08 at `0x00C44405` (group GA's row and handler, a fix row:
                    // the size 0x100 at 0xC44403 becomes 0x400):
                    // the seam answers the size. The buffer (0x698 below the frame pointer) has 0x500 bytes up to
                    // the name (0x198 below it). One load while JIP's fixes are not in.
                    let size = if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
                        e.site(0x00c4_4405, &[0x100]).unwrap_or(0x100)
                    } else {
                        0x100
                    };
                    e.call(
                        GET_PRIVATE_PROFILE_STRING,
                        &args![section, name, current, string_text, size, file],
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x00c3_3170,
                        crate::dispatch::object_callbacks::initialize_setting_key(
                            e,
                            crate::word_as(setting),
                            crate::word_as(string_text)
                        )
                    );
                }
                1 => {
                    let source = default_source(e, setting, false);
                    let current = e.mem.u32(source);
                    let value = e
                        .call(
                            GET_PRIVATE_PROFILE_INT,
                            &args![section, name, current, file],
                        )
                        .u32();
                    e.mem.set_u8(value_slot, crate::crt::low_byte(value));
                }
                3 => {
                    let source = default_source(e, setting, false);
                    let current = e.mem.u32(source);
                    let value = e
                        .call(
                            GET_PRIVATE_PROFILE_INT,
                            &args![section, name, current, file],
                        )
                        .u32();
                    if !setting.is_null() {
                        e.mem.set_u32(value_slot, value);
                    }
                }
                5 => {
                    let source = if !setting.is_null() {
                        value_slot
                    } else {
                        e.mem.set_u32(NULL_SETTING_VALUE, 0);
                        NULL_SETTING_VALUE
                    };
                    let current = x87_load32(e.mem.u32(source));
                    e.call(
                        SPRINTF,
                        &args![default_text, 0x100u32, FORMAT_FLOAT_READ, current],
                    );
                    let length = e
                        .call(
                            GET_PRIVATE_PROFILE_STRING,
                            &args![section, name, default_text, read_text, 0x100u32, file],
                        )
                        .u32();
                    if length != 0 {
                        let count = e
                            .call(SSCANF, &args![read_text, FORMAT_FLOAT_READ, value_slot])
                            .u32();
                        parsed = u8::from(count == 1);
                    }
                }
                7 | 8 => {
                    let length = e
                        .call(
                            GET_PRIVATE_PROFILE_STRING,
                            &args![section, name, EMPTY_STRING, read_text, 0x100u32, file],
                        )
                        .u32();
                    if length != 0 {
                        let value = if kind == 7 {
                            let (red, green, blue) = (at(0xaa4), at(0xaa0), at(0xa9c));
                            let count = e
                                .call(SSCANF, &args![read_text, FORMAT_RGB, red, green, blue])
                                .u32();
                            parsed = u8::from(count == 3);
                            e.mem.u32(red) << 24
                                | (e.mem.u32(green) & 0xff) << 16
                                | (e.mem.u32(blue) & 0xff) << 8
                                | 0xff
                        } else {
                            let (red, green, blue, alpha) =
                                (at(0xab4), at(0xab0), at(0xaac), at(0xaa8));
                            let count = e
                                .call(
                                    SSCANF,
                                    &args![read_text, FORMAT_RGBA, red, green, blue, alpha],
                                )
                                .u32();
                            parsed = u8::from(count == 4);
                            e.mem.u32(red) << 24
                                | (e.mem.u32(green) & 0xff) << 16
                                | (e.mem.u32(blue) & 0xff) << 8
                                | (e.mem.u32(alpha) & 0xff)
                        };
                        e.mem.set_u32(value_slot, value);
                    }
                }
                0 => {
                    let source = default_source(e, setting, true);
                    let current = u32::from(e.mem.u8(source) != 0);
                    let value = e
                        .call(
                            GET_PRIVATE_PROFILE_INT,
                            &args![section, name, current, file],
                        )
                        .u32();
                    e.mem.set_u8(value_slot, u8::from(value != 0));
                }
                // 2, 4 and anything above 8.
                _ => {
                    let source = default_source(e, setting, false);
                    let current = e.mem.u32(source);
                    let value = e
                        .call(
                            GET_PRIVATE_PROFILE_INT,
                            &args![section, name, current, file],
                        )
                        .u32();
                    if !setting.is_null() {
                        e.mem.set_u32(value_slot, value);
                    }
                }
            }
        });
    }
    if opened_here {
        e.vcall(this.addr(), 0x1c, &[]);
    }
    parsed
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_3e90, ini_setting_collection_write_setting(Ptr, Ptr) -> u8),
        entry!(0x00c4_4280, ini_setting_collection_read_setting(Ptr, Ptr) -> u8),
    ]
}
