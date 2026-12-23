//! The Havok stream unit (`fallout_shared_havok/havokstream.rs`): the Havok start-up, the game's Havok error
//! handler, the file system object Havok opens streams through and the file stream reader and
//! writer. Converted from
//! `crates/engine-fallout-env/src/units/fallout_shared_havok/havokstream.rs`.
//!
//! `HavokError` keeps the reports Havok may not print as an `hkArray` of (file name, line) pairs
//! at +8 and the ids it may not print as an `hkPointerMap` at +0x14; both are reached through
//! their `hkArray` and `hkMap` helpers in other units, called by address.
//!
//! A `hkBool` argument is a stack word whose low byte is the value; it is made and read through
//! the game's own `hkBool` constructor (`00622570`) and getter (`005609f0`).
//!
//! The exception-unwinding frames (`FS:[0]`) and the `/GS` cookie checks (`00ec408c`) of the
//! functions the translation marks `Translation incomplete` are not modeled here either.

use super::FAMILY;
use crate::facegen;
use crate::image;
use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `"TES4"` and `"tes4"`: the folder the engine's source tree is rooted at.
const TES4_UPPER: u32 = 0x0101_c664;
const TES4_LOWER: u32 = 0x0104_de98;
/// `"TES4\\Havok\\SDK\\Include\\"`, `" : "`, `"%s:%d: %s : %s'"` and the two separator
/// characters `"/\\"`.
const HAVOK_INCLUDE_PATH: u32 = 0x0104_df58;
const TEXT_SEPARATOR: u32 = 0x0104_df70;
const LOG_FORMAT: u32 = 0x0104_df74;
const PATH_SEPARATORS: u32 = 0x0104_df84;
/// The visual debugger's file name: the file whose reports are switched off at start-up.
const VISUAL_DEBUGGER_FILE: u32 = 0x0104_ded8;
/// The labels `message` passes to the report handlers.
const LABEL_ERROR: u32 = 0x0104_df38;
const LABEL_ASSERT: u32 = 0x0104_df40;
const LABEL_WARNING: u32 = 0x0104_df48;
const LABEL_REPORT: u32 = 0x0104_df50;
/// The source file name `InitHavokSystem` gives its scope guard.
const SOURCE_FILE_NAME: u32 = 0x0104_de50;

/// Vtables the constructors install.
const VTABLE_FACTORY: u32 = 0x0104_dea4;
const VTABLE_FILE_SYSTEM: u32 = 0x0104_dec0;
const VTABLE_ERROR: u32 = 0x0104_def4;
const VTABLE_ERROR_BASE: u32 = 0x0104_df8c;
const VTABLE_STREAM_READER_BASE: u32 = 0x0104_dfb4;
const VTABLE_STREAM_WRITER_BASE: u32 = 0x0104_dfe8;
const VTABLE_FILE_READER: u32 = 0x0104_e014;
const VTABLE_FILE_WRITER: u32 = 0x0104_e054;
/// Release of a Havok singleton's reference (`00c903b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_03b0;
/// `TESFile` read and write (`00462d80`, `00473180`: `this`, buffer, size), its tell
/// (`004720a0`) and the file's ok test (`008905f0`).
/// The report printer (`005b5e40`, cdecl: level, format, arguments).
const LOG_PRINT: u32 = 0x005b_5e40;
/// The word `006259f0` returns: the message handler object.
const MESSAGE_HANDLER: u32 = 0x0120_2d74;
/// `bhkWorld::InitSystem` (`00c68230`), `hkMonitorStream::init` (`00cb0db0`),
/// `bhkWorld::Shutdown` (`00c66670`) and the world's update-mode setter (`00c661d0`).
const UPDATE_MODE_HOLDER: u32 = 0x011c_c2e8;
const GET_CURRENT_DIRECTORY: u32 = 0x00fd_f0c0;

/// The globals holding the `HavokError` (`01268360`) and the `HavokStreambufFactory`
/// (`01268364`) singletons.
const ERROR_SINGLETON: u32 = 0x0126_8360;
const FACTORY_SINGLETON: u32 = 0x0126_8364;

/// Ids `HavokError::HavokError` switches off (`setEnabled(id, false)`), in order.
const INITIALLY_DISABLED_IDS: [u32; 41] = [
    0x6e8d_163b,
    0x6cee_9071,
    0xf0de_4355,
    0x2ff8_c16f,
    0xf0fe_4356,
    0x275e_c1fd,
    0x1ada_ad0e,
    0x70dc_41cb,
    0x1ff8_8f0e,
    0x475d_86b1,
    0x6fe8_4a9b,
    0x21c8_ab2a,
    0x3093_14d9,
    0xad67_fa3a,
    0xad67_fa3a,
    0xf032_de34,
    0x34df_5494,
    0xf02e_32e1,
    0xf02e_32e2,
    0xf02e_32df,
    0xf043_d534,
    0xf021_84ed,
    0xf02d_e43e,
    0xf02e_32e0,
    0xf021_32df,
    0xf021_32ff,
    0x5400_6467,
    0x717c_3b1d,
    0xf032_df30,
    0x0f02_13de,
    0xad89_66aa,
    0x2a1d_b936,
    0x68c4_e1dc,
    0x38f1_276d,
    0xf032_43df,
    0x2ff8_c16d,
    0xabba_efbf,
    0x761e_c287,
    0x53fe_2ebc,
    0x1f06_90f0,
    0x56f8_0833,
];
/// Lines of the visual debugger's file whose reports `HavokError::HavokError` switches off
/// (`disableReport`), in order.
const INITIALLY_DISABLED_LINES: [u32; 11] = [
    0x26, 0x56, 0x5d, 0x6a, 0x6e, 0x73, 0x7e, 0x85, 0xbf, 0xf6, 0x115,
];

image! {
    /// `HavokError` (Xbox PDB), 0x124 bytes: the Havok error handler.
    pub struct HavokError / HavokErrorImage: 0x124 {
        0x00 vtable: u32,
        0x04 padding_04: [u8; 4],
        /// `m_disabledReports` (Xbox PDB): `hkArray<HavokError::hkFileLine>`,
        /// its data pointer (the array starts here).
        0x08 m_disabledReports: u32,
        /// `m_disabledReports.m_size` (Xbox PDB).
        0x0C m_disabledReportsSize: u32,
        0x10 padding_10: [u8; 4],
        /// `m_disabledAssertIds` (Xbox PDB): the `hkPointerMap<int,int>`
        /// starts here (its element pointer).
        0x14 m_disabledAssertIds: u32,
        0x18 padding_18: [u8; 8],
        /// `pRootDir` (Xbox PDB): `char[260]`, the folder in front of `TES4`
        /// in the working directory; its first byte says whether it is set.
        0x20 pRootDir: u8,
        0x21 padding_21: [u8; 0x103],
    }

    /// `HavokError::hkFileLine` (Xbox PDB): a file name and a line.
    pub struct HkFileLine / HkFileLineImage: 0x08 {
        /// `m_file` (Xbox PDB): `const char *`, a copy made by `strDup`.
        0x00 m_file: u32,
        /// `m_line` (Xbox PDB).
        0x04 m_line: i32,
    }

    /// `HavokFileStreambufReader` (Xbox PDB), 0x10 bytes.
    pub struct HavokFileStreambufReader / HavokFileStreambufReaderImage: 0x10 {
        0x00 vtable: u32,
        /// `m_referenceCount` (Xbox PDB): the `hkReferencedObject` base's count, not read here.
        0x04 m_referenceCount: u32,
        /// `pFile` (Xbox PDB): `BSFile *`.
        0x08 pFile: u32,
        /// `bOwned` (Xbox PDB).
        0x0C bOwned: u8,
        0x0D padding_0d: [u8; 3],
    }

    /// `HavokFileStreambufWriter` (Xbox PDB), 0x10 bytes.
    pub struct HavokFileStreambufWriter / HavokFileStreambufWriterImage: 0x10 {
        0x00 vtable: u32,
        /// `m_referenceCount` (Xbox PDB): the `hkReferencedObject` base's count, not read here.
        0x04 m_referenceCount: u32,
        /// `pFile` (Xbox PDB): `BSFile *`.
        0x08 pFile: u32,
        /// `bOwned` (Xbox PDB).
        0x0C bOwned: u8,
        0x0D padding_0d: [u8; 3],
    }
}

/// An `hkBool` stack word made by the game's constructor.
fn hk_bool_word(e: &mut Engine, value: bool) -> u32 {
    e.with_stack(4, |e, temp| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_2570,
            crate::havok::cell_mopp::construct_bool(
                e,
                crate::word_as(temp),
                crate::word_as(value as u32)
            )
        );
        e.mem.u32(temp.addr())
    })
}

/// `_splitpath_s(file, 0, 0, 0, 0, name, 0x80, extension, 0x20)` followed by appending the
/// extension to the name: the file's base name with extension.
fn base_name_with_extension(e: &mut Engine, file: Ptr, name: u32, extension: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0046_2d40,
        crate::forms::components::tesdatahandler_query_split_path_s(
            e,
            crate::word_as(file),
            engine_core::Ptr::new(0),
            0u32,
            engine_core::Ptr::new(0),
            0u32,
            crate::word_as(name),
            0x80u32,
            crate::word_as(extension),
            0x20u32
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(name),
            0x80u32,
            crate::word_as(extension)
        )
    );
}

// Typed from 00624bf0
pub fn init_havok_system(e: &mut Engine) {
    e.with_stack(4, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x10u32,
                crate::word_as(true),
                crate::word_as(SOURCE_FILE_NAME),
                0xacu32
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_8230,
            crate::havok::world_queries::bhk_world_init_system(e)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00cb_0db0,
            crate::havok::methods::hk_monitor_stream_init(e)
        );
        let block = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d280,
            crate::cell_refs::havok_members::havok_allocate(e, 0x124u32)
        ))
        .ptr::<HavokError>();
        let error = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x0062_4f90, havok_error_havok_error(e, block))
        };
        typed_call!(FAMILY, 0x0062_63c0, fn_006263c0(e, error.addr()));
        let block = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d280,
            crate::cell_refs::havok_members::havok_allocate(e, 8u32)
        ))
        .ptr::<()>();
        let factory = if block.is_null() {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x0062_4de0, fn_00624de0(e, block))
        };
        typed_call!(FAMILY, 0x0062_63f0, fn_006263f0(e, factory.addr()));
        e.with_stack(0x104, |e, directory| {
            e.call(GET_CURRENT_DIRECTORY, &args![0x104u32, directory]);
            typed_call!(FAMILY, 0x0062_4d70, fn_00624d70(e, error, directory));
        });
        let mode_word = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(UPDATE_MODE_HOLDER))
        );
        let mode = e.mem.u32(mode_word);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_61d0,
            crate::havok::world_shapes::bhk_world_set_update_mode(e, crate::word_as(mode))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00624d70
pub fn fn_00624d70(e: &mut Engine, this: Ptr<HavokError>, path: Ptr) {
    let mut found = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(path), crate::word_as(TES4_UPPER))
    ))
    .addr();
    if found == 0 {
        found = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7750,
            crate::crt::unplaced_b_g5::strstr(e, crate::word_as(path), crate::word_as(TES4_LOWER))
        ))
        .addr();
    }
    if found != 0 {
        let length = found.wrapping_sub(path.addr());
        let root = this.byte_add(HavokError::pRootDir.off);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_dd50,
            crate::dispatch::forward::bipedanim_forward_to_member_strncpy_s(
                e,
                crate::word_as(root),
                crate::word_as(path),
                crate::word_as(length)
            )
        );
        e.mem
            .set_u8(this.addr().wrapping_add(length).wrapping_add(0x20), 0);
    }
}

// Typed from 00624de0
pub fn fn_00624de0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0062_4e00, fn_00624e00(e, this));
    e.mem.set_u32(this.addr(), VTABLE_FACTORY);
    this
}

// Typed from 00624e00
pub fn fn_00624e00(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8ef0,
        crate::cell_refs::tesland::fn_00538ef0(e, crate::word_as(this))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(8))
    );
    e.mem.set_u32(this.addr(), VTABLE_FILE_SYSTEM);
    this
}

// Typed from 00624e70
pub fn fn_00624e70(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    1
}

// Typed from 00624e90
pub fn havok_streambuf_factory_open_reader(e: &mut Engine, _this: Ptr, name: u32) -> Ptr {
    let block = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d280,
        crate::cell_refs::havok_members::havok_allocate(e, 0x10u32)
    ))
    .ptr::<()>();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x0062_6000, fn_00626000(e, block, name))
    }
}

// Typed from 00624f10
pub fn havok_streambuf_factory_open_writer(e: &mut Engine, _this: Ptr, file_name: u32) -> Ptr {
    let block = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d280,
        crate::cell_refs::havok_members::havok_allocate(e, 0x10u32)
    ))
    .ptr::<()>();
    if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x0062_61a0,
            havok_file_streambuf_writer_havok_file_streambuf_writer(e, block, file_name)
        )
    }
}

// Typed from 00624f90
/// `HavokError::HavokError` (engine map): the `hkError` base, the `HavokError` vtable, the
/// empty report array and id map, then 41 ids switched off (`setEnabled(id, false)`; the id
/// `0xad67fa3a` twice), the reports of eleven lines of the visual debugger's file disabled, and an
/// empty root directory. Returns `this`.
pub fn havok_error_havok_error(e: &mut Engine, this: Ptr<HavokError>) -> Ptr<HavokError> {
    typed_call!(FAMILY, 0x0062_5f10, fn_00625f10(e, this.cast()));
    e.mem.set_u32(this.addr(), VTABLE_ERROR);
    typed_call!(
        crate::env::FAMILY,
        0x0062_99a0,
        crate::env::loadedareabound::fn_006299a0(e, crate::word_as(this.byte_add(0x08)))
    );
    typed_call!(
        FAMILY,
        0x0062_6450,
        fn_00626450(e, this.byte_add(HavokError::m_disabledAssertIds.off))
    );
    for id in INITIALLY_DISABLED_IDS {
        let disabled = hk_bool_word(e, false);
        typed_call!(
            FAMILY,
            0x0062_55d0,
            havok_error_set_enabled(e, this, id, disabled)
        );
    }
    for line in INITIALLY_DISABLED_LINES {
        typed_call!(
            FAMILY,
            0x0062_5e70,
            havok_error_disable_report(e, this, Ptr::new(VISUAL_DEBUGGER_FILE), line)
        );
    }
    e.set(this, HavokError::pRootDir, 0);
    this
}

// Typed from 006255d0
pub fn havok_error_set_enabled(e: &mut Engine, this: Ptr<HavokError>, id: u32, enabled: u32) {
    let map = this.byte_add(HavokError::m_disabledAssertIds.off);
    let on = e.with_stack(4, |e, temp| {
        e.mem.set_u32(temp.addr(), enabled);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_09f0,
            crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(temp))
        )
    });
    if on {
        typed_call!(FAMILY, 0x0062_64b0, fn_006264b0(e, map, id));
    } else {
        typed_call!(FAMILY, 0x0062_6470, fn_00626470(e, map, id, 1));
    }
}

// Typed from 00625610
pub fn havok_error_is_enabled(e: &mut Engine, this: Ptr<HavokError>, result: Ptr, id: u32) -> Ptr {
    let map = this.byte_add(HavokError::m_disabledAssertIds.off);
    let value = typed_call!(FAMILY, 0x0062_6490, fn_00626490(e, map, id, 0));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(
            e,
            crate::word_as(result),
            crate::word_as((value == 0) as u32)
        )
    );
    result
}

// Typed from 00625650
/// `HavokError::enableAll` (engine map): clears the disabled-id map.
pub fn havok_error_enable_all(e: &mut Engine, this: Ptr<HavokError>) {
    typed_call!(
        FAMILY,
        0x0062_64d0,
        fn_006264d0(e, this.byte_add(HavokError::m_disabledAssertIds.off))
    );
}

// Typed from 00625670
pub fn havok_error_message(
    e: &mut Engine,
    this: Ptr<HavokError>,
    severity: u32,
    id: u32,
    text: u32,
    file: u32,
    line: u32,
) -> bool {
    if id == u32::MAX {
        if !typed_call!(
            FAMILY,
            0x0062_5c50,
            havok_error_is_report_enabled(e, this, Ptr::new(file), line)
        ) {
            return false;
        }
    } else {
        let enabled = e.with_stack(4, |e, result| {
            let hk_bool = e.vcall(this.addr(), 0x14, &args![result, id]).ptr::<()>();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_09f0,
                crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(hk_bool))
            )
        });
        if !enabled {
            return false;
        }
    }
    let (slot, label) = match severity {
        0 => (0x38, LABEL_REPORT),
        1 => (0x34, LABEL_WARNING),
        2 | 3 => (0x2c, LABEL_ASSERT),
        _ => (0x30, LABEL_ERROR),
    };
    e.vcall(this.addr(), slot, &args![label, id, text, file, line]);
    true
}

// Typed from 00625790
/// `HavokError::assertMessage` (engine map): builds `label` (or nothing) plus `" : "` and
/// `text` in a 1024-byte buffer; when a root directory is set, shows the file as the root
/// directory plus the part of `file` from `TES4` (or `tes4`) on, or, for a name starting `..`,
/// plus the Havok include path string and the name from its third character; shows the plain file
/// otherwise. Asks the assert handler (slot +0xC, given the file, line and text) what to do,
/// and when it answers 5 calls `setEnabled(id, false)` (slot +0x10).
pub fn havok_error_assert_message(
    e: &mut Engine,
    this: Ptr<HavokError>,
    label: u32,
    id: u32,
    text: u32,
    file: u32,
    line: u32,
) {
    // The exe's frame (`SUB ESP,0x520` under `EBP`): the message at +0x118 (`EBP-0x408`) and
    // the path at +0x10 (`EBP-0x510`).
    e.with_stack(0x520, |e, frame| {
        let buffer = frame.addr() + 0x118;
        let path = frame.addr() + 0x10;
        if label == 0 {
            e.mem.set_u8(buffer, 0);
        } else {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(buffer),
                    0x400u32,
                    crate::word_as(label)
                )
            );
        }
        if text != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(buffer),
                    0x400u32,
                    crate::word_as(TEXT_SEPARATOR)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(buffer),
                    0x400u32,
                    crate::word_as(text)
                )
            );
        }
        let root = this.byte_add(HavokError::pRootDir.off);
        let mut shown = 0;
        if e.get(this, HavokError::pRootDir) != 0 {
            let mut found = (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7750,
                crate::crt::unplaced_b_g5::strstr(
                    e,
                    crate::word_as(file),
                    crate::word_as(TES4_UPPER)
                )
            ))
            .addr();
            if found == 0 {
                found = (engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_7750,
                    crate::crt::unplaced_b_g5::strstr(
                        e,
                        crate::word_as(file),
                        crate::word_as(TES4_LOWER)
                    )
                ))
                .addr();
            }
            if found != 0 {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(root)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(found)
                    )
                );
                shown = path;
            } else if e.mem.u8(file) == b'.' && e.mem.u8(file + 1) == b'.' {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(root)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(HAVOK_INCLUDE_PATH)
                    )
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        0x104u32,
                        crate::word_as(file + 3)
                    )
                );
                shown = path;
            }
        }
        if shown == 0 {
            shown = file;
        }
        let handler = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bd00,
            crate::cell_refs::fields::modelloader_read_message_sink_2(e)
        );
        let answer = e.vcall(handler, 0xc, &args![shown, line, buffer]).i32();
        if answer == 5 {
            let disabled = hk_bool_word(e, false);
            e.vcall(this.addr(), 0x10, &args![id, disabled]);
        }
    });
}

// Typed from 006259b0
pub fn havok_error_error_message(
    e: &mut Engine,
    _this: Ptr<HavokError>,
    label: u32,
    _unused_2: u32,
    text: u32,
    file: u32,
    line: u32,
) {
    typed_call!(FAMILY, 0x0062_59f0, fn_006259f0(e));
    e.call(LOG_PRINT, &args![0u32, LOG_FORMAT, file, line, label, text]);
}

// Typed from 006259f0
pub fn fn_006259f0(e: &mut Engine) -> u32 {
    e.global::<u32>(MESSAGE_HANDLER)
}

// Typed from 00625a00
pub fn havok_error_warning_message(
    e: &mut Engine,
    _this: Ptr<HavokError>,
    label: u32,
    _unused_2: u32,
    text: u32,
    file: u32,
    line: u32,
) {
    typed_call!(FAMILY, 0x0062_59f0, fn_006259f0(e));
    e.call(LOG_PRINT, &args![1u32, LOG_FORMAT, file, line, label, text]);
}

// Typed from 00625a40
pub fn havok_error_program_flow_message(
    e: &mut Engine,
    _this: Ptr<HavokError>,
    label: u32,
    _unused_2: u32,
    text: u32,
    file: u32,
    line: u32,
) {
    typed_call!(FAMILY, 0x0062_59f0, fn_006259f0(e));
    e.call(LOG_PRINT, &args![2u32, LOG_FORMAT, file, line, label, text]);
}

// Typed from 00625a80
/// `HavokError::showString` (engine map): prints the string at report level 4.
pub fn havok_error_show_string(e: &mut Engine, _this: Ptr<HavokError>, text: u32) {
    typed_call!(FAMILY, 0x0062_59f0, fn_006259f0(e));
    e.call(LOG_PRINT, &args![4u32, text]);
}

// Typed from 00625aa0
pub fn havok_error_hk_get_file_base_name(e: &mut Engine, _this: Ptr<HavokError>, path: u32) -> u32 {
    let mut path = path;
    for index in 0..2u32 {
        let separator = e.mem.i8(PATH_SEPARATORS + index) as i32;
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x00cb_1150,
            crate::dispatch::forward::hk_string_str_rchr(
                e,
                crate::word_as(path),
                crate::word_as(separator)
            )
        );
        path = if found == 0 { 0 } else { found + 1 };
    }
    path
}

// Typed from 00625b10
pub fn havok_error_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HavokError>,
    flags: u32,
) -> Ptr<HavokError> {
    typed_call!(FAMILY, 0x0062_5b40, fn_00625b40(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00625b40
pub fn fn_00625b40(e: &mut Engine, this: Ptr<HavokError>) {
    e.mem.set_u32(this.addr(), VTABLE_ERROR);
    let reports = this.byte_add(HavokError::m_disabledReports.off);
    typed_call!(FAMILY, 0x0062_5bf0, fn_00625bf0(e, this.cast(), reports));
    typed_call!(
        FAMILY,
        0x0062_5bd0,
        fn_00625bd0(e, this.byte_add(HavokError::m_disabledAssertIds.off))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_c530,
        crate::cell_refs::lifecycle::tesobjectrefr_invoke_in_order(e, crate::word_as(reports))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d6c0,
        crate::dispatch::forward::tesobjectrefr_forward(e, crate::word_as(this))
    );
}

// Typed from 00625bd0
/// Destroys the `hkPointerMap` at `this` (its destructor body, `006264f0`).
pub fn fn_00625bd0(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0062_64f0, fn_006264f0(e, this));
}

// Typed from 00625bf0
pub fn fn_00625bf0(e: &mut Engine, _this: Ptr, array: Ptr) {
    let mut index = 0i32;
    while index
        < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, array))
            .into_ret()
            .i32()
    {
        let element = Ptr::<HkFileLine>::new(typed_call!(
            crate::havok::FAMILY,
            0x0062_6660,
            crate::havok::report_entries::element(e, crate::word_as(array), index as u32)
        ));
        let file = e.get(element, HkFileLine::m_file);
        typed_call!(FAMILY, 0x0062_6760, fn_00626760(e, file));
        index += 1;
    }
}

// Typed from 00625c50
pub fn havok_error_is_report_enabled(
    e: &mut Engine,
    this: Ptr<HavokError>,
    file: Ptr,
    line: u32,
) -> bool {
    let reports = this.byte_add(HavokError::m_disabledReports.off);
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, reports)) == 0 {
        return true;
    }
    e.with_stack(0xa0, |e, locals| {
        let name = locals.addr();
        base_name_with_extension(e, file, name, name + 0x80);
        let mut index = 0i32;
        while index
            < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, reports))
                .into_ret()
                .i32()
        {
            let element = Ptr::<HkFileLine>::new(typed_call!(
                crate::havok::FAMILY,
                0x0062_6660,
                crate::havok::report_entries::element(e, crate::word_as(reports), index as u32)
            ));
            let report_file = e.get(element, HkFileLine::m_file);
            let report_line = e.get(element, HkFileLine::m_line);
            let same_file = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fe0, crate::havok::streams_and_strings::hkstring_sdk::hk_string_str_casecmp(e,crate::word_as(name),crate::word_as(report_file)); registers name, report_file).i32() == 0;
            if same_file && line == report_line as u32 {
                return false;
            }
            index += 1;
        }
        true
    })
}

// Typed from 00625d60
pub fn havok_error_enable_report(e: &mut Engine, this: Ptr<HavokError>, file: Ptr, line: u32) {
    let reports = this.byte_add(HavokError::m_disabledReports.off);
    e.with_stack(0xa0, |e, locals| {
        let name = locals.addr();
        base_name_with_extension(e, file, name, name + 0x80);
        let mut index = 0i32;
        while index
            < typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, reports))
                .into_ret()
                .i32()
        {
            let element = Ptr::<HkFileLine>::new(typed_call!(
                crate::havok::FAMILY,
                0x0062_6660,
                crate::havok::report_entries::element(e, crate::word_as(reports), index as u32)
            ));
            let report_file = e.get(element, HkFileLine::m_file);
            let report_line = e.get(element, HkFileLine::m_line);
            let same_file = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_0fe0, crate::havok::streams_and_strings::hkstring_sdk::hk_string_str_casecmp(e,crate::word_as(name),crate::word_as(report_file)); registers name, report_file).i32() == 0;
            if same_file && line == report_line as u32 {
                typed_call!(FAMILY, 0x0062_6760, fn_00626760(e, report_file));
                typed_call!(FAMILY, 0x0062_6680, fn_00626680(e, reports, index as u32));
                return;
            }
            index += 1;
        }
    });
}

// Typed from 00625e70
pub fn havok_error_disable_report(e: &mut Engine, this: Ptr<HavokError>, file: Ptr, line: u32) {
    let reports = this.byte_add(HavokError::m_disabledReports.off);
    e.with_stack(0xa0 + 8, |e, locals| {
        let name = locals.addr();
        base_name_with_extension(e, file, name, name + 0x80);
        let copy = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1410,
            crate::havok::entity_simulation::hk_string_str_dup(e, crate::word_as(name))
        );
        let entry = locals.byte_add(0xa0).cast::<HkFileLine>();
        e.set(entry, HkFileLine::m_file, copy);
        e.set(entry, HkFileLine::m_line, line as i32);
        typed_call!(FAMILY, 0x0062_6420, fn_00626420(e, reports, entry.addr()));
    });
}

// Typed from 00625f10
pub fn fn_00625f10(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8ef0,
        crate::cell_refs::tesland::fn_00538ef0(e, crate::word_as(this))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(8))
    );
    e.mem.set_u32(this.addr(), VTABLE_ERROR_BASE);
    this
}

// Typed from 00625f80
pub fn fn_00625f80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d6c0,
        crate::dispatch::forward::tesobjectrefr_forward(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00625fb0
/// Shuts the Havok world system down (`bhkWorld::Shutdown`, `00c66670`).
pub fn fn_00625fb0(e: &mut Engine) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6670,
        crate::havok::world_shapes::bhk_world_shutdown(e)
    );
}

// Typed from 00625fc0
pub fn fn_00625fc0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8ef0,
        crate::cell_refs::tesland::fn_00538ef0(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_STREAM_READER_BASE);
    this
}

// Typed from 00625fe0
pub fn fn_00625fe0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8ef0,
        crate::cell_refs::tesland::fn_00538ef0(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_STREAM_WRITER_BASE);
    this
}

// Typed from 00626000
pub fn fn_00626000(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_5fc0, fn_00625fc0(e, this));
    e.mem.set_u32(this.addr(), VTABLE_FILE_READER);
    e.set(
        this.cast::<HavokFileStreambufReader>(),
        HavokFileStreambufReader::bOwned,
        1,
    );
    this
}

// Typed from 00626030
pub fn havok_file_streambuf_reader_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
    flags: u32,
) -> Ptr<HavokFileStreambufReader> {
    typed_call!(FAMILY, 0x0062_6060, fn_00626060(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00626060
/// Destructor body of `HavokFileStreambufReader`: restores the vtable, deletes the file through
/// its deleting destructor (slot 0, argument 1) when it is set and owned, then the
/// reference-counted base. The compiler's second null test of the file is folded into the
/// first.
pub fn fn_00626060(e: &mut Engine, this: Ptr<HavokFileStreambufReader>) {
    e.mem.set_u32(this.addr(), VTABLE_FILE_READER);
    let file = e.get(this, HavokFileStreambufReader::pFile);
    if file != 0 && e.get(this, HavokFileStreambufReader::bOwned) != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d6c0,
        crate::dispatch::forward::tesobjectrefr_forward(e, crate::word_as(this))
    );
}

// Typed from 00626100
pub fn havok_file_streambuf_reader_read(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
    buffer: u32,
    size: u32,
) -> u32 {
    let file = e.get(this, HavokFileStreambufReader::pFile);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2d80,
        crate::forms::file_records::tesdatahandler_update_frame_bytes(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    )
}

// Typed from 00626120
pub fn havok_file_streambuf_reader_sys_get_file_size(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
) -> u32 {
    let file = e.get(this, HavokFileStreambufReader::pFile);
    if file == 0 {
        u32::MAX
    } else {
        e.vcall(file, 0x28, &args![]).u32()
    }
}

// Typed from 00626160
pub fn havok_file_streambuf_reader_is_ok(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
    result: Ptr,
) -> Ptr {
    let file = e.get(this, HavokFileStreambufReader::pFile);
    let ok = if file == 0 {
        0
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x0089_05f0,
            crate::ai::actor_p2_trap::byte_at_2c(e, crate::word_as(file))
        )
    };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(
            e,
            crate::word_as(result),
            crate::word_as(ok as u32)
        )
    );
    result
}

// Typed from 006261a0
pub fn havok_file_streambuf_writer_havok_file_streambuf_writer(
    e: &mut Engine,
    this: Ptr,
    file_name: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0062_5fe0, fn_00625fe0(e, this));
    e.mem.set_u32(this.addr(), VTABLE_FILE_WRITER);
    let writer = this.cast::<HavokFileStreambufWriter>();
    e.set(writer, HavokFileStreambufWriter::bOwned, 1);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x158u32)
    )
    .addr();
    let file = if block == 0 {
        0
    } else {
        typed_call!(
            crate::archives::FAMILY,
            0x00b0_0260,
            crate::archives::files::construct(
                e,
                crate::word_as(block),
                crate::word_as(file_name),
                1u32,
                0x4000u32,
                0u8
            )
        )
        .addr()
    };
    e.set(writer, HavokFileStreambufWriter::pFile, file);
    this
}

// Typed from 00626250
pub fn havok_file_streambuf_writer_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufWriter>,
    flags: u32,
) -> Ptr<HavokFileStreambufWriter> {
    typed_call!(FAMILY, 0x0062_6280, fn_00626280(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_8eb0,
            crate::cell_refs::tesland::fn_00538eb0(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00626280
/// Destructor body of `HavokFileStreambufWriter`: like the reader's, with the writer's vtable.
pub fn fn_00626280(e: &mut Engine, this: Ptr<HavokFileStreambufWriter>) {
    e.mem.set_u32(this.addr(), VTABLE_FILE_WRITER);
    let file = e.get(this, HavokFileStreambufWriter::pFile);
    if file != 0 && e.get(this, HavokFileStreambufWriter::bOwned) != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0056_d6c0,
        crate::dispatch::forward::tesobjectrefr_forward(e, crate::word_as(this))
    );
}

// Typed from 00626320
pub fn havok_file_streambuf_writer_write(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufWriter>,
    buffer: u32,
    size: u32,
) -> u32 {
    let file = e.get(this, HavokFileStreambufWriter::pFile);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3180,
        crate::forms::file_records::bs_file_update_bsfile_write(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    )
}

// Typed from 00626340
pub fn havok_file_streambuf_reader_seek(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
    offset: u32,
    origin: u32,
) -> u32 {
    let file = e.get(this, HavokFileStreambufReader::pFile);
    if file == 0 {
        return 1;
    }
    e.vcall(file, 0x14, &args![offset, origin]);
    0
}

// Typed from 00626390
pub fn havok_file_streambuf_reader_tell(
    e: &mut Engine,
    this: Ptr<HavokFileStreambufReader>,
) -> u32 {
    let file = e.get(this, HavokFileStreambufReader::pFile);
    if file == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0047_20a0,
            crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
        )
    }
}

// Typed from 006263c0
pub fn fn_006263c0(e: &mut Engine, error: u32) {
    let old = e.global::<u32>(ERROR_SINGLETON);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.set_global(ERROR_SINGLETON, error);
}

// Typed from 006263f0
pub fn fn_006263f0(e: &mut Engine, factory: u32) {
    let old = e.global::<u32>(FACTORY_SINGLETON);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.set_global(FACTORY_SINGLETON, factory);
}

// Typed from 00626420
pub fn fn_00626420(e: &mut Engine, this: Ptr, value: u32) {
    let allocator = e.with_stack(4, |e, temp| {
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(temp),
                crate::word_as(this)
            )
        )
    });
    typed_call!(
        crate::havok::FAMILY,
        0x0062_66f0,
        crate::havok::report_entries::append(e, this, allocator, value)
    );
}

// Typed from 00626450
pub fn fn_00626450(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_6560,
        crate::havok::report_entries::construct_map(e, this, 0u32)
    );
    this
}

// Typed from 00626470
pub fn fn_00626470(e: &mut Engine, this: Ptr, key: u32, value: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_65c0,
        crate::havok::report_entries::insert(e, this, key, value)
    );
}

// Typed from 00626490
pub fn fn_00626490(e: &mut Engine, this: Ptr, key: u32, default: u32) -> u32 {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1930, crate::havok::matrix_and_memory_ops::hkmap_group::hk_map_base_u32_get_with_default(e,crate::word_as(this),crate::word_as(key),crate::word_as(default)); registers this, key, default)
        .u32()
}

// Typed from 006264d0
/// `hkPointerMap::clear` (by its use): the map's clear (`00cb1a60`).
pub fn fn_006264d0(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_1a60, crate::havok::matrix_and_memory_ops::hkmap_group::clear_empties_the_slots_and_keeps_the_ownership_flag(e,crate::word_as(this)));
}

// Typed from 006264f0
pub fn fn_006264f0(e: &mut Engine, this: Ptr) {
    let allocator = e.with_stack(4, |e, temp| {
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4840,
            crate::forms::lifecycle::query_thread_memory_router(
                e,
                crate::word_as(temp),
                crate::word_as(this)
            )
        )
    });
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_1a90,
        crate::havok::operations::hk_map_base_u32_clear_and_deallocate(
            e,
            crate::word_as(this),
            crate::word_as(allocator)
        )
    );
    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

// Typed from 00626680
pub fn fn_00626680(e: &mut Engine, this: Ptr, index: u32) {
    let data = e.mem.u32(this.addr());
    const ELEMENT_BYTES: u32 = 8;
    let element = data.wrapping_add(index.wrapping_mul(ELEMENT_BYTES));
    typed_call!(crate::havok::FAMILY, 0x0062_6790, crate::havok::bodies::empty_loop(e, element, 1); words element, 1u32; unused 0u32);
    let size = e.mem.u32(this.addr() + 4).wrapping_sub(1);
    e.mem.set_u32(this.addr() + 4, size);
    if size != index {
        let data = e.mem.u32(this.addr());
        typed_call!(
            crate::havok::FAMILY,
            0x0062_67c0,
            crate::havok::report_entries::copy_entry(
                e,
                data.wrapping_add(index.wrapping_mul(8)),
                data.wrapping_add(size.wrapping_mul(8))
            )
        );
    }
}

// Typed from 00626760
pub fn fn_00626760(e: &mut Engine, pointer: u32) {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = typed_call!(
        facegen::FAMILY,
        0x0044_edb0,
        facegen::keyframe::word_at_10(e, Ptr::new(router))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_56c0,
        crate::havok::world_shapes::hk_memory_router_easy_free(
            e,
            crate::word_as(allocator),
            crate::word_as(pointer)
        )
    );
}

// Typed from 006264b0
/// Unnamed in the engine map (only caller `006255f0`): forwards `this` and one integer to
/// `00cb1fb0` (the Havok SDK map in the engine map), which compares `00cb18f0(count)` with
/// the field at `this+8` and returns `EAX` = 1 when it is larger, else calls `00cb19b0` and
/// returns `EAX` = 0 (`MOV EAX,1` / `XOR EAX,EAX`, a full-register result). The wrapper returns
/// it unchanged.
pub fn fn_006264b0(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_1fb0,
        crate::havok::operations::hkmap_query_m_hash_mod(
            e,
            crate::word_as(this),
            crate::word_as(count)
        )
    )
}

/// This file's functions, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0062_4bf0, init_havok_system()),
        entry!(0x0062_4d70, fn_00624d70(Ptr<HavokError>, Ptr)),
        entry!(0x0062_4de0, fn_00624de0(Ptr) -> Ptr),
        entry!(0x0062_4e00, fn_00624e00(Ptr) -> Ptr),
        entry!(0x0062_4e70, fn_00624e70(Ptr, u32, u32) -> u32),
        entry!(0x0062_4e90, havok_streambuf_factory_open_reader(Ptr, u32) -> Ptr),
        entry!(0x0062_4f10, havok_streambuf_factory_open_writer(Ptr, u32) -> Ptr),
        entry!(0x0062_4f90, havok_error_havok_error(Ptr<HavokError>) -> Ptr<HavokError>),
        entry!(0x0062_55d0, havok_error_set_enabled(Ptr<HavokError>, u32, u32)),
        entry!(0x0062_5610, havok_error_is_enabled(Ptr<HavokError>, Ptr, u32) -> Ptr),
        entry!(0x0062_5650, havok_error_enable_all(Ptr<HavokError>)),
        entry!(0x0062_5670, havok_error_message(Ptr<HavokError>, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0062_5790, havok_error_assert_message(Ptr<HavokError>, u32, u32, u32, u32, u32)),
        entry!(0x0062_59b0, havok_error_error_message(Ptr<HavokError>, u32, u32, u32, u32, u32)),
        entry!(0x0062_59f0, fn_006259f0() -> u32),
        entry!(0x0062_5a00, havok_error_warning_message(Ptr<HavokError>, u32, u32, u32, u32, u32)),
        entry!(0x0062_5a40, havok_error_program_flow_message(Ptr<HavokError>, u32, u32, u32, u32, u32)),
        entry!(0x0062_5a80, havok_error_show_string(Ptr<HavokError>, u32)),
        entry!(0x0062_5aa0, havok_error_hk_get_file_base_name(Ptr<HavokError>, u32) -> u32),
        entry!(0x0062_5b10, havok_error_scalar_deleting_destructor(Ptr<HavokError>, u32) -> Ptr<HavokError>),
        entry!(0x0062_5b40, fn_00625b40(Ptr<HavokError>)),
        entry!(0x0062_5bd0, fn_00625bd0(Ptr)),
        entry!(0x0062_5bf0, fn_00625bf0(Ptr, Ptr)),
        entry!(0x0062_5c50, havok_error_is_report_enabled(Ptr<HavokError>, Ptr, u32) -> bool),
        entry!(0x0062_5d60, havok_error_enable_report(Ptr<HavokError>, Ptr, u32)),
        entry!(0x0062_5e70, havok_error_disable_report(Ptr<HavokError>, Ptr, u32)),
        entry!(0x0062_5f10, fn_00625f10(Ptr) -> Ptr),
        entry!(0x0062_5f80, fn_00625f80(Ptr, u32) -> Ptr),
        entry!(0x0062_5fb0, fn_00625fb0()),
        entry!(0x0062_5fc0, fn_00625fc0(Ptr) -> Ptr),
        entry!(0x0062_5fe0, fn_00625fe0(Ptr) -> Ptr),
        entry!(0x0062_6000, fn_00626000(Ptr, u32) -> Ptr),
        entry!(0x0062_6030, havok_file_streambuf_reader_scalar_deleting_destructor(Ptr<HavokFileStreambufReader>, u32) -> Ptr<HavokFileStreambufReader>),
        entry!(0x0062_6060, fn_00626060(Ptr<HavokFileStreambufReader>)),
        entry!(0x0062_6100, havok_file_streambuf_reader_read(Ptr<HavokFileStreambufReader>, u32, u32) -> u32),
        entry!(0x0062_6120, havok_file_streambuf_reader_sys_get_file_size(Ptr<HavokFileStreambufReader>) -> u32),
        entry!(0x0062_6160, havok_file_streambuf_reader_is_ok(Ptr<HavokFileStreambufReader>, Ptr) -> Ptr),
        entry!(0x0062_61a0, havok_file_streambuf_writer_havok_file_streambuf_writer(Ptr, u32) -> Ptr),
        entry!(0x0062_6250, havok_file_streambuf_writer_scalar_deleting_destructor(Ptr<HavokFileStreambufWriter>, u32) -> Ptr<HavokFileStreambufWriter>),
        entry!(0x0062_6280, fn_00626280(Ptr<HavokFileStreambufWriter>)),
        entry!(0x0062_6320, havok_file_streambuf_writer_write(Ptr<HavokFileStreambufWriter>, u32, u32) -> u32),
        entry!(0x0062_6340, havok_file_streambuf_reader_seek(Ptr<HavokFileStreambufReader>, u32, u32) -> u32),
        entry!(0x0062_6390, havok_file_streambuf_reader_tell(Ptr<HavokFileStreambufReader>) -> u32),
        entry!(0x0062_63c0, fn_006263c0(u32)),
        entry!(0x0062_63f0, fn_006263f0(u32)),
        entry!(0x0062_6420, fn_00626420(Ptr, u32)),
        entry!(0x0062_6450, fn_00626450(Ptr) -> Ptr),
        entry!(0x0062_6470, fn_00626470(Ptr, u32, u32)),
        entry!(0x0062_6490, fn_00626490(Ptr, u32, u32) -> u32),
        entry!(0x0062_64d0, fn_006264d0(Ptr)),
        entry!(0x0062_64f0, fn_006264f0(Ptr)),
        entry!(0x0062_6680, fn_00626680(Ptr, u32)),
        entry!(0x0062_6760, fn_00626760(u32)),
        entry!(0x0062_64b0, fn_006264b0(Ptr, u32) -> u32),
    ]
}
