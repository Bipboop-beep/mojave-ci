//! `BGSSaveLoadManager`'s save and load operations (`fallout_misc/bgssaveloadmanager.rs`):
//! removing a save, closing and rotating its file, `SaveGame`, the load with its retry, quick
//! save and load, the queued saves, the name and version texts, the save folder's list, and the
//! Xbox copy of saves from the host.

use super::manager::copy_string;
use super::{manager, structs, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, Engine};

// ---- Globals -------------------------------------------------------------

/// `BGSSaveLoadManager` singleton pointer.
const MANAGER_INSTANCE: u32 = 0x011d_e134;
/// The `BGSSaveLoadGame` object pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// The player character pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// `Main` pointer.
const MAIN: u32 = 0x011d_ea0c;
/// The `TES` world object pointer.
const WORLD: u32 = 0x011d_ea10;
/// The interface manager pointer.
const INTERFACE_MANAGER: u32 = 0x011d_ea24;
/// The model loader pointer.
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `ExteriorCellLoader` pointer.
const EXTERIOR_CELL_LOADER: u32 = 0x011c_9618;
/// `FaderManager` pointer.
const FADER_MANAGER: u32 = 0x011d_8804;
/// The `VATS` object (its address, not a pointer to it).
const VATS: u32 = 0x011f_2250;
/// The `BSTimer` object (its address).
const TIMER: u32 = 0x011f_6394;
/// The `ProcessLists` object (its address).
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// A float game setting the post-load code uses as the fade time.
const FADE_SETTING: u32 = 0x011c_3e7c;
/// An integer game setting; `CloseSaveFile` uses its value as the `.bak` generations.
const BACKUP_COUNT_SETTING: u32 = 0x011d_e2c8;
/// Pointer to the I/O manager the save routines pause and resume.
const IO_MANAGER: u32 = 0x0120_2d98;
/// An object whose first byte `LoadGame` tests (zero makes the load quiet).
const QUIET_LOAD_SETTING: u32 = 0x011d_e248;
/// The retry message box's save name (260 bytes), device id and statistics flag.
const RETRY_NAME: u32 = 0x011d_e138;
const RETRY_DEVICE_ID: u32 = 0x011a_224c;
const RETRY_FLAG: u32 = 0x011d_e23c;

// ---- Settings and strings --------------------------------------------------

/// `Setting` value getter: `this == 0 ? 0 : *(this + 4)`.
const SETTING_VALUE: u32 = 0x0040_3df0;
/// A second copy of the same code.
const SETTING_VALUE_COPY: u32 = 0x004c_69f0;
const MESSAGE_SETTING_CANNOT_SAVE: u32 = 0x011d_2364;
const MESSAGE_SETTING_SAVING: u32 = 0x011d_4930;
const MESSAGE_SETTING_SAVE_FAILED: u32 = 0x011d_4f0c;
const MESSAGE_SETTING_QUICKSAVING: u32 = 0x011d_3600;
const MESSAGE_SETTING_QUICKLOADING: u32 = 0x011d_35ac;
const MESSAGE_SETTING_LOAD_FAILED: u32 = 0x011d_2100;
const MESSAGE_SETTING_BUTTON_YES: u32 = 0x011d_34f8;
const MESSAGE_SETTING_BUTTON_NO: u32 = 0x011d_3684;
const MESSAGE_SETTING_BUTTON_OK: u32 = 0x011d_38b8;
const MESSAGE_SETTING_CORRUPT_SAVE: u32 = 0x011d_3d0c;
const NAME_PREFIX_ALTERNATE: u32 = 0x011d_3ed4;
const NAME_PREFIX_GENERATED: u32 = 0x011d_4060;
const ICON_SAD: u32 = 0x0102_08a0;
const ICON_NEUTRAL: u32 = 0x0102_08e0;
/// The seconds a notice stays up.
const NOTICE_SECONDS: u32 = 0x0101_62c0;
const BACKUP_EXTENSION: u32 = 0x0107_facc;
const SAVE_EXTENSION: u32 = 0x0107_6e74;
const WILDCARD: u32 = 0x0101_ffbc;
const SPACE: u32 = 0x0102_0770;
const EMPTY_STRING: u32 = 0x0101_1584;
const QUICKSAVE_NAME: u32 = 0x0107_fad4;
const AUTOSAVE_NAME: u32 = 0x0107_fae0;
const SYSTEMSAVE_NAME: u32 = 0x0107_faec;
const NEWER_VERSION_MESSAGE: u32 = 0x0107_faf8;
const OUTDATED_VERSION_MESSAGE: u32 = 0x0107_fb78;
const VERSION_INFO_FORMAT: u32 = 0x0107_fbe0;
const LOCAL_TIME_FORMAT: u32 = 0x0107_fc10;
const SAVE_NAME_FORMAT: u32 = 0x0107_fc2c;
const FORBIDDEN_NAME_CHARACTERS: u32 = 0x0107_fc40;
const PLAY_TIME_FORMAT: u32 = 0x0107_fc54;
const PLAY_TIME_FORMAT_LONG: u32 = 0x0107_fc64;
const TWO_STRINGS_FORMAT: u32 = 0x0101_2058;
const EXE_VERSION: u32 = 0x0107_6e68;
/// The major save version this build writes and reads.
const SAVE_VERSION: i32 = 0x30;
/// The oldest major save version it can read.
const OLDEST_LOADABLE_VERSION: i32 = 0x2f;
/// The minor save version.
const SAVE_MINOR_VERSION: u32 = 0x1b;
/// The longest system save name.
const SYSTEM_NAME_LIMIT: u32 = 0x1b;
/// The size of a path buffer.
const PATH_SIZE: u32 = 0x104;

// ---- Functions of other units ---------------------------------------------

const FORMAT: u32 = 0x0040_6d00;
const STRING_COMPARE_IGNORE_CASE: u32 = 0x0040_4dc0;
const STRING_FIND_CHARACTER: u32 = 0x00ec_7690;
const DELETE_FILE: u32 = 0x00fd_f0d4;
const GET_USER_NAME: u32 = 0x00fd_f014;
const GET_LOCAL_TIME: u32 = 0x00fd_f0d8;
const FIND_FIRST_FILE: u32 = 0x00fd_f070;
const FIND_NEXT_FILE: u32 = 0x00fd_f068;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FILE_ENTRY_COMPARE: u32 = 0x0084_fbe0;
const LIST_COUNT: u32 = 0x005a_e380;
const SHOW_NOTICE: u32 = 0x0070_52f0;
const SHOW_MESSAGE_BOX: u32 = 0x0070_3e80;
const PLAYER_NAME: u32 = 0x0055_d520;
const COPY_DONE_CALLBACK: u32 = 0x0085_2740;
const DEBUG_PRINT: u32 = 0x0084_cbd0;
const COPY_GUARD_OBJECT: u32 = 0x011d_e308;
const SETTING_PLAYER_NAME: u32 = 0x011d_3954;
const SETTING_CELL_NAME: u32 = 0x011d_4f78;
const SETTING_LEVEL_LABEL: u32 = 0x011d_3b2c;
const COPY_FOLDER: u32 = 0x0107_fd90;
const COPY_SLASH: u32 = 0x0106_3cbc;
const COPY_PATH_FORMAT: u32 = 0x0101_996c;
const COPY_BUFFER_NAME: u32 = 0x0107_fca4;
const COPY_TITLE: u32 = 0x0107_fabc;
const COPY_LOCATION: u32 = 0x0104_47cc;
const COPY_DASH: u32 = 0x0103_45e0;
const COPY_TEXT_FORMAT: u32 = 0x0107_fc90;
const COPY_IMAGE: u32 = 0x0107_fc74;
const COPY_PROGRESS: u32 = 0x0107_fd60;
const COPY_READ_FAILED: u32 = 0x0107_fd08;
const COPY_OPEN_FAILED: u32 = 0x0107_fcb0;

// ---- Offsets ---------------------------------------------------------------

/// The size the directory walker object takes.
const DIRECTORY_SIZE: u32 = 0x258;
/// The size of a file object.
const FILE_OBJECT_SIZE: u32 = 0x20;
/// `BGSSaveLoadFileEntry`: file name at +0, device id at +0x34, size 0x7c.
const FILE_ENTRY_FILE_NAME: u32 = 0x00;
const FILE_ENTRY_DEVICE_ID: u32 = 0x34;
const FILE_ENTRY_SIZE: u32 = 0x7c;
/// `WIN32_FIND_DATAA`: size, `nFileSizeLow` +0x20, `cFileName` +0x2c.
const FIND_DATA_SIZE: u32 = 0x140;
const FIND_DATA_FILE_SIZE_LOW: u32 = 0x20;
const FIND_DATA_FILE_NAME: u32 = 0x2c;

// `BGSSaveLoadManager` fields (the translation's layout): pSaveGameList +0x00,
// iSaveGameCount +0x04, iCurrentSaveGameNumber +0x08, bSimulatedMode +0x0c,
// bAutosaveDisabledForDiskspace +0x0d, bhandledCorrupt +0x0e, cQueuedAutosave
// +0x0f, cQueuedForceSave +0x10, cQueuedSystemSave +0x11, pMostRecentSaveGame
// +0x14, iMostRecentSaveGameDeviceID +0x18, pSaveLoadFile +0x20,
// bStartMenuLoading +0x26, SystemSaveName (a BSString) +0x30.

// ---- Small helpers ---------------------------------------------------------

fn append_string(e: &mut Engine, destination: u32, size: u32, source: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d50,
        crate::crt::game_wrappers::strcat_s(
            e,
            crate::word_as(destination),
            crate::word_as(size),
            crate::word_as(source)
        )
    );
}

fn string_length(e: &mut Engine, text: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(text))
    )
}

/// Shows an on-screen notice: the text of `setting` (read with `getter`), the icon and the flag.
fn show_notice(e: &mut Engine, getter: u32, setting: u32, icon: u32, flag: u32) {
    let seconds: f32 = e.global(NOTICE_SECONDS);
    let text = e.call(getter, &args![setting]).u32();
    e.call(SHOW_NOTICE, &args![text, 0u32, icon, 0u32, seconds, flag]);
}

/// Opens a message box with `text` and a single button (the version errors).
fn show_error_box(e: &mut Engine, text: u32) {
    let ok = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(MESSAGE_SETTING_BUTTON_OK))
    );
    e.call(
        SHOW_MESSAGE_BOX,
        &args![text, 0u32, 0u32, 0u32, 0u32, 0x17u32, 0.0f32, 0.0f32, ok, 0u32],
    );
}

/// True while the fader (kinds 1 and 2) or the in-game loading menu stops a queued save.
fn queued_save_blocked(e: &mut Engine) -> bool {
    let faders = e.global::<u32>(FADER_MANAGER);
    if engine_core::typed_call!(crate::interface::FAMILY,0x0070_1450,crate::interface::faders::opaque(e,engine_core::Ptr::new(faders),1i32); registers faders, 1u32).bool() {
        return true;
    }
    let faders = e.global::<u32>(FADER_MANAGER);
    if engine_core::typed_call!(crate::interface::FAMILY,0x0070_1450,crate::interface::faders::opaque(e,engine_core::Ptr::new(faders),2i32); registers faders, 2u32).bool() {
        return true;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5ea0,
        crate::interface::interface_cpp_p2::interface_is_in_game_loading_menu_open(e)
    )
}

/// Hands the frame time (`00453850`, in ST0) to `Sky::Update`, on the object `008d8520` returns
/// for the world object.
fn update_sky_for_save(e: &mut Engine) {
    let seconds = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3850,
        crate::game_update::tes_helpers::scaled_frame_seconds(e)
    );
    let world = e.global::<u32>(WORLD);
    let owner = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, world));
    typed_call!(
        crate::sky::FAMILY,
        0x0063_ac70,
        crate::sky::frame::update(e, owner, seconds)
    );
}

// Typed from 008467e0
/// `BGSSaveLoadManager::RemoveSaveGame` (Xbox PDB): deletes the save file of a list entry and
/// takes the entry out of the manager's list. The body treats `entry` as the
/// `BGSSaveLoadFileEntry`: file name at +0, device id at +0x34.
pub fn bgssaveloadmanager_remove_save_game(e: &mut Engine, entry: Ptr) {
    let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
    let file_name = Ptr::new(e.mem.u32(entry.addr() + FILE_ENTRY_FILE_NAME));
    let device_id = e.mem.u32(entry.addr() + FILE_ENTRY_DEVICE_ID);
    typed_call!(
        FAMILY,
        0x0085_0360,
        fn_00850360(e, manager, file_name, device_id)
    );
    typed_call!(FAMILY, 0x0085_1620, fn_00851620(e, manager, entry));
}

// Typed from 00847dd0
pub fn fn_00847dd0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5c10,
        crate::save::savegame_buffer::destruct(e, crate::word_as(this))
    );
}

// Typed from 00850100
pub fn bgssaveloadmanager_close_save_file(e: &mut Engine, this: Ptr, file: Ptr, rotate: bool) {
    e.with_stack(5 * PATH_SIZE, |e, base| {
        let file_name = base.addr();
        let temp_name = file_name + PATH_SIZE;
        let final_name = temp_name + PATH_SIZE;
        let older = final_name + PATH_SIZE;
        let newer = older + PATH_SIZE;

        let path = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
        copy_string(e, file_name, PATH_SIZE, path);
        if !file.is_null() {
            typed_call!(FAMILY, 0x0085_0330, fn_00850330(e, file, 1));
        }
        if rotate {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0084_ff90,
                crate::main_unit::misc_018::fn_0084ff90(
                    e,
                    crate::word_as(this),
                    crate::word_as(file_name),
                    crate::word_as(temp_name),
                    crate::word_as(rotate)
                )
            );
            copy_string(e, final_name, PATH_SIZE, temp_name);
            let length = string_length(e, final_name);
            e.mem
                .set_u8(final_name.wrapping_add(length).wrapping_sub(4), 0);
            let counter = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(BACKUP_COUNT_SETTING))
            );
            let mut generation = e.mem.i32(counter).wrapping_sub(1);
            while generation >= 0 {
                copy_string(e, older, PATH_SIZE, final_name);
                for _ in 0..generation {
                    append_string(e, older, PATH_SIZE, BACKUP_EXTENSION);
                }
                copy_string(e, newer, PATH_SIZE, older);
                append_string(e, newer, PATH_SIZE, BACKUP_EXTENSION);
                if typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_bf05,
                    crate::crt::stdio::access(e, crate::word_as(older), 0u32)
                ) != -1
                {
                    if typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_bf05,
                        crate::crt::stdio::access(e, crate::word_as(newer), 0u32)
                    ) != -1
                    {
                        e.call(DELETE_FILE, &args![newer]);
                    }
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_862c,
                        crate::crt::stdio_b::rename(
                            e,
                            crate::word_as(older),
                            crate::word_as(newer)
                        )
                    );
                }
                generation -= 1;
            }
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_862c,
                crate::crt::stdio_b::rename(
                    e,
                    crate::word_as(temp_name),
                    crate::word_as(final_name)
                )
            );
            copy_string(e, temp_name, PATH_SIZE, final_name);
        }
    });
}

// Typed from 00850330
pub fn fn_00850330(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::save::FAMILY,
        0x0084_62c0,
        crate::save::save_file::fn_008462c0(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00850360
pub fn fn_00850360(e: &mut Engine, this: Ptr, name: Ptr, _unused_1: u32) {
    e.with_stack(PATH_SIZE, |e, path| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_ff90,
            crate::main_unit::misc_018::fn_0084ff90(
                e,
                crate::word_as(this),
                crate::word_as(name),
                crate::word_as(path),
                0u32
            )
        );
        // The seam at this call (`0x00850398`, ADR-0016): the script extender deletes the
        // save's co-save first (xNVSE's `DeleteGameHook`); words: the path.
        e.site(0x0085_0398, &[path.addr()]);
        e.call(DELETE_FILE, &args![path]);
    });
}

// Typed from 008503b0
/// The save must finish pending grid work before the manager tests the name.
pub fn bgssaveloadmanager_save_game(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    device_id: u32,
    dump_statistics: bool,
) -> bool {
    engine_core::hitch::one(engine_core::hitch::Count::Saves);
    engine_core::draw_thread::save_or_load(e, 0x0085_03b0);
    crate::cell_refs::tes::grid_steps_finish(e);
    let is_autosave = typed_call!(FAMILY, 0x0085_1a20, manager::fn_00851a20(e, this, name));
    let is_quicksave = typed_call!(FAMILY, 0x0085_1a60, manager::fn_00851a60(e, this, name));
    let is_system_save = typed_call!(FAMILY, 0x0085_1b00, manager::fn_00851b00(e, this, name));
    let quiet = is_autosave || e.mem.u8(this.addr() + 0x10) != 0 || is_system_save;

    if !typed_call!(FAMILY, 0x0085_0fe0, fn_00850fe0(e, this, is_autosave)) {
        if !quiet {
            show_notice(e, SETTING_VALUE, MESSAGE_SETTING_CANNOT_SAVE, ICON_SAD, 0);
        }
        return false;
    }

    if e.mem.u32(this.addr() + 0x08) == 0 {
        typed_call!(FAMILY, 0x0085_1330, fn_00851330(e, this));
        typed_call!(FAMILY, 0x0085_1540, fn_00851540(e, this));
    }

    e.with_stack(3 * PATH_SIZE + 0x40, |e, base| {
        let generated = base.addr();
        let name_copy = generated + PATH_SIZE + 0x10;
        let statistics = name_copy + PATH_SIZE + 0x10;

        let mut name = name;
        if name.is_null() {
            typed_call!(
                FAMILY,
                0x0085_17c0,
                bgssaveloadmanager_generate_save_file_name(
                    e,
                    this,
                    Ptr::new(generated),
                    false,
                    false
                )
            );
            name = Ptr::new(generated);
        }
        copy_string(e, name_copy, PATH_SIZE, name.addr());
        let game = e.global::<u32>(SAVE_LOAD_GAME);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_ab20,
            crate::dispatch::saveload::cleanup_expired_data(e, crate::word_as(game))
        );
        let history = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(game))
        );
        let history_size = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(history))
        );
        typed_call!(FAMILY, 0x0085_0ba0, fn_00850ba0(e, this));

        let open_file = e.mem.u32(this.addr() + 0x20);
        let file = if open_file != 0 {
            Ptr::new(open_file)
        } else {
            Ptr::new(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_0030,
                crate::dispatch::object_callbacks::query_make_path(
                    e,
                    crate::word_as(this),
                    crate::word_as(name),
                    crate::word_as(1u32),
                    crate::word_as(2u32),
                    crate::word_as(device_id)
                )
            ))
        };
        if file.is_null() {
            typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));
            return false;
        }

        if quiet {
            e.mem.set_u8(this.addr() + 0x0d, 0);
            show_notice(
                e,
                SETTING_VALUE_COPY,
                MESSAGE_SETTING_SAVING,
                ICON_NEUTRAL,
                1,
            );
        }
        typed_call!(FAMILY, 0x0085_0ea0, fn_00850ea0(e, this, file));
        typed_call!(
            crate::save::FAMILY,
            0x0084_7850,
            crate::save::game::bgssaveloadgame_save_game(
                e,
                crate::word_as(game),
                crate::word_as(file)
            )
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_21d0,
            crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_244(e, crate::word_as(game))
        ) {
            typed_call!(
                crate::save::FAMILY,
                0x0084_7d00,
                crate::save::misc_small::fn_00847d00(e, crate::word_as(game), 0u8)
            );
            show_notice(
                e,
                SETTING_VALUE_COPY,
                MESSAGE_SETTING_SAVE_FAILED,
                ICON_SAD,
                0,
            );
            typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));
            return false;
        }
        typed_call!(FAMILY, 0x0085_0bf0, manager::fn_00850bf0(e, this));

        let open_file = e.mem.u32(this.addr() + 0x20);
        if file.addr() != open_file {
            typed_call!(
                FAMILY,
                0x0085_0100,
                bgssaveloadmanager_close_save_file(e, this, file, true)
            );
        }
        if dump_statistics {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0084_ff90,
                crate::main_unit::misc_018::fn_0084ff90(
                    e,
                    crate::word_as(this),
                    crate::word_as(name),
                    crate::word_as(statistics),
                    0u32
                )
            );
            typed_call!(
                FAMILY,
                0x0085_3a30,
                structs::fn_00853a30(e, Ptr::new(statistics))
            );
        }
        let history = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(game))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0084_e250,
            crate::save::history::bgs_save_load_history_rewind(
                e,
                crate::word_as(history),
                crate::word_as(history_size)
            )
        );

        let open_file = e.mem.u32(this.addr() + 0x20);
        if file.addr() != open_file && e.mem.u32(this.addr()) != 0 {
            let number = e.mem.u32(this.addr() + 0x08);
            typed_call!(
                FAMILY,
                0x0085_1680,
                fn_00851680(e, this, Ptr::new(name_copy), device_id, number)
            );
        }
        if !is_quicksave && !is_autosave {
            let number = e.mem.u32(this.addr() + 0x08);
            e.mem.set_u32(this.addr() + 0x08, number.wrapping_add(1));
        }
        typed_call!(
            FAMILY,
            0x0085_1250,
            fn_00851250(e, this, Ptr::new(name_copy), device_id as i32)
        );
        true
    })
}

// Typed from 00850720
pub fn fn_00850720(e: &mut Engine) {
    let answer = typed_call!(
        crate::interface::FAMILY,
        0x0070_3fa0,
        crate::interface::interface_cpp::interface_get_message_menu_result(e)
    ) as i8;
    if answer == 1 {
        let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
        let device_id: u32 = e.global(RETRY_DEVICE_ID);
        let flag: u8 = e.global(RETRY_FLAG);
        typed_call!(
            FAMILY,
            0x0085_0760,
            fn_00850760(e, manager, Ptr::new(RETRY_NAME), device_id, flag, 1)
        );
    }
}

// Typed from 00850760
pub fn fn_00850760(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    device_id: u32,
    do_stats: u8,
    quiet_load: u8,
) -> bool {
    e.with_stack(2 * PATH_SIZE + 0x10, |e, base| {
        let name_copy = base.addr();
        let statistics = name_copy + PATH_SIZE + 0x10;
        let mut quiet_load = quiet_load;
        if !name.is_null() {
            copy_string(e, name_copy, PATH_SIZE, name.addr());
        }
        let open_file = e.mem.u32(this.addr() + 0x20);
        let file = if open_file != 0 {
            Ptr::new(open_file)
        } else {
            Ptr::new(engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_0030,
                crate::dispatch::object_callbacks::query_make_path(
                    e,
                    crate::word_as(this),
                    crate::word_as(name),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(device_id)
                )
            ))
        };
        let mut loaded = false;
        if !file.is_null() {
            let console_was_visible = typed_call!(
                crate::interface::FAMILY,
                0x0070_3d50,
                crate::interface::interface_cpp::interface_is_console_visible(e)
            );
            let setting = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(QUIET_LOAD_SETTING))
            );
            if e.mem.u8(setting) == 0 {
                quiet_load = 1;
            }
            if (typed_call!(
                crate::save::FAMILY,
                0x0084_63c0,
                crate::save::save_file::fn_008463c0(e, crate::word_as(file))
            ) != 0)
                && typed_call!(
                    FAMILY,
                    0x0085_0ed0,
                    bgssaveloadmanager_load_game_header(e, this, file)
                )
            {
                e.mem.set_u8(this.addr() + 0x26, 1);
                let game = e.global::<u32>(SAVE_LOAD_GAME);
                loaded = typed_call!(
                    crate::save::FAMILY,
                    0x0084_7df0,
                    crate::save::game::bgssaveloadgame_load_game(
                        e,
                        crate::word_as(game),
                        crate::word_as(file),
                        crate::word_as(quiet_load)
                    )
                );
                e.mem.set_u8(this.addr() + 0x26, 0);
                if loaded {
                    typed_call!(FAMILY, 0x0085_0d60, fn_00850d60(e, this));
                } else {
                    copy_string(e, RETRY_NAME, PATH_SIZE, name.addr());
                    e.set_global(RETRY_DEVICE_ID, device_id);
                    e.set_global(RETRY_FLAG, do_stats);
                    let text = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(MESSAGE_SETTING_LOAD_FAILED)
                        )
                    );
                    let yes = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(MESSAGE_SETTING_BUTTON_YES)
                        )
                    );
                    let no = typed_call!(
                        crate::game_update::FAMILY,
                        0x0040_3df0,
                        crate::game_update::readers::setting_string(
                            e,
                            crate::word_as(MESSAGE_SETTING_BUTTON_NO)
                        )
                    );
                    e.call(
                        SHOW_MESSAGE_BOX,
                        &args![
                            text,
                            0u32,
                            0u32,
                            0x0085_0720u32,
                            1u32,
                            0x17u32,
                            0.0f32,
                            0.0f32,
                            yes,
                            no,
                            0u32
                        ],
                    );
                }
            }
            let open_file = e.mem.u32(this.addr() + 0x20);
            if file.addr() != open_file {
                typed_call!(
                    FAMILY,
                    0x0085_0100,
                    bgssaveloadmanager_close_save_file(e, this, file, false)
                );
            }
            if loaded && do_stats != 0 {
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0084_ff90,
                    crate::main_unit::misc_018::fn_0084ff90(
                        e,
                        crate::word_as(this),
                        crate::word_as(name),
                        crate::word_as(statistics),
                        0u32
                    )
                );
                typed_call!(
                    FAMILY,
                    0x0085_3a30,
                    structs::fn_00853a30(e, Ptr::new(statistics))
                );
            }
            if console_was_visible {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0070_3e10,
                    crate::interface::interface_cpp::interface_open_console(e)
                );
                let interface = e.global::<u32>(INTERFACE_MANAGER);
                let manager = typed_call!(
                    crate::game_update::FAMILY,
                    0x004b_7210,
                    crate::game_update::readers::platform_swap_word(e)
                );
                typed_call!(
                    crate::interface::FAMILY,
                    0x0071_4d70,
                    crate::interface::records::set_interface_manager_p_pick_ref(
                        e,
                        crate::word_as(manager),
                        crate::word_as(interface)
                    )
                );
            }
            if loaded {
                typed_call!(
                    FAMILY,
                    0x0085_1250,
                    fn_00851250(e, this, Ptr::new(name_copy), device_id as i32)
                );
            }
        }
        let main = e.global::<u32>(MAIN);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_7430,
            crate::main_unit::main_p2::main_kill_menu_bg_texture(e, crate::word_as(main))
        );
        loaded
    })
}

// Typed from 008509a0
/// Quick save: shows the "quick saving" notice and saves as `quicksave`.
pub fn fn_008509a0(e: &mut Engine, this: Ptr) {
    show_notice(
        e,
        SETTING_VALUE,
        MESSAGE_SETTING_QUICKSAVING,
        ICON_NEUTRAL,
        0,
    );
    typed_call!(
        FAMILY,
        0x0085_03b0,
        bgssaveloadmanager_save_game(e, this, Ptr::new(QUICKSAVE_NAME), u32::MAX, false)
    );
}

// Typed from 008509f0
pub fn fn_008509f0(e: &mut Engine, this: Ptr) -> bool {
    show_notice(
        e,
        SETTING_VALUE,
        MESSAGE_SETTING_QUICKLOADING,
        ICON_NEUTRAL,
        0,
    );
    typed_call!(
        FAMILY,
        0x0085_0760,
        fn_00850760(e, this, Ptr::new(QUICKSAVE_NAME), u32::MAX, 0, 1)
    )
}

// Typed from 00850a40
pub fn fn_00850a40(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x0f, 0);
    e.mem.set_u8(this.addr() + 0x0e, 0);
    update_sky_for_save(e);
    typed_call!(
        FAMILY,
        0x0085_03b0,
        bgssaveloadmanager_save_game(e, this, Ptr::new(AUTOSAVE_NAME), u32::MAX, false)
    );
}

// Typed from 00850a90
pub fn fn_00850a90(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x11, 0);
    e.mem.set_u8(this.addr() + 0x0e, 0);
    update_sky_for_save(e);
    e.with_stack(PATH_SIZE, |e, name| {
        typed_call!(FAMILY, 0x0085_0b40, fn_00850b40(e, name));
        let stored = this.addr() + 0x30;
        if typed_call!(
            crate::magic::FAMILY,
            0x0040_48e0,
            crate::magic::methods::effectitem_query_offset(e, crate::word_as(stored))
        ) == 0
        {
            engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(stored),
                    crate::word_as(name),
                    crate::word_as(0u32)
                )
            );
        }
        typed_call!(
            FAMILY,
            0x0085_03b0,
            bgssaveloadmanager_save_game(e, this, name, u32::MAX, false)
        );
    });
}

// Typed from 00850b40
pub fn fn_00850b40(e: &mut Engine, buffer: Ptr) {
    let player = e.global::<u32>(PLAYER);
    let player_name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_d520,
        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
    );
    e.call(
        FORMAT,
        &args![
            buffer,
            PATH_SIZE,
            TWO_STRINGS_FORMAT,
            SYSTEMSAVE_NAME,
            player_name
        ],
    );
    if string_length(e, buffer.addr()) > SYSTEM_NAME_LIMIT {
        e.mem.set_u8(buffer.addr() + SYSTEM_NAME_LIMIT, 0);
    }
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    typed_call!(
        FAMILY,
        0x0085_18d0,
        bgssaveloadmanager_scrub_file_name(e, Ptr::new(manager), buffer)
    );
}

// Typed from 00850ba0
pub fn fn_00850ba0(e: &mut Engine, _unused_this: Ptr) {
    let path_manager = typed_call!(
        crate::forms::FAMILY,
        0x0047_d0b0,
        crate::forms::actor_base_data::path_manager_instance(e)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bc70,
        crate::pathing::pause_control::pause(e, crate::word_as(path_manager))
    );
    let io_manager = e.global::<u32>(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e310,
        crate::io_tasks::fn_00c3e310(e, crate::word_as(io_manager))
    );
    loop {
        let path_manager = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        if typed_call!(
            crate::pathing::FAMILY,
            0x006e_bc90,
            crate::pathing::pause_control::is_paused(e, crate::word_as(path_manager))
        ) {
            break;
        }
        let path_manager = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bc50,
            crate::pathing::path_messages::update_manager(e, crate::word_as(path_manager))
        );
    }
}

// Typed from 00850c20
pub fn fn_00850c20(e: &mut Engine, _unused_this: Ptr) {
    let loader = e.global::<u32>(EXTERIOR_CELL_LOADER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0052_7fc0,
        crate::cell_refs::reference_lifecycle::exteriorcellloader_invoke_frame_bytes(
            e,
            crate::word_as(loader)
        )
    );
    let model_loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8420,
        crate::cell_refs::reference_queries::modelloader_invoke_task_manager_before_cancel(
            e,
            crate::word_as(model_loader)
        )
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005b_4940,
        crate::scripts::messages::reset_message_answer(e)
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e270,
        crate::forms::unplaced_a_005::creature_notes_misc::reset_tls_words(e)
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_9d60,
        crate::scripts::tesscript::fn_005a9d60(e)
    );
    // `BSAudio::KillAllOfType(-1, 0)`.
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_84e0,
        crate::audio::bsaudio::bs_audio_kill_all_of_type(
            e,
            crate::word_as(audio),
            crate::word_as(u32::MAX),
            0u32
        )
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    let multithreaded = typed_call!(
        crate::scripts::FAMILY,
        0x005b_b4d0,
        crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(audio))
    );
    // `BSAudio::SetMultiThreaded(0)`, ten flushes, then the old setting back.
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7230,
        crate::audio::bsaudio::bs_audio_set_multi_threaded(e, crate::word_as(audio), 0u8)
    );
    for _ in 0..10u32 {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_7740,
            crate::audio::bsaudio::fn_00ad7740(e, crate::word_as(audio), 0u8)
        );
    }
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_7230,
        crate::audio::bsaudio::bs_audio_set_multi_threaded(
            e,
            crate::word_as(audio),
            crate::word_as(multithreaded)
        )
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x0052_5430,
        crate::game_update::readers::word_8_set(e, crate::word_as(VATS))
    ) {
        // `VATS::QuitVATSPlayback(1, 0)` and `VATS::SetMode(0, 0)`.
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8950,
            crate::ai::vats::vats_quit_vats_playback(
                e,
                crate::word_as(VATS),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_6c30,
            crate::ai::vats::vats_set_mode(
                e,
                crate::word_as(VATS),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
    // `BSTimer::SetGlobalTimeMultiplier(1.0, true)`.
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4db0,
        crate::bs_core::bstimer::bs_timer_set_global_time_multiplier(
            e,
            crate::word_as(TIMER),
            crate::word_as(1.0f32),
            crate::word_as(1u32)
        )
    );
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        typed_call!(crate::ai::FAMILY, 0x0093_e770, crate::ai::operations::playercharacter_update_game_timer(e, crate::word_as(player), crate::word_as(2u32), true); words player, 2u32, 1u32);
    }
    let world = e.global::<u32>(WORLD);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7d70,
        crate::cell_refs::tes_p2::fn_00457d70(
            e,
            crate::word_as(world),
            1u8,
            engine_core::Ptr::new(0),
            0u8
        )
    );
    loop {
        let path_manager = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        if typed_call!(
            crate::pathing::FAMILY,
            0x006e_bcb0,
            crate::pathing::pause_control::is_running(e, crate::word_as(path_manager))
        ) {
            break;
        }
        let path_manager = typed_call!(
            crate::forms::FAMILY,
            0x0047_d0b0,
            crate::forms::actor_base_data::path_manager_instance(e)
        );
        engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006e_bc50,
            crate::pathing::path_messages::update_manager(e, crate::word_as(path_manager))
        );
        let obstacles = typed_call!(
            crate::pathing::FAMILY,
            0x006c_0720,
            crate::pathing::obstacle_manager::instance(e)
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x006c_3640,
            crate::pathing::obstacle_update::update(e, crate::word_as(obstacles))
        );
    }
    let path_manager = typed_call!(
        crate::forms::FAMILY,
        0x0047_d0b0,
        crate::forms::actor_base_data::path_manager_instance(e)
    );
    engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x006e_bcf0,
        crate::pathing::path_messages::cancel_manager(e, crate::word_as(path_manager))
    );
}

// Typed from 00850d60
pub fn fn_00850d60(e: &mut Engine, _unused_this: Ptr) {
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5880,
        crate::forms::component_queries::initialize_globals(e)
    );
    let main = e.global::<u32>(MAIN);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_f6a0,
        crate::main_unit::unit::main_update_non_render_safe_ai_tasks(e, crate::word_as(main))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_f670,
        crate::game_update::scripts::frame_scripts(e, crate::word_as(main))
    );
    let model_loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(crate::cell_refs::FAMILY, 0x0044_8620, crate::cell_refs::model_requests::remove_unused_models(e, Ptr::new(model_loader), 0); words model_loader, 0u32);
    let world = e.global::<u32>(WORLD);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_9a00,
        crate::cell_refs::tes_p2::fn_00459a00(e, crate::word_as(world))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(main))
    );
    let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
    typed_call!(
        crate::game_update::FAMILY,
        0x004b_a8d0,
        crate::game_update::grid_cell_array::fn_004ba8d0(e, crate::word_as(grid))
    );
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x009c_a410,
        crate::ai::vats::vats_clear_command_list(e, crate::word_as(VATS))
    );

    let player = e.global::<u32>(PLAYER);
    let world_space = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5d70,
        crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
            e,
            crate::word_as(player)
        )
    );
    if world_space != 0 {
        // Virtual slot 0x1f4 of the player (`Actor::GetLocationOnReference` in the player's
        // vtable) returns a position.
        let position = e.vcall(player, 0x1f4, &args![]).u32();
        let terrain = typed_call!(
            crate::game_update::FAMILY,
            0x0058_6170,
            crate::game_update::cell_frame::world_terrain_manager(e, crate::word_as(world_space))
        );
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_ca90,
            crate::distant_terrain::terrain_manager::update(
                e,
                crate::word_as(terrain),
                crate::word_as(position),
                0xfu32
            )
        );
    }
    let start_menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5920,
        crate::dispatch::operations::initialize_globals_3(e)
    );
    if start_menu != 0 {
        let start_menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007d_0bd0,
            crate::interface::fields::startmenu_write_u8_at_88(e, crate::word_as(start_menu), 1u8)
        );
        let start_menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5920,
            crate::dispatch::operations::initialize_globals_3(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x007d_0bb0,
            crate::interface::fields::startmenu_write_u8_at_87(e, crate::word_as(start_menu))
        );
    }
    let fade = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FADE_SETTING))
    );
    let fade_seconds = e.mem.f32(fade);
    let faders = e.global::<u32>(FADER_MANAGER);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_0960,
        crate::interface::faders::create(e, engine_core::Ptr::new(faders), 1, fade_seconds, true)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0078_cfc0,
        crate::interface::operations::loading_menu_suspend_background_thread(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7d70,
        crate::cell_refs::tes_p2::fn_00457d70(
            e,
            crate::word_as(world),
            0u8,
            engine_core::Ptr::new(0),
            0u8
        )
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_8740,
        crate::audio::bsaudio::fn_00ad8740(e, crate::word_as(audio))
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0083_0660,
        crate::audio::media::fn_00830660(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_7660,
        crate::ai::process_lists::rebuild_close_to_player(e, crate::word_as(PROCESS_LISTS))
    );
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::save::FAMILY,
        0x0084_cc40,
        crate::save::global_data::fn_0084cc40(e, crate::word_as(game), 0u8)
    );
    let obstacles = typed_call!(
        crate::pathing::FAMILY,
        0x006c_0720,
        crate::pathing::obstacle_manager::instance(e)
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_39c0,
        crate::pathing::obstacle_update::run_update_cycle(e, crate::word_as(obstacles))
    );
    let path_manager = typed_call!(
        crate::forms::FAMILY,
        0x0047_d0b0,
        crate::forms::actor_base_data::path_manager_instance(e)
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_bcd0,
        crate::pathing::pause_control::resume(e, crate::word_as(path_manager))
    );
}

// Typed from 00850ea0
pub fn fn_00850ea0(e: &mut Engine, _unused_this: Ptr, file: Ptr) {
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    typed_call!(
        crate::save::FAMILY,
        0x0084_7d00,
        crate::save::misc_small::fn_00847d00(e, crate::word_as(game), 1u8)
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_d4b0,
        crate::save::header::bgssaveloadheader_save_header(e, crate::word_as(file))
    );
}

// Typed from 00850ed0
pub fn bgssaveloadmanager_load_game_header(e: &mut Engine, _unused_this: Ptr, file: Ptr) -> bool {
    let version = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::save::FAMILY,
        0x0084_d8c0,
        crate::save::header::bgssaveloadheader_load_header(e, crate::word_as(file))
    ))
    .i32();
    if (OLDEST_LOADABLE_VERSION..=SAVE_VERSION).contains(&version) {
        return true;
    }
    if version <= 0 {
        let text = e
            .call(SETTING_VALUE_COPY, &args![MESSAGE_SETTING_CORRUPT_SAVE])
            .u32();
        show_error_box(e, text);
    } else {
        e.with_stack(PATH_SIZE, |e, message| {
            let format = if version < SAVE_VERSION {
                OUTDATED_VERSION_MESSAGE
            } else {
                NEWER_VERSION_MESSAGE
            };
            e.call(
                FORMAT,
                &args![message, PATH_SIZE, format, version, SAVE_VERSION],
            );
            show_error_box(e, message.addr());
        });
    }
    false
}

// Typed from 00850fe0
pub fn fn_00850fe0(e: &mut Engine, _unused_this: Ptr, is_autosave: bool) -> bool {
    let player = e.global::<u32>(PLAYER);
    if player != 0 {
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::dispatch::FAMILY,
            0x004f_8960,
            crate::dispatch::refs::word_108(e, crate::word_as(player))
        ))
        .i32()
            == 2
            || engine_core::abi::RetVal::into_ret(typed_call!(
                crate::dispatch::FAMILY,
                0x004f_8960,
                crate::dispatch::refs::word_108(e, crate::word_as(player))
            ))
            .i32()
                == 1
        {
            return false;
        }
        if engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_a740,
            crate::ai::process_tasks::playercharacter_address_of_b_ai_controlled_from_pos(
                e,
                crate::word_as(player)
            )
        ) {
            return false;
        }
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x0052_5430,
        crate::game_update::readers::word_8_set(e, crate::word_as(VATS))
    ) {
        return false;
    }
    if !is_autosave {
        let count = typed_call!(
            crate::interface::FAMILY,
            0x0070_2440,
            crate::interface::interface_cpp::fn_00702440(e)
        );
        for index in 0..count {
            let menu = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::interface::FAMILY,
                0x0070_2400,
                crate::interface::interface_cpp::fn_00702400(e, crate::word_as(index))
            ))
            .i32();
            if menu > 0x3e9 {
                if menu != 0x3f5 {
                    return false;
                }
            } else if menu == 0x3e9 {
                if typed_call!(FAMILY, 0x0085_10e0, manager::fn_008510e0(e)) > 0 {
                    return false;
                }
            } else if menu != 0 && menu != 3 {
                return false;
            }
        }
    }
    true
}

// Typed from 00851120
pub fn bgssaveloadmanager_get_version_info(
    e: &mut Engine,
    _unused_this: Ptr,
    buffer: Ptr,
    size: u32,
) {
    e.with_stack(2 * PATH_SIZE + 4 + 16, |e, base| {
        let user = base.addr();
        let time_text = user + PATH_SIZE;
        let name_size = time_text + PATH_SIZE;
        let system_time = name_size + 4;
        let empty = e.mem.u8(EMPTY_STRING);
        e.mem.set_u8(user, empty);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(user + 1), 0u32, 0x103u32)
        );
        e.mem.set_u8(time_text, empty);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(time_text + 1), 0u32, 0x103u32)
        );
        e.mem.set_u32(name_size, PATH_SIZE);
        e.call(GET_USER_NAME, &args![user, name_size]);
        e.call(GET_LOCAL_TIME, &args![system_time]);
        // SYSTEMTIME: wYear +0, wMonth +2, wDay +6, wHour +8, wMinute +10, wSecond +12.
        let year = e.mem.u16(system_time) as u32;
        let month = e.mem.u16(system_time + 2) as u32;
        let day = e.mem.u16(system_time + 6) as u32;
        let hour = e.mem.u16(system_time + 8) as u32;
        let minute = e.mem.u16(system_time + 10) as u32;
        let second = e.mem.u16(system_time + 12) as u32;
        e.call(
            FORMAT,
            &args![
                time_text,
                PATH_SIZE,
                LOCAL_TIME_FORMAT,
                month,
                day,
                year,
                hour,
                minute,
                second
            ],
        );
        e.call(
            FORMAT,
            &args![
                buffer,
                size,
                VERSION_INFO_FORMAT,
                user,
                time_text,
                EXE_VERSION,
                SAVE_VERSION,
                SAVE_MINOR_VERSION
            ],
        );
    });
}

// Typed from 00851250
pub fn fn_00851250(e: &mut Engine, this: Ptr, name: Ptr, device_id: i32) {
    if name.is_null() {
        return;
    }
    let current = e.mem.u32(this.addr() + 0x14);
    if current != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0040_8b20,
            crate::dispatch::forward::forward_strcmp(
                e,
                crate::word_as(current),
                crate::word_as(name)
            )
        ) == 0
    {
        return;
    }
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(current))
    );
    let size = string_length(e, name.addr()).wrapping_add(1);
    let copy = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    ))
    .ptr::<()>();
    e.mem.set_u32(this.addr() + 0x14, copy.addr());
    copy_string(e, copy.addr(), size, name.addr());
    e.mem.set_u32(this.addr() + 0x18, device_id as u32);
}

// Typed from 008512f0
pub fn bgssaveloadmanager_load_most_recent_save_game(e: &mut Engine, this: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x0085_1230, manager::fn_00851230(e, this)) {
        return false;
    }
    let name = Ptr::new(e.mem.u32(this.addr() + 0x14));
    let device_id = e.mem.i32(this.addr() + 0x18);
    typed_call!(
        FAMILY,
        0x0085_0760,
        fn_00850760(e, this, name, device_id as u32, 0, 1)
    )
}

// Typed from 00851330
pub fn fn_00851330(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr()) != 0 {
        typed_call!(FAMILY, 0x0085_1540, fn_00851540(e, this));
    }
    let node = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 8u32)
    )
    .addr();
    let list = if node != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(node))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(this.addr(), list);
    e.mem.set_u32(this.addr() + 0x08, 1);

    e.with_stack(PATH_SIZE + FIND_DATA_SIZE, |e, base| {
        let pattern = base.addr();
        let find_data = pattern + PATH_SIZE;
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_ff30,
            crate::dispatch::lifecycle::invoke_base_path(
                e,
                crate::word_as(this),
                crate::word_as(pattern)
            )
        );
        append_string(e, pattern, PATH_SIZE, WILDCARD);
        append_string(e, pattern, PATH_SIZE, SAVE_EXTENSION);
        let handle = e.call(FIND_FIRST_FILE, &args![pattern, find_data]).u32();
        if handle == u32::MAX {
            return;
        }
        loop {
            if e.mem.u32(find_data + FIND_DATA_FILE_SIZE_LOW) != 0 {
                typed_call!(
                    FAMILY,
                    0x0085_1680,
                    fn_00851680(
                        e,
                        this,
                        Ptr::new(find_data + FIND_DATA_FILE_NAME),
                        u32::MAX,
                        0
                    )
                );
            }
            if e.call(FIND_NEXT_FILE, &args![handle, find_data]).u32() == 0 {
                break;
            }
        }
        e.call(FIND_CLOSE, &args![handle]);
        let list = e.mem.u32(this.addr());
        typed_call!(
            crate::dispatch::FAMILY,
            0x0083_fd60,
            crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
                e,
                Ptr::new(list),
                FILE_ENTRY_COMPARE
            )
        );
        let list = e.mem.u32(this.addr());
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let first = e.mem.u32(head);
        if first != 0 && e.mem.u32(this.addr() + 0x08) <= 1 {
            let number = typed_call!(
                crate::interface::FAMILY,
                0x007d_6950,
                crate::interface::lifecycle::startmenu_query_file_entry_load_data_4(
                    e,
                    crate::word_as(first)
                )
            );
            e.mem.set_u32(this.addr() + 0x08, number);
            if !(typed_call!(
                crate::save::FAMILY,
                0x0084_6ad0,
                crate::save::save_file::fn_00846ad0(e, crate::word_as(first))
            ) != 0)
                && !(typed_call!(
                    crate::save::FAMILY,
                    0x0084_6af0,
                    crate::save::save_file::is_autosave(e, crate::word_as(first))
                ) != 0)
                && !(typed_call!(
                    crate::save::FAMILY,
                    0x0084_6b10,
                    crate::save::save_file::fn_00846b10(e, crate::word_as(first))
                ) != 0)
            {
                let current = e.mem.u32(this.addr() + 0x08);
                e.mem.set_u32(this.addr() + 0x08, current.wrapping_add(1));
            }
        }
    });
}

// Typed from 00851540
pub fn fn_00851540(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr());
    while node != 0 {
        let head = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(head);
        if entry != 0 {
            typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(entry), 1));
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let list = e.mem.u32(this.addr());
    if list != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
        let list = e.mem.u32(this.addr());
        if list != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x0047_02f0,
                crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
            );
        }
        e.mem.set_u32(this.addr(), 0);
    }
    e.mem.set_u32(this.addr() + 0x04, 0);
}

// Typed from 008515f0
pub fn fn_008515f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::save::FAMILY,
        0x0084_6690,
        crate::save::save_file::fn_00846690(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00851620
pub fn fn_00851620(e: &mut Engine, this: Ptr, entry: Ptr) {
    let list = e.mem.u32(this.addr());
    if list == 0 {
        return;
    }
    let removed = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry.addr());
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0090_5330,
            crate::ai::combat_behavior::remove_list_item_by_pointer(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
        e.mem.u32(slot.addr())
    });
    if removed != 0 {
        typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(removed), 1));
    }
    let list = e.mem.u32(this.addr());
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    e.mem.set_u32(this.addr() + 0x04, count);
}

// Typed from 00851680
pub fn fn_00851680(e: &mut Engine, this: Ptr, name: Ptr, device_id: u32, _unused_2: u32) {
    e.with_stack(PATH_SIZE + 4, |e, base| {
        let buffer = base.addr();
        let entry_slot = buffer + PATH_SIZE;
        copy_string(e, buffer, PATH_SIZE, name.addr());
        let length = string_length(e, buffer);
        if length > 4 {
            let suffix = buffer + length - 4;
            if e.call(STRING_COMPARE_IGNORE_CASE, &args![suffix, SAVE_EXTENSION])
                .i32()
                == 0
            {
                e.mem.set_u8(suffix, 0);
            }
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(FILE_ENTRY_SIZE))
        )
        .addr();
        let entry = if block != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0084_65b0,
                crate::save::save_file::fn_008465b0(
                    e,
                    crate::word_as(block),
                    crate::word_as(buffer),
                    crate::word_as(device_id)
                )
            )
            .addr()
        } else {
            0
        };
        e.mem.set_u32(entry_slot, entry);
        typed_call!(
            crate::save::FAMILY,
            0x0084_6a20,
            crate::save::save_file::fn_00846a20(e, crate::word_as(entry))
        );
        let list = e.mem.u32(this.addr());
        crate::forms::unplaced_a_005::prepend(e, list, entry_slot);
        let count = e.mem.u32(this.addr() + 0x04);
        e.mem.set_u32(this.addr() + 0x04, count.wrapping_add(1));
    });
}

// Typed from 008517c0
pub fn bgssaveloadmanager_generate_save_file_name(
    e: &mut Engine,
    this: Ptr,
    buffer: Ptr,
    long_hours: bool,
    alternate_prefix: bool,
) {
    e.with_stack(2 * PATH_SIZE, |e, base| {
        let location = base.addr();
        let play_time = location + PATH_SIZE;
        let player = e.global::<u32>(PLAYER);
        let player_name = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_d520,
            crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(player))
        );
        typed_call!(
            FAMILY,
            0x0085_1b40,
            bgssaveloadmanager_get_player_location_name(e, this, Ptr::new(location))
        );
        typed_call!(
            FAMILY,
            0x0085_1bf0,
            bgssaveloadmanager_get_play_time_string(e, this, Ptr::new(play_time), long_hours)
        );
        let prefix_setting = if alternate_prefix {
            NAME_PREFIX_ALTERNATE
        } else {
            NAME_PREFIX_GENERATED
        };
        let prefix = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(prefix_setting))
        );
        let number = e.mem.u32(this.addr() + 0x08);
        e.call(
            FORMAT,
            &args![
                buffer,
                PATH_SIZE,
                SAVE_NAME_FORMAT,
                prefix,
                number,
                player_name,
                location,
                play_time
            ],
        );
        if !long_hours {
            if string_length(e, buffer.addr()) > PATH_SIZE - 5 {
                e.mem.set_u8(buffer.addr() + PATH_SIZE - 5, 0);
            }
            typed_call!(
                FAMILY,
                0x0085_18d0,
                bgssaveloadmanager_scrub_file_name(e, this, buffer)
            );
        }
    });
}

// Typed from 008518d0
pub fn bgssaveloadmanager_scrub_file_name(e: &mut Engine, _unused_this: Ptr, text: Ptr) {
    let length = string_length(e, text.addr());
    for index in 0..length {
        let at = text.addr() + index;
        if (e.mem.u8(at) as i8) < 0x30 {
            e.mem.set_u8(at, 0x20);
        }
        let character = e.mem.u8(at) as i8;
        if character > 0x7a {
            e.mem.set_u8(at, 0x20);
        } else if e
            .call(
                STRING_FIND_CHARACTER,
                &args![FORBIDDEN_NAME_CHARACTERS, character as i32],
            )
            .u32()
            != 0
        {
            if character == 0x22 {
                e.mem.set_u8(at, 0x27);
            } else {
                e.mem.set_u8(at, 0x20);
            }
        }
    }
}

// Typed from 00851980
pub fn bgssaveloadmanager_is_save_file_name_generated(
    e: &mut Engine,
    _unused_this: Ptr,
    name: Ptr,
) -> bool {
    e.with_stack(PATH_SIZE, |e, prefix| {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(NAME_PREFIX_GENERATED))
        );
        copy_string(e, prefix.addr(), PATH_SIZE, text);
        append_string(e, prefix.addr(), PATH_SIZE, SPACE);
        if name.is_null() {
            return false;
        }
        let length = string_length(e, prefix.addr());
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::game_update::FAMILY,
            0x0045_64f0,
            crate::game_update::tes_helpers::strnicmp(
                e,
                crate::word_as(name),
                crate::word_as(prefix),
                crate::word_as(length)
            )
        ))
        .u32()
            == 0
    })
}

// Typed from 00851aa0
pub fn fn_00851aa0(e: &mut Engine, this: Ptr, name: Ptr) -> bool {
    !(typed_call!(
        FAMILY,
        0x0085_1980,
        bgssaveloadmanager_is_save_file_name_generated(e, this, name)
    ) || typed_call!(FAMILY, 0x0085_1a20, manager::fn_00851a20(e, this, name))
        || typed_call!(FAMILY, 0x0085_1a60, manager::fn_00851a60(e, this, name))
        || typed_call!(FAMILY, 0x0085_1b00, manager::fn_00851b00(e, this, name)))
}

// Typed from 00851b40
pub fn bgssaveloadmanager_get_player_location_name(e: &mut Engine, _unused_this: Ptr, buffer: Ptr) {
    e.with_stack(8, |e, text| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(text))
        );
        let player = e.global::<u32>(PLAYER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_8870,
            crate::cell_refs::scene_effects::reference_location_name(
                e,
                crate::word_as(player),
                crate::word_as(text)
            )
        );
        let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
        if data != 0 {
            let data = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, text));
            copy_string(e, buffer.addr(), PATH_SIZE, data);
        } else {
            copy_string(e, buffer.addr(), PATH_SIZE, EMPTY_STRING);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(text))
        );
    });
}

// Typed from 00851bf0
pub fn bgssaveloadmanager_get_play_time_string(
    e: &mut Engine,
    _unused_this: Ptr,
    buffer: Ptr,
    long_hours: bool,
) {
    let player = e.global::<u32>(PLAYER);
    let mut time = typed_call!(
        FAMILY,
        0x0085_1cb0,
        manager::fn_00851cb0(e, Ptr::new(player))
    );
    let hours = time / 3_600_000;
    time -= hours * 3_600_000;
    let minutes = time / 60_000;
    time -= minutes * 60_000;
    let seconds = time / 1000;
    let format = if long_hours {
        PLAY_TIME_FORMAT_LONG
    } else {
        PLAY_TIME_FORMAT
    };
    e.call(
        FORMAT,
        &args![buffer, PATH_SIZE, format, hours, minutes, seconds],
    );
}

// Typed from 00851d90
pub fn bgssaveloadmanager_update_queued_saves(e: &mut Engine, this: Ptr) {
    let autosave = e.mem.u8(this.addr() + 0x0f);
    if autosave != 0 {
        if autosave > 1 {
            e.mem.set_u8(this.addr() + 0x0f, autosave - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(FAMILY, 0x0085_0a40, fn_00850a40(e, manager));
        }
        return;
    }
    let forced = e.mem.u8(this.addr() + 0x10);
    if forced != 0 {
        if forced > 1 {
            e.mem.set_u8(this.addr() + 0x10, forced - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(
                FAMILY,
                0x0085_03b0,
                bgssaveloadmanager_save_game(e, manager, Ptr::NULL, u32::MAX, false)
            );
            e.mem.set_u8(this.addr() + 0x10, 0);
        }
        return;
    }
    let system = e.mem.u8(this.addr() + 0x11);
    if system != 0 {
        if system > 1 {
            e.mem.set_u8(this.addr() + 0x11, system - 1);
        } else if !queued_save_blocked(e) {
            let manager = Ptr::new(e.global::<u32>(MANAGER_INSTANCE));
            typed_call!(FAMILY, 0x0085_0a90, fn_00850a90(e, manager));
        }
    }
}

// Typed from 00852080
pub fn bgssaveloadmanager_copy_save_games(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let guard_data = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(COPY_GUARD_OBJECT))
    );
    let saved_byte = e.mem.u8(guard_data);
    typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(COPY_GUARD_OBJECT), 0u8); words COPY_GUARD_OBJECT, 0u32);

    e.with_stack(0x6a0, |e, block| {
        let walker = block.addr();
        let folder = walker + DIRECTORY_SIZE;
        let path = folder + PATH_SIZE;
        let message = path + PATH_SIZE;
        let description = message + PATH_SIZE;
        let file = description + 0x100;
        let size = file + FILE_OBJECT_SIZE;
        let bytes_read = size + 8;
        let finished = bytes_read + 8;

        append_string(e, folder, PATH_SIZE, COPY_FOLDER);
        append_string(e, folder, PATH_SIZE, COPY_SLASH);
        engine_core::typed_call!(crate::archives::FAMILY,0x00b0_0820,crate::archives::file_cache::construct_search(e,crate::word_as(walker),crate::word_as(folder)));
        e.mem.set_u8(finished, 0);
        loop {
            engine_core::typed_call!(crate::archives::FAMILY,0x00b0_0720,crate::archives::file_cache::next_file(e,crate::word_as(walker),crate::word_as(finished)));
            if e.mem.u8(finished) != 0 {
                break;
            }
            if typed_call!(crate::dispatch::FAMILY, 0x0085_2700, crate::dispatch::methods::get_offset(e, crate::word_as(walker)); registers walker).u32() & 0xff != 1 {
                continue;
            }
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(walker))
            )
            .addr();
            let length = string_length(e, name);
            let name_end = name.wrapping_add(length).wrapping_sub(4);
            let differs = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::game_update::FAMILY,
                0x0045_64f0,
                crate::game_update::tes_helpers::strnicmp(
                    e,
                    crate::word_as(name_end),
                    crate::word_as(SAVE_EXTENSION),
                    4u32
                )
            ))
            .u32();
            if differs != 0 {
                continue;
            }
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(walker))
            )
            .addr();
            e.call(
                FORMAT,
                &args![path, PATH_SIZE, COPY_PATH_FORMAT, folder, name],
            );
            engine_core::typed_call!(crate::archives::FAMILY,0x00b0_0900,crate::archives::file_cache::construct_system_file(e,crate::word_as(file),crate::word_as(path),0u32,0u32,0u32));
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file)) != 0 {
                e.call(DEBUG_PRINT, &args![COPY_OPEN_FAILED, path]);
            } else {
                let places = CopyPlaces {
                    file,
                    path,
                    message,
                    description,
                    size,
                    bytes_read,
                };
                copy_one_save(e, this, &places);
            }
            engine_core::typed_call!(crate::archives::FAMILY,0x00b0_0950,crate::archives::file_cache::close_system_file(e,crate::word_as(file)));
        }
        typed_call!(crate::cell_refs::FAMILY, 0x004d_e2d0, crate::cell_refs::operations::renderer_query(e, crate::word_as(COPY_GUARD_OBJECT), crate::word_as(saved_byte as u32)); words COPY_GUARD_OBJECT, saved_byte as u32);
        engine_core::typed_call!(crate::archives::FAMILY,0x00b0_0860,crate::archives::file_cache::destroy_search(e,crate::word_as(walker)));
    });
}

/// The stack locals `CopySaveGames` hands to the per-file part.
struct CopyPlaces {
    file: u32,
    path: u32,
    message: u32,
    description: u32,
    size: u32,
    bytes_read: u32,
}

/// The body of `CopySaveGames` for one opened file: read it, make the entry and the buffer, and
/// start the copy.
fn copy_one_save(e: &mut Engine, this: Ptr, at: &CopyPlaces) {
    let CopyPlaces {
        file,
        path,
        message,
        description,
        size,
        bytes_read,
    } = *at;
    e.mem.set_u32(size, 0);
    e.mem.set_u32(size + 4, 0);
    typed_call!(
        crate::archives::FAMILY,
        0x0065_c290,
        crate::archives::search_paths::system_file_do_get_size(
            e,
            crate::word_as(file),
            crate::word_as(size)
        )
    );
    let size_low = e.mem.u32(size);
    let size_high = e.mem.u32(size + 4);
    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x110u32)
    )
    .addr();
    let save_file = if memory != 0 {
        typed_call!(
            crate::save::FAMILY,
            0x0084_61e0,
            crate::save::save_file::file_construct(
                e,
                crate::word_as(memory),
                crate::word_as(COPY_BUFFER_NAME),
                0u8,
                crate::word_as(size_low)
            )
        )
        .addr()
    } else {
        0
    };
    let buffer = typed_call!(
        crate::pathing::FAMILY,
        0x0068_efb0,
        crate::pathing::navmesh::info(e, crate::word_as(save_file))
    );
    e.mem.set_u32(bytes_read, 0);
    e.mem.set_u32(bytes_read + 4, 0);
    let data = typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(buffer))
    );
    typed_call!(
        crate::archives::FAMILY,
        0x0085_26d0,
        crate::archives::search_paths::system_file_do_read(
            e,
            crate::word_as(file),
            crate::word_as(data),
            crate::word_as(size_low),
            crate::word_as(size_high),
            crate::word_as(bytes_read)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file)) != 0 {
        e.call(DEBUG_PRINT, &args![COPY_READ_FAILED, path]);
        return;
    }

    e.call(FORMAT, &args![message, PATH_SIZE, COPY_PROGRESS]);
    append_string(e, message, PATH_SIZE, path);
    let utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let dialog = typed_call!(
        crate::crt::FAMILY,
        0x0085_26c0,
        crate::crt::platform::msg_dialog_utility_q_instance(e, crate::word_as(utility))
    )
    .addr();
    e.vcall(dialog, 8, &args![message, 1000u32]);

    let memory = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(FILE_ENTRY_SIZE))
    )
    .addr();
    let entry = if memory != 0 {
        typed_call!(
            crate::save::FAMILY,
            0x0084_65b0,
            crate::save::save_file::fn_008465b0(
                e,
                crate::word_as(memory),
                crate::word_as(path),
                0u32
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::save::FAMILY,
        0x0084_dab0,
        crate::save::header::fn_0084dab0(e, crate::word_as(save_file), crate::word_as(entry))
    );
    typed_call!(
        crate::pathing::FAMILY,
        0x006e_a330,
        crate::pathing::task_messages::task_data_set_cancelled(e, crate::word_as(entry))
    );
    typed_call!(
        FAMILY,
        0x0085_1f60,
        manager::fn_00851f60(e, Ptr::new(buffer), Ptr::new(COPY_TITLE))
    );

    let location = typed_call!(
        crate::interface::FAMILY,
        0x007d_6970,
        crate::interface::lifecycle::startmenu_query_file_entry_load_data_5(
            e,
            crate::word_as(entry)
        )
    );
    let location_length = if location != 0 {
        let location = typed_call!(
            crate::interface::FAMILY,
            0x007d_6970,
            crate::interface::lifecycle::startmenu_query_file_entry_load_data_5(
                e,
                crate::word_as(entry)
            )
        );
        string_length(e, location)
    } else {
        0
    };
    if location != 0 && location_length != 0 {
        let location = typed_call!(
            crate::interface::FAMILY,
            0x007d_6970,
            crate::interface::lifecycle::startmenu_query_file_entry_load_data_5(
                e,
                crate::word_as(entry)
            )
        );
        typed_call!(
            FAMILY,
            0x0085_1f90,
            manager::fn_00851f90(e, Ptr::new(buffer), Ptr::new(location))
        );
    } else {
        typed_call!(
            FAMILY,
            0x0085_1f90,
            manager::fn_00851f90(e, Ptr::new(buffer), Ptr::new(COPY_LOCATION))
        );
    }

    let player_name = if typed_call!(
        crate::interface::FAMILY,
        0x007d_5180,
        crate::interface::lifecycle::startmenu_query_file_entry_load_data_3(
            e,
            crate::word_as(entry)
        )
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_5180,
            crate::interface::lifecycle::startmenu_query_file_entry_load_data_3(
                e,
                crate::word_as(entry)
            )
        )
    } else {
        typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_PLAYER_NAME))
        )
    };
    let level_name = if typed_call!(
        crate::interface::FAMILY,
        0x007d_5140,
        crate::interface::lifecycle::startmenu_query_file_entry_load_data(e, crate::word_as(entry))
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x007d_5140,
            crate::interface::lifecycle::startmenu_query_file_entry_load_data(
                e,
                crate::word_as(entry)
            )
        )
    } else {
        COPY_DASH
    };
    let cell_name = if typed_call!(
        crate::interface::FAMILY,
        0x0075_f8c0,
        crate::interface::lifecycle::creditsmenu_query_entry_load_data(e, crate::word_as(entry))
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0075_f8c0,
            crate::interface::lifecycle::creditsmenu_query_entry_load_data(
                e,
                crate::word_as(entry)
            )
        )
    } else {
        typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(SETTING_CELL_NAME))
        )
    };
    let player_label = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_PLAYER_NAME))
    );
    let level = typed_call!(
        crate::interface::FAMILY,
        0x007d_5160,
        crate::interface::lifecycle::startmenu_query_file_entry_load_data_2(
            e,
            crate::word_as(entry)
        )
    );
    let level_label = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_LEVEL_LABEL))
    );
    e.call(
        FORMAT,
        &args![
            description,
            0x100u32,
            COPY_TEXT_FORMAT,
            cell_name,
            level_label,
            level,
            level_name,
            player_label,
            player_name
        ],
    );
    typed_call!(
        FAMILY,
        0x0085_1fc0,
        manager::fn_00851fc0(e, Ptr::new(buffer), Ptr::new(description))
    );

    let data = typed_call!(
        crate::ai::FAMILY,
        0x008d_85e0,
        crate::ai::actor_steps::word_15c(e, crate::word_as(buffer))
    );
    let third = data.wrapping_add(typed_call!(
        FAMILY,
        0x0085_1f30,
        manager::fn_00851f30(e, Ptr::new(entry))
    ));
    let second = typed_call!(
        FAMILY,
        0x0085_1f10,
        manager::fn_00851f10(e, Ptr::new(entry))
    );
    let first = typed_call!(
        FAMILY,
        0x0085_1ef0,
        manager::fn_00851ef0(e, Ptr::new(entry))
    );
    typed_call!(
        FAMILY,
        0x0085_1ff0,
        manager::fn_00851ff0(e, Ptr::new(buffer), first, second, third)
    );
    typed_call!(
        FAMILY,
        0x0085_2030,
        manager::fn_00852030(e, Ptr::new(buffer), Ptr::new(COPY_IMAGE))
    );
    typed_call!(
        FAMILY,
        0x0085_2060,
        manager::fn_00852060(e, Ptr::new(buffer), COPY_DONE_CALLBACK)
    );

    if entry != 0 {
        typed_call!(FAMILY, 0x0085_15f0, fn_008515f0(e, Ptr::new(entry), 1));
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9c0,
        crate::forms::object::set_word_20(e, crate::word_as(this), crate::word_as(save_file))
    );
    let utility = typed_call!(
        crate::crt::FAMILY,
        0x00af_2640,
        crate::crt::platform::system_utility(e)
    )
    .addr();
    let operations = typed_call!(FAMILY, 0x0085_1f50, manager::fn_00851f50(e, utility));
    e.vcall(operations, 0x20, &args![buffer]);
    loop {
        let utility = typed_call!(
            crate::crt::FAMILY,
            0x00af_2640,
            crate::crt::platform::system_utility(e)
        )
        .addr();
        let operations = typed_call!(FAMILY, 0x0085_1f50, manager::fn_00851f50(e, utility));
        if u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x004f_1540,
            crate::dispatch::refs::extra_kind(e, crate::word_as(operations))
        )) & 0xff
            != 1
        {
            break;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_fca0,
            crate::dispatch::forward::forward_sleep_import(e, 10u32)
        );
    }
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0084_67e0, bgssaveloadmanager_remove_save_game(Ptr)),
        entry!(0x0084_7dd0, fn_00847dd0(Ptr)),
        entry!(
            0x0085_0100,
            bgssaveloadmanager_close_save_file(Ptr, Ptr, bool)
        ),
        entry!(0x0085_0330, fn_00850330(Ptr, u32) -> Ptr),
        entry!(0x0085_0360, fn_00850360(Ptr, Ptr, u32)),
        entry!(0x0085_03b0, bgssaveloadmanager_save_game(Ptr, Ptr, u32, bool) -> bool),
        entry!(0x0085_0720, fn_00850720()),
        entry!(0x0085_0760, fn_00850760(Ptr, Ptr, u32, u8, u8) -> bool),
        entry!(0x0085_09a0, fn_008509a0(Ptr)),
        entry!(0x0085_09f0, fn_008509f0(Ptr) -> bool),
        entry!(0x0085_0a40, fn_00850a40(Ptr)),
        entry!(0x0085_0a90, fn_00850a90(Ptr)),
        entry!(0x0085_0b40, fn_00850b40(Ptr)),
        entry!(0x0085_0ba0, fn_00850ba0(Ptr)),
        entry!(0x0085_0c20, fn_00850c20(Ptr)),
        entry!(0x0085_0d60, fn_00850d60(Ptr)),
        entry!(0x0085_0ea0, fn_00850ea0(Ptr, Ptr)),
        entry!(0x0085_0ed0, bgssaveloadmanager_load_game_header(Ptr, Ptr) -> bool),
        entry!(0x0085_0fe0, fn_00850fe0(Ptr, bool) -> bool),
        entry!(
            0x0085_1120,
            bgssaveloadmanager_get_version_info(Ptr, Ptr, u32)
        ),
        entry!(0x0085_1250, fn_00851250(Ptr, Ptr, i32)),
        entry!(0x0085_12f0, bgssaveloadmanager_load_most_recent_save_game(Ptr) -> bool),
        entry!(0x0085_1330, fn_00851330(Ptr)),
        entry!(0x0085_1540, fn_00851540(Ptr)),
        entry!(0x0085_15f0, fn_008515f0(Ptr, u32) -> Ptr),
        entry!(0x0085_1620, fn_00851620(Ptr, Ptr)),
        entry!(0x0085_1680, fn_00851680(Ptr, Ptr, u32, u32)),
        entry!(
            0x0085_17c0,
            bgssaveloadmanager_generate_save_file_name(Ptr, Ptr, bool, bool)
        ),
        entry!(0x0085_18d0, bgssaveloadmanager_scrub_file_name(Ptr, Ptr)),
        entry!(0x0085_1980, bgssaveloadmanager_is_save_file_name_generated(Ptr, Ptr) -> bool),
        entry!(0x0085_1aa0, fn_00851aa0(Ptr, Ptr) -> bool),
        entry!(
            0x0085_1b40,
            bgssaveloadmanager_get_player_location_name(Ptr, Ptr)
        ),
        entry!(
            0x0085_1bf0,
            bgssaveloadmanager_get_play_time_string(Ptr, Ptr, bool)
        ),
        entry!(0x0085_1d90, bgssaveloadmanager_update_queued_saves(Ptr)),
        entry!(0x0085_2080, bgssaveloadmanager_copy_save_games(Ptr, u32)),
    ]
}
