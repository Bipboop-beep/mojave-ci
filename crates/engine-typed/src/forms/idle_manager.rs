//! `TESIdleManager`'s unit (`005ff890` to `00600f40`): the idle animation roots (`IDLE_ANIM_ROOT`)
//! and their file lists, the manager's constructor, destructor and loaded idles, its root map's
//! constructors and destructors, the root, loose idle and file list lookups, the idle directory
//! name, the used item's statics and `GetIdleToPlay`.
//!
//! **Native.** The exe's order of reads, stores and calls stays. Calls to native functions are
//! `typed_call!`s; the rest go by address. Virtual calls stay virtual. The two 0x80-byte path
//! buffers and the lookup's result cell are heap blocks, as in the translation.
//!
//! **Which thread.** Main and the loaders' threads. No floats.

use super::{debug_string, FAMILY};
use crate::{ai, animation, crt, dispatch, draw_f, pathing, process, scene};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `IDLE_ANIM_ROOT` (Xbox PDB), 0x68 bytes: `IdleArray` (+0), `LooseIdleArray` (+0x18),
/// `IdleDir` (+0x30) and twelve file lists (+0x38), one per weapon type.
const ROOT_SIZE: u32 = 0x68;
const ROOT_LOOSE_IDLE_ARRAY: u32 = 0x18;
const ROOT_KF_FILE_LISTS: u32 = 0x38;
const ROOT_KF_FILE_LIST_COUNT: u32 = 12;
/// `TESIdleManager`: the root map (+0), `bInitialized` (+0x14), the loaded idles (+0x18).
const MANAGER_INITIALIZED: u32 = 0x14;
const MANAGER_LOADED_IDLE_ARRAY: u32 = 0x18;
/// The byte set while a root's file list is built, the `ModelLoader` singleton, `"IdleAnims"`.
const BUILDING_ROOT_FLAG: u32 = 0x011c_b71c;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const IDLE_ANIMS_TEXT: u32 = 0x0101_70ec;
/// The string copy (cdecl(destination, size, source)), `strrchr` (cdecl), the append
/// (cdecl(destination, size, source)) and the substring search (cdecl(text, part)).
const STRING_COPY: u32 = 0x0040_6d30;
const STRRCHR: u32 = 0x0040_ab30;
const STRING_APPEND: u32 = 0x0040_6d50;
const STRING_FIND: u32 = 0x0048_12f0;
/// The C runtime's `strrchr` the file name list's walk calls.
const STRRCHR_CRT: u32 = 0x00ec_6e30;
const BACKSLASH: u32 = 0x5c;
/// The path buffers: 0x80 bytes (in a heap block of 0x90) and 0x104 bytes on the stack.
const KEY_SIZE: u32 = 0x80;
const KEY_BLOCK: u32 = 0x90;
const PATH_SIZE: u32 = 0x104;
const MODEL_PATH_FRAME: u32 = 0x108;
/// The `ModelLoader`'s list copy and its animation file list.
const MODEL_LOADER_COPY_FILENAME_LIST: u32 = 0x0044_7850;
const MODEL_LOADER_BUILD_KF_FILE_LIST: u32 = 0x0044_7330;
const FORM_ARRAY_CLEAR: u32 = 0x0086_3db0;
/// The left-hand file names that move from weapon type 4 to type 0.
const LEFT_HAND_NAMES: [u32; 4] = [0x0104_a030, 0x0104_a020, 0x0104_a014, 0x0104_a004];
const LEFT_HAND_WEAPON: u32 = 4;
/// A file list: an 8-byte `BSSimpleList`, its construction, add and head removal.
const LIST_SIZE: u32 = 8;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_ADD: u32 = 0x005a_e3d0;
const LIST_REMOVE_HEAD: u32 = 0x0063_f7b0;
const STRING_TEMPLATE_MAP_VTABLE: u32 = 0x0104_a070;
/// The map's `RemoveAll` and the free of its blocks; its count of buckets (+4), its table (+8)
/// and its key-copy byte (+0x10); a chain item's next (+0) and key (+4).
const MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const MAP_FREE: u32 = 0x00aa_10f0;
const MAP_BUCKETS: u32 = 4;
const MAP_TABLE: u32 = 8;
const MAP_COPIES_KEYS: u32 = 0x10;
const ITEM_KEY: u32 = 4;
const IDLE_ARRAY_COMPACT: u32 = 0x0060_0bc0;
const IDLE_ARRAY_REMOVE_ALL: u32 = 0x005e_03d0;
const IDLE_ARRAY_ADD: u32 = 0x0096_a610;
/// The idle forms' tests: `004013e0`, `TESIdleForm::InitParents`, `005ff1d0`,
/// `TESIdleForm::CheckIdleFile`, and the pick of `GetIdleToPlay`.
const FORM_TEST_4013E0: u32 = 0x0040_13e0;
const IDLE_FORM_INIT_PARENTS: u32 = 0x005f_edb0;
const IDLE_FORM_TEST_5FF1D0: u32 = 0x005f_f1d0;
const IDLE_FORM_CHECK_IDLE_FILE: u32 = 0x005f_f280;
const IDLE_FORM_PICK: u32 = 0x005f_f2e0;
/// `TESModel::GetModel` and `TESObjectREFR::GetModel`.
const MODEL_GET_MODEL: u32 = 0x0048_95b0;
const REFERENCE_GET_MODEL: u32 = 0x0057_15d0;
/// The virtual slots: a form's scalar deleting destructor, an idle's init, an actor's process.
const SLOT_DELETE: u32 = 0x10;
const SLOT_IDLE_INIT: u32 = 0x88;
const SLOT_PROCESS: u32 = 0x1e4;
/// The part of the process `GetIdleToPlay` hands the pick.
const PROCESS_PART: u32 = 0x134;
const WORD: u32 = 4;

/// The address of the `index`th word from `base + offset`.
fn word_slot(base: u32, offset: u32, index: u32) -> u32 {
    base.wrapping_add(offset)
        .wrapping_add(index.wrapping_mul(WORD))
}

/// Copies `path` into the 0x80-byte buffer and puts `"IdleAnims"` after its last backslash.
fn idle_anims_key(e: &mut Engine, buffer: u32, path: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(KEY_SIZE),
            crate::word_as(path)
        )
    );
    let separator = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_ab30,
        crate::dispatch::forward::magicitem_forward_crt_strrchr(
            e,
            crate::word_as(buffer),
            crate::word_as(BACKSLASH)
        )
    )
    .addr();
    let room = KEY_SIZE
        .wrapping_sub(separator.wrapping_sub(buffer))
        .wrapping_sub(1);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(separator.wrapping_add(1)),
            crate::word_as(room),
            crate::word_as(IDLE_ANIMS_TEXT)
        )
    );
}

// Typed from 005ff950
/// `IDLE_ANIM_ROOT::AddRootFilenameList` (`thiscall(list)`): moves each file name of `list`
/// (null: nothing) into the root's list for its weapon type (the left-hand names of type 4 go to
/// type 0), making that list when the root has none; then deletes `list`.
pub fn add_root_filename_list(e: &mut Engine, this: u32, list: u32) {
    if list == 0 {
        return;
    }
    e.with_stack(4, |e, name| {
        e.with_stack(4, |e, movement| {
            e.with_stack(4, |e, weapon| {
                e.with_stack(4, |e, prefixed| {
                    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                        let file = e.mem.u32(item);
                        e.mem.set_u32(name.addr(), file);
                        typed_call!(
                            animation::FAMILY,
                            0x005f_38d0,
                            animation::anim_group::parse_file_name(
                                e,
                                Ptr::new(file),
                                movement,
                                weapon,
                                prefixed
                            )
                        );
                        if e.mem.u32(weapon.addr()) == LEFT_HAND_WEAPON {
                            let file = e.mem.u32(name.addr());
                            let separator = engine_core::typed_call!(
                                crate::crt::FAMILY,
                                0x00ec_6e30,
                                crate::crt::unplaced_b_g5::strrchr(
                                    e,
                                    crate::word_as(file),
                                    crate::word_as(BACKSLASH)
                                )
                            )
                            .addr();
                            if separator != 0 {
                                let file_name = separator.wrapping_add(1);
                                let mut left_hand = false;
                                for text in LEFT_HAND_NAMES {
                                    let differs = typed_call!(
                                        crt::FAMILY,
                                        0x00ec_68e4,
                                        crt::string::stricmp(e, file_name, text)
                                    );
                                    if differs == 0 {
                                        left_hand = true;
                                        break;
                                    }
                                }
                                if left_hand {
                                    e.mem.set_u32(weapon.addr(), 0);
                                }
                            }
                        }
                        let weapon_type = e.mem.u32(weapon.addr());
                        let slot = word_slot(this, ROOT_KF_FILE_LISTS, weapon_type);
                        if e.mem.u32(slot) == 0 {
                            let block = typed_call!(
                                crt::FAMILY,
                                0x0040_1000,
                                crt::crt_a::operator_new(e, LIST_SIZE)
                            )
                            .addr();
                            let made = if block == 0 {
                                0
                            } else {
                                engine_core::typed_call!(
                                    crate::ai::FAMILY,
                                    0x0096_a2d0,
                                    crate::ai::playercharacter_p4::fn_0096a2d0(
                                        e,
                                        crate::word_as(block)
                                    )
                                )
                                .addr()
                            };
                            e.mem.set_u32(slot, made);
                        }
                        let target = e.mem.u32(slot);
                        engine_core::typed_call!(
                            crate::forms::FAMILY,
                            0x005a_e3d0,
                            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                                e,
                                crate::word_as(target),
                                crate::word_as(name)
                            )
                        );
                        engine_core::typed_call!(
                            crate::sky::FAMILY,
                            0x0063_f7b0,
                            crate::sky::runs::pop_first_node(e, crate::word_as(list))
                        );
                    }
                });
            });
        });
    });
    typed_call!(
        scene::FAMILY,
        0x0047_02f0,
        scene::containers::list_delete(e, Ptr::new(list), 1)
    );
}

// Typed from 005ffbf0
/// Adds a non-null `idle` to the loaded idles (`thiscall(idle)`; the add gets the argument's
/// address).
pub fn add_loaded_idle(e: &mut Engine, this: u32, idle: u32) {
    if idle == 0 {
        return;
    }
    e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), idle);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(
                e,
                crate::word_as(this.wrapping_add(MANAGER_LOADED_IDLE_ARRAY)),
                crate::word_as(item)
            )
        );
    });
}

/// Stores a null idle at `index` of the loaded idles (the store gets a zero local's address).
fn clear_loaded_idle(e: &mut Engine, array: u32, index: u32) {
    e.with_stack(4, |e, zero| {
        e.mem.set_u32(zero.addr(), 0);
        typed_call!(
            process::FAMILY,
            0x0096_ae90,
            process::array::set_element(e, Ptr::new(array), index, zero)
        );
    });
}

/// The loaded idles' size, as the exe reads it once.
fn loaded_idle_count(e: &mut Engine, array: u32) -> u32 {
    u32::from(typed_call!(
        dispatch::FAMILY,
        0x0065_8930,
        dispatch::scene::array_size(e, Ptr::new(array))
    ))
}

/// The idle at `index` of the loaded idles.
fn loaded_idle(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

// Typed from 005ffc20
/// Initialises the loaded idles (`thiscall`): a null idle, or one `004013e0` says yes to, is
/// cleared, the others get their virtual `+0x88`; then each idle `InitParents` says yes to is
/// cleared; then the array is compacted and `bInitialized` set. The count is read once.
pub fn init_loaded_idles(e: &mut Engine, this: u32) {
    let array = this.wrapping_add(MANAGER_LOADED_IDLE_ARRAY);
    let count = loaded_idle_count(e, array);
    let mut index = 0u32;
    while index < count {
        let idle = loaded_idle(e, array, index);
        if idle == 0
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_13e0,
                crate::dispatch::form_words::flag_8(e, crate::word_as(idle))
            )
        {
            clear_loaded_idle(e, array, index);
        } else {
            e.vcall(idle, SLOT_IDLE_INIT, &args![]);
        }
        index += 1;
    }
    let mut index = 0u32;
    while index < count {
        let idle = loaded_idle(e, array, index);
        if idle != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005f_edb0,
                crate::forms::idle_order::insert_idle(e, crate::word_as(idle))
            )
        {
            clear_loaded_idle(e, array, index);
        }
        index += 1;
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_0bc0,
        crate::forms::unplaced_a_006::idle_array_compact(e, crate::word_as(array))
    );
    e.mem.set_u8(this.wrapping_add(MANAGER_INITIALIZED), 1);
}

/// Each form of a form array (count read once) deleted through its virtual `+0x10` with 1.
fn delete_forms(e: &mut Engine, array: u32) {
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    let mut index = 0u32;
    while index < count {
        let form = typed_call!(
            ai::FAMILY,
            0x004d_6170,
            ai::actor_update::form_array_at(e, Ptr::new(array), index)
        );
        if form != 0 {
            e.vcall(form, SLOT_DELETE, &args![1u32]);
        }
        index += 1;
    }
}

/// Empties a root's twelve file lists: each name freed and removed, the list deleted; with
/// `clear`, the slot cleared after.
fn release_file_lists(e: &mut Engine, root: u32, clear: bool) {
    let mut index = 0u32;
    while index < ROOT_KF_FILE_LIST_COUNT {
        let slot = word_slot(root, ROOT_KF_FILE_LISTS, index);
        if e.mem.u32(slot) != 0 {
            loop {
                let list = e.mem.u32(slot);
                if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                    break;
                }
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
                let name = e.mem.u32(item);
                typed_call!(
                    draw_f::FAMILY,
                    0x0040_1030,
                    draw_f::memory::operator_delete(e, Ptr::new(name))
                );
                let list = e.mem.u32(slot);
                engine_core::typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(list))
                );
            }
            let list = e.mem.u32(slot);
            if list != 0 {
                typed_call!(
                    scene::FAMILY,
                    0x0047_02f0,
                    scene::containers::list_delete(e, Ptr::new(list), 1)
                );
            }
            if clear {
                e.mem.set_u32(slot, 0);
            }
        }
        index += 1;
    }
}

/// Walks the root map: `f(root, key)` for each entry with a root (the key and value cleared
/// before each step).
fn for_each_root(e: &mut Engine, this: u32, mut f: impl FnMut(&mut Engine, u32, u32)) {
    let map = Ptr::new(this);
    let first = typed_call!(scene::FAMILY, 0x004b_9ba0, scene::maths::map_first(e, map));
    e.with_stack(4, |e, position| {
        e.mem.set_u32(position.addr(), first);
        e.with_stack(4, |e, key| {
            e.with_stack(4, |e, value| {
                while e.mem.u32(position.addr()) != 0 {
                    e.mem.set_u32(value.addr(), 0);
                    e.mem.set_u32(key.addr(), 0);
                    typed_call!(
                        pathing::FAMILY,
                        0x006b_7f20,
                        pathing::navmesh_info_map::map_step(e, map, position, key, value)
                    );
                    let root = e.mem.u32(value.addr());
                    if root != 0 {
                        let name = e.mem.u32(key.addr());
                        f(e, root, name);
                    }
                }
            });
        });
    });
}

// Typed from 005ffd20
/// Releases everything the manager holds (`thiscall`): for each root, the forms of both its
/// arrays, its file lists and the root itself; then the loaded idles, the array's removal of all
/// and the map's `RemoveAll`.
pub fn release_all(e: &mut Engine, this: u32) {
    for_each_root(e, this, |e, root, _| {
        delete_forms(e, root);
        delete_forms(e, root.wrapping_add(ROOT_LOOSE_IDLE_ARRAY));
        release_file_lists(e, root, false);
        typed_call!(
            crate::forms::FAMILY,
            0x005f_ff90,
            crate::forms::destroy::idle_anim_root_scalar_deleting_destructor(e, Ptr::new(root), 1)
        )
        .addr();
    });
    let array = this.wrapping_add(MANAGER_LOADED_IDLE_ARRAY);
    let count = loaded_idle_count(e, array);
    let mut index = 0u32;
    while index < count {
        let idle = loaded_idle(e, array, index);
        if idle != 0 {
            e.vcall(idle, SLOT_DELETE, &args![1u32]);
        }
        index += 1;
    }
    e.call(IDLE_ARRAY_REMOVE_ALL, &args![array]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0043_8af0,
        crate::forms::shared_queries::clear_buckets(e, crate::word_as(this))
    );
}

// Typed from 00600030
/// Deletes the forms of each root (`thiscall`, from the map's `ClearData`): its idle array's,
/// the array cleared, then its loose array's, that array cleared.
pub fn clear_root_forms(e: &mut Engine, this: u32) {
    for_each_root(e, this, |e, root, _| {
        let loose = root.wrapping_add(ROOT_LOOSE_IDLE_ARRAY);
        delete_forms(e, root);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_3db0,
            crate::forms::component_queries::tessaveloadgame_release(e, crate::word_as(root))
        );
        delete_forms(e, loose);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0086_3db0,
            crate::forms::component_queries::tessaveloadgame_release(e, crate::word_as(loose))
        );
    });
}

/// `new IDLE_ANIM_ROOT(path)`: null when the allocation fails.
fn new_root(e: &mut Engine, path: u32) -> u32 {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, ROOT_SIZE)
    )
    .addr();
    if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x005f_f890,
            crate::forms::lifecycle::idle_anim_root_construct(e, Ptr::new(block), Ptr::new(path))
        )
        .addr()
    }
}

// Typed from 00600170
/// `TESIdleManager::AddRootIdleArray` (`thiscall(path, list, force)`): null while a root's list
/// is being built and `force` is 0, or for a null or empty path; else the root registered for the
/// path, or a new one: from `list` copied by the `ModelLoader`, registered under the path's
/// `IdleAnims` key; without a list, from the `ModelLoader`'s file list for the path (the building
/// flag set around it), registered under the path.
pub fn add_root_idle_array(e: &mut Engine, this: u32, path: u32, filenames: u32, force: u8) -> u32 {
    let building = e.global::<u8>(BUILDING_ROOT_FLAG);
    if (building != 0 && force == 0) || path == 0 || e.mem.i8(path) == 0 {
        return 0;
    }
    let found = typed_call!(FAMILY, 0x0060_0560, root_idle_array(e, this, path));
    if found != 0 {
        return found;
    }
    if filenames != 0 {
        let buffer = e.mem.alloc(KEY_BLOCK);
        idle_anims_key(e, buffer, path);
        let array = new_root(e, path);
        let loader = e.global::<u32>(MODEL_LOADER);
        let list = e
            .call(
                MODEL_LOADER_COPY_FILENAME_LIST,
                &args![loader, filenames, 0u32],
            )
            .u32();
        typed_call!(FAMILY, 0x005f_f950, add_root_filename_list(e, array, list));
        typed_call!(
            scene::FAMILY,
            0x0047_0200,
            scene::string_maps::set_at(e, Ptr::new(this), buffer, array)
        );
        e.mem.free(buffer);
        array
    } else {
        let array = new_root(e, path);
        e.set_global::<u8>(BUILDING_ROOT_FLAG, 1);
        let loader = e.global::<u32>(MODEL_LOADER);
        let list = e
            .call(
                MODEL_LOADER_BUILD_KF_FILE_LIST,
                &args![loader, path, 1u32, 0u32, 0u32],
            )
            .u32();
        typed_call!(FAMILY, 0x005f_f950, add_root_filename_list(e, array, list));
        e.set_global::<u8>(BUILDING_ROOT_FLAG, 0);
        typed_call!(
            scene::FAMILY,
            0x0047_0200,
            scene::string_maps::set_at(e, Ptr::new(this), path, array)
        );
        array
    }
}

// Typed from 006003c0
/// `TESIdleManager::RebuildRootFilenameLists` (`thiscall`): for each root, its file lists
/// emptied (each slot cleared), then the `ModelLoader`'s file list for its key added.
pub fn rebuild_root_filename_lists(e: &mut Engine, this: u32) {
    for_each_root(e, this, |e, root, name| {
        release_file_lists(e, root, true);
        let loader = e.global::<u32>(MODEL_LOADER);
        let list = e
            .call(
                MODEL_LOADER_BUILD_KF_FILE_LIST,
                &args![loader, name, 1u32, 0u32, 0u32],
            )
            .u32();
        typed_call!(FAMILY, 0x005f_f950, add_root_filename_list(e, root, list));
    });
}

// Typed from 006004f0
/// `AddRootIdleArray` of a model (`thiscall(model)`): its idle directory into a stack buffer,
/// then `AddRootIdleArray(directory, 0, 0)`; null without a model.
pub fn add_root_idle_array_of_model(e: &mut Engine, this: u32, model: u32) -> u32 {
    if model == 0 {
        return 0;
    }
    e.with_stack(PATH_SIZE, |e, name| {
        let path = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_95b0,
            crate::forms::component_queries::tes_model_get_model(e, crate::word_as(model))
        );
        typed_call!(FAMILY, 0x0060_07f0, idle_dir_name(e, path, name.addr()));
        typed_call!(
            FAMILY,
            0x0060_0170,
            add_root_idle_array(e, this, name.addr(), 0, 0)
        )
    })
}

/// The map lookup of a non-empty path: the value found, or null.
fn lookup_root(e: &mut Engine, this: u32, path: u32) -> u32 {
    if path == 0 || e.mem.i8(path) == 0 {
        return 0;
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), 0);
        let found = typed_call!(
            dispatch::FAMILY,
            0x0085_3130,
            dispatch::refs::map_lookup(e, Ptr::new(this), path, Ptr::new(value.addr()))
        );
        if found != 0 {
            e.mem.u32(value.addr())
        } else {
            0
        }
    })
}

// Typed from 00600560
/// `TESIdleManager::GetRootIdleArray` (`thiscall(path)`): the root registered for a non-empty
/// path, else null.
pub fn root_idle_array(e: &mut Engine, this: u32, path: u32) -> u32 {
    lookup_root(e, this, path)
}

// Typed from 006005c0
/// `GetRootIdleArray` of a model (`thiscall(model)`): the root of its idle directory; null
/// without a model.
pub fn root_idle_array_of_model(e: &mut Engine, this: u32, model: u32) -> u32 {
    if model == 0 {
        return 0;
    }
    e.with_stack(MODEL_PATH_FRAME, |e, directory| {
        let path = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_95b0,
            crate::forms::component_queries::tes_model_get_model(e, crate::word_as(model))
        );
        typed_call!(
            FAMILY,
            0x0060_07f0,
            idle_dir_name(e, path, directory.addr())
        );
        typed_call!(
            FAMILY,
            0x0060_0560,
            root_idle_array(e, this, directory.addr())
        )
    })
}

// Typed from 00600630
/// `TESIdleManager::GetLooseIdleArray` (`thiscall(path)`): the loose array (+0x18) of the root
/// registered for a non-empty path, else null.
pub fn loose_idle_array(e: &mut Engine, this: u32, path: u32) -> u32 {
    let root = lookup_root(e, this, path);
    if root == 0 {
        0
    } else {
        root.wrapping_add(ROOT_LOOSE_IDLE_ARRAY)
    }
}

// Typed from 00600690
/// `GetLooseIdleArray` of a model (`thiscall(model)`): the loose array of its idle directory's
/// root; null without a model.
pub fn loose_idle_array_of_model(e: &mut Engine, this: u32, model: u32) -> u32 {
    if model == 0 {
        return 0;
    }
    e.with_stack(PATH_SIZE, |e, name| {
        let path = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_95b0,
            crate::forms::component_queries::tes_model_get_model(e, crate::word_as(model))
        );
        typed_call!(FAMILY, 0x0060_07f0, idle_dir_name(e, path, name.addr()));
        typed_call!(FAMILY, 0x0060_0630, loose_idle_array(e, this, name.addr()))
    })
}

// Typed from 00600700
/// `TESIdleManager::GetRootFilenameList` (`thiscall(path, index)`): for a non-empty path, the
/// `index`th file list of the root registered under its `IdleAnims` key; else null.
pub fn root_filename_list(e: &mut Engine, this: u32, path: u32, index: u32) -> u32 {
    if path == 0 || e.mem.i8(path) == 0 {
        return 0;
    }
    let buffer = e.mem.alloc(KEY_BLOCK);
    let entry_cell = e.mem.alloc(4);
    e.mem.set_u32(entry_cell, 0);
    idle_anims_key(e, buffer, path);
    let found = typed_call!(
        dispatch::FAMILY,
        0x0085_3130,
        dispatch::refs::map_lookup(e, Ptr::new(this), buffer, Ptr::new(entry_cell))
    );
    let entry = e.mem.u32(entry_cell);
    let result = if found != 0 && entry != 0 {
        e.mem.u32(word_slot(entry, ROOT_KF_FILE_LISTS, index))
    } else {
        0
    };
    e.mem.free(entry_cell);
    e.mem.free(buffer);
    result
}

// Typed from 006007f0
/// `TESIdleManager::GetIdleDirName` (cdecl(model path, out)): `out` emptied; for a non-empty
/// path, its copy cut after its `IdleAnims` part, or else after its last backslash with
/// `IdleAnims` appended (nothing without one), copied into `out`.
pub fn idle_dir_name(e: &mut Engine, model: u32, out: u32) {
    e.mem.set_u8(out, 0);
    if model == 0 || e.mem.i8(model) == 0 {
        return;
    }
    e.with_stack(PATH_SIZE, |e, copy| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(copy),
                crate::word_as(PATH_SIZE),
                crate::word_as(model)
            )
        );
        let part = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0048_12f0,
            crate::forms::component_members::find_substring(
                e,
                crate::word_as(copy),
                crate::word_as(IDLE_ANIMS_TEXT)
            )
        );
        if part != 0 {
            let length = typed_call!(
                FAMILY,
                0x0044_a670,
                debug_string::text_length(e, IDLE_ANIMS_TEXT)
            );
            e.mem.set_u8(part.wrapping_add(length), 0);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(out),
                    crate::word_as(PATH_SIZE),
                    crate::word_as(copy)
                )
            );
        } else {
            let separator = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_ab30,
                crate::dispatch::forward::magicitem_forward_crt_strrchr(
                    e,
                    crate::word_as(copy),
                    crate::word_as(BACKSLASH)
                )
            )
            .addr();
            if separator != 0 {
                e.mem.set_u8(separator.wrapping_add(1), 0);
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(out),
                        crate::word_as(PATH_SIZE),
                        crate::word_as(copy)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(out),
                        crate::word_as(PATH_SIZE),
                        crate::word_as(IDLE_ANIMS_TEXT)
                    )
                );
            }
        }
    });
}

// Typed from 00600950
/// `TESIdleManager::GetIdleToPlay` (`thiscall(actor, word)`): for a non-null actor, each idle of
/// its model's idle directory's root asked in turn (`005ff2e0(actor, word, process + 0x134)`, the
/// process part null with no process) until one answers; an answer `005ff1d0` says yes to but
/// `CheckIdleFile` says no to becomes null.
pub fn idle_to_play(e: &mut Engine, this: u32, actor: u32, word: u32) -> u32 {
    let mut result = 0u32;
    if actor != 0 {
        e.with_stack(PATH_SIZE, |e, name| {
            let path = engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0057_15d0,
                crate::refr_3d::set_3d::tes_object_refr_get_model(e, crate::word_as(actor))
            );
            typed_call!(FAMILY, 0x0060_07f0, idle_dir_name(e, path, name.addr()));
            let process = e.vcall(actor, SLOT_PROCESS, &args![]).u32();
            let root = typed_call!(FAMILY, 0x0060_0560, root_idle_array(e, this, name.addr()));
            if root != 0 {
                let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, root));
                let mut index = 0u32;
                while index < count {
                    let idle = typed_call!(
                        ai::FAMILY,
                        0x004d_6170,
                        ai::actor_update::form_array_at(e, Ptr::new(root), index)
                    );
                    if idle != 0 {
                        let part = if process == 0 {
                            0
                        } else {
                            process.wrapping_add(PROCESS_PART)
                        };
                        result = e
                            .call(IDLE_FORM_PICK, &args![idle, actor, word, part])
                            .u32();
                    }
                    if result != 0 {
                        break;
                    }
                    index += 1;
                }
            }
        });
    }
    if result != 0
        && engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_f1d0,
            crate::forms::records::tes_idle_form_c_anim_data_bit_7_set(e, crate::word_as(result))
        )
        && !engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_f280,
            crate::forms::entry_conditions::tes_idle_form_check_idle_file(
                e,
                crate::word_as(result)
            )
        )
    {
        result = 0;
    }
    result
}

// Typed from 00600d90
/// The string template map's destructor body (`thiscall`): its vtable; when it copies its keys,
/// each key of each bucket's chain freed; then the `NiTMap` one.
pub fn string_template_map_destruct(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, STRING_TEMPLATE_MAP_VTABLE);
    if e.mem.u8(this.wrapping_add(MAP_COPIES_KEYS)) != 0 {
        let mut bucket = 0u32;
        while bucket < e.mem.u32(this.wrapping_add(MAP_BUCKETS)) {
            let table = e.mem.u32(this.wrapping_add(MAP_TABLE));
            let mut item = e.mem.u32(word_slot(table, 0, bucket));
            while item != 0 {
                let current = item;
                item = e.mem.u32(current);
                let key = e.mem.u32(current.wrapping_add(ITEM_KEY));
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00aa_10f0,
                    crate::dispatch::object_callbacks::release(e, crate::word_as(key))
                );
            }
            bucket = bucket.wrapping_add(1);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0060_0e50,
        crate::forms::operations::ni_t_map_base_destruct(e, Ptr::new(this))
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x005f_f950, add_root_filename_list(u32, u32)),
        entry!(0x005f_fbf0, add_loaded_idle(u32, u32)),
        entry!(0x005f_fc20, init_loaded_idles(u32)),
        entry!(0x005f_fd20, release_all(u32)),
        entry!(0x0060_0030, clear_root_forms(u32)),
        entry!(0x0060_0170, add_root_idle_array(u32, u32, u32, u8) -> u32),
        entry!(0x0060_03c0, rebuild_root_filename_lists(u32)),
        entry!(0x0060_04f0, add_root_idle_array_of_model(u32, u32) -> u32),
        entry!(0x0060_0560, root_idle_array(u32, u32) -> u32),
        entry!(0x0060_05c0, root_idle_array_of_model(u32, u32) -> u32),
        entry!(0x0060_0630, loose_idle_array(u32, u32) -> u32),
        entry!(0x0060_0690, loose_idle_array_of_model(u32, u32) -> u32),
        entry!(0x0060_0700, root_filename_list(u32, u32, u32) -> u32),
        entry!(0x0060_07f0, idle_dir_name(u32, u32)),
        entry!(0x0060_0950, idle_to_play(u32, u32, u32) -> u32),
        entry!(0x0060_0d90, string_template_map_destruct(u32)),
    ]
}
