//! The reference's persistence and animation members (`00565260` to `00566970`): whether its base
//! form makes it persistent (`MustRefPersist`), its persistent flag and the cell's persistent list
//! (`GetRefPersists`, `SetRefPersists`), the search of a 3D tree for a time controller
//! (`HasTimeControllers`), the base form's slot 0x94, the script or inventory test, the set-up of a
//! reference's animation from its loaded 3D (`InitAnimation`) with the list of KF files it loads
//! (`BuildKFFileList`), and the controller manager's two small members it calls.
//!
//! **Native.** The exe's order of reads, stores and calls stays, and every local the exe hands a
//! callee by address (the list walk's position, the velocity records, the open-state flags word, the
//! fixed strings and the path buffers) is a stack block of the same size. Called by address, as
//! `Load3D` calls them: the reference's extra data list (`005d43c0`) and a form's type (`00401170`).
//! Called with `typed_call!`: the leaves, the form's file and
//! `ForceChange` (the forms family's), the save object's false body (the draw family's), the extra
//! data getters and setters and the game loader's flag (the extra data family's), the scene
//! graph's controller, children, cast, 3D and `NiPointer` store (the dispatch and scene families'),
//! the update data, manager and flag setters, the action test and the player's animation (the game
//! update family's), the actor's weapon, animation, force-update byte, current object and thread
//! test (the AI family's), the sex of an actor base, `strnicmp`, and the family's own functions.
//! The reference's slots 0x100 and 0x1d0 are [`super::is_actor`] and [`super::slot_3d`]; every
//! other virtual call stays virtual. The log line (`005b5e40`) is overridable: called by address.
//!
//! **Which thread.** Main for the cell loads and the scripts, the loaders' threads for the 3D a
//! reference loads. No arithmetic on floats: the update's `-1.0` (`01012054`), the saved animation
//! time and the negated `FLT_MAX` (`0102f510`) go through the x87's load and store (a signalling NaN
//! comes out quiet), and the value `00568ad0` returns is compared with the double `0.0` at
//! `01012060` as the exe's `fcomp` does, NaN not greater.

use super::load_3d::extra_list;
use super::scene::get_3d;
use super::{base_form, extra_list as extra_list_mod, is_actor, slot_3d, FAMILY};
use crate::{ai, animation, crt, dispatch, draw, extra_data, forms, game_update, scene};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_5260, must_ref_persist(u32) -> bool),
        entry!(0x0056_53d0, get_ref_persists(u32) -> bool),
        entry!(0x0056_5450, persistent_flag(u32) -> bool),
        entry!(0x0056_5480, set_ref_persists(u32, u8)),
        entry!(0x0056_5580, has_time_controllers(u32) -> bool),
        entry!(0x0056_5670, map_remove(u32) -> bool),
        entry!(0x0056_5690, base_slot_94(u32) -> u8),
        entry!(0x0056_56d0, has_script_or_inventory(u32) -> u8),
        entry!(0x0056_59f0, init_animation(u32)),
        entry!(0x0056_6910, manager_byte_68(u32) -> u8),
        entry!(0x0056_6930, set_controller_flag_40(u32, u8)),
        entry!(0x0056_6970, build_kf_file_list(u32, u32) -> u32),
    ]
}

/// The reference's base form (`pObjectReference`, +0x20), its `TESChildCell` (+0x18, whose slot 0
/// answers the parent cell) and `TESForm::iFormFlags`' persistent flag (`0x400`).
const BASE_FORM: u32 = 0x20;
const CHILD_CELL: u32 = 0x18;
const FORM_FLAG_PERSISTENT: u32 = 0x400;
/// The base form ids whose references must persist (the exe's jump table over `id - 4`).
const PERSISTENT_BASE_IDS: [u32; 11] = [4, 5, 6, 0x10, 0x12, 0x15, 0x1f, 0x23, 0x24, 0x34, 0x3b];
/// The base form types `MustRefPersist` asks about, and the actor base data of an NPC or a creature
/// (+0x30) whose test `0055e200` is.
const FORM_TYPE_04: u8 = 4;
const FORM_TYPE_16: u8 = 0x16;
const FORM_TYPE_1C: u8 = 0x1c;
const FORM_TYPE_23: u8 = 0x23;
const FORM_TYPE_LIGHT: u8 = 0x28;
const FORM_TYPE_NPC: u8 = 0x2a;
const FORM_TYPE_CREATURE: u8 = 0x2b;
const ACTOR_BASE_DATA: u32 = 0x30;
const PERSIST_TEST_ACTOR: u32 = 0x0055_e200;
/// `GetRefPersists`' tests: the data handler's two (`004516b0`, `004226e0`) and the file's
/// (`00471c20`), and the globals they are asked of.
const DATA_HANDLER_POINTER: u32 = 0x011c_3f2c;
const SAVE_GAME_POINTER: u32 = 0x011d_e45c;
const SLOT_SET_CHANGED: u32 = 0x48;
const SLOT_C8: u32 = 0xc8;
/// The map `00565670` removes a key from (`00405430`), a global object.
const MAP: u32 = 0x011c_a0e0;
/// The base form's slot 0x94, and the inventory changes (`004bf220`, cdecl) and their test.
const SLOT_BASE_94: u32 = 0x94;
/// A 3D object's slot 0xc (its node, or 0).
const SLOT_AS_NODE: u32 = 0xc;

/// `InitAnimation`'s calls by address: `SetAnimation`, the model path, the log line, `strrchr`,
/// `Animation::Update`, `operator new` and the `Animation` constructor.
const LOG_MESSAGE: u32 = 0x005b_5e40;
const SPRINTF: u32 = 0x00ec_623a;
const ANIMATION_SIZE: u32 = 0x13c;
/// The reference's slots: its biped (0x1e8), the two actor tests of the weapon step (0x218, 0x21c),
/// the 1st-person test (0x22c), the child test (0x1a0); a base form's name (0x130); a node's
/// velocity (0xa4); the process's slots.
const SLOT_BIPED: u32 = 0x1e8;
const SLOT_218: u32 = 0x218;
const SLOT_21C: u32 = 0x21c;
const SLOT_22C: u32 = 0x22c;
const SLOT_IS_CHILD: u32 = 0x1a0;
const SLOT_NAME: u32 = 0x130;
const SLOT_NODE_VELOCITY: u32 = 0xa4;
const SLOT_PROCESS_WORN: u32 = 0x160;
const SLOT_PROCESS_ANIMATION: u32 = 0x18c;
const SLOT_PROCESS_DRAWN: u32 = 0x1cc;
const SLOT_PROCESS_22C: u32 = 0x22c;
const SLOT_PROCESS_WEAPON: u32 = 0x148;
const SLOT_PROCESS_458: u32 = 0x458;
const SLOT_PROCESS_474: u32 = 0x474;
/// The strings the set-up reports with, the skeleton's file name prefix (8 characters) and the
/// name `InitAnimation` looks for in an actor's ("Lily").
const SKELETON_PREFIX: u32 = 0x0101_3458;
const SKELETON_PREFIX_LENGTH: u32 = 8;
const SKELETON_MESSAGE: u32 = 0x0102_ff48;
const CUMULATIVE_MESSAGE: u32 = 0x0102_fee8;
const NOT_LOOPING_MESSAGE: u32 = 0x0102_feb4;
const MOVED_MESSAGE: u32 = 0x0102_fe74;
const NPC_ANIMATION_MESSAGE: u32 = 0x0102_fdd0;
const CREATURE_ANIMATION_MESSAGE: u32 = 0x0102_fe20;
const LILY_NAME: u32 = 0x0102_fdc8;
const BACKSLASH: u32 = 0x5c;
/// The form type names (3 words a type, the name first).
const TYPE_NAME_TABLE: u32 = 0x0118_7004;
const TYPE_NAME_STRIDE: u32 = 12;
/// The character path: the biped's part removal, the 3D's reset, the animation's load of the KF
/// list, the base form's value and animation set (+0xc4) with its KF test, its package (`00717e50`)
/// and the special animations, the creature's 3D.
const ANIMATION_LOAD: u32 = 0x0048_ffd0;
const ANIMATION_SET: u32 = 0xc4;
const ANIMATION_SET_PACKAGE: u32 = 0x0071_7e50;
const PATH_SIZE: u32 = 0x104;
/// The doubles and floats the exe reads: `0.0`, `-1.0` and `FLT_MAX`.
const ZERO_DOUBLE: u32 = 0x0101_2060;
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
const FLOAT_MAX: u32 = 0x0102_f510;
/// The controller manager: its type descriptor, `ForceChange`'s flag, the open/close form's tests,
/// the open state, the change flag word (`0x800000`) and the loading object's change test, the two
/// idle names (pointers in `.data`), the fixed string and the manager's and sequences' calls.
const MANAGER_TYPE: u32 = 0x011f_36ac;
const CHANGED_ANIMATION: u32 = 0x1000_0000;
const OPEN_CLOSE_TEST: u32 = 0x0047_a490;
const ACTION_OPEN: u32 = 8;
const CHANGE_FLAG_OPEN: u32 = 0x80_0000;
const SET_OPEN_STATE: u32 = 0x0047_aec0;
const NAME_IDLE_A: u32 = 0x0119_77d8;
const NAME_IDLE_B: u32 = 0x0119_7820;
const MANAGER_FIND_SEQUENCE: u32 = 0x0047_a520;
const VELOCITY_SIZE: u32 = 0xc;
/// The cumulative byte of a controller manager (+0x68) and the controller flag `00566930` sets.
const MANAGER_CUMULATIVE: u32 = 0x68;
const CONTROLLER_FLAG_40: u16 = 0x40;
/// The actor step: the player and the loading object (globals), the worn item of slot 5
/// (`004c8c10`), the weapon attach of the manager (`0087b360`) and the actor's own (`00571760`),
/// the actor's name text, the second animation word (`00496940`), the actor test of the weapon
/// state, the player's biped, the drawn test, the controller of type `011f36bc` the 3D gives.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
const LOADING_POINTER: u32 = 0x011d_df38;
const WORN_SLOT: u32 = 5;
const ACTOR_NAME_TEXT: u32 = 0x0055_d520;
const CONTROLLER_RECORD: u32 = 0x011f_36bc;

/// `BuildKFFileList`'s model loader (a global) and its list builders, the idle manager (a global)
/// and its root list, the weapon index and the two tables it indexes.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const ROOT_FILENAME_LIST: u32 = 0x0060_0700;
const WEAPON_INDEX_TABLE: u32 = 0x0118_a838;
const HOLSTER_PREFIX_TABLE: u32 = 0x0119_77a4;
const BASE_MODEL: u32 = 0xdc;
const SLOT_MODEL_PATH: u32 = 0x14;
const FEMALE: i32 = 1;
const STANDARD_ID: u32 = 7;
/// The strings the lists are built from.
const PATH_DATA: u32 = 0x0101_6fb4;
const PATH_MESHES: u32 = 0x0101_dccc;
const PATH_BACKSLASH: u32 = 0x0101_3444;
const PATH_MT_IDLE: u32 = 0x0101_6fa0;
const PATH_HOLSTER: u32 = 0x0101_6f90;
const PATH_POWER_ARMOR_HOLSTER: u32 = 0x0101_6f80;
const PATH_DEATH: u32 = 0x0101_6f74;
const PATH_CHILD_IDLES: u32 = 0x0101_6f58;
const PATH_FEMALE_IDLES: u32 = 0x0101_6f38;
const PATH_MALE_IDLES: u32 = 0x0101_6f1c;
const PATH_FULL_MALE_LOCOMOTION: u32 = 0x0102_ffe4;
const PATH_MALE_LOCOMOTION: u32 = 0x0102_ffbc;
const PATH_FULL_MALE_IDLE: u32 = 0x0102_ff94;
/// A word on the stack: the list walk's position, the fixed string, the change flags.
const WORD_SIZE: u32 = 4;

/// A form's type (`00401170`).
#[inline]
pub(super) fn form_type(e: &mut Engine, form: u32) -> u8 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, Ptr::new(form))
    )
}

/// The type of the reference's base form, read from the reference as the exe reads it each time.
#[inline]
fn base_type(e: &mut Engine, reference: u32) -> u8 {
    let base = e.mem.u32(reference.wrapping_add(BASE_FORM));
    form_type(e, base)
}

/// A form's id (`0084e3a0`).
#[inline]
fn form_id(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

/// `TESForm::iFormFlags` (`0044ddc0`).
#[inline]
fn form_flags(e: &mut Engine, form: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, form))
}

/// The actor's process (`008d8520`).
#[inline]
pub(super) fn process_of(e: &mut Engine, actor: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor))
}

/// Whether the process's level (`0045cd60`) is 0 or 1.
#[inline]
fn process_level_low(e: &mut Engine, process: u32) -> bool {
    let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) as i32;
    (0..=1).contains(&level)
}

/// The game loader's flag (`0042ce10` on the loading object, read again each time).
#[inline]
fn loading(e: &mut Engine) -> bool {
    let loader = e.global::<u32>(LOADING_POINTER);
    typed_call!(
        extra_data::FAMILY,
        0x0042_ce10,
        extra_data::classes::flag_2_of_244(e, loader)
    )
}

/// A 3D object's first controller (`0043b230`).
#[inline]
fn first_controller(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        dispatch::FAMILY,
        0x0043_b230,
        dispatch::scene::first_controller(e, Ptr::new(object))
    )
    .addr()
}

/// The node of a loaded 3D (its slot 0xc), 0 without one.
#[inline]
fn node_of(e: &mut Engine, loaded: u32) -> u32 {
    if loaded == 0 {
        0
    } else {
        e.vcall(loaded, SLOT_AS_NODE, &args![]).u32()
    }
}

/// `NiUpdateData`'s constructor (`0043d410(record, time, controllers, parallel)`).
#[inline]
fn update_data(e: &mut Engine, record: u32, time: f32, controllers: u8) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, record, time, controllers, 0)
    );
}

/// The 3D object's update with a record (`00a59c60`).
#[inline]
fn update_3d(e: &mut Engine, object: u32, record: u32) {
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, Ptr::new(object), record)
    );
}

/// The base form's name (slot 0x130) and id in the log line `message`.
fn log_base(e: &mut Engine, message: u32, base: u32) {
    let id = form_id(e, base);
    let name = e.vcall(base, SLOT_NAME, &args![]).u32();
    e.call(LOG_MESSAGE, &args![message, name, id]);
}

// Typed from 00565260
/// `TESObjectREFR::MustRefPersist` (Xbox PDB), `thiscall(this)`: whether the base form, by its id
/// or its type, keeps the reference persistent.
pub fn must_ref_persist(e: &mut Engine, this: u32) -> bool {
    let base = base_form(e, this);
    if base == 0 {
        return false;
    }
    if PERSISTENT_BASE_IDS.contains(&form_id(e, base)) {
        return true;
    }
    match form_type(e, base) {
        FORM_TYPE_04 | FORM_TYPE_23 => true,
        FORM_TYPE_16 => {
            typed_call!(crate::forms::FAMILY, 0x004f_ede0, crate::forms::operations::bgs_talking_activator_is_radio_station(e, crate::word_as(base)); words base; unused 0u32)
        }
        FORM_TYPE_1C => {
            typed_call!(
                crate::forms::FAMILY,
                0x0051_94d0,
                crate::forms::methods::address_of_offset(e, crate::word_as(base))
            ) || engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8e50,
                crate::cell_refs::reference_streams::tesobjectrefr_query_extra_get_link(
                    e,
                    crate::word_as(this)
                )
            ) != 0
        }
        FORM_TYPE_NPC | FORM_TYPE_CREATURE => e
            .call(
                PERSIST_TEST_ACTOR,
                &args![base.wrapping_add(ACTOR_BASE_DATA)],
            )
            .bool(),
        _ => false,
    }
}

// Typed from 005653d0
/// `TESObjectREFR::GetRefPersists` (Xbox PDB), `thiscall(this)`.
pub fn get_ref_persists(e: &mut Engine, this: u32) -> bool {
    let file = typed_call!(
        forms::FAMILY,
        0x0048_4e60,
        forms::tesform::get_file(e, this, -1)
    );
    if file != 0 {
        let handler = e.global::<u32>(DATA_HANDLER_POINTER);
        if !(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_16b0,
            crate::cell_refs::fields::tes_data_handler_read_u8_at_61a(e, crate::word_as(handler))
        ) != 0)
        {
            let save = e.global::<u32>(SAVE_GAME_POINTER);
            if !typed_call!(
                draw::FAMILY,
                0x0047_c850,
                draw::shapes::answers_false(e, save)
            ) {
                let handler = e.global::<u32>(DATA_HANDLER_POINTER);
                if typed_call!(
                    extra_data::FAMILY,
                    0x0042_26e0,
                    extra_data::followers::clearing_data(e, handler)
                ) == 0
                    && !typed_call!(
                        crate::forms::FAMILY,
                        0x0047_1c20,
                        crate::forms::operations::tes_file_get_master(e, crate::word_as(file))
                    )
                {
                    return true;
                }
            }
        }
    }
    typed_call!(FAMILY, 0x0056_5450, persistent_flag(e, this))
}

// Typed from 00565450
/// `thiscall(this)`: whether the form flag `0x400` is set.
pub fn persistent_flag(e: &mut Engine, this: u32) -> bool {
    form_flags(e, this) & FORM_FLAG_PERSISTENT != 0
}

// Typed from 00565480
/// `TESObjectREFR::SetRefPersists` (Xbox PDB), `thiscall(this, persists)`, `ret 4`.
pub fn set_ref_persists(e: &mut Engine, this: u32, persists: u8) {
    let cell = e.vcall(this.wrapping_add(CHILD_CELL), 0, &args![]).u32();
    let flags = form_flags(e, this);
    let flags = if persists != 0 {
        flags | FORM_FLAG_PERSISTENT
    } else {
        flags & !FORM_FLAG_PERSISTENT
    };
    typed_call!(
        FAMILY,
        0x0040_3550,
        extra_list_mod::set_next(e, this, flags)
    );
    if persists != 0 {
        e.vcall(this, SLOT_SET_CHANGED, &args![1u32]);
    }
    if persists != 0 {
        if cell != 0
            && !typed_call!(
                game_update::FAMILY,
                0x0042_5fd0,
                game_update::frame::cell_is_interior(e, cell)
            )
            && !typed_call!(
                FAMILY,
                0x0055_16c0,
                super::cell_members::is_persistent(e, cell)
            )
        {
            let world = typed_call!(
                FAMILY,
                0x0054_ddd0,
                super::cell_members::world_space(e, cell)
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_7ff0,
                crate::cell_refs::operations::tes_world_space_add_persistent_ref(
                    e,
                    crate::word_as(world),
                    crate::word_as(this)
                )
            );
        }
    } else if cell != 0
        && typed_call!(
            FAMILY,
            0x0055_16c0,
            super::cell_members::is_persistent(e, cell)
        )
    {
        let world = typed_call!(
            FAMILY,
            0x0054_ddd0,
            super::cell_members::world_space(e, cell)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_8030,
            crate::cell_refs::methods::tes_world_space_remove_persistent_ref(
                e,
                crate::word_as(world),
                crate::word_as(this)
            )
        );
        e.vcall(this, SLOT_C8, &args![1u32]);
    }
}

// Typed from 00565580
/// `TESObjectREFR::HasTimeControllers` (Xbox PDB), `cdecl(node)`: whether the object, an item of
/// its list (`00430830`, walked by `0057cbe0` from a position on the stack) or a child of its node,
/// at any depth, has a controller.
pub fn has_time_controllers(e: &mut Engine, node: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut found = first_controller(e, node) != 0;
    if !found {
        let list = typed_call!(
            extra_data::FAMILY,
            0x0043_0830,
            extra_data::objects::angles_of(e, node)
        );
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.with_stack(WORD_SIZE, |e, position| {
            e.mem.set_u32(position.addr(), first);
            while e.mem.u32(position.addr()) != 0 && !found {
                let list = typed_call!(
                    extra_data::FAMILY,
                    0x0043_0830,
                    extra_data::objects::angles_of(e, node)
                );
                let slot = typed_call!(
                    scene::FAMILY,
                    0x0057_cbe0,
                    scene::frame::list_step(e, Ptr::new(list), position)
                );
                let item = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
                if item != 0 {
                    found = first_controller(e, item) != 0;
                }
            }
        });
    }
    if !found {
        let children = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
        if children != 0 {
            let count = u32::from(typed_call!(
                dispatch::FAMILY,
                0x0043_b480,
                dispatch::scene::child_count(e, Ptr::new(children))
            ));
            for index in 0..count {
                let child = typed_call!(
                    dispatch::FAMILY,
                    0x0043_b4a0,
                    dispatch::scene::child(e, Ptr::new(children), index)
                )
                .addr();
                if typed_call!(FAMILY, 0x0056_5580, has_time_controllers(e, child)) {
                    return true;
                }
            }
        }
    }
    found
}

// Typed from 00565670
/// `cdecl(key)`: the key removed from the map at `011ca0e0` (`00405430`), and whether it was there.
pub fn map_remove(e: &mut Engine, key: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0040_5430,
        ai::combat_threat_map::remove_at(e, Ptr::new(MAP), key)
    )
}

// Typed from 00565690
/// `thiscall(this)`: the base form's slot 0x94, 0 without a base form.
pub fn base_slot_94(e: &mut Engine, this: u32) -> u8 {
    if base_form(e, this) == 0 {
        return 0;
    }
    let base = base_form(e, this);
    e.vcall(base, SLOT_BASE_94, &args![]).u8()
}

// Typed from 005656d0
/// `thiscall(this)`: whether the base form has a script, or else the container's inventory changes'
/// test.
pub fn has_script_or_inventory(e: &mut Engine, this: u32) -> u8 {
    let base = base_form(e, this);
    if typed_call!(FAMILY, 0x0048_26d0, super::script::form_script(e, base)) != 0 {
        return 1;
    }
    if typed_call!(FAMILY, 0x0055_d310, super::script::has_container(e, this)) != 0 {
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        );
        // The test's byte as it comes back in `AL` (00565720).
        return engine_core::typed_call!(crate::forms::FAMILY, 0x004d_0490, crate::forms::inventory_stacks::find_scripted_item(e, crate::word_as(changes)); registers changes).u8();
    }
    0
}

// Typed from 005659f0
/// `TESObjectREFR::InitAnimation` (Xbox PDB), `thiscall(this)`: the reference's animation built
/// from its loaded 3D. An NPC (with a biped) or a creature gets a new `Animation` loaded with its KF
/// files; any other base form sets up its node's controller manager. An actor's process then learns
/// its weapon and animation, and a saved animation time (the extra data `00418200`) goes into the
/// 3D.
pub fn init_animation(e: &mut Engine, this: u32) {
    let loaded = get_3d(e, this);
    let mut node = node_of(e, loaded);
    let biped = e.vcall(this, SLOT_BIPED, &args![]).u32();
    let mut animation = 0u32;
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e50,
        crate::cell_refs::reference_queries::tes_object_refr_set_animation(
            e,
            crate::word_as(this),
            crate::word_as(animation)
        )
    );
    if node == 0 || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let base = e.mem.u32(this.wrapping_add(BASE_FORM));
    let actor = if is_actor(e, this) { this } else { 0 };
    let mut skeleton = 0u32;
    if base_type(e, this) == FORM_TYPE_NPC || base_type(e, this) == FORM_TYPE_CREATURE {
        let model = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
        );
        let slash = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(model), crate::word_as(BACKSLASH))
        ))
        .addr();
        if slash != 0
            && typed_call!(
                crt::FAMILY,
                0x00ec_7ec0,
                crt::string::strnicmp(
                    e,
                    slash.wrapping_add(1),
                    SKELETON_PREFIX,
                    SKELETON_PREFIX_LENGTH
                )
            ) != 0
        {
            let named = e.mem.u32(this.wrapping_add(BASE_FORM));
            let name = e.vcall(named, SLOT_NAME, &args![]).u32();
            e.call(LOG_MESSAGE, &args![SKELETON_MESSAGE, name, model]);
        }
        skeleton = typed_call!(
            crate::ai::FAMILY,
            0x008a_1760,
            crate::ai::actor_p3::fn_008a1760(e, crate::word_as(actor))
        );
    }
    match base_type(e, this) {
        FORM_TYPE_NPC => {
            if biped != 0 {
                match character_animation(e, this, base, skeleton, biped, false) {
                    Some((created, created_node)) => {
                        animation = created;
                        node = created_node;
                    }
                    None => return,
                }
            }
        }
        FORM_TYPE_CREATURE => match character_animation(e, this, base, skeleton, 0, true) {
            Some((created, created_node)) => {
                animation = created;
                node = created_node;
            }
            None => return,
        },
        kind => {
            if kind == FORM_TYPE_LIGHT {
                let light = e.mem.u32(this.wrapping_add(BASE_FORM));
                if typed_call!(
                    crate::forms::FAMILY,
                    0x004c_0bf0,
                    crate::forms::operations::inventorychanges_test_in_order(
                        e,
                        crate::word_as(light)
                    )
                ) {
                    typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_26e0,
                        crate::refr_3d::queries::tes_object_refr_set_light(
                            e,
                            crate::word_as(this),
                            crate::word_as(node),
                            0u8
                        )
                    );
                }
            }
            controller_manager(e, this, node);
        }
    }
    if animation != 0 {
        let minus_one = x87_quiet(e.global::<f32>(MINUS_ONE_FLOAT));
        typed_call!(
            crate::animation::FAMILY,
            0x0049_1180,
            crate::animation::anim_object::update(
                e,
                crate::word_as(animation),
                crate::word_as(this),
                0.0f32,
                crate::word_as(minus_one)
            )
        );
    }
    if actor != 0 {
        actor_state(e, this, actor, biped, animation, node);
    }
    let list = extra_list(e, this);
    let saved = typed_call!(
        extra_data::FAMILY,
        0x0041_8200,
        extra_data::access::anim_save(e, list)
    );
    if saved != 0 && animation != 0 {
        let time = x87_quiet(e.mem.f32(saved.wrapping_add(SAVED_TIME)));
        e.with_stack(VELOCITY_SIZE, |e, record| {
            update_data(e, record.addr(), time, 0);
            let current = get_3d(e, this);
            update_3d(e, current, record.addr());
        });
        let list = extra_list(e, this);
        typed_call!(
            extra_data::FAMILY,
            0x0041_ae10,
            extra_data::setters::remove_anim_save(e, list)
        );
    }
}

/// The saved animation time in its extra data (+0x10).
const SAVED_TIME: u32 = 0x10;

/// `InitAnimation`'s NPC (`creature` false, the biped's parts removed first) and creature path: a
/// new `Animation` installed, the 3D's node read again (none: the \"moved\" line and `None`), the KF
/// list built and loaded, the special animations of the base form's animation set added from the
/// model's folder, a creature's base form given the 3D. The new animation and node.
fn character_animation(
    e: &mut Engine,
    this: u32,
    base: u32,
    skeleton: u32,
    biped: u32,
    creature: bool,
) -> Option<(u32, u32)> {
    if !creature {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_ae70,
            crate::cell_refs::reference_queries::biped_anim_remove_all_parts(
                e,
                crate::word_as(biped)
            )
        );
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, ANIMATION_SIZE)
    )
    .addr();
    let object = if block != 0 {
        typed_call!(
            crate::animation::FAMILY,
            0x0048_f810,
            crate::animation::anim_object::animation_construct(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    let animation = typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_2e50,
        crate::cell_refs::reference_queries::tes_object_refr_set_animation(
            e,
            crate::word_as(this),
            crate::word_as(object)
        )
    );
    let loaded = get_3d(e, this);
    let node = node_of(e, loaded);
    if node == 0 {
        log_base(e, MOVED_MESSAGE, base);
        return None;
    }
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_10c0,
        crate::refr_3d::set_3d::fn_005710c0(e, crate::word_as(this))
    );
    let list = typed_call!(FAMILY, 0x0056_6970, build_kf_file_list(e, this, skeleton));
    if !e
        .call(ANIMATION_LOAD, &args![animation, list, node, this, 1u32])
        .bool()
    {
        let message = if creature {
            CREATURE_ANIMATION_MESSAGE
        } else {
            NPC_ANIMATION_MESSAGE
        };
        log_base(e, message, base);
    }
    let value = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_8ad0, crate::cell_refs::reference_streams::tesobjectrefr_query_actor_field_108(e, crate::word_as(this)); registers this).f64();
    let zero: f64 = e.global(ZERO_DOUBLE);
    if value > zero
        && typed_call!(
            crate::forms::FAMILY,
            0x0047_fd90,
            crate::forms::methods::tes_animation_has_kf_files(
                e,
                crate::word_as(base.wrapping_add(ANIMATION_SET))
            )
        )
    {
        let model = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
        );
        e.with_stack(PATH_SIZE, |e, path| {
            let path = path.addr();
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(e, Ptr::new(path), PATH_SIZE, Ptr::new(model))
            );
            let slash = typed_call!(
                crate::dispatch::FAMILY,
                0x0040_ab30,
                crate::dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    crate::word_as(path),
                    crate::word_as(BACKSLASH)
                )
            )
            .addr();
            if slash != 0 {
                e.mem.set_u8(slash, 0);
                let package = e
                    .call(
                        ANIMATION_SET_PACKAGE,
                        &args![base.wrapping_add(ANIMATION_SET)],
                    )
                    .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_0330,
                    crate::animation::anim_object::add_special_animations(
                        e,
                        crate::word_as(animation),
                        crate::word_as(package),
                        crate::word_as(path)
                    )
                );
            }
        });
    }
    if creature {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_bdd0,
            crate::forms::record_values::tescreature_update_offset(
                e,
                crate::word_as(base),
                crate::word_as(loaded)
            )
        );
    }
    Some((animation, node))
}

/// The node's motion cleared: an empty update record handed to its slot 0xa4 with 0.
fn clear_node_motion(e: &mut Engine, node: u32) {
    e.with_stack(VELOCITY_SIZE, |e, record| {
        update_data(e, record.addr(), 0.0, 0);
        e.vcall(node, SLOT_NODE_VELOCITY, &args![record, 0u32]);
    });
}

/// The 3D updated with a record of `time` and controllers on.
fn update_with_time(e: &mut Engine, node: u32, time: f32) {
    e.with_stack(VELOCITY_SIZE, |e, record| {
        update_data(e, record.addr(), time, 1);
        update_3d(e, node, record.addr());
    });
}

/// The manager's sequence named by the C string the `.data` pointer `name_global` holds, looked up
/// through a fixed string on the stack.
fn find_sequence(e: &mut Engine, manager: u32, name_global: u32) -> u32 {
    let name = e.global::<u32>(name_global);
    e.with_stack(WORD_SIZE, |e, fixed| {
        let handle = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(handle)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        sequence
    })
}

/// The sequence activated (`(sequence, 0, 0, 1.0, 0.0, 0)`), its offset set to `-FLT_MAX`, and its
/// offset time.
fn start_sequence(e: &mut Engine, manager: u32, sequence: u32) -> f32 {
    typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 0u8, 1.0f32, 0.0f32, 0u32); words manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32);
    let most = -x87_quiet(e.global::<f32>(FLOAT_MAX));
    typed_call!(
        crate::ai::FAMILY,
        0x0098_adb0,
        crate::ai::fields::combatgroup_write_f32_at_48(
            e,
            crate::word_as(sequence),
            crate::word_as(most)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0075_9450,
        crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(sequence))
    )
}

/// The manager's deactivation of every sequence, with a blend of 0.
fn deactivate_all(e: &mut Engine, manager: u32) {
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
    );
}

/// The manager switched on or off (`0047aa40`).
pub(super) fn set_active(e: &mut Engine, manager: u32, on: u8) {
    typed_call!(
        game_update::FAMILY,
        0x0047_aa40,
        game_update::cell_frame::manager_set_active(e, manager, on)
    );
}

/// `InitAnimation` for every base form but an NPC's or a creature's: the node's controller manager
/// (its first controller cast) marked changed, reported when cumulative, an open/close base form's
/// open state set, and its idle sequences started; without a manager the node's motion cleared.
fn controller_manager(e: &mut Engine, this: u32, node: u32) {
    if first_controller(e, node) == 0 {
        clear_node_motion(e, node);
        return;
    }
    let controller = first_controller(e, node);
    let manager = typed_call!(
        dispatch::FAMILY,
        0x0065_3270,
        dispatch::scene::cast_if(e, MANAGER_TYPE, controller)
    );
    if manager == 0 {
        clear_node_motion(e, node);
        return;
    }
    typed_call!(
        forms::FAMILY,
        0x0048_4b90,
        forms::tesform::force_change(e, this, CHANGED_ANIMATION)
    );
    if typed_call!(FAMILY, 0x0056_6910, manager_byte_68(e, manager)) != 0 {
        let model = typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_15d0,
            crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
        );
        let kind = u32::from(base_type(e, this));
        let name =
            e.global::<u32>(TYPE_NAME_TABLE.wrapping_add(kind.wrapping_mul(TYPE_NAME_STRIDE)));
        e.call(LOG_MESSAGE, &args![CUMULATIVE_MESSAGE, name, model]);
    }
    let mut open_state_set = 0u8;
    let base = base_form(e, this);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_a490,
        crate::forms::bgsopencloseform::bgs_open_close_form_is_open_close_form(
            e,
            crate::word_as(base)
        )
    ) {
        let mut open = u8::from(typed_call!(
            game_update::FAMILY,
            0x0057_2d30,
            game_update::script_blocks::has_action(e, this, ACTION_OPEN)
        ));
        if !loading(e) {
            let default_open = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_1d90, crate::cell_refs::reference_lifecycle::tes_object_refr_get_original_open_by_default_state(e, crate::word_as(this)));
            let changed = e.with_stack(WORD_SIZE, |e, flags| {
                typed_call!(
                    dispatch::FAMILY,
                    0x008c_71b0,
                    dispatch::refs::store_word(e, flags, CHANGE_FLAG_OPEN)
                );
                let flags = e.mem.u32(flags.addr());
                let loader = e.global::<u32>(LOADING_POINTER);
                typed_call!(
                    crate::save::FAMILY,
                    0x0084_a6d0,
                    crate::save::game::bgssaveloadgame_get_change(
                        e,
                        crate::word_as(loader),
                        crate::word_as(this),
                        crate::word_as(flags)
                    )
                )
            });
            open = u8::from(default_open != u8::from(changed));
        }
        open_state_set = e
            .call(SET_OPEN_STATE, &args![this, u32::from(open), 1u32])
            .u8();
    }
    let idle_a = find_sequence(e, manager, NAME_IDLE_A);
    let idle_b = find_sequence(e, manager, NAME_IDLE_B);
    if idle_a == 0 && idle_b == 0 {
        if open_state_set == 0 {
            set_active(e, manager, 1);
            deactivate_all(e, manager);
            let first = typed_call!(
                game_update::FAMILY,
                0x0049_5d20,
                game_update::cell_frame::manager_sequence_at(e, manager, 0)
            );
            let time = start_sequence(e, manager, first);
            update_with_time(e, node, time);
        }
        deactivate_all(e, manager);
        set_active(e, manager, 0);
    } else {
        let mut time = 0.0f32;
        if idle_a != 0 {
            if crate::forms::unplaced_a_005::read_word_24(e, idle_a) == 0 {
                time = start_sequence(e, manager, idle_a);
            } else {
                let model = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_15d0,
                    crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
                );
                e.call(LOG_MESSAGE, &args![NOT_LOOPING_MESSAGE, model]);
            }
        }
        if idle_b != 0 {
            time = start_sequence(e, manager, idle_b);
        }
        update_with_time(e, node, time);
    }
}

/// The actor's process level 0 or 1: its process, else 0.
fn low_process(e: &mut Engine, actor: u32) -> u32 {
    if process_of(e, actor) == 0 {
        return 0;
    }
    let process = process_of(e, actor);
    if process_level_low(e, process) {
        process_of(e, actor)
    } else {
        0
    }
}

/// The force-update byte of the actor's process (`00566950`, called on the actor).
#[inline]
fn force_next_update(e: &mut Engine, actor: u32) -> bool {
    typed_call!(
        ai::FAMILY,
        0x0056_6950,
        ai::movement::force_next_update(e, Ptr::new(actor))
    ) != 0
}

/// The process's drawn-weapon state (slot 0x1cc) with the actor's own animation.
fn drawn_state(e: &mut Engine, actor: u32, biped: u32) {
    let process = process_of(e, actor);
    let animation = typed_call!(
        ai::FAMILY,
        0x008b_70d0,
        ai::actor_frame::actor_animation(e, Ptr::new(actor))
    );
    let drawn = typed_call!(
        crate::ai::FAMILY,
        0x008a_16d0,
        crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
    );
    e.vcall(
        process,
        SLOT_PROCESS_DRAWN,
        &args![u32::from(drawn), biped, animation, actor],
    );
}

/// `InitAnimation`'s last part for an actor (`actor` is the reference): a process of level 0 or 1 of
/// an actor that is not the player, while the game is not loading, is given the worn item of slot
/// 5 and the 3D, has the worn weapon attached (not for \"Lily\"), its animation state and its
/// drawn-weapon state; the 3D's controller of type `011f36bc` gets flag 0x40.
fn actor_state(e: &mut Engine, this: u32, actor: u32, biped: u32, animation: u32, node: u32) {
    let process = low_process(e, actor);
    if process != 0 && this != e.global::<u32>(PLAYER_POINTER) && !loading(e) {
        let changes = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_f220,
            crate::forms::component_queries::inventory_changes_get_inventory_changes(
                e,
                crate::word_as(this)
            )
        );
        let worn = if changes != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(changes), crate::word_as(WORN_SLOT), 0u8); words changes, WORN_SLOT, 0u32)
        } else {
            0
        };
        let worn_flags = if worn != 0 { form_flags(e, worn) } else { 0 };
        let worn_again = if changes != 0 {
            engine_core::typed_call!(crate::forms::FAMILY, 0x004c_8c10, crate::forms::inventory_stacks::worn_item_at_slot(e, crate::word_as(changes), crate::word_as(WORN_SLOT), 0u8); words changes, WORN_SLOT, 0u32)
        } else {
            0
        };
        let node_3d = slot_3d(e, this);
        e.vcall(
            process,
            SLOT_PROCESS_WORN,
            &args![worn_again, node_3d, 0u32],
        );
        let named = if is_actor(e, this) { this } else { 0 };
        let lily = if is_actor(e, this) && force_next_update(e, named) {
            let text = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_d520,
                crate::cell_refs::object_refr::fn_0055d520(e, crate::word_as(named))
            );
            (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7750,
                crate::crt::unplaced_b_g5::strstr(
                    e,
                    crate::word_as(text),
                    crate::word_as(LILY_NAME)
                )
            ))
            .addr()
                != 0
        } else {
            false
        };
        if is_actor(e, this)
            && (e.vcall(this, SLOT_218, &args![]).bool() || lily)
            && worn_flags != 0
            && !e.vcall(process, SLOT_PROCESS_474, &args![1u32]).bool()
            && worn != 0
        {
            if typed_call!(
                ai::FAMILY,
                0x008c_7aa0,
                ai::actor_update::thread_is_special(e)
            ) && this
                != engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0047_b200,
                    crate::forms::inventory_updates::bgsopencloseform_get_tls_index_word_offset(e)
                )
            {
                let flags = form_flags(e, worn);
                let manager =
                    typed_call!(ai::FAMILY, 0x0045_37b0, ai::actor_update::current_object(e));
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_b360,
                    crate::task_queue::interface::task_queue_interface_queue_attach_weapon(
                        e,
                        crate::word_as(manager),
                        crate::word_as(this),
                        crate::word_as(flags)
                    )
                );
            } else if !lily {
                let flags = form_flags(e, worn);
                typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_1760,
                    crate::refr_3d::equip::fn_00571760(
                        e,
                        crate::word_as(this),
                        crate::word_as(flags)
                    )
                );
            }
        }
        if animation != 0 && held_at_8(e, animation) != 0 {
            let actor_process = process_of(e, actor);
            let first = held_at_8(e, animation);
            let second = typed_call!(
                crate::animation::FAMILY,
                0x0049_6940,
                animation::helpers::manager_of(e, Ptr::new(animation))
            );
            e.vcall(actor_process, SLOT_PROCESS_ANIMATION, &args![second, first]);
        }
        if !loading(e) {
            e.vcall(process, SLOT_PROCESS_22C, &args![]);
            if (typed_call!(
                crate::ai::FAMILY,
                0x008a_6970,
                crate::ai::actor_packages::is_weapon_out(e, crate::word_as(actor))
            ) != 0)
            {
                e.vcall(process, SLOT_PROCESS_458, &args![actor, 1u32]);
            }
            let player = e.global::<u32>(PLAYER_POINTER);
            if this == player
                && biped
                    == typed_call!(crate::ai::FAMILY, 0x0095_0b00, crate::ai::methods::player_character_get_biped(e, crate::word_as(player), 1u8); words player, 1u32)
            {
                let actor_process = process_of(e, actor);
                let player = e.global::<u32>(PLAYER_POINTER);
                let player_animation = typed_call!(
                    game_update::FAMILY,
                    0x0095_0a60,
                    game_update::player_steps::animation(e, player, 1)
                );
                let drawn = typed_call!(
                    crate::ai::FAMILY,
                    0x008a_16d0,
                    crate::ai::actor_p3::actor_is_weapon_drawn(e, crate::word_as(actor))
                );
                e.vcall(
                    actor_process,
                    SLOT_PROCESS_DRAWN,
                    &args![u32::from(drawn), biped, player_animation, actor],
                );
            } else {
                drawn_state(e, actor, biped);
            }
        }
    }
    if e.vcall(this, SLOT_21C, &args![]).bool() && force_next_update(e, actor) && loading(e) {
        drawn_state(e, actor, biped);
    }
    let controller = typed_call!(
        scene::FAMILY,
        0x00a5_c570,
        scene::passes::get_controller(e, Ptr::new(node), Ptr::new(CONTROLLER_RECORD))
    )
    .addr();
    if controller != 0 {
        typed_call!(
            FAMILY,
            0x0056_6930,
            set_controller_flag_40(e, controller, 1)
        );
    }
}

/// The animation's word at +8 (`005585e0`).
#[inline]
fn held_at_8(e: &mut Engine, animation: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0055_85e0,
        scene::frame::held_at_8(e, Ptr::new(animation))
    )
}

// Typed from 00566910
/// `thiscall(this)`: a controller manager's cumulative byte (+0x68).
pub fn manager_byte_68(e: &mut Engine, this: u32) -> u8 {
    e.mem.u8(this.wrapping_add(MANAGER_CUMULATIVE))
}

// Typed from 00566930
/// `thiscall(this, set)`, `ret 4`: the controller's flag 0x40 set or cleared (`0047aa60`).
pub fn set_controller_flag_40(e: &mut Engine, this: u32, set: u8) {
    typed_call!(
        game_update::FAMILY,
        0x0047_aa60,
        game_update::cell_frame::flags_set(e, this, set, CONTROLLER_FLAG_40)
    );
}

/// The holster and power armor holster files of the actor's weapon (its prefix from the two tables,
/// when not empty) and the death file, each built from `path` with its name written at `slash` and
/// added to `list`.
fn add_holster_and_death_files(e: &mut Engine, this: u32, path: u32, slash: u32, list: u32) {
    let weapon = typed_call!(
        ai::FAMILY,
        0x008a_1710,
        ai::actor_update::current_weapon(e, Ptr::new(this))
    );
    let index = if weapon == 0 {
        0
    } else {
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, crate::word_as(weapon))
        ))
        .u32()
    };
    let slot = e.global::<u32>(WEAPON_INDEX_TABLE.wrapping_add(index.wrapping_mul(WORD_SIZE)));
    let prefix = e.global::<u32>(HOLSTER_PREFIX_TABLE.wrapping_add(slot.wrapping_mul(WORD_SIZE)));
    if prefix != 0 && e.mem.u8(prefix) != 0 {
        for format in [PATH_HOLSTER, PATH_POWER_ARMOR_HOLSTER] {
            e.call(SPRINTF, &args![slash, format, prefix]);
            let model = typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_15d0,
                crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
            );
            let loader = e.global::<u32>(MODEL_LOADER);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0044_7300,
                crate::dispatch::forward::model_loader_build_file_list(
                    e,
                    crate::word_as(loader),
                    crate::word_as(path),
                    crate::word_as(model),
                    crate::word_as(list)
                )
            );
        }
    }
    let room = PATH_SIZE.wrapping_sub(slash.wrapping_sub(path));
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(e, Ptr::new(slash), room, Ptr::new(PATH_DEATH))
    );
    let model = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_15d0,
        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
    );
    let loader = e.global::<u32>(MODEL_LOADER);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0044_7300,
        crate::dispatch::forward::model_loader_build_file_list(
            e,
            crate::word_as(loader),
            crate::word_as(path),
            crate::word_as(model),
            crate::word_as(list)
        )
    );
}

// Typed from 00566970
/// `TESObjectREFR::BuildKFFileList` (Xbox PDB), `thiscall(this, selector)`, `ret 4`: the model
/// loader's list of KF files for a creature (its weapon's table entry as the selector when its
/// process asks) or an NPC, 0 for any other base form.
pub fn build_kf_file_list(e: &mut Engine, this: u32, selector: u32) -> u32 {
    let mut selector = selector;
    let mut list = 0u32;
    if base_form(e, this) == 0 {
        return list;
    }
    let base = base_form(e, this);
    match form_type(e, base) {
        FORM_TYPE_CREATURE => {
            if process_of(e, this) != 0 && !e.vcall(this, SLOT_22C, &args![0u32]).bool() {
                let process = process_of(e, this);
                if process_level_low(e, process) {
                    let process = process_of(e, this);
                    if e.vcall(process, SLOT_PROCESS_WEAPON, &args![]).u32() != 0 {
                        let weapon = e.vcall(process, SLOT_PROCESS_WEAPON, &args![]).u32();
                        let flags = form_flags(e, weapon);
                        let index = engine_core::abi::RetVal::into_ret(typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_6390,
                            crate::cell_refs::methods::modelloader_get_current_weapon(
                                e,
                                crate::word_as(flags)
                            )
                        ))
                        .u32();
                        selector = e
                            .global(WEAPON_INDEX_TABLE.wrapping_add(index.wrapping_mul(WORD_SIZE)));
                    } else if (typed_call!(
                        crate::ai::FAMILY,
                        0x008a_6970,
                        crate::ai::actor_packages::is_weapon_out(e, crate::word_as(this))
                    ) != 0)
                    {
                        selector = 1;
                    }
                }
            }
            if !e.vcall(this, SLOT_22C, &args![1u32]).bool() {
                let model = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0057_15d0,
                    crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
                );
                let loader = e.global::<u32>(MODEL_LOADER);
                list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_7330,
                    crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                        e,
                        crate::word_as(loader),
                        crate::word_as(model),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(selector)
                    )
                ; words loader, model, 1u32, 1u32, selector))
                .u32();
            } else {
                e.with_stack(PATH_SIZE, |e, path| {
                    let path = path.addr();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(path),
                            PATH_SIZE,
                            Ptr::new(PATH_DATA)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            Ptr::new(path),
                            PATH_SIZE,
                            Ptr::new(PATH_MESHES)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            Ptr::new(path),
                            PATH_SIZE,
                            Ptr::new(PATH_BACKSLASH)
                        )
                    );
                    let model = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d50,
                        crate::crt::game_wrappers::strcat_s(
                            e,
                            Ptr::new(path),
                            PATH_SIZE,
                            Ptr::new(model)
                        )
                    );
                    let slash = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_ab30,
                        crate::dispatch::forward::magicitem_forward_crt_strrchr(
                            e,
                            crate::word_as(path),
                            crate::word_as(BACKSLASH)
                        )
                    )
                    .addr();
                    let room = PATH_SIZE.wrapping_sub(slash.wrapping_sub(path));
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(slash),
                            room,
                            Ptr::new(PATH_MT_IDLE)
                        )
                    );
                    let model = typed_call!(
                        crate::refr_3d::FAMILY,
                        0x0057_15d0,
                        crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(this))
                    );
                    let loader = e.global::<u32>(MODEL_LOADER);
                    list = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0044_7300,
                        crate::dispatch::forward::model_loader_build_file_list(
                            e,
                            crate::word_as(loader),
                            crate::word_as(path),
                            crate::word_as(model),
                            0u32
                        )
                    );
                    add_holster_and_death_files(e, this, path, slash, list);
                });
            }
        }
        FORM_TYPE_NPC => {
            let base = base_form(e, this);
            if form_id(e, base) == STANDARD_ID || !e.vcall(this, SLOT_22C, &args![1u32]).bool() {
                let model_holder = base.wrapping_add(BASE_MODEL);
                let model = e.vcall(model_holder, SLOT_MODEL_PATH, &args![]).u32();
                let loader = e.global::<u32>(MODEL_LOADER);
                list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_7330,
                    crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                        e,
                        crate::word_as(loader),
                        crate::word_as(model),
                        crate::word_as(1u32),
                        crate::word_as(1u32),
                        crate::word_as(selector)
                    )
                ; words loader, model, 1u32, 1u32, selector))
                .u32();
                let model = e.vcall(model_holder, SLOT_MODEL_PATH, &args![]).u32();
                e.with_stack(PATH_SIZE, |e, path| {
                    let path = path.addr();
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(path),
                            PATH_SIZE,
                            Ptr::new(model)
                        )
                    );
                    let slash = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0040_ab30,
                        crate::dispatch::forward::magicitem_forward_crt_strrchr(
                            e,
                            crate::word_as(path),
                            crate::word_as(BACKSLASH)
                        )
                    )
                    .addr();
                    let room = PATH_SIZE
                        .wrapping_sub(slash.wrapping_sub(path))
                        .wrapping_sub(1);
                    let idles = if e.vcall(this, SLOT_IS_CHILD, &args![1u32]).bool() {
                        PATH_CHILD_IDLES
                    } else if typed_call!(
                        forms::FAMILY,
                        0x005f_0cc0,
                        forms::actor_base::get_sex(e, base)
                    ) == FEMALE
                    {
                        PATH_FEMALE_IDLES
                    } else {
                        PATH_MALE_IDLES
                    };
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_6d30,
                        crate::crt::game_wrappers::strcpy_s(
                            e,
                            Ptr::new(slash),
                            room,
                            Ptr::new(idles)
                        )
                    );
                    let idle_manager = e.global::<u32>(IDLE_MANAGER);
                    let idle_list = e
                        .call(ROOT_FILENAME_LIST, &args![idle_manager, path, 0u32])
                        .u32();
                    let loader = e.global::<u32>(MODEL_LOADER);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_7850,
                        crate::cell_refs::reference_streams::model_loader_copy_filename_list(
                            e,
                            crate::word_as(loader),
                            crate::word_as(idle_list),
                            crate::word_as(list)
                        )
                    );
                });
            } else {
                e.with_stack(PATH_SIZE, |e, full| {
                    e.with_stack(PATH_SIZE, |e, short| {
                        let full = full.addr();
                        let short = short.addr();
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                Ptr::new(full),
                                PATH_SIZE,
                                Ptr::new(PATH_FULL_MALE_LOCOMOTION)
                            )
                        );
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                Ptr::new(short),
                                PATH_SIZE,
                                Ptr::new(PATH_MALE_LOCOMOTION)
                            )
                        );
                        let loader = e.global::<u32>(MODEL_LOADER);
                        list = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0044_7300,
                            crate::dispatch::forward::model_loader_build_file_list(
                                e,
                                crate::word_as(loader),
                                crate::word_as(full),
                                crate::word_as(short),
                                0u32
                            )
                        );
                        typed_call!(
                            crate::crt::FAMILY,
                            0x0040_6d30,
                            crate::crt::game_wrappers::strcpy_s(
                                e,
                                Ptr::new(full),
                                PATH_SIZE,
                                Ptr::new(PATH_FULL_MALE_IDLE)
                            )
                        );
                        let slash = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0040_ab30,
                            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                                e,
                                crate::word_as(full),
                                crate::word_as(BACKSLASH)
                            )
                        )
                        .addr();
                        add_holster_and_death_files(e, this, full, slash, list);
                    });
                });
            }
        }
        _ => {}
    }
    list
}
