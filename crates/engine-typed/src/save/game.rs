//! `BGSSaveLoadGame` (`fallout_misc/bgssaveloadgame.rs`): the object (`[0x011ddf38]`) that writes and
//! reads the body of a save file - its constructor and destructor, the plugin list, the header,
//! `SaveGame`, `LoadGame`, the unload pass, the changed-form bookkeeping and the small map classes it
//! owns.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

// ---- Globals -------------------------------------------------------------

/// The `BGSSaveLoadGame` singleton pointer.
const SAVE_LOAD_GAME: u32 = 0x011d_df38;
/// The `BGSSaveLoadManager` singleton pointer.
const MANAGER_INSTANCE: u32 = 0x011d_e134;
/// The `TESDataHandler` pointer.
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// The player character pointer.
const PLAYER: u32 = 0x011d_ea3c;
/// The `TES` world object pointer.
const WORLD: u32 = 0x011d_ea10;
/// Pointer to the I/O manager.
const IO_MANAGER: u32 = 0x0120_2d98;
/// Pointer to the object `00848e40` forwards to (null when there is none).
const MENU_OBJECT: u32 = 0x011d_aac0;
/// The `Calendar` object (its address, not a pointer to it).
const CALENDAR: u32 = 0x011d_e7b8;

// ---- Texts -----------------------------------------------------------------

const MISSING_PLUGIN_WARNING: u32 = 0x0107_eec8;
const FINISHED_SAVING_NOTE: u32 = 0x0107_ef18;
const SAVE_FORM_MISSING_WARNING: u32 = 0x0107_ef38;
const SAVING_NOTE: u32 = 0x0107_ef98;
const FINISHED_LOADING_NOTE: u32 = 0x0107_efb0;
const FORM_TYPE_MISMATCH_WARNING: u32 = 0x0107_efd0;
const LOADING_NOTE: u32 = 0x0107_f048;
const LOAD_ERROR_TYPE_MISMATCH_WARNING: u32 = 0x0107_f068;
const UNLOAD_NO_PLACE_WARNING: u32 = 0x0107_f0f0;
const UNLOAD_HAS_BUFFER_WARNING: u32 = 0x0107_f148;
const SOURCE_PATH: u32 = 0x0107_f1b0;
const MISSING_PLACE_WARNING: u32 = 0x0107_f200;
const TEXT_MOVED: u32 = 0x0107_f270;
const TEXT_CREATED: u32 = 0x0107_f278;
const REVERT_LOCATION_WARNING: u32 = 0x0107_f280;
const RENUMBERED_WARNING: u32 = 0x0107_f2e0;
const CHANGED_ID_CONFLICT_WARNING: u32 = 0x0107_f338;

// ---- Callees outside this file ---------------------------------------------

const STRING_COMPARE_IGNORE_CASE: u32 = 0x0040_4dc0;
const DATA_HANDLER_GET_COMPILED_FILE: u32 = 0x0046_5010;
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
const CHANGES_MAP_CONSTRUCT: u32 = 0x0084_5550;
const FORM_ID_MAP_CONSTRUCT: u32 = 0x0084_6b60;
const REFERENCES_MAP_CONSTRUCT: u32 = 0x0085_2a70;
const QUEUED_SUB_BUFFERS_MAP_CONSTRUCT: u32 = 0x0086_51d0;
const CHANGED_FORM_ID_MAP_CONSTRUCT: u32 = 0x006e_2080;
const HISTORY_CONSTRUCT: u32 = 0x0084_ded0;
const RECONSTRUCT_FORMS_CONSTRUCT: u32 = 0x0084_33d0;
const FORM_ID_MAP_DESTRUCT: u32 = 0x0084_6be0;
const REFERENCES_MAP_DESTRUCT: u32 = 0x0085_2ae0;
const QUEUED_SUB_BUFFERS_MAP_DESTRUCT: u32 = 0x0086_5220;
const HISTORY_DESTRUCT: u32 = 0x0084_df30;
const LOAD_FORM_BUFFER_CONSTRUCT: u32 = 0x0086_43b0;
const LOAD_FORM_BUFFER_LOAD_DATA: u32 = 0x0086_4540;
const UNLOADED_FORM_BUFFER_CREATE_LOAD_BUFFER: u32 = 0x0086_6480;
const UNLOADED_FORM_BUFFER_ADVANCED: u32 = 0x0086_6390;
const INITIAL_DATA_KIND: u32 = 0x0084_e730;
const HISTORY_ADD_NOTE: u32 = 0x0084_dff0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const THREAD_FLAGS_OFFSET: u32 = 0x294;
const REFERENCE_MOVE_TO_LOCATION: u32 = 0x0056_1ef0;
const FORM_NAME_LENGTH: u32 = 0x0047_4cb0;
const REFERENCE_FULL_NAME: u32 = 0x0055_d520;
const FORM_BUFFER_ARRAY_DESTRUCT: u32 = 0x0084_b5a0;
const PACKAGE_LOCATION_MAP_DESTRUCT: u32 = 0x0084_b6c0;
const EXPIRY_QUEUE_DESTRUCT: u32 = 0x0084_b9c0;

// ---- Callees of the load and unload passes ---------------------------------

/// `BGSSaveLoadGame` functions of this file, reached across each other.
const GAME_CHECK_INITIAL_DATA: u32 = 0x0084_9d00;
const HANDLE_UNREVERTIBLE_CHANGES: u32 = 0x0084_a3a0;
/// `BGSSaveLoadInitialData` (cdecl): `LoadInitialDataFromFile(file, kind, struct)`, and
/// `(id, a, flags)` returning the kind.
const LOAD_INITIAL_DATA_FROM_FILE: u32 = 0x0084_e850;
/// Three words in `.data` the game copies into the position and rotation it passes to reference
/// slot `0x138`.
const DEFAULT_POSITION: u32 = 0x011f_426c;

// ---- The map classes' vtables and helpers -----------------------------------

const PACKAGE_LOCATION_MAP_VTABLE: u32 = 0x0107_f474;
const EXPIRY_QUEUE_VTABLE: u32 = 0x0107_f494;
const FORM_BUFFER_ARRAY_VTABLE: u32 = 0x0107_f4b4;
const HASH_MAP_BASE_VTABLE: u32 = 0x0107_f4c8;
const EXPIRY_QUEUE_BASE_VTABLE: u32 = 0x0107_f4e8;
const HASH_MAP_BASE_DESTRUCT: u32 = 0x0084_b720;

// ---- BGSSaveLoadGame's fields ----------------------------------------------

const GAME_CHANGES_MAP: u32 = 0x000;
const GAME_OLD_CHANGES_MAP: u32 = 0x004;
const GAME_FORM_ID_MAP: u32 = 0x008;
const GAME_WORLDSPACE_FORM_ID_MAP: u32 = 0x00c;
const GAME_REFERENCES_MAP: u32 = 0x010;
const GAME_QUEUED_SUB_BUFFERS_MAP: u32 = 0x014;
const GAME_CHANGED_FORM_ID_MAP: u32 = 0x018;
const GAME_HISTORY: u32 = 0x01c;
const GAME_RECONSTRUCT_FORMS: u32 = 0x020;
const GAME_FORM_BUFFER_ARRAY: u32 = 0x024;
const GAME_PACKAGE_LOCATION_MAP: u32 = 0x034;
const GAME_FILE_INDEX_ARRAY: u32 = 0x044;
const GAME_REVERSE_FILE_INDEX_ARRAY: u32 = 0x143;
const GAME_GLOBAL_FLAGS: u32 = 0x244;
const GAME_CURRENT_MINOR_VERSION: u32 = 0x248;

// ---- The save body header's fields -----------------------------------------

const HEADER_FORMS_POSITION: u32 = 0x08;
const HEADER_FORM_COUNT: u32 = 0x1c;

// ---- Other classes' fields -------------------------------------------------

const LOAD_GAME_BUFFER_DATA: u32 = 0x004;
const LOAD_GAME_BUFFER_SIZE: u32 = 0x008;
const LOAD_GAME_BUFFER_POSITION: u32 = 0x00c;
const LOAD_FORM_BUFFER_FLAGS: u32 = 0x028;
const DATA_HANDLER_DONT_REMOVE_IDS: u32 = 0x621;
const HASH_MAP_SIZE: u32 = 0x004;
const HASH_MAP_TABLE: u32 = 0x008;
const HASH_MAP_COUNT: u32 = 0x00c;

// Virtual slots (byte offsets) the code uses.
const BUFFER_SLOT_GET_FORM: u32 = 0x04;
const FORM_SLOT_SAVE: u32 = 0x54;
const FORM_SLOT_LOAD: u32 = 0x5c;
const FORM_SLOT_REVERT: u32 = 0x70;
const FORM_SLOT_CHECK_SAVE_GAME: u32 = 0x80;
const FORM_SLOT_IS_REFERENCE: u32 = 0xf0;
const FORM_SLOT_IS_ACTOR: u32 = 0x100;
const FORM_SLOT_NAME: u32 = 0x130;
const FORM_SLOT_DELETE: u32 = 0x10;
const FORM_SLOT_SET_NEW_ID: u32 = 0x128;
const REFERENCE_SLOT_PLACE: u32 = 0x1f4;
const PLAYER_SLOT_RESET: u32 = 0x228;
const REFERENCE_SLOT_LOCATION: u32 = 0x138;
const REFERENCE_SLOT_UNLOAD_TEST_A: u32 = 0x224;
const REFERENCE_SLOT_UNLOAD_TEST_B: u32 = 0x324;
const PROCESS_SLOT_VALUE: u32 = 0x0c;

// ---- Helpers ---------------------------------------------------------------

/// The low byte of a word, as a byte store or compare of it sees it.
#[inline(always)]
fn low_byte(word: u32) -> u8 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u8
    }
}

/// `new` of `size` bytes, then the constructor at `constructor` with `extra` words after `this`,
/// when the allocation worked; null otherwise.
fn new_and_construct(e: &mut Engine, size: u32, constructor: u32, extra: &[u32]) -> Ptr {
    let block: Ptr = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    ))
    .ptr();
    if block.is_null() {
        return Ptr::NULL;
    }
    if constructor == CHANGES_MAP_CONSTRUCT {
        return typed_call!(
            super::FAMILY,
            0x0084_5550,
            super::changes_map::construct_changes_map(e, block)
        );
    }
    let mut words = vec![block.addr()];
    words.extend_from_slice(extra);
    e.call(constructor, &words).ptr()
}

/// A temporary `BGSChangeFlags` holding `value`: `008c71b0(temp, value)`. Returns the word.
fn change_flags(e: &mut Engine, value: u32) -> u32 {
    e.with_stack(4, |e, temp| {
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(temp), crate::word_as(value))
        );
        e.mem.u32(temp.addr())
    })
}

/// Deletes an owned object through the scalar deleting destructor at `destructor` (`this`, 1),
/// when it is not null.
fn delete_with(e: &mut Engine, object: Ptr, destructor: u32) {
    if !object.is_null() {
        e.call(destructor, &args![object, 1u32]);
    }
}

/// Deletes an owned object through its virtual destructor (slot 0, flag 1).
fn delete_virtual(e: &mut Engine, object: Ptr) {
    if !object.is_null() {
        e.vcall(object.addr(), 0, &args![1u32]);
    }
}

/// Reads the `u32` at `address` through the game's getter `00559450`.
fn read_word(e: &mut Engine, address: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, address))
}

/// Sets or clears `mask` in the word at `address` (`on` set, otherwise clear).
fn update_flag(e: &mut Engine, address: u32, mask: u32, on: bool) {
    let flags = e.mem.u32(address);
    e.mem
        .set_u32(address, if on { flags | mask } else { flags & !mask });
}

/// The shape of the scalar deleting destructors: run the destructor body at `body` on `this`, then
/// free the block when bit 0 of `flags` is set.
fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32, body: u32) -> Ptr {
    e.call(body, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The warning for a form whose saved type differs from its current type.
fn warn_type_mismatch(e: &mut Engine, format: u32, form: u32, form_id: u32, saved_type: u32) {
    let current_type_name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_0e30,
        crate::cell_refs::reference_updates::modelloader_get_c_form_type(e, crate::word_as(form))
    );
    let saved_type_name = typed_call!(
        crate::forms::FAMILY,
        0x0046_12b0,
        crate::forms::unplaced_members::form_type_name(e, crate::word_as(saved_type & 0xff))
    );
    let form_name = e.vcall(form, FORM_SLOT_NAME, &args![]).u32();
    e.call(
        SAVE_GAME_WARNING,
        &args![
            format,
            form_name,
            form_id,
            saved_type_name,
            current_type_name
        ],
    );
}

/// Releases a form buffer of the second pass of a load: deletes it when it is not null and clears
/// its slot in the form buffer array.
fn drop_form_buffer(e: &mut Engine, array: Ptr, index: u32, buffer: Ptr, zero_slot: u32) {
    if !buffer.is_null() {
        typed_call!(
            crate::magic::FAMILY,
            0x0081_db60,
            crate::magic::projectiles::load_game_buffer_delete(e, crate::word_as(buffer), 1u32)
        );
    }
    e.mem.set_u32(zero_slot, 0);
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a110,
        crate::forms::components::object_set(
            e,
            crate::word_as(array),
            crate::word_as(index),
            crate::word_as(zero_slot)
        )
    );
}

// ---- The game object: construction, destruction, small helpers -------------

/// The form id map's bucket count the constructor gives. JIP LN NVSE's G45 (the row
/// `NV_JIP_GAME_PATCHES`) makes it `0x7D63`: the seam answers the count. With the word's `FIXES`
/// bit clear: one load, then `0x13AF`.
#[inline]
fn form_id_map_buckets(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(count) = e.site(0x0084_6ffb, &[]) {
            return count;
        }
    }
    0x13af
}

// Typed from 00846f30
pub fn bgssaveloadgame_bgssaveloadgame(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), 0);
    typed_call!(
        crate::save::FAMILY,
        0x0084_b570,
        crate::save::game::fn_0084b570(e, crate::word_as(this.byte_add(0x24)))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_b4b0,
        crate::save::game::fn_0084b4b0(e, crate::word_as(this.byte_add(0x34)), 0x25u32)
    );
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 0);
    e.mem
        .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
    typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(this), false); words this, 0u32);

    let changes_map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_CHANGES_MAP),
        changes_map.addr(),
    );
    let buckets = form_id_map_buckets(e);
    let form_id_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[buckets]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_FORM_ID_MAP),
        form_id_map.addr(),
    );
    let worldspace_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[0x25]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP),
        worldspace_map.addr(),
    );
    let references_map = new_and_construct(e, 0x30, REFERENCES_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_REFERENCES_MAP),
        references_map.addr(),
    );
    let sub_buffers_map = new_and_construct(e, 0x30, QUEUED_SUB_BUFFERS_MAP_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP),
        sub_buffers_map.addr(),
    );
    let changed_id_map = new_and_construct(e, 0x10, CHANGED_FORM_ID_MAP_CONSTRUCT, &[0x25]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP),
        changed_id_map.addr(),
    );
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let reconstruct = new_and_construct(e, 0x34, RECONSTRUCT_FORMS_CONSTRUCT, &[]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS),
        reconstruct.addr(),
    );

    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(GAME_FILE_INDEX_ARRAY)),
            crate::word_as(0xffu32),
            0xffu32
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(GAME_REVERSE_FILE_INDEX_ARRAY)),
            crate::word_as(0xffu32),
            0xffu32
        )
    );
    this
}

// Typed from 008471f0
/// `BGSSaveLoadGame::~BGSSaveLoadGame` body: deletes the changes map (through its virtual
/// destructor), the two form id maps, the references map, the queued sub buffers map, the changed
/// form id map (virtual), the history and the reconstruct map (virtual), then destroys the package
/// location map and the form buffer array. The old changes map at +4 is not deleted.
pub fn fn_008471f0(e: &mut Engine, this: Ptr) {
    let changes_map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    delete_virtual(e, Ptr::new(changes_map));
    let form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    delete_with(e, Ptr::new(form_id_map), 0x0084_73c0);
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    delete_with(e, Ptr::new(worldspace_map), 0x0084_73c0);
    let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    delete_with(e, Ptr::new(references_map), 0x0084_73f0);
    let sub_buffers_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP));
    delete_with(e, Ptr::new(sub_buffers_map), 0x0084_7420);
    let changed_id_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    delete_virtual(e, Ptr::new(changed_id_map));
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    delete_with(e, Ptr::new(history), 0x0084_7450);
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    delete_virtual(e, Ptr::new(reconstruct));
    typed_call!(
        crate::save::FAMILY,
        0x0084_b6c0,
        crate::save::game::fn_0084b6c0(e, crate::word_as(this.byte_add(GAME_PACKAGE_LOCATION_MAP)))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_b5a0,
        crate::save::game::fn_0084b5a0(e, crate::word_as(this.byte_add(GAME_FORM_BUFFER_ARRAY)))
    );
}

// Typed from 008473c0
pub fn fn_008473c0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, FORM_ID_MAP_DESTRUCT)
}

// Typed from 008473f0
pub fn fn_008473f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, REFERENCES_MAP_DESTRUCT)
}

// Typed from 00847420
pub fn fn_00847420(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, QUEUED_SUB_BUFFERS_MAP_DESTRUCT)
}

// Typed from 00847450
pub fn fn_00847450(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, HISTORY_DESTRUCT)
}

// Typed from 00847480
pub fn bgssaveloadgame_create(e: &mut Engine) {
    let game = new_and_construct(e, 0x24c, 0x0084_6f30, &[]);
    e.set_global(SAVE_LOAD_GAME, game.addr());
    typed_call!(
        crate::save::FAMILY,
        0x0085_35e0,
        crate::save::structs::fn_008535e0(e)
    );
}

// Typed from 00847500
pub fn fn_00847500(e: &mut Engine) {
    let game: Ptr = Ptr::new(e.global::<u32>(SAVE_LOAD_GAME));
    if !game.is_null() {
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_7540, fn_00847540(e, game, 1));
    }
    e.set_global(SAVE_LOAD_GAME, 0u32);
}

// Typed from 00847540
pub fn fn_00847540(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_71f0, fn_008471f0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00847570
pub fn bgssaveloadgame_get_current_minor_version(e: &mut Engine, this: Ptr) -> u8 {
    e.mem
        .u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION))
}

// Typed from 00847590
pub fn bgssaveloadgame_save_plugin_list(e: &mut Engine, _this: Ptr, file: Ptr) {
    let buffer = e.mem.alloc(0x14);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5bd0,
        crate::save::savegame_buffer::construct(e, crate::word_as(buffer))
    );
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let count = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0051_f550,
        crate::ai::fields::middle_high_process_get_head_node(e, crate::word_as(data_handler))
    ))
    .u8();
    let count_slot = e.mem.alloc(4);
    e.mem.set_u8(count_slot, count);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(count_slot),
            1u32,
            0u32
        )
    );
    for index in 0..u32::from(count) {
        let compiled = e
            .call(DATA_HANDLER_GET_COMPILED_FILE, &args![data_handler, index])
            .u32();
        let name = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, crate::word_as(compiled))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0086_5e70,
            crate::save::savegame_buffer::save_string(
                e,
                crate::word_as(buffer),
                crate::word_as(name),
                0u32
            )
        );
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5c40,
        crate::save::savegame_buffer::save(e, crate::word_as(buffer), crate::word_as(file))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5c10,
        crate::save::savegame_buffer::destruct(e, crate::word_as(buffer))
    );
    e.mem.free(count_slot);
    e.mem.free(buffer);
}

// Typed from 00847660
pub fn bgssaveloadgame_load_plugin_list(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let loaded_count = u32::from(
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0051_f550,
            crate::ai::fields::middle_high_process_get_head_node(e, crate::word_as(data_handler))
        ))
        .u8(),
    );
    let buffer = e.mem.alloc(0x10);
    typed_call!(
        crate::save::FAMILY,
        0x0086_46b0,
        crate::save::load_game_buffer::construct(e, crate::word_as(buffer))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4740,
        crate::save::load_game_buffer::bgs_load_game_buffer_load(
            e,
            crate::word_as(buffer),
            crate::word_as(file)
        )
    );
    let mut all_found = true;
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(GAME_FILE_INDEX_ARRAY)),
            crate::word_as(0xffu32),
            0xffu32
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.byte_add(GAME_REVERSE_FILE_INDEX_ARRAY)),
            crate::word_as(0xffu32),
            0xffu32
        )
    );
    let count_slot = e.mem.alloc(4);
    e.mem.set_u8(count_slot, 0);
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(count_slot),
            1u32
        )
    );
    let saved_count = u32::from(e.mem.u8(count_slot));
    let name = e.mem.alloc(0x108);
    for saved_index in 0..saved_count {
        typed_call!(
            crate::save::FAMILY,
            0x0086_49a0,
            crate::save::load_game_buffer::bgs_load_game_buffer_load_string(
                e,
                crate::word_as(buffer),
                crate::word_as(name)
            )
        );
        let mut found = false;
        for loaded_index in 0..loaded_count {
            let compiled = e
                .call(
                    DATA_HANDLER_GET_COMPILED_FILE,
                    &args![data_handler, loaded_index],
                )
                .u32();
            let compiled_name = typed_call!(
                crate::scene::FAMILY,
                0x0089_1170,
                crate::scene::frame::member_at_20(e, crate::word_as(compiled))
            );
            let different = e
                .call(STRING_COMPARE_IGNORE_CASE, &args![name, compiled_name])
                .u32();
            if different == 0 {
                e.mem.set_u8(
                    this.addr()
                        .wrapping_add(GAME_FILE_INDEX_ARRAY + saved_index),
                    low_byte(loaded_index),
                );
                e.mem.set_u8(
                    this.addr()
                        .wrapping_add(GAME_REVERSE_FILE_INDEX_ARRAY + loaded_index),
                    low_byte(saved_index),
                );
                found = true;
                break;
            }
        }
        if !found {
            all_found = false;
            e.mem.set_u8(
                this.addr()
                    .wrapping_add(GAME_FILE_INDEX_ARRAY + saved_index),
                0xff,
            );
            e.call(SAVE_GAME_WARNING, &args![MISSING_PLUGIN_WARNING, name]);
        }
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_46f0,
        crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(buffer))
    );
    e.mem.free(name);
    e.mem.free(count_slot);
    e.mem.free(buffer);
    all_found
}

// Typed from 00847850
pub fn bgssaveloadgame_save_game(e: &mut Engine, this: Ptr, file: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_7d00,
        crate::save::misc_small::fn_00847d00(e, crate::word_as(this), 1u8)
    );
    let name = e.mem.alloc(0x104);
    let version = e.mem.alloc(0x104);
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let file_name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_fec0,
        crate::dispatch::methods::invoke_string_copy(
            e,
            crate::word_as(manager),
            crate::word_as(file_name),
            crate::word_as(name)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0085_1120,
        crate::save::manager_ops::bgssaveloadmanager_get_version_info(
            e,
            crate::word_as(manager),
            crate::word_as(version),
            0x104u32
        )
    );
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, SAVING_NOTE, name, version],
    );
    let minor_version = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::save::FAMILY,
        0x0085_1110,
        crate::save::manager::fn_00851110(e, crate::word_as(manager))
    ))
    .u8();
    let minor_slot = e.mem.alloc(4);
    e.mem.set_u8(minor_slot, minor_version);
    typed_call!(
        crate::save::FAMILY,
        0x0084_5d00,
        crate::save::defines::save_game_data_to_file_function(
            e,
            crate::word_as(file),
            crate::word_as(minor_slot),
            1u32
        )
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_7590,
        bgssaveloadgame_save_plugin_list(e, this, file)
    );
    let header_position = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    let header: Ptr = Ptr::new(e.mem.alloc(0x6e));
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_7d50, fn_00847d50(e, header));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6330,
        crate::save::save_file::file_write(
            e,
            crate::word_as(file),
            crate::word_as(header),
            0x6eu32
        )
    );
    let forms_position = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    e.mem.set_u32(
        header.addr().wrapping_add(HEADER_FORMS_POSITION),
        forms_position,
    );
    let first_block =
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_7d70, fn_00847d70(e, file));
    e.mem.set_u32(header.addr().wrapping_add(0x14), first_block);
    let after_first_block = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    e.mem
        .set_u32(header.addr().wrapping_add(0x0c), after_first_block);

    let buffer = e.mem.alloc(0x24);
    typed_call!(
        crate::save::FAMILY,
        0x0086_59c0,
        crate::save::save_form_buffer::construct(e, crate::word_as(buffer))
    );
    let position_slot = e.mem.alloc(4);
    let key_slot = e.mem.alloc(4);
    let value_slot = e.mem.alloc(4);
    let word_slot = e.mem.alloc(4);
    let old_flags_slot = e.mem.alloc(4);
    let known_flags_slot = e.mem.alloc(4);
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let first = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    e.mem.set_u32(position_slot, first);
    while e.mem.u32(position_slot) != 0 {
        e.mem.set_u32(key_slot, 0);
        e.mem.set_u32(value_slot, 0);
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(map),
                crate::word_as(position_slot),
                crate::word_as(key_slot),
                crate::word_as(value_slot)
            )
        );
        let key = e.mem.u32(key_slot);
        let value = e.mem.u32(value_slot);

        // An entry with a stored buffer is an unloaded form.
        if read_word(e, value.wrapping_add(4)) != 0 {
            let flags = e.mem.u32(value);
            typed_call!(
                crate::save::FAMILY,
                0x0086_6200,
                crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_save(
                    e,
                    crate::word_as(value.wrapping_add(4)),
                    crate::word_as(file),
                    crate::word_as(key),
                    crate::word_as(flags)
                )
            );
            let count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
            e.mem
                .set_u32(header.addr().wrapping_add(HEADER_FORM_COUNT), count + 1);
            continue;
        }

        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(key))
        );
        if form == 0 {
            let flags = read_word(e, value);
            e.call(
                SAVE_GAME_WARNING,
                &args![SAVE_FORM_MISSING_WARNING, key, flags],
            );
            continue;
        }

        typed_call!(
            crate::save::FAMILY,
            0x0084_7db0,
            crate::save::misc_small::fn_00847db0(e, crate::word_as(buffer))
        );
        let minor = typed_call!(
            crate::save::FAMILY,
            0x0085_1110,
            crate::save::manager::fn_00851110(e, crate::word_as(manager))
        );
        let form_type = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        ));
        let flags = e.mem.u32(value);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5ad0,
            crate::save::save_form_buffer::fn_00865ad0(
                e,
                crate::word_as(buffer),
                crate::word_as(key),
                crate::word_as(flags),
                crate::word_as(form_type),
                crate::word_as(minor)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9c0,
            crate::forms::object::set_word_20(e, crate::word_as(buffer), crate::word_as(form))
        );
        e.vcall(form, FORM_SLOT_CHECK_SAVE_GAME, &args![buffer]);

        let value_flags = read_word(e, value);
        let header_flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word_slot)
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_7cd0,
            fn_00847cd0(
                e,
                Ptr::new(header_flags),
                Ptr::new(old_flags_slot),
                value_flags,
            )
        );
        if read_word(e, old_flags_slot) != 0 {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            let flags = e.mem.u32(old_flags_slot);
            typed_call!(
                crate::game_update::FAMILY,
                0x0084_57b0,
                crate::game_update::changes::add_change_flags(
                    e,
                    crate::word_as(map),
                    crate::word_as(key),
                    crate::word_as(flags)
                )
            );
        }

        let header_flags = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(word_slot)
            )
        );
        let header_flags = read_word(e, header_flags);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_7cd0,
            fn_00847cd0(e, Ptr::new(value), Ptr::new(known_flags_slot), header_flags)
        );
        if read_word(e, known_flags_slot) != 0 {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            let flags = e.mem.u32(known_flags_slot);
            let known = typed_call!(
                crate::save::FAMILY,
                0x0084_5a80,
                crate::save::changes_map::fn_00845a80(
                    e,
                    crate::word_as(map),
                    crate::word_as(key),
                    crate::word_as(flags)
                )
            );
            if known {
                continue;
            }
        }

        let flags = e.mem.u32(value);
        typed_call!(
            crate::save::FAMILY,
            0x0084_eb80,
            crate::save::initial_data::bgs_save_load_initial_data_save_initial_data(
                e,
                crate::word_as(buffer),
                crate::word_as(form),
                crate::word_as(flags)
            )
        );
        e.vcall(form, FORM_SLOT_SAVE, &args![buffer]);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5a30,
            crate::save::save_form_buffer::bgs_save_form_buffer_save(
                e,
                crate::word_as(buffer),
                crate::word_as(file)
            )
        );
        let count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
        e.mem
            .set_u32(header.addr().wrapping_add(HEADER_FORM_COUNT), count + 1);
    }

    let before_second_block = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    e.mem
        .set_u32(header.addr().wrapping_add(0x10), before_second_block);
    let second_block =
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_7d90, fn_00847d90(e, file));
    e.mem
        .set_u32(header.addr().wrapping_add(0x18), second_block);
    let maps_position = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    e.mem.set_u32(header.addr(), maps_position);
    let form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6e00,
        crate::save::refs::form_id_map_save(e, crate::word_as(form_id_map), crate::word_as(file))
    );
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6e00,
        crate::save::refs::form_id_map_save(
            e,
            crate::word_as(worldspace_map),
            crate::word_as(file)
        )
    );
    let after_maps = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    e.mem.set_u32(header.addr().wrapping_add(0x04), after_maps);
    // The seam here (`0x00847C45`, ADR-0016): the script extender writes its co-save (xNVSE's
    // `SaveGameHook`); words: the save's name.
    e.site(0x0084_7c45, &[name]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, FINISHED_SAVING_NOTE, name],
    );
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    typed_call!(
        crate::save::FAMILY,
        0x0084_e0d0,
        crate::save::history::bgs_save_load_history_save(
            e,
            crate::word_as(history),
            crate::word_as(file)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(e, crate::word_as(file), crate::word_as(header_position))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_6330,
        crate::save::save_file::file_write(
            e,
            crate::word_as(file),
            crate::word_as(header),
            0x6eu32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_7d00,
        crate::save::misc_small::fn_00847d00(e, crate::word_as(this), 0u8)
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_7dd0,
        crate::save::manager_ops::fn_00847dd0(e, crate::word_as(buffer))
    );

    for block in [
        known_flags_slot,
        old_flags_slot,
        word_slot,
        value_slot,
        key_slot,
        position_slot,
        buffer,
        header.addr(),
        minor_slot,
        version,
        name,
    ] {
        e.mem.free(block);
    }
}

// Typed from 00847cd0
pub fn fn_00847cd0(e: &mut Engine, this: Ptr, out: Ptr, mask: u32) -> Ptr {
    let flags = !mask & e.mem.u32(this.addr());
    typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(out), crate::word_as(flags))
    );
    out
}

// Typed from 00847d50
pub fn fn_00847d50(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(e, crate::word_as(this), crate::word_as(0u32), 0x6eu32)
    );
    this
}

// Typed from 00847d70
pub fn fn_00847d70(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0084_bb50,
        crate::save::misc_small::fn_0084bb50(e, crate::word_as(file), 0u32, 0xcu32)
    )
}

// Typed from 00847d90
pub fn fn_00847d90(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0084_bb50,
        crate::save::misc_small::fn_0084bb50(e, crate::word_as(file), 1000u32, 1001u32)
    )
}

// ---- Loading ---------------------------------------------------------------

// Typed from 00847df0
/// `BGSSaveLoadGame::LoadGame` (Xbox PDB): reads the body of a save from `file`. Returns false
/// when it fails: a plugin of the save is missing and `quiet` is not set (nothing has been touched
/// but the history), or a form fails to load or the load was cancelled during the form pass (then
/// the load flag is cleared and the form buffers are released).
///
/// Order: a new history for the load; the file name and version note; the plugin list; the old
/// history is dropped and the references map reset; the header is read; the form id maps and the
/// history are loaded from the positions in the header; the global data are loaded with a fresh
/// changes map; every form header is read, matched with its live form and given its old change
/// flags (first pass, buffers kept in the form buffer array); the changes are applied
/// (`00848e70`); then the second pass loads each form's data (`0084f330`, then
/// `TESForm::LoadGame`); the trailing global block, the unload pass (`008492b0`) and the closing
/// notes follow.
pub fn bgssaveloadgame_load_game(e: &mut Engine, this: Ptr, file: Ptr, quiet: bool) -> bool {
    engine_core::hitch::one(engine_core::hitch::Count::Loads);
    engine_core::draw_thread::save_or_load(e, 0x0084_7df0);
    crate::cell_refs::tes::grid_steps_finish(e);
    let name = e.mem.alloc(0x104);
    let version = e.mem.alloc(0x104);
    let save_name = e.mem.alloc(0x104);
    let header: Ptr = Ptr::new(e.mem.alloc(0x6e));
    let slots = e.mem.alloc(0x40);
    let result = load_game_body(
        e, this, file, quiet, name, version, save_name, header, slots,
    );
    for block in [slots, header.addr(), save_name, version, name] {
        e.mem.free(block);
    }
    // The seam here (`0x00848C91`, ADR-0016): the epilogue every return passes, where the script
    // extender learns how the load went (xNVSE's `FinishLoadGameHook`); word: the result.
    e.site(0x0084_8c91, &[u32::from(result)]);
    result
}

/// The body of [`bgssaveloadgame_load_game`], with its stack locals passed in (`slots` is a
/// scratch block of 16 words).
#[allow(clippy::too_many_arguments)]
fn load_game_body(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    quiet: bool,
    name: u32,
    version: u32,
    save_name: u32,
    header: Ptr,
    slots: u32,
) -> bool {
    // Scratch words of the frame.
    let header_flags_slot = slots;
    let old_flags_slot = slots + 4;
    let new_flags_slot = slots + 8;
    let combined_flags_slot = slots + 12;
    let buffer_flags_slot = slots + 16;
    let form_slot = slots + 20;
    let unloaded_buffer_slot = slots + 24;
    let zero_slot = slots + 28;
    let buffer_slot = slots + 32;
    let array = this.byte_add(GAME_FORM_BUFFER_ARRAY);
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let player = e.global::<u32>(PLAYER);

    let previous_history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let file_name = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, file));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_fec0,
        crate::dispatch::methods::invoke_string_copy(
            e,
            crate::word_as(manager),
            crate::word_as(file_name),
            crate::word_as(name)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0085_1120,
        crate::save::manager_ops::bgssaveloadmanager_get_version_info(
            e,
            crate::word_as(manager),
            crate::word_as(version),
            0x104u32
        )
    );
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, LOADING_NOTE, name, version],
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_5d20,
        crate::save::defines::load_game_data_from_file_function(
            e,
            crate::word_as(file),
            crate::word_as(this.byte_add(GAME_CURRENT_MINOR_VERSION)),
            1u32
        )
    );
    let plugins_found = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_7660,
        bgssaveloadgame_load_plugin_list(e, this, file)
    );
    if !plugins_found && !quiet {
        let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
        if history != 0 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_7450,
                fn_00847450(e, Ptr::new(history), 1)
            );
        }
        e.mem
            .set_u32(this.addr().wrapping_add(GAME_HISTORY), previous_history);
        e.mem
            .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_8e40, fn_00848e40(e, 1));
        return false;
    }

    if previous_history != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_7450,
            fn_00847450(e, Ptr::new(previous_history), 1)
        );
    }
    let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    typed_call!(
        crate::save::FAMILY,
        0x0085_2b60,
        crate::save::references_map::clear_references_map(e, crate::word_as(references_map))
    );
    // The seam after this call (`0x00847FD9`, ADR-0016): the script extender's pre-load (xNVSE's
    // `PreLoadGameHook`); words: the save's name.
    e.site(0x0084_7fd9, &[name]);
    typed_call!(
        crate::save::FAMILY,
        0x0085_0c20,
        crate::save::manager_ops::fn_00850c20(e, crate::word_as(manager))
    );
    let io_manager = e.global::<u32>(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e310,
        crate::io_tasks::fn_00c3e310(e, crate::word_as(io_manager))
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_8ca0, fn_00848ca0(e, this, true));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8e10,
        fn_00848e10(e, Ptr::new(player))
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_7d50, fn_00847d50(e, header));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6300,
        crate::save::save_file::file_read(e, crate::word_as(file), crate::word_as(header), 0x6eu32)
    );
    let forms_position = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    let maps_position = e.mem.u32(header.addr());
    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(e, crate::word_as(file), crate::word_as(maps_position))
    );

    let previous_form_id_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
    let form_id_map = new_and_construct(e, 0x24, FORM_ID_MAP_CONSTRUCT, &[0x13af]);
    e.mem.set_u32(
        this.addr().wrapping_add(GAME_FORM_ID_MAP),
        form_id_map.addr(),
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_6e70,
        crate::save::refs::form_id_map_load(e, crate::word_as(form_id_map), crate::word_as(file))
    );
    let worldspace_map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_WORLDSPACE_FORM_ID_MAP));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6e70,
        crate::save::refs::form_id_map_load(
            e,
            crate::word_as(worldspace_map),
            crate::word_as(file)
        )
    );
    let previous_history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    let history = new_and_construct(e, 0x10, HISTORY_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_HISTORY), history.addr());
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    typed_call!(
        crate::save::FAMILY,
        0x0084_e190,
        crate::save::history::bgs_save_load_history_load(
            e,
            crate::word_as(history),
            crate::word_as(file)
        )
    );
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    typed_call!(
        crate::save::FAMILY,
        0x0084_e2c0,
        crate::save::history::bgs_save_load_history_add_history(
            e,
            crate::word_as(history),
            crate::word_as(previous_history)
        )
    );
    if previous_history != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_7450,
            fn_00847450(e, Ptr::new(previous_history), 1)
        );
    }

    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(e, crate::word_as(file), crate::word_as(forms_position))
    );
    // The old changes map is parked at +4 while a new one is built; the new one stays current
    // only for the two global loads below.
    let current_map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), current_map);
    let new_map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), new_map.addr());
    typed_call!(
        crate::save::FAMILY,
        0x0084_c270,
        crate::save::global_data::fn_0084c270(e, 0u8)
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8df0,
        fn_00848df0(e, Ptr::new(data_handler), 1)
    );
    let first_block = e.mem.u32(header.addr().wrapping_add(0x14));
    typed_call!(
        crate::save::FAMILY,
        0x0084_bc20,
        crate::save::game::fn_0084bc20(e, crate::word_as(file), crate::word_as(first_block))
    );
    let old_map = e.mem.u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), old_map);
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP), 0);

    let before_forms_position = typed_call!(
        crate::save::FAMILY,
        0x0084_6400,
        crate::save::save_file::get_file_position(e, crate::word_as(file))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(array), 0u8)
    );
    let form_count = e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT));
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0084_b5c0,
        crate::ai::process_tasks::bs_simple_array_set_reserved_size(
            e,
            crate::word_as(array),
            crate::word_as(form_count)
        )
    );
    typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(this), false); words this, 0u32);

    // First pass: read every form header and match it with the live form.
    let mut index = 0u32;
    while index < e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT)) {
        let buffer = new_and_construct(e, 0x30, LOAD_FORM_BUFFER_CONSTRUCT, &[]);
        e.mem.set_u32(buffer_slot, buffer.addr());
        typed_call!(
            crate::save::FAMILY,
            0x0086_44b0,
            crate::save::load_form_buffer::bgs_load_form_buffer_load_header(
                e,
                crate::word_as(buffer),
                crate::word_as(file)
            )
        );
        let saved_type = typed_call!(
            crate::save::FAMILY,
            0x0086_65b0,
            crate::save::unloaded_form_buffer::fn_008665b0(e, crate::word_as(buffer))
        );
        let form_id = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0042_8110,
            crate::extra_data::classes::save_kind_to(
                e,
                crate::word_as(buffer),
                crate::word_as(header_flags_slot)
            )
        );
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0084_56e0,
            crate::save::changes_map::fn_008456e0(
                e,
                crate::word_as(map),
                crate::word_as(old_flags_slot),
                crate::word_as(form_id)
            )
        );
        typed_call!(
            crate::save::FAMILY,
            0x0084_56e0,
            crate::save::changes_map::fn_008456e0(
                e,
                crate::word_as(new_map),
                crate::word_as(new_flags_slot),
                crate::word_as(form_id)
            )
        );
        if read_word(e, new_flags_slot) != 0 {
            let flags = read_word(e, new_flags_slot);
            typed_call!(
                crate::game_update::FAMILY,
                0x0084_1100,
                crate::game_update::changes::or_bits(
                    e,
                    crate::word_as(old_flags_slot),
                    crate::word_as(flags)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0084_5a20,
                crate::save::changes_map::remove_changes(
                    e,
                    crate::word_as(new_map),
                    crate::word_as(form_id)
                )
            );
        }
        let header_flags = e.mem.u32(header_flags_slot);
        typed_call!(
            crate::save::FAMILY,
            0x0084_58b0,
            crate::save::changes_map::fn_008458b0(
                e,
                crate::word_as(new_map),
                crate::word_as(form_id),
                crate::word_as(header_flags)
            )
        );
        let old_flags = e.mem.u32(old_flags_slot);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0086_cf00,
            crate::main_unit::unit::fn_0086cf00(
                e,
                crate::word_as(buffer),
                crate::word_as(old_flags)
            )
        );
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_37c0,
            crate::dispatch::refs::set_date(e, crate::word_as(buffer), crate::word_as(form))
        );
        let initial_size = e
            .call(
                GAME_CHECK_INITIAL_DATA,
                &args![this, file, buffer, previous_form_id_map],
            )
            .u32();
        typed_call!(
            crate::save::FAMILY,
            0x0086_4580,
            crate::save::load_form_buffer::bgs_load_form_buffer_skip_data(
                e,
                crate::word_as(buffer),
                crate::word_as(file),
                crate::word_as(initial_size)
            )
        );
        let form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
        e.mem.set_u32(form_slot, form);
        let flags_ptr = typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce30,
            crate::extra_data::classes::buffer_flags_to(
                e,
                crate::word_as(buffer),
                crate::word_as(buffer_flags_slot)
            )
        );
        let old_flags = e.mem.u32(flags_ptr);
        e.mem.set_u32(old_flags_slot, old_flags);

        let mut remove_changes = false;
        if form == 0 {
            remove_changes = true;
        } else {
            let form_type = u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            ));
            let mismatch = form_type != saved_type
                || (e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
                    && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0);
            if mismatch {
                if typed_call!(
                    crate::save::FAMILY,
                    0x0046_9860,
                    crate::save::refs::is_created_id(
                        e,
                        crate::word_as(data_handler),
                        crate::word_as(form_id)
                    )
                ) {
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_a880,
                        bgssaveloadgame_clear_form(e, this, Ptr::new(form))
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_37c0,
                        crate::dispatch::refs::set_date(e, crate::word_as(buffer), 0u32)
                    );
                    let none = change_flags(e, 0);
                    typed_call!(
                        crate::main_unit::FAMILY,
                        0x0086_cf00,
                        crate::main_unit::unit::fn_0086cf00(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(none)
                        )
                    );
                    remove_changes = true;
                } else {
                    if u32::from(typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_1170,
                        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
                    )) != saved_type
                    {
                        warn_type_mismatch(
                            e,
                            FORM_TYPE_MISMATCH_WARNING,
                            form,
                            form_id,
                            saved_type,
                        );
                    }
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_8d90,
                        fn_00848d90(e, buffer, true)
                    );
                }
            } else {
                e.vcall(form, FORM_SLOT_REVERT, &args![buffer]);
                let old_flags = e.mem.u32(old_flags_slot);
                let header_flags = e.mem.u32(header_flags_slot);
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_1120,
                    crate::save::misc_small::fn_00841120(
                        e,
                        crate::word_as(combined_flags_slot),
                        crate::word_as(old_flags),
                        crate::word_as(header_flags),
                        crate::word_as(saved_type),
                        1u8
                    )
                );
                if read_word(e, combined_flags_slot) != 0 {
                    e.mem.set_u32(form_slot, form);
                    let combined = e.mem.u32(combined_flags_slot);
                    let handled = e
                        .call(
                            HANDLE_UNREVERTIBLE_CHANGES,
                            &args![this, form_slot, combined, 0u32],
                        )
                        .bool();
                    if !handled {
                        let reconstruct =
                            e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                        let form = e.mem.u32(form_slot);
                        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3630, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_form(e, crate::word_as(reconstruct), crate::word_as(form), crate::word_as(0u32)));
                        typed_call!(
                            crate::extra_data::FAMILY,
                            0x0042_ce50,
                            crate::extra_data::classes::set_flag_8_of_28(
                                e,
                                crate::word_as(buffer),
                                1u8
                            )
                        );
                    }
                }
                remove_changes = true;
            }
        }
        if remove_changes {
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            typed_call!(
                crate::save::FAMILY,
                0x0084_5a20,
                crate::save::changes_map::remove_changes(
                    e,
                    crate::word_as(map),
                    crate::word_as(form_id)
                )
            );
        }
        typed_call!(
            crate::ai::FAMILY,
            0x007c_b2e0,
            crate::ai::components::hitdata_update_array_reserve_slot(
                e,
                crate::word_as(array),
                crate::word_as(buffer_slot)
            )
        );
        index += 1;
    }

    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8e70,
        fn_00848e70(e, this, new_map, Ptr::new(previous_form_id_map))
    );
    typed_call!(
        crate::lights::FAMILY,
        0x00b6_0040,
        crate::lights::queue::drain_scene_nodes(e)
    );
    if previous_form_id_map != 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_73c0,
            fn_008473c0(e, Ptr::new(previous_form_id_map), 1)
        );
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8df0,
        fn_00848df0(e, Ptr::new(data_handler), 0)
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_a5b0,
        crate::save::game::fn_0084a5b0(e, crate::word_as(this))
    );
    typed_call!(
        crate::save::FAMILY,
        0x0084_6440,
        crate::save::save_file::seek_set(
            e,
            crate::word_as(file),
            crate::word_as(before_forms_position)
        )
    );

    // Second pass: load the data of every form.
    let mut index = 0u32;
    while index < e.mem.u32(header.addr().wrapping_add(HEADER_FORM_COUNT)) {
        let element = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
        );
        let buffer = Ptr::new(e.mem.u32(element));
        if engine_core::typed_call!(crate::save::FAMILY, 0x0084_8dd0, fn_00848dd0(e, buffer)) {
            let form_id = typed_call!(
                crate::facegen::FAMILY,
                0x0044_edb0,
                crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
            );
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            typed_call!(
                crate::save::FAMILY,
                0x0084_5a20,
                crate::save::changes_map::remove_changes(
                    e,
                    crate::word_as(map),
                    crate::word_as(form_id)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_44b0,
                crate::save::load_form_buffer::bgs_load_form_buffer_load_header(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(file)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4580,
                crate::save::load_form_buffer::bgs_load_form_buffer_skip_data(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(file),
                    0u32
                )
            );
            drop_form_buffer(e, array, index, buffer, zero_slot);
            index += 1;
            continue;
        }
        let form_id = typed_call!(
            crate::facegen::FAMILY,
            0x0044_edb0,
            crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
        );
        let form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
        if form == 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0044_dee0,
                crate::forms::fields::construct_zero_word(e, crate::word_as(unloaded_buffer_slot))
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_62c0,
                crate::save::unloaded_form_buffer::bgs_unloaded_form_buffer_load(
                    e,
                    crate::word_as(unloaded_buffer_slot),
                    crate::word_as(file)
                )
            );
            let word_ptr = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8110,
                crate::extra_data::classes::save_kind_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(header_flags_slot)
                )
            );
            let header_flags = e.mem.u32(word_ptr);
            let unloaded = e.mem.u32(unloaded_buffer_slot);
            let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
            typed_call!(
                crate::save::FAMILY,
                0x0084_5960,
                crate::save::changes_map::fn_00845960(
                    e,
                    crate::word_as(map),
                    crate::word_as(form_id),
                    crate::word_as(header_flags),
                    crate::word_as(unloaded)
                )
            );
        } else {
            typed_call!(
                crate::save::FAMILY,
                0x0086_44b0,
                crate::save::load_form_buffer::bgs_load_form_buffer_load_header(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(file)
                )
            );
            let saved_type = typed_call!(
                crate::save::FAMILY,
                0x0086_65b0,
                crate::save::unloaded_form_buffer::fn_008665b0(e, crate::word_as(buffer))
            );
            let mut skip = false;
            if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            )) != saved_type
            {
                warn_type_mismatch(e, FORM_TYPE_MISMATCH_WARNING, form, form_id, saved_type);
                skip = true;
            } else if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
                && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form)) == 0
            {
                skip = true;
            }
            if skip {
                let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_5a20,
                    crate::save::changes_map::remove_changes(
                        e,
                        crate::word_as(map),
                        crate::word_as(form_id)
                    )
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4580,
                    crate::save::load_form_buffer::bgs_load_form_buffer_skip_data(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(file),
                        0u32
                    )
                );
                drop_form_buffer(e, array, index, buffer, zero_slot);
                index += 1;
                continue;
            }
            let loaded = e
                .call(LOAD_FORM_BUFFER_LOAD_DATA, &args![buffer, file])
                .i32();
            if loaded < 0
                || engine_core::typed_call!(crate::save::FAMILY, 0x0084_8cf0, fn_00848cf0(e, this))
            {
                typed_call!(
                    crate::save::FAMILY,
                    0x0086_4580,
                    crate::save::load_form_buffer::bgs_load_form_buffer_skip_data(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(file),
                        0u32
                    )
                );
                drop_form_buffer(e, array, index, buffer, zero_slot);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0084_54f0,
                    crate::dispatch::refs::array_clear(e, crate::word_as(array), 1u8)
                );
                e.vcall(player, PLAYER_SLOT_RESET, &args![0u32]);
                typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(this), true); words this, 1u32);
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_8ca0,
                    fn_00848ca0(e, this, false)
                );
                return false;
            }
            let word_ptr = typed_call!(
                crate::extra_data::FAMILY,
                0x0042_8110,
                crate::extra_data::classes::save_kind_to(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(header_flags_slot)
                )
            );
            let header_flags = e.mem.u32(word_ptr);
            typed_call!(
                crate::save::FAMILY,
                0x0084_f330,
                crate::save::initial_data::bgs_save_load_initial_data_load_initial_data(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(form),
                    crate::word_as(header_flags)
                )
            );
            let loaded_form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
            if loaded_form != 0
                && !engine_core::typed_call!(crate::save::FAMILY, 0x0084_8cf0, fn_00848cf0(e, this))
            {
                typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(form), 1u8); words form, 1u32);
                e.vcall(form, FORM_SLOT_LOAD, &args![buffer]);
            }
        }
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_8d50,
            bgsloadgamebuffer_delete_buffer(e, buffer)
        );
        index += 1;
    }

    let trailer_offset = e.mem.u32(header.addr().wrapping_add(0x20));
    typed_call!(
        crate::save::FAMILY,
        0x0084_6490,
        crate::save::save_file::seek_current(
            e,
            crate::word_as(file),
            crate::word_as(trailer_offset)
        )
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_8d10, fn_00848d10(e));
    // By address: the half-loaded actor row (crates/host) wraps the second pass.
    e.call(0x0084_92b0, &args![this, 1u32]);
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_8d30, fn_00848d30(e));
    let second_block = e.mem.u32(header.addr().wrapping_add(0x18));
    typed_call!(
        crate::save::FAMILY,
        0x0084_bc20,
        crate::save::game::fn_0084bc20(e, crate::word_as(file), crate::word_as(second_block))
    );
    e.mem
        .set_u8(this.addr().wrapping_add(GAME_CURRENT_MINOR_VERSION), 0xff);
    typed_call!(
        crate::save::FAMILY,
        0x0085_0b40,
        crate::save::manager_ops::fn_00850b40(e, crate::word_as(save_name))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(manager + 0x30),
            crate::word_as(save_name),
            crate::word_as(0u32)
        )
    );
    // The seam here (`0x00848C3C`, ADR-0016): the script extender's load callbacks (xNVSE's
    // `LoadGameHook`); words: the save's name.
    e.site(0x0084_8c3c, &[name]);
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    e.call(
        HISTORY_ADD_NOTE,
        &args![history, FINISHED_LOADING_NOTE, name],
    );
    typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(this), true); words this, 1u32);
    typed_call!(
        crate::save::FAMILY,
        0x0086_7a20,
        crate::save::calendar::fn_00867a20(e, crate::word_as(CALENDAR))
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8ca0,
        fn_00848ca0(e, this, false)
    );
    true
}

// ---- The load's flags, buffers and change passes ---------------------------

// Typed from 00848ca0
/// Sets (`on`) or clears bit 1 (mask 2) of `[+0x244]`: the load is running.
pub fn fn_00848ca0(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 2, on);
}

// Typed from 00848cf0
/// Tests bit 7 (mask 0x80) of `[+0x244]`.
pub fn fn_00848cf0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(GAME_GLOBAL_FLAGS)) & 0x80 != 0
}

// Typed from 00848d10
/// Runs the global data loader `0084bfb0(0, 0xc)` (cdecl).
pub fn fn_00848d10(e: &mut Engine) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_bfb0,
        crate::save::global_data::fn_0084bfb0(e, 0u32, 0xcu32)
    );
}

// Typed from 00848d30
/// Runs the global data loader `0084c110(0, 0xc)` (cdecl).
pub fn fn_00848d30(e: &mut Engine) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_c110,
        crate::save::global_data::fn_0084c110(e, 0u32, 0xcu32)
    );
}

// Typed from 00848d50
pub fn bgsloadgamebuffer_delete_buffer(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_DATA));
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(data))
    );
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_DATA), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_SIZE), 0);
    e.mem
        .set_u32(this.addr().wrapping_add(LOAD_GAME_BUFFER_POSITION), 0);
}

// Typed from 00848d90
pub fn fn_00848d90(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 1, on);
}

// Typed from 00848dd0
/// Tests bit 0 (mask 1) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00848dd0(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS)) & 1 != 0
}

// Typed from 00848df0
/// Sets the byte at +0x621 of the data handler (`bDontRemoveIDs`).
pub fn fn_00848df0(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(
        this.addr().wrapping_add(DATA_HANDLER_DONT_REMOVE_IDS),
        value,
    );
}

// Typed from 00848e10
/// Clears the word at +0xd68 of the player and the list at its +0x5fc (`00470470`).
pub fn fn_00848e10(e: &mut Engine, player: Ptr) {
    e.mem.set_u32(player.addr().wrapping_add(0xd68), 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(player.byte_add(0x5fc)))
    );
}

// Typed from 00848e40
pub fn fn_00848e40(e: &mut Engine, value: u8) {
    let object = e.global::<u32>(MENU_OBJECT);
    if object != 0 {
        typed_call!(crate::interface::FAMILY, 0x0075_f6f0, crate::interface::methods::creditsmenu_set_step(e, crate::word_as(object), 0x2000_0000u32, crate::word_as(u32::from(value))); words object, 0x2000_0000u32, u32::from(value));
    }
}

// Typed from 00848e70
pub fn fn_00848e70(e: &mut Engine, this: Ptr, changes_map: Ptr, form_id_map: Ptr) {
    let mut map = changes_map;
    if map.is_null() {
        map = new_and_construct(e, 0x10, CHANGES_MAP_CONSTRUCT, &[]);
    }
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let world = e.global::<u32>(WORLD);
    let slots = e.mem.alloc(0x40);
    let position_slot = slots;
    let key_slot = slots + 4;
    let value_slot = slots + 8;
    let form_slot = slots + 12;
    let flags_slot = slots + 16;
    let entry_word_slot = slots + 20;
    let entry_out_slot = slots + 24;
    let cell_slot = slots + 28;
    let place_slot = slots + 32;
    let initial_data = e.mem.alloc(0x30);
    let buffer = e.mem.alloc(0x30);

    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let first = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(current))
    );
    e.mem.set_u32(position_slot, first);
    while e.mem.u32(position_slot) != 0 {
        e.mem.set_u32(key_slot, 0);
        e.mem.set_u32(value_slot, 0);
        let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::pathing::FAMILY,
            0x006b_7f20,
            crate::pathing::navmesh_info_map::map_step(
                e,
                crate::word_as(current),
                crate::word_as(position_slot),
                crate::word_as(key_slot),
                crate::word_as(value_slot)
            )
        );
        let key = e.mem.u32(key_slot);
        let value = e.mem.u32(value_slot);
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(key))
        );
        e.mem.set_u32(form_slot, form);
        if form != 0 {
            if typed_call!(
                crate::save::FAMILY,
                0x0046_9860,
                crate::save::refs::is_created_id(
                    e,
                    crate::word_as(data_handler),
                    crate::word_as(key)
                )
            ) {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a880,
                    bgssaveloadgame_clear_form(e, this, Ptr::new(form))
                );
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_5a20,
                    crate::save::changes_map::remove_changes(
                        e,
                        crate::word_as(map),
                        crate::word_as(key)
                    )
                );
                continue;
            }
            typed_call!(
                crate::save::FAMILY,
                0x0086_43b0,
                crate::save::load_form_buffer::construct(e, crate::word_as(buffer))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_37c0,
                crate::dispatch::refs::set_date(e, crate::word_as(buffer), crate::word_as(form))
            );
            let stored_flags = e.mem.u32(value);
            typed_call!(
                crate::main_unit::FAMILY,
                0x0086_cf00,
                crate::main_unit::unit::fn_0086cf00(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(stored_flags)
                )
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9240,
                fn_00849240(e, Ptr::new(buffer), true)
            );
            e.vcall(form, FORM_SLOT_REVERT, &args![buffer]);
            let form_type = u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
            ));
            let none = change_flags(e, 0);
            let stored_flags = e.mem.u32(value);
            typed_call!(
                crate::save::FAMILY,
                0x0084_1120,
                crate::save::misc_small::fn_00841120(
                    e,
                    crate::word_as(flags_slot),
                    crate::word_as(stored_flags),
                    crate::word_as(none),
                    crate::word_as(form_type),
                    0u8
                )
            );
            if read_word(e, flags_slot) != 0 {
                let flags = e.mem.u32(flags_slot);
                let handled = e
                    .call(
                        HANDLE_UNREVERTIBLE_CHANGES,
                        &args![this, form_slot, flags, 1u32],
                    )
                    .bool();
                let form_now = e.mem.u32(form_slot);
                if !handled && form_now != 0 {
                    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3630, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_form(e, crate::word_as(reconstruct), crate::word_as(form_now), crate::word_as(8u32)));
                }
            }
            let form_now = e.mem.u32(form_slot);
            if form_now != 0
                && typed_call!(
                    crate::save::FAMILY,
                    0x0084_0f70,
                    crate::save::misc_small::fn_00840f70(
                        e,
                        crate::word_as(value),
                        crate::word_as(form_now)
                    )
                )
            {
                let stored_flags = e.mem.u32(value);
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0084_57b0,
                    crate::game_update::changes::add_change_flags(
                        e,
                        crate::word_as(map),
                        crate::word_as(key),
                        crate::word_as(stored_flags)
                    )
                );
            }
            typed_call!(
                crate::magic::FAMILY,
                0x0081_db90,
                crate::magic::projectiles::load_game_buffer_destruct_entry(
                    e,
                    crate::word_as(buffer)
                )
            );
        } else if !form_id_map.is_null() {
            let stored_buffer = e.mem.u32(value.wrapping_add(4));
            e.mem.set_u32(entry_word_slot, stored_buffer);
            if read_word(e, entry_word_slot) != 0 {
                let stored_flags = e.mem.u32(value);
                let inner = engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_9220,
                    fn_00849220(e, Ptr::new(entry_word_slot))
                );
                let kind = e
                    .call(INITIAL_DATA_KIND, &args![key, inner, stored_flags])
                    .u32();
                if kind == 6 {
                    let previous_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
                    e.mem.set_u32(
                        this.addr().wrapping_add(GAME_FORM_ID_MAP),
                        form_id_map.addr(),
                    );
                    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
                    typed_call!(
                        crate::save::FAMILY,
                        0x0084_5760,
                        crate::save::changes_map::fn_00845760(
                            e,
                            crate::word_as(current),
                            crate::word_as(entry_out_slot),
                            crate::word_as(key)
                        )
                    );
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_9280,
                        fn_00849280(e, Ptr::new(initial_data))
                    );
                    let advanced = e
                        .call(UNLOADED_FORM_BUFFER_ADVANCED, &args![entry_out_slot])
                        .u32();
                    typed_call!(crate::save::FAMILY, 0x0084_e930, crate::save::initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov3(e, crate::word_as(advanced), crate::word_as(kind), crate::word_as(initial_data)));
                    e.mem.set_u32(cell_slot, 0);
                    e.mem.set_u32(place_slot, 0);
                    typed_call!(crate::save::FAMILY, 0x0084_e6a0, crate::save::initial_data::reference_initial_data_get_original_location_cell_and_world(e, crate::word_as(initial_data), crate::word_as(cell_slot), crate::word_as(place_slot)));
                    let cell = e.mem.u32(cell_slot);
                    if cell != 0
                        && typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0045_11e0,
                            crate::cell_refs::attach::is_cell_loaded(
                                e,
                                crate::word_as(world),
                                crate::word_as(cell),
                                0u8
                            )
                        )
                    {
                        let reconstruct =
                            e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                        engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3750, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference(e, crate::word_as(reconstruct), crate::word_as(cell), crate::word_as(key), crate::word_as(8u32)));
                    }
                    e.mem
                        .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), previous_map);
                }
            }
        }
    }
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_39e0,
        crate::main_unit::resource_management::reconstruct_all_files(
            e,
            crate::word_as(reconstruct)
        )
    );
    let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_35a0,
        crate::main_unit::resource_management::delete_file_maps(e, crate::word_as(reconstruct))
    );
    let current = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    delete_virtual(e, Ptr::new(current));
    e.mem
        .set_u32(this.addr().wrapping_add(GAME_CHANGES_MAP), map.addr());
    for block in [buffer, initial_data, slots] {
        e.mem.free(block);
    }
}

// Typed from 00849220
pub fn fn_00849220(e: &mut Engine, this: Ptr) -> u32 {
    let inner = e.mem.u32(this.addr());
    typed_call!(
        crate::save::FAMILY,
        0x0085_3640,
        crate::save::structs::fn_00853640(e, crate::word_as(inner))
    )
}

// Typed from 00849240
/// Sets (`on`) or clears bit 2 (mask 4) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00849240(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 4, on);
}

// Typed from 00849280
pub fn fn_00849280(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x14))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, this.byte_add(0x20))
    );
    this
}

// Typed from 00849540
/// Sets (`on`) or clears bit 3 (mask 8) of `[+0x244]`: the unload pass is running.
pub fn fn_00849540(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(GAME_GLOBAL_FLAGS), 8, on);
}

// Typed from 00849590
/// Tests bit 4 (mask 0x10) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_00849590(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS)) & 0x10 != 0
}

// Typed from 008495b0
/// Sets the word at +0x68 of the I/O manager to 5.
pub fn fn_008495b0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr().wrapping_add(0x68), 5);
}

// Typed from 008495d0
pub fn bgssaveloadgame_load_form(e: &mut Engine, this: Ptr, form: Ptr) {
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(this))
    ) {
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(map), crate::word_as(form_id))
    );
    if entry == 0 || read_word(e, entry.wrapping_add(4)) == 0 {
        return;
    }
    let stored_type = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_9220,
        fn_00849220(e, Ptr::new(entry + 4))
    );
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    )) != stored_type
    {
        warn_type_mismatch(
            e,
            LOAD_ERROR_TYPE_MISMATCH_WARNING,
            form.addr(),
            form_id,
            stored_type,
        );
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0084_5a20,
            crate::save::changes_map::remove_changes(
                e,
                crate::word_as(map),
                crate::word_as(form_id)
            )
        );
        return;
    }
    let previous_thread_flag = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let load_buffer = e
        .call(UNLOADED_FORM_BUFFER_CREATE_LOAD_BUFFER, &args![entry + 4])
        .u32();
    typed_call!(
        crate::lockfree::FAMILY,
        0x0066_65a0,
        crate::lockfree::node::clear_marked_pointer(e, crate::word_as(entry + 4))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_37c0,
        crate::dispatch::refs::set_date(e, crate::word_as(load_buffer), crate::word_as(form))
    );
    let header_flags = e.mem.u32(entry);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_8130,
        crate::extra_data::classes::set_save_kind(
            e,
            crate::word_as(load_buffer),
            crate::word_as(header_flags)
        )
    );
    typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(form), 1u8); words form, 1u32);
    let header_flags = e.mem.u32(entry);
    typed_call!(
        crate::save::FAMILY,
        0x0084_f330,
        crate::save::initial_data::bgs_save_load_initial_data_load_initial_data(
            e,
            crate::word_as(load_buffer),
            crate::word_as(form),
            crate::word_as(header_flags)
        )
    );
    e.vcall(form.addr(), FORM_SLOT_LOAD, &args![load_buffer]);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8d50,
        bgsloadgamebuffer_delete_buffer(e, Ptr::new(load_buffer))
    );
    let slot = e.mem.alloc(4);
    e.mem.set_u32(slot, load_buffer);
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(this.byte_add(GAME_FORM_BUFFER_ARRAY)),
            crate::word_as(slot)
        )
    );
    e.mem.free(slot);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_23f0,
        crate::forms::inventory_updates::tesdatahandler_clear(
            e,
            crate::word_as(this),
            crate::word_as(u32::from(previous_thread_flag))
        )
    );
}

// Typed from 00849730
pub fn bgssaveloadgame_unload_form(e: &mut Engine, this: Ptr, form: Ptr, force: bool) {
    let guard = e.mem.alloc(8);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(guard),
            0x11u32,
            1u8,
            crate::word_as(SOURCE_PATH),
            0x37eu32
        )
    );
    unload_form_body(e, this, form, force);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(guard))
    );
    e.mem.free(guard);
}

/// Whether `UnloadForm` goes on with `form`. JIP LN NVSE's G45 (the row `NV_JIP_GAME_PATCHES`)
/// replaces the call: a temporary form (and a projectile that says so) is not written. The seam
/// is asked with the game and the form and answers the byte. With the word's `FIXES` bit clear:
/// one load, then the exe's call.
#[inline]
fn should_save_unloaded_form(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    if e.jip_patches() & engine_core::extend::jip_patches::FIXES != 0 {
        if let Some(answer) = e.site(0x0084_97cd, &[this.addr(), form.addr()]) {
            return low_byte(answer) != 0;
        }
    }
    typed_call!(
        crate::save::FAMILY,
        0x0084_9a90,
        crate::save::game::fn_00849a90(e, crate::word_as(this), crate::word_as(form))
    )
}

/// The body of [`bgssaveloadgame_unload_form`] between the scope guard's construction and
/// destruction.
fn unload_form_body(e: &mut Engine, this: Ptr, form: Ptr, force: bool) {
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(this))
    ) && !force
    {
        return;
    }
    let data_handler = e.global::<u32>(DATA_HANDLER);
    if (typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
    ) != 0)
    {
        return;
    }
    if !should_save_unloaded_form(e, this, form) {
        return;
    }
    let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(map), crate::word_as(form_id))
    );
    if entry == 0 {
        return;
    }
    if read_word(e, entry.wrapping_add(4)) != 0 {
        let name = e.vcall(form.addr(), FORM_SLOT_NAME, &args![]).u32();
        e.call(
            SAVE_GAME_WARNING,
            &args![UNLOAD_HAS_BUFFER_WARNING, name, form_id],
        );
        return;
    }
    let manager = e.global::<u32>(MANAGER_INSTANCE);
    let buffer = e.mem.alloc(0x24);
    let word_slot = e.mem.alloc(4);
    let flags_slot = e.mem.alloc(4);
    typed_call!(
        crate::save::FAMILY,
        0x0086_59c0,
        crate::save::save_form_buffer::construct(e, crate::word_as(buffer))
    );
    let minor = typed_call!(
        crate::save::FAMILY,
        0x0085_1110,
        crate::save::manager::fn_00851110(e, crate::word_as(manager))
    );
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ));
    let stored_flags = e.mem.u32(entry);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ad0,
        crate::save::save_form_buffer::fn_00865ad0(
            e,
            crate::word_as(buffer),
            crate::word_as(form_id),
            crate::word_as(stored_flags),
            crate::word_as(form_type),
            crate::word_as(minor)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9c0,
        crate::forms::object::set_word_20(e, crate::word_as(buffer), crate::word_as(form))
    );
    e.vcall(form.addr(), FORM_SLOT_CHECK_SAVE_GAME, &args![buffer]);
    let header_flags = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_8110,
        crate::extra_data::classes::save_kind_to(
            e,
            crate::word_as(buffer),
            crate::word_as(word_slot)
        )
    );
    let header_flags = read_word(e, header_flags);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_7cd0,
        fn_00847cd0(e, Ptr::new(entry), Ptr::new(flags_slot), header_flags)
    );
    if read_word(e, flags_slot) != 0 {
        let map = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        let flags = e.mem.u32(flags_slot);
        if typed_call!(
            crate::save::FAMILY,
            0x0084_5a80,
            crate::save::changes_map::fn_00845a80(
                e,
                crate::word_as(map),
                crate::word_as(form_id),
                crate::word_as(flags)
            )
        ) {
            typed_call!(
                crate::save::FAMILY,
                0x0084_7dd0,
                crate::save::manager_ops::fn_00847dd0(e, crate::word_as(buffer))
            );
            e.mem.free(flags_slot);
            e.mem.free(word_slot);
            e.mem.free(buffer);
            return;
        }
    }
    let stored_flags = e.mem.u32(entry);
    let kind = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::save::FAMILY,
        0x0084_eb80,
        crate::save::initial_data::bgs_save_load_initial_data_save_initial_data(
            e,
            crate::word_as(buffer),
            crate::word_as(form),
            crate::word_as(stored_flags)
        )
    ))
    .i32();
    e.vcall(form.addr(), FORM_SLOT_SAVE, &args![buffer]);
    typed_call!(
        crate::save::FAMILY,
        0x0086_6570,
        crate::save::unloaded_form_buffer::fn_00866570(
            e,
            crate::word_as(entry + 4),
            crate::word_as(buffer)
        )
    );
    if kind == 5 || kind == 6 {
        let references_map = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(form))
        );
        let world_space = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5d70,
            crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                e,
                crate::word_as(form)
            )
        );
        if cell != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
        {
            let cell_word = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, cell));
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9a70,
                fn_00849a70(e, Ptr::new(references_map), cell_word, form_id)
            );
            if kind == 6 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_9a50,
                    fn_00849a50(e, Ptr::new(references_map), form_id)
                );
            }
        } else if world_space != 0 {
            let place = e.vcall(form.addr(), REFERENCE_SLOT_PLACE, &args![]).u32();
            let world_word =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, world_space));
            typed_call!(
                crate::save::FAMILY,
                0x0085_2c00,
                crate::save::references_map::add_reference_to_world_cell_array_map(
                    e,
                    crate::word_as(references_map),
                    crate::word_as(world_word),
                    crate::word_as(form_id),
                    crate::word_as(place)
                )
            );
            if kind == 6 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_9a50,
                    fn_00849a50(e, Ptr::new(references_map), form_id)
                );
            }
        } else {
            let name = e.vcall(form.addr(), FORM_SLOT_NAME, &args![]).u32();
            e.call(
                SAVE_GAME_WARNING,
                &args![UNLOAD_NO_PLACE_WARNING, name, form_id],
            );
        }
    }
    typed_call!(
        crate::save::FAMILY,
        0x0084_7dd0,
        crate::save::manager_ops::fn_00847dd0(e, crate::word_as(buffer))
    );
    e.mem.free(flags_slot);
    e.mem.free(word_slot);
    e.mem.free(buffer);
}

// Typed from 00849a50
pub fn fn_00849a50(e: &mut Engine, this: Ptr, id: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(this),
            crate::word_as(id),
            crate::word_as(id)
        )
    );
}

// Typed from 00849a70
pub fn fn_00849a70(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    typed_call!(
        crate::pathing::FAMILY,
        0x0085_2950,
        crate::pathing::los_map::add_to_key_array(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 00849a90
pub fn fn_00849a90(e: &mut Engine, _this: Ptr, form: Ptr) -> bool {
    if typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    ) {
        return false;
    }
    if e.vcall(form.addr(), FORM_SLOT_IS_REFERENCE, &args![])
        .bool()
        && e.vcall(form.addr(), REFERENCE_SLOT_UNLOAD_TEST_A, &args![])
            .bool()
        && !e
            .vcall(form.addr(), REFERENCE_SLOT_UNLOAD_TEST_B, &args![])
            .bool()
    {
        return false;
    }
    true
}

// Typed from 00849b10
pub fn bgssaveloadgame_load_cell(e: &mut Engine, this: Ptr, cell: Ptr) {
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(this))
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_95d0,
        bgssaveloadgame_load_form(e, this, cell)
    );
    e.with_stack(0x34, |e, pending| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_33d0,
            crate::main_unit::operations::bgsreconstructformsinallfilesmap_constructor(
                e,
                crate::word_as(pending)
            )
        );
        let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0085_2d20,
            crate::save::references_map::load_references_for_cell(
                e,
                crate::word_as(references),
                crate::word_as(cell),
                crate::word_as(pending)
            )
        );
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_9c00, fn_00849c00(e, this, true));
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_39e0,
            crate::main_unit::resource_management::reconstruct_all_files(
                e,
                crate::word_as(pending)
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_9c00,
            fn_00849c00(e, this, false)
        );
        let count =
            engine_core::typed_call!(crate::save::FAMILY, 0x0084_9c80, fn_00849c80(e, pending));
        for index in 0..count {
            let reference = engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9ca0,
                fn_00849ca0(e, pending, index)
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_95d0,
                bgssaveloadgame_load_form(e, this, Ptr::new(reference))
            );
        }
        typed_call!(
            crate::main_unit::FAMILY,
            0x0084_34d0,
            crate::main_unit::operations::bgs_reconstruct_forms_in_all_files_map_destructor(
                e,
                crate::word_as(pending)
            )
        );
    });
}

// Typed from 00849c00
/// Sets (`on`) or clears bit 1 (mask 2) of the per-thread flag word at +0x294 of the TLS block.
/// `this` is not read.
pub fn fn_00849c00(e: &mut Engine, _this: Ptr, on: bool) {
    let word = e.tls() + THREAD_FLAGS_OFFSET;
    update_flag(e, word, 2, on);
}

// Typed from 00849c80
pub fn fn_00849c80(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3bb0,
        crate::main_unit::methods::bgsreconstructformsinallfilesmap_get_offset(
            e,
            crate::word_as(this.byte_add(0x10))
        )
    )
}

// Typed from 00849ca0
/// The reference at `index` of a reconstruct map: `00843330` on its list at +0x10.
pub fn fn_00849ca0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3330,
        crate::main_unit::resource_management::form_entry_at(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(index)
        )
    ))
    .u32()
}

// Typed from 00849cc0
/// `00849ce0` on the references map (`[+0x10]`).
pub fn fn_00849cc0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_9ce0,
        fn_00849ce0(e, Ptr::new(references), id)
    )
}

// Typed from 00849ce0
pub fn fn_00849ce0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        (typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(this),
                crate::word_as(id),
                crate::word_as(slot)
            )
        ) != 0)
    })
}

// ---- The initial data check ------------------------------------------------

/// The slots of `CheckInitialData`'s stack frame, as offsets into the block the entry point
/// allocates.
const CHECK_HEADER_FLAGS: u32 = 0x00;
const CHECK_OLD_FLAGS: u32 = 0x04;
const CHECK_CELL: u32 = 0x08;
const CHECK_WORLD: u32 = 0x0c;
const CHECK_COMBINED_FLAGS: u32 = 0x10;
const CHECK_ENTRY: u32 = 0x14;
const CHECK_LOCATION_FORM: u32 = 0x18;
const CHECK_POSITION: u32 = 0x20;
const CHECK_ROTATION: u32 = 0x30;
const CHECK_INITIAL_DATA: u32 = 0x40;
const CHECK_SECOND_INITIAL_DATA: u32 = 0x70;

// Typed from 00849d00
pub fn bgssaveloadgame_check_initial_data(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    buffer: Ptr,
    id_map: Ptr,
) -> u32 {
    e.with_stack(0xe0, |e, frame| {
        check_initial_data_body(e, this, file, buffer, id_map, frame.addr())
    })
}

fn check_initial_data_body(
    e: &mut Engine,
    this: Ptr,
    file: Ptr,
    buffer: Ptr,
    id_map: Ptr,
    frame: u32,
) -> u32 {
    let world = e.global::<u32>(WORLD);
    let player = e.global::<u32>(PLAYER);
    let header_flags_slot = frame + CHECK_HEADER_FLAGS;
    let old_flags_slot = frame + CHECK_OLD_FLAGS;
    let cell_slot = frame + CHECK_CELL;
    let world_slot = frame + CHECK_WORLD;
    let init = frame + CHECK_INITIAL_DATA;
    let mut result = 0u32;
    let form_type = typed_call!(
        crate::save::FAMILY,
        0x0086_65b0,
        crate::save::unloaded_form_buffer::fn_008665b0(e, crate::word_as(buffer))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_8110,
        crate::extra_data::classes::save_kind_to(
            e,
            crate::word_as(buffer),
            crate::word_as(header_flags_slot)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce30,
        crate::extra_data::classes::buffer_flags_to(
            e,
            crate::word_as(buffer),
            crate::word_as(old_flags_slot)
        )
    );
    let header_flags = e.mem.u32(header_flags_slot);
    let old_flags = e.mem.u32(old_flags_slot);
    let id = typed_call!(
        crate::facegen::FAMILY,
        0x0044_edb0,
        crate::facegen::keyframe::word_at_10(e, crate::word_as(buffer))
    );
    let mut form = e.vcall(buffer.addr(), BUFFER_SLOT_GET_FORM, &args![]).u32();
    let kind = e
        .call(INITIAL_DATA_KIND, &args![id, form_type, header_flags])
        .u32();
    if kind == 5 || kind == 6 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_9280,
            fn_00849280(e, Ptr::new(init))
        );
        result = e
            .call(LOAD_INITIAL_DATA_FROM_FILE, &args![file, kind, init])
            .u32();
        let mut owner = 0u32;
        if form != 0 {
            let mut mismatch = false;
            if !e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool() {
                mismatch = kind == 5;
            } else {
                owner = form;
                if kind == 5 {
                    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, owner));
                    let base_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, base));
                    if base_id != e.mem.u32(init.wrapping_add(4)) {
                        mismatch = true;
                    }
                }
            }
            if mismatch {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a880,
                    bgssaveloadgame_clear_form(e, this, Ptr::new(form))
                );
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_37c0,
                    crate::dispatch::refs::set_date(e, crate::word_as(buffer), 0u32)
                );
                let none = change_flags(e, 0);
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0086_cf00,
                    crate::main_unit::unit::fn_0086cf00(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(none)
                    )
                );
                form = 0;
                owner = 0;
            }
        }
        e.mem.set_u32(cell_slot, 0);
        e.mem.set_u32(world_slot, 0);
        typed_call!(
            crate::save::FAMILY,
            0x0084_e610,
            crate::save::initial_data::reference_initial_data_get_location_cell_and_world(
                e,
                crate::word_as(init),
                crate::word_as(cell_slot),
                crate::word_as(world_slot)
            )
        );
        let cell = e.mem.u32(cell_slot);
        let place_loaded = cell != 0
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell),
                    0u8
                )
            );
        let flag_two = e.mem.u8(init.wrapping_add(0x2c)) & 2 != 0;
        let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
        if place_loaded || flag_two {
            if kind == 5 {
                if form != 0 {
                    let combined = frame + CHECK_COMBINED_FLAGS;
                    typed_call!(
                        crate::save::FAMILY,
                        0x0084_1120,
                        crate::save::misc_small::fn_00841120(
                            e,
                            crate::word_as(combined),
                            crate::word_as(old_flags),
                            crate::word_as(header_flags),
                            crate::word_as(form_type),
                            1u8
                        )
                    );
                    if read_word(e, combined) != 0 {
                        engine_core::typed_call!(
                            crate::save::FAMILY,
                            0x0084_a9f0,
                            bgssaveloadgame_delete_form(e, this, Ptr::new(form))
                        );
                        form = 0;
                        let none = change_flags(e, 0);
                        typed_call!(
                            crate::main_unit::FAMILY,
                            0x0086_cf00,
                            crate::main_unit::unit::fn_0086cf00(
                                e,
                                crate::word_as(buffer),
                                crate::word_as(none)
                            )
                        );
                    }
                }
                form = typed_call!(
                    crate::save::FAMILY,
                    0x0084_f8e0,
                    crate::save::initial_data::bgs_save_load_initial_data_create_reference(
                        e,
                        crate::word_as(id),
                        crate::word_as(init),
                        crate::word_as(form)
                    )
                )
                .addr();
                if form != 0 {
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_37c0,
                        crate::dispatch::refs::set_date(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(form)
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_8d90,
                        fn_00848d90(e, buffer, true)
                    );
                }
            } else if kind == 6 && form == 0 {
                // The slots are not cleared again, so `0084e6a0` starts from the cell and world
                // `0084e610` left in them (it writes nothing for a form that is not a cell or
                // worldspace).
                typed_call!(crate::save::FAMILY, 0x0084_e6a0, crate::save::initial_data::reference_initial_data_get_original_location_cell_and_world(e, crate::word_as(init), crate::word_as(cell_slot), crate::word_as(world_slot)));
                let original_cell = e.mem.u32(cell_slot);
                if original_cell != 0 {
                    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3750, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference(e, crate::word_as(reconstruct), crate::word_as(original_cell), crate::word_as(id), crate::word_as(0u32)));
                } else {
                    let original_world = e.mem.u32(world_slot);
                    let x = e.mem.u32(init.wrapping_add(0xc));
                    let y = e.mem.u32(init.wrapping_add(0x10));
                    engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_38b0, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference_ov2(e, crate::word_as(reconstruct), crate::word_as(original_world), crate::word_as(x), crate::word_as(y), crate::word_as(id), crate::word_as(0u32)));
                }
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce50,
                    crate::extra_data::classes::set_flag_8_of_28(e, crate::word_as(buffer), 1u8)
                );
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a360,
                    fn_0084a360(e, buffer, true)
                );
            }
            return result;
        }
        // The place is not loaded and the data does not insist on it.
        if owner != 0
            && (typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_53d0,
                crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(owner))
            ) || owner == player)
        {
            return result;
        }
        let references = e.mem.u32(this.addr().wrapping_add(GAME_REFERENCES_MAP));
        let first_word = e.mem.u32(init);
        if cell != 0
            && typed_call!(
                crate::game_update::FAMILY,
                0x0042_5fd0,
                crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
            )
        {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9a70,
                fn_00849a70(e, Ptr::new(references), first_word, id)
            );
            if kind == 6 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_9a50,
                    fn_00849a50(e, Ptr::new(references), id)
                );
            }
        } else if e.mem.u32(world_slot) != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0085_2c00,
                crate::save::references_map::add_reference_to_world_cell_array_map(
                    e,
                    crate::word_as(references),
                    crate::word_as(first_word),
                    crate::word_as(id),
                    crate::word_as(init + 0x14)
                )
            );
            if kind == 6 {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_9a50,
                    fn_00849a50(e, Ptr::new(references), id)
                );
            }
        } else {
            let name = if kind == 5 { TEXT_CREATED } else { TEXT_MOVED };
            e.call(
                SAVE_GAME_WARNING,
                &args![MISSING_PLACE_WARNING, first_word, name],
            );
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_8d90,
                fn_00848d90(e, buffer, true)
            );
        }
        if owner != 0 {
            let parent = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(owner))
            );
            if parent != 0 {
                let parent = typed_call!(
                    crate::ai_queries::FAMILY,
                    0x008d_6f30,
                    crate::ai_queries::queries::word_at_40(e, crate::word_as(owner))
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_ca90,
                    crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                        e,
                        crate::word_as(parent),
                        crate::word_as(owner)
                    )
                );
            }
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_a9f0,
                bgssaveloadgame_delete_form(e, this, Ptr::new(form))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_37c0,
                crate::dispatch::refs::set_date(e, crate::word_as(buffer), 0u32)
            );
        }
        return result;
    }
    let second_kind = e
        .call(INITIAL_DATA_KIND, &args![id, form_type, old_flags])
        .u32();
    if second_kind != 6 {
        return result;
    }
    if form == 0 {
        let entry_slot = frame + CHECK_ENTRY;
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0084_5760,
            crate::save::changes_map::fn_00845760(
                e,
                crate::word_as(changes),
                crate::word_as(entry_slot),
                crate::word_as(id)
            )
        );
        if read_word(e, entry_slot) != 0 {
            let second_init = frame + CHECK_SECOND_INITIAL_DATA;
            let saved_map = e.mem.u32(this.addr().wrapping_add(GAME_FORM_ID_MAP));
            e.mem
                .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), id_map.addr());
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_9280,
                fn_00849280(e, Ptr::new(second_init))
            );
            let advanced = e
                .call(UNLOADED_FORM_BUFFER_ADVANCED, &args![entry_slot])
                .u32();
            typed_call!(
                crate::save::FAMILY,
                0x0084_e930,
                crate::save::initial_data::bgs_save_load_initial_data_load_initial_data_struct_ov3(
                    e,
                    crate::word_as(advanced),
                    crate::word_as(second_kind),
                    crate::word_as(second_init)
                )
            );
            e.mem.set_u32(cell_slot, 0);
            e.mem.set_u32(world_slot, 0);
            typed_call!(crate::save::FAMILY, 0x0084_e6a0, crate::save::initial_data::reference_initial_data_get_original_location_cell_and_world(e, crate::word_as(second_init), crate::word_as(cell_slot), crate::word_as(world_slot)));
            let cell = e.mem.u32(cell_slot);
            if cell != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(world),
                        crate::word_as(cell),
                        0u8
                    )
                )
            {
                let reconstruct = e.mem.u32(this.addr().wrapping_add(GAME_RECONSTRUCT_FORMS));
                engine_core::typed_call!(crate::main_unit::FAMILY, 0x0084_3750, crate::main_unit::resource_management::bgs_reconstruct_forms_in_all_files_map_add_reference(e, crate::word_as(reconstruct), crate::word_as(cell), crate::word_as(id), crate::word_as(0u32)));
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0042_ce50,
                    crate::extra_data::classes::set_flag_8_of_28(e, crate::word_as(buffer), 1u8)
                );
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a360,
                    fn_0084a360(e, buffer, true)
                );
            }
            e.mem
                .set_u32(this.addr().wrapping_add(GAME_FORM_ID_MAP), saved_map);
        }
    } else if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_53d0,
            crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(form))
        )
    {
        // The reference's own location (the three words at `DEFAULT_POSITION` are what the call
        // starts from) must be in a loaded cell.
        let location_slot = frame + CHECK_LOCATION_FORM;
        let position = frame + CHECK_POSITION;
        let rotation = frame + CHECK_ROTATION;
        e.mem.set_u32(location_slot, 0);
        for offset in [0u32, 4, 8] {
            let value = e.global::<u32>(DEFAULT_POSITION + offset);
            e.mem.set_u32(position + offset, value);
            e.mem.set_u32(rotation + offset, value);
        }
        let mut remove = false;
        if !e
            .vcall(
                form,
                REFERENCE_SLOT_LOCATION,
                &args![position, rotation, location_slot, 0u32],
            )
            .bool()
        {
            remove = true;
        } else {
            let location = e.mem.u32(location_slot);
            let place = if u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1170,
                crate::dispatch::form_words::byte_at_4(e, crate::word_as(location))
            )) == 0x41
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_7550,
                    crate::cell_refs::components::tes_world_space_get_cell_from_world_coord(
                        e,
                        crate::word_as(location),
                        crate::word_as(position)
                    )
                )
                .addr()
            } else {
                location
            };
            if place == 0
                || !typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_11e0,
                    crate::cell_refs::attach::is_cell_loaded(
                        e,
                        crate::word_as(world),
                        crate::word_as(place),
                        0u8
                    )
                )
            {
                remove = true;
            }
        }
        if remove {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0084_a9f0,
                bgssaveloadgame_delete_form(e, this, Ptr::new(form))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_37c0,
                crate::dispatch::refs::set_date(e, crate::word_as(buffer), 0u32)
            );
            let none = change_flags(e, 0);
            typed_call!(
                crate::main_unit::FAMILY,
                0x0086_cf00,
                crate::main_unit::unit::fn_0086cf00(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(none)
                )
            );
        }
    }
    result
}

// Typed from 0084a360
/// Sets (`on`) or clears bit 1 (mask 2) of a `BGSLoadFormBuffer`'s `iFlags`.
pub fn fn_0084a360(e: &mut Engine, this: Ptr, on: bool) {
    update_flag(e, this.addr().wrapping_add(LOAD_FORM_BUFFER_FLAGS), 2, on);
}

// Typed from 0084a3a0
pub fn bgssaveloadgame_handle_unrevertible_changes(
    e: &mut Engine,
    this: Ptr,
    form_slot: Ptr,
    flags: u32,
    delete_unpersistent: bool,
) -> bool {
    let player = e.global::<u32>(PLAYER);
    let form = e.mem.u32(form_slot.addr());
    if form == player {
        return true;
    }
    e.with_stack(4, |e, flag_slot| {
        e.mem.set_u32(flag_slot.addr(), flags);
        if e.vcall(form, FORM_SLOT_IS_REFERENCE, &args![]).bool()
            && typed_call!(
                crate::extra_data::FAMILY,
                0x0042_80f0,
                crate::extra_data::classes::has_any(e, crate::word_as(flag_slot), 0xeu32)
            )
        {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            let data_handler = e.global::<u32>(DATA_HANDLER);
            if typed_call!(
                crate::save::FAMILY,
                0x0046_9860,
                crate::save::refs::is_created_id(
                    e,
                    crate::word_as(data_handler),
                    crate::word_as(id)
                )
            ) || e
                .call(REFERENCE_MOVE_TO_LOCATION, &args![form, 0u32])
                .bool()
            {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_2210,
                    crate::cell_refs::methods::bgs_change_flags_clear(
                        e,
                        crate::word_as(flag_slot),
                        0xeu32
                    )
                );
                if read_word(e, flag_slot.addr()) == 0
                    && e.vcall(form, FORM_SLOT_IS_ACTOR, &args![]).bool()
                {
                    engine_core::typed_call!(
                        crate::save::FAMILY,
                        0x0084_a520,
                        bgssaveloadgame_queue_init_package_locations(e, this, Ptr::new(form))
                    );
                }
            } else if !delete_unpersistent
                || typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_53d0,
                    crate::cell_refs::refr_animation::get_ref_persists(e, crate::word_as(form))
                )
            {
                let name = if e.call(FORM_NAME_LENGTH, &args![form]).u32() != 0 {
                    e.vcall(form, FORM_SLOT_NAME, &args![]).u32()
                } else {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0055_d520,
                        crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(form))
                    )
                };
                let flags_now = read_word(e, flag_slot.addr());
                let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, form));
                let type_name = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_0e30,
                    crate::cell_refs::reference_updates::modelloader_get_c_form_type(
                        e,
                        crate::word_as(base)
                    )
                );
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.call(
                    SAVE_GAME_WARNING,
                    &args![REVERT_LOCATION_WARNING, name, id, type_name, flags_now],
                );
            } else {
                engine_core::typed_call!(
                    crate::save::FAMILY,
                    0x0084_a9f0,
                    bgssaveloadgame_delete_form(e, this, Ptr::new(form))
                );
                e.mem.set_u32(form_slot.addr(), 0);
            }
        }
        read_word(e, flag_slot.addr()) == 0
    })
}

// Typed from 0084a520
pub fn bgssaveloadgame_queue_init_package_locations(e: &mut Engine, this: Ptr, actor: Ptr) {
    let process = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(actor))
    );
    let value = e
        .vcall(process + 0x100, PROCESS_SLOT_VALUE, &args![0x10u32])
        .f64();
    if value > e.global::<f64>(ZERO_DOUBLE) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
        typed_call!(
            crate::save::FAMILY,
            0x0084_4700,
            crate::save::refs::set_at(
                e,
                crate::word_as(this.byte_add(0x34)),
                crate::word_as(id),
                crate::word_as(actor)
            )
        );
    }
}

// Typed from 0084a580
pub fn bgssaveloadgame_cancel_init_package_locations(e: &mut Engine, this: Ptr, actor: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, actor));
    typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(
            e,
            crate::word_as(this.byte_add(0x34)),
            crate::word_as(id)
        )
    );
}

// Typed from 0084a5b0
pub fn fn_0084a5b0(e: &mut Engine, this: Ptr) {
    let map = this.byte_add(GAME_PACKAGE_LOCATION_MAP);
    e.with_stack(0xc, |e, slots| {
        let position = slots.addr();
        let key = position + 4;
        let value = position + 8;
        let first = typed_call!(
            crate::scene::FAMILY,
            0x004b_9ba0,
            crate::scene::maths::map_first(e, crate::word_as(map))
        );
        e.mem.set_u32(position, first);
        while e.mem.u32(position) != 0 {
            e.mem.set_u32(key, 0);
            e.mem.set_u32(value, 0);
            typed_call!(
                crate::pathing::FAMILY,
                0x006b_7f20,
                crate::pathing::navmesh_info_map::map_step(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let actor = e.mem.u32(value);
            if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
                typed_call!(
                    crate::ai::FAMILY,
                    0x0089_3340,
                    crate::ai::actor_p3::actor_init_package_locations(
                        e,
                        crate::word_as(actor),
                        1u8
                    )
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(map))
    );
}

// Typed from 0084a6d0
pub fn bgssaveloadgame_get_change(e: &mut Engine, this: Ptr, form: Ptr, mask: u32) -> bool {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    (typed_call!(
        crate::save::FAMILY,
        0x0084_5720,
        crate::save::changes_map::fn_00845720(
            e,
            crate::word_as(changes),
            crate::word_as(id),
            crate::word_as(mask)
        )
    ) != 0)
}

// Typed from 0084a700
/// The same test on the old changes map (`[+4]`); false when there is none.
pub fn fn_0084a700(e: &mut Engine, this: Ptr, form: Ptr, mask: u32) -> bool {
    let old = e.mem.u32(this.addr().wrapping_add(GAME_OLD_CHANGES_MAP));
    if old == 0 {
        return false;
    }
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    (typed_call!(
        crate::save::FAMILY,
        0x0084_5720,
        crate::save::changes_map::fn_00845720(
            e,
            crate::word_as(old),
            crate::word_as(id),
            crate::word_as(mask)
        )
    ) != 0)
}

// Typed from 0084a740
pub fn fn_0084a740(e: &mut Engine, this: Ptr, form: Ptr) -> bool {
    typed_call!(
        crate::game_update::FAMILY,
        0x0057_0f00,
        crate::game_update::changes::game_recording(e, crate::word_as(this))
    ) && !typed_call!(
        crate::game_update::FAMILY,
        0x0040_77c0,
        crate::game_update::changes::form_temporary(e, crate::word_as(form))
    )
}

// Typed from 0084a780
pub fn fn_0084a780(e: &mut Engine, this: Ptr, form: Ptr, flags: u32) {
    if engine_core::typed_call!(crate::save::FAMILY, 0x0084_a740, fn_0084a740(e, this, form)) {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0084_5a80,
            crate::save::changes_map::fn_00845a80(
                e,
                crate::word_as(changes),
                crate::word_as(id),
                crate::word_as(flags)
            )
        );
    }
}

// Typed from 0084a7c0
pub fn bgssaveloadgame_remove_changes(e: &mut Engine, this: Ptr, form: Ptr) {
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    let entry = typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(changes), crate::word_as(id))
    );
    if entry != 0 && read_word(e, entry.wrapping_add(4)) == 0 {
        let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
        typed_call!(
            crate::save::FAMILY,
            0x0084_5a20,
            crate::save::changes_map::remove_changes(
                e,
                crate::word_as(changes),
                crate::word_as(id)
            )
        );
    }
}

// Typed from 0084a810
pub fn bgssaveloadgame_queue_sub_buffer(e: &mut Engine, this: Ptr, a: u32, b: u32, c: u32) {
    let queue = e
        .mem
        .u32(this.addr().wrapping_add(GAME_QUEUED_SUB_BUFFERS_MAP));
    typed_call!(
        crate::save::FAMILY,
        0x0086_52f0,
        crate::save::load_game_sub_buffer::bgs_save_load_queued_sub_buffer_map_queue_sub_buffer(
            e,
            crate::word_as(queue),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c)
        )
    );
}

// Typed from 0084a840
pub fn fn_0084a840(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_8ca0, fn_00848ca0(e, this, true));
    typed_call!(
        crate::save::FAMILY,
        0x0084_c270,
        crate::save::global_data::fn_0084c270(e, 1u8)
    );
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8e70,
        fn_00848e70(e, this, Ptr::NULL, Ptr::NULL)
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_a5b0, fn_0084a5b0(e, this));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_8ca0,
        fn_00848ca0(e, this, false)
    );
}

// Typed from 0084a880
pub fn bgssaveloadgame_clear_form(e: &mut Engine, this: Ptr, form: Ptr) {
    if form.is_null() {
        return;
    }
    let form_type = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
    ));
    match form_type {
        0x3a..=0x40 | 0x49 | 0x69 => engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_a9f0,
            bgssaveloadgame_delete_form(e, this, form)
        ),
        0x04 | 0x11 | 0x12 | 0x2a | 0x2b | 0x39 | 0x42 | 0x43 => renumber_form(e, form),
        _ => {
            let type_name = typed_call!(
                crate::forms::FAMILY,
                0x0046_12b0,
                crate::forms::unplaced_members::form_type_name(e, crate::word_as(form_type & 0xff))
            );
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
            e.call(
                SAVE_GAME_WARNING,
                &args![RENUMBERED_WARNING, id, form_type, type_name],
            );
            renumber_form(e, form);
        }
    }
}

/// Gives `form` the next form id of the data handler (form slot `0x128`).
fn renumber_form(e: &mut Engine, form: Ptr) {
    let data_handler = e.global::<u32>(DATA_HANDLER);
    let new_id = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_9800,
        crate::forms::file_records::tes_data_handler_get_next_id(e, crate::word_as(data_handler))
    );
    // `00469800` takes no stack word (plain RET); the pushed 1 is the second word of the form's
    // +0x128 (`00485c10`, RET 8).
    e.vcall(form.addr(), FORM_SLOT_SET_NEW_ID, &args![new_id, 1u32]);
}

// Typed from 0084a9c0
pub fn bgssaveloadgame_clear_form_id(e: &mut Engine, this: Ptr, id: u32) {
    let form: Ptr = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    ))
    .ptr();
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_a880,
        bgssaveloadgame_clear_form(e, this, form)
    );
}

// Typed from 0084a9f0
pub fn bgssaveloadgame_delete_form(e: &mut Engine, _this: Ptr, form: Ptr) {
    if !form.is_null() {
        e.vcall(form.addr(), FORM_SLOT_DELETE, &args![1u32]);
    }
}

/// `BGSSaveLoadGame::AddChangedFormID` (Xbox PDB): maps `old_id` to `new_id` in the changed form
/// id map (`[+0x18]`), with a warning when `old_id` was already mapped (the new value replaces
/// the old one).
pub fn bgssaveloadgame_add_changed_form_id(e: &mut Engine, this: Ptr, old_id: u32, new_id: u32) {
    let map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    e.with_stack(4, |e, slot| {
        if (typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(old_id),
                crate::word_as(slot)
            )
        ) != 0)
        {
            let existing = e.mem.u32(slot.addr());
            e.call(
                SAVE_GAME_WARNING,
                &args![CHANGED_ID_CONFLICT_WARNING, new_id, old_id, existing],
            );
        }
    });
    typed_call!(
        crate::save::FAMILY,
        0x0084_4700,
        crate::save::refs::set_at(
            e,
            crate::word_as(map),
            crate::word_as(old_id),
            crate::word_as(new_id)
        )
    );
}

// Typed from 0084aa90
/// The id `old_id` was changed to in the changed form id map, 0 when it was not.
pub fn fn_0084aa90(e: &mut Engine, this: Ptr, old_id: u32) -> u32 {
    let map = e
        .mem
        .u32(this.addr().wrapping_add(GAME_CHANGED_FORM_ID_MAP));
    e.with_stack(4, |e, slot| {
        if (typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(old_id),
                crate::word_as(slot)
            )
        ) != 0)
        {
            e.mem.u32(slot.addr())
        } else {
            0
        }
    })
}

// Typed from 0084aad0
/// Whether the changes map has an entry for the id.
pub fn fn_0084aad0(e: &mut Engine, this: Ptr, id: u32) -> bool {
    let changes = e.mem.u32(this.addr().wrapping_add(GAME_CHANGES_MAP));
    typed_call!(
        crate::ai::FAMILY,
        0x009a_4250,
        crate::ai::movement::target_attacker_array(e, crate::word_as(changes), crate::word_as(id))
    ) != 0
}

// Typed from 0084ab00
pub fn bgssaveloadgame_save_game_warning_function(
    e: &mut Engine,
    this: Ptr,
    format: u32,
    arguments: u32,
) {
    let history = e.mem.u32(this.addr().wrapping_add(GAME_HISTORY));
    typed_call!(
        crate::save::FAMILY,
        0x0084_e020,
        crate::save::history::bgs_save_load_history_add_note_var_args(
            e,
            crate::word_as(history),
            crate::word_as(format),
            crate::word_as(arguments)
        )
    );
}

// ---- The map classes the game owns ----------------------------------------

/// An item of the expiry queue (`NiTMapItem<__int64,int>`, 0x18 bytes): the next item at +0, the
/// 64 bit key as two words at +8 and +0xc, the value at +0x10.
const EXPIRY_ITEM_NEXT: u32 = 0x00;
const EXPIRY_ITEM_KEY_LOW: u32 = 0x08;
const EXPIRY_ITEM_KEY_HIGH: u32 = 0x0c;
const EXPIRY_ITEM_VALUE: u32 = 0x10;

/// Walks the bucket of the key (hash from virtual slot +4, comparison from slot +8) and returns
/// the bucket array address, the bucket index and the item with an equal key (0 when there is
/// none).
fn expiry_find_item(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32) -> (u32, u32, u32) {
    let index = e.vcall(this.addr(), 0x4, &args![key_low, key_high]).u32();
    let buckets = e.mem.u32(this.addr().wrapping_add(HASH_MAP_TABLE));
    let mut item = e.mem.u32(buckets.wrapping_add(index.wrapping_mul(4)));
    while item != 0 {
        let item_low = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_KEY_LOW));
        let item_high = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_KEY_HIGH));
        let equal = e.vcall(
            this.addr(),
            0x8,
            &args![key_low, key_high, item_low, item_high],
        );
        if equal.bool() {
            break;
        }
        item = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_NEXT));
    }
    (buckets, index, item)
}

// Typed from 0084b450
pub fn fn_0084b450(e: &mut Engine, this: Ptr) -> u8 {
    let block = e.mem.u32(this.addr());
    e.mem.u8(block.wrapping_add(1))
}

// Typed from 0084b470
/// `NiTMapBase<...>::RemoveAt(this, key)` (Xbox PDB name of the body, `00405430`).
pub fn fn_0084b470(e: &mut Engine, this: Ptr, key: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x0040_5430,
        crate::ai::combat_threat_map::remove_at(e, crate::word_as(this), crate::word_as(key))
    );
}

// Typed from 0084b490
pub fn fn_0084b490(e: &mut Engine, this: Ptr, a: u32, b: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0085_2a10,
        crate::save::references_map::remove_reference_from_cell_array_map(
            e,
            crate::word_as(this.byte_add(0x10)),
            crate::word_as(a),
            crate::word_as(b)
        )
    );
}

// Typed from 0084b4b0
pub fn fn_0084b4b0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_b650, fn_0084b650(e, this, size));
    e.mem.set_u32(this.addr(), PACKAGE_LOCATION_MAP_VTABLE);
    this
}

// Typed from 0084b4e0
pub fn fn_0084b4e0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(
        crate::save::FAMILY,
        0x0084_b750,
        crate::save::game::fn_0084b750(e, crate::word_as(this), crate::word_as(size))
    );
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_VTABLE);
    this
}

// Typed from 0084b510
pub fn fn_0084b510(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, PACKAGE_LOCATION_MAP_DESTRUCT)
}

// Typed from 0084b540
pub fn fn_0084b540(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, EXPIRY_QUEUE_DESTRUCT)
}

// Typed from 0084b570
pub fn fn_0084b570(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), FORM_BUFFER_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(e, crate::word_as(this), 0u32, 0u32)
    );
    this
}

// Typed from 0084b5a0
pub fn fn_0084b5a0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), FORM_BUFFER_ARRAY_VTABLE);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(this), 1u8)
    );
}

// Typed from 0084b650
pub fn fn_0084b650(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), HASH_MAP_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_SIZE), size);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_COUNT), 0);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size << 2))
    ))
    .u32();
    e.mem
        .set_u32(this.addr().wrapping_add(HASH_MAP_TABLE), buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(size << 2)
        )
    );
    this
}

// Typed from 0084b6c0
/// Destructor body of the package location map `NiTMap<unsigned int,Actor *>`: its vtable,
/// `00438af0(this)`, then the base destructor body `0084b720`.
pub fn fn_0084b6c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PACKAGE_LOCATION_MAP_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_b720,
        crate::dispatch::lifecycle::destruct_5(e, crate::word_as(this))
    );
}

// Typed from 0084b750
pub fn fn_0084b750(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_BASE_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_SIZE), size);
    e.mem.set_u32(this.addr().wrapping_add(HASH_MAP_COUNT), 0);
    let buckets = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_1070,
        crate::dispatch::runtime_objects::allocate_bytes(e, crate::word_as(size << 2))
    ))
    .u32();
    e.mem
        .set_u32(this.addr().wrapping_add(HASH_MAP_TABLE), buckets);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(buckets),
            crate::word_as(0u32),
            crate::word_as(size << 2)
        )
    );
    this
}

// Typed from 0084b8b0
pub fn fn_0084b8b0(e: &mut Engine, this: Ptr, key_low: u32, key_high: u32, out: u32) -> bool {
    let (_, _, item) = expiry_find_item(e, this, key_low, key_high);
    if item == 0 {
        return false;
    }
    let value = e.mem.u32(item.wrapping_add(EXPIRY_ITEM_VALUE));
    e.mem.set_u32(out, value);
    true
}

// Typed from 0084b990
pub fn fn_0084b990(e: &mut Engine, _this: Ptr, item: u32, key_low: u32, key_high: u32, value: u32) {
    e.mem
        .set_u32(item.wrapping_add(EXPIRY_ITEM_KEY_LOW), key_low);
    e.mem
        .set_u32(item.wrapping_add(EXPIRY_ITEM_KEY_HIGH), key_high);
    e.mem.set_u32(item.wrapping_add(EXPIRY_ITEM_VALUE), value);
}

// Typed from 0084b9c0
/// Destructor body of the expiry queue `NiTMap<__int64,int>`: its vtable, `00438af0(this)`, then
/// the base destructor body `0084ba20`.
pub fn fn_0084b9c0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_ba20, fn_0084ba20(e, this));
}

// Typed from 0084ba20
pub fn fn_0084ba20(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), EXPIRY_QUEUE_BASE_VTABLE);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
    let buckets = e.mem.u32(this.addr().wrapping_add(HASH_MAP_TABLE));
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buckets))
    );
}

// Typed from 0084ba50
pub fn fn_0084ba50(e: &mut Engine, this: Ptr) -> u32 {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_bb30,
        fn_0084bb30(e, this.byte_add(0xc))
    )
}

// Typed from 0084ba70
pub fn fn_0084ba70(e: &mut Engine, this: Ptr, item: u32) {
    e.mem.set_u32(item.wrapping_add(EXPIRY_ITEM_VALUE), 0);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_8310,
        crate::pathing::search::free_item(
            e,
            crate::word_as(this.byte_add(0xc)),
            crate::word_as(item)
        )
    );
}

// Typed from 0084baa0
pub fn fn_0084baa0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, FORM_BUFFER_ARRAY_DESTRUCT)
}

// Typed from 0084bad0
pub fn fn_0084bad0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    scalar_deleting_destructor(e, this, flags, HASH_MAP_BASE_DESTRUCT)
}

// Typed from 0084bb00
pub fn fn_0084bb00(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::save::FAMILY, 0x0084_ba20, fn_0084ba20(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0084bb30
pub fn fn_0084bb30(e: &mut Engine, _this: Ptr) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x18u32)
    )
    .addr()
}

// Typed from 0084bc20
pub fn fn_0084bc20(e: &mut Engine, file: u32, count: u32) {
    for _ in 0..count {
        e.with_stack(0x14, |e, stack| {
            let buffer = stack.addr();
            let record_type = buffer + 0x10;
            typed_call!(
                crate::save::FAMILY,
                0x0086_46b0,
                crate::save::load_game_buffer::construct(e, crate::word_as(buffer))
            );
            e.mem.set_u32(record_type, 0);
            typed_call!(
                crate::save::FAMILY,
                0x0084_5d20,
                crate::save::defines::load_game_data_from_file_function(
                    e,
                    crate::word_as(file),
                    crate::word_as(record_type),
                    4u32
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_4740,
                crate::save::load_game_buffer::bgs_load_game_buffer_load(
                    e,
                    crate::word_as(buffer),
                    crate::word_as(file)
                )
            );
            let kind = e.mem.u32(record_type);
            typed_call!(
                crate::save::FAMILY,
                0x0084_be40,
                crate::save::global_data::bgs_save_load_global_data_load_global_data(
                    e,
                    crate::word_as(kind),
                    crate::word_as(buffer)
                )
            );
            typed_call!(
                crate::save::FAMILY,
                0x0086_46f0,
                crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(buffer))
            );
        });
    }
}
