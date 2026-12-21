//! The camera path unit of `fallout shared` (batch forms-002): `BGSCameraPath`'s constructor,
//! destructor, start values, clear, load, `InitItem`, parent and next-path fixing, child array,
//! copy, compare, duplicate and save, each as the exe does it.
//!
//! `BGSCameraPath` is 0x38 bytes: the form at +0, the conditions at +0x18, the shot list at
//! +0x20, the data byte at +0x28, the child array at +0x2C, the parent path at +0x30 and the
//! previous path at +0x34. The root path array is at `011ca700`.
//!
//! **Native.** The field reads and writes are done in place, and the calls this batch holds are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the allocator, the string and list functions, the form array's operations, the
//! form lookup and cast, the file's chunk readers, the warning printer and the virtual slots
//! (every virtual call goes through its slot).
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here.

use super::actor_base::cast_form as cast;
use super::FAMILY;
use engine_core::abi::RetVal;
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// The root camera path array (`011ca700`).
const ROOT_PATHS: u32 = 0x011c_a700;
/// `NiFormArray::GetIndexForForm` (engine map), `004d6100` (`RET 4`).
const ARRAY_INDEX_OF: u32 = 0x004d_6100;
/// `NiFormArray::GetFormAt` (engine map), `004d6170` (`RET 4`).
const ARRAY_FORM_AT: u32 = 0x004d_6170;
/// `0061bdc0` (`thiscall`): compacts a form array.
/// `0061bc10` (`thiscall`, `RET 8`): inserts a form at an index.
/// `0061bd20` (`thiscall`, `RET 8`): removes the entry at an index into an out word.
const TYPE_CAMERA_PATH: u32 = 0x0118_c268;
const TYPE_CAMERA_SHOT: u32 = 0x0118_6334;
/// `005b5e40` (`cdecl`, variadic): writes a warning.
const WARN: u32 = 0x005b_5e40;
/// Chunk words.
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_CTDA: u32 = 0x4144_5443;
const CHUNK_DATA: u32 = 0x4154_4144;
const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_SNAM: u32 = 0x4d41_4e53;

/// `004867a0` (`ECX` = form, `RET 8`: a byte, the references map): the form's duplicate.
const FORM_DUPLICATE: u32 = 0x0048_67a0;
/// The child's virtual slot that duplicates it (`RET 8`: the byte and the map).
const SLOT_DUPLICATE: u32 = 0x40;
/// The path's data byte (+0x28) and child array (+0x2C).
const DATA_OFFSET: u32 = 0x28;
const CHILDREN_OFFSET: u32 = 0x2c;
/// `pParentPath` (+0x30) and `pPrevPath` (+0x34).
const PARENT_OFFSET: u32 = 0x30;
const PREVIOUS_OFFSET: u32 = 0x34;
/// The path's vtable.
const PATH_VTABLE: u32 = 0x0103_245c;

/// The form a stored form ID names, as the path's file sees it:
/// `TESForm::AddCompileIndex(&id, GetFile(-1))` on a local, then the form (`004839c0`) cast to
/// `target`. Answers the cast and the adjusted ID.
fn resolve(e: &mut Engine, this: Ptr, id: u32, target: u32) -> (u32, u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), id);
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(this),
                crate::word_as(0xffff_ffffu32)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(slot), crate::word_as(file))
        );
        let id = e.mem.u32(slot.addr());
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        (cast(e, form, target), id)
    })
}

/// A warning with the path's name: a local `BSStringT` filled by virtual slot 0x90,
/// `005b5e40(format, words..., characters)`, then the string destroyed.
fn warn_with_name(e: &mut Engine, this: Ptr, format: u32, id: Option<u32>) {
    e.with_stack(8, |e, name| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(name))
        );
        e.vcall(this.addr(), 0x90, &args![name]);
        let chars = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name));
        match id {
            Some(id) => e.call(WARN, &args![format, id, chars]),
            None => e.call(WARN, &args![format, chars]),
        };
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(name))
        );
    });
}

// Typed from 0058a380
/// Constructor of the form `CreateFormOfType` (`00465110`) makes for form type 0x5c (0x38
/// bytes); `ECX` is the object. The engine map names it `BGSCameraPath::BGSCameraPath` (Xbox
/// PDB); the RTTI name of the vtable it stores at `+0` (`0x0103_245c`) is `BGSCameraPath`, which
/// agrees. It runs the base and component constructors by address, stores the vtable pointers
/// and sets the fields to their start values.
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie bookkeeping are not
/// translated.
pub fn fn_0058a380(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(base, PATH_VTABLE);
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0890,
        crate::forms::conditions::construct(e, crate::word_as(base + 0x18))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(base + 0x20))
    );
    e.call(0x004f_15a0, &args![this, 0x5cu32]);
    e.mem.set_u32(base + 0x2c, 0x0);
    typed_call!(FAMILY, 0x0058_a620, fn_0058a620(e, this));
    this
}

// Typed from 0058a420
pub fn fn_0058a420(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x0058_a450,
        crate::forms::bgscamerapath::fn_0058a450(e, crate::word_as(this))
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

// Typed from 0058a450
/// `BGSCameraPath`'s destructor (no Xbox PDB name; the vtable `0103245c`): clears the path
/// (`0058a650`); unless `004226e0` on the object at `011c3f2c` says so, unlinks it: from its
/// parent (`00671d10`, then `0058b730` on the parent) or, without one, from the root array
/// (`011ca700`): the next root path's previous path becomes this one's, the entry is removed and
/// the array compacted. Every child (`0058b600` of them, `0058b630`) loses its parent and is
/// deleted (virtual slot 0x10 with 1), then the child array (+0x2C, slot 0 with 1). Then the shot
/// list (+0x20, `0046ffb0`), the conditions (+0x18, `006808b0`) and `TESForm::~TESForm`.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef800e`) are not translated.
pub fn fn_0058a450(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PATH_VTABLE);
    typed_call!(FAMILY, 0x0058_a650, fn_0058a650(e, this));
    let guard = e.mem.u32(0x011c_3f2c);
    if !(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(guard))
    ) != 0)
    {
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this)) != 0 {
            let parent = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
            typed_call!(
                crate::forms::FAMILY,
                0x0058_b730,
                crate::forms::bgscamerapath::fn_0058b730(
                    e,
                    crate::word_as(parent),
                    crate::word_as(this)
                )
            );
        } else {
            let roots = e.mem.u32(ROOT_PATHS);
            let roots = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots));
            if roots != 0 {
                let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_6100,
                    crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
                        e,
                        crate::word_as(roots),
                        crate::word_as(this)
                    )
                ))
                .u32();
                if index != 0xffff_ffff {
                    let next = e
                        .call(ARRAY_FORM_AT, &args![roots, index.wrapping_add(1)])
                        .u32();
                    if next != 0 {
                        let previous = typed_call!(
                            crate::ai::FAMILY,
                            0x005f_36f0,
                            crate::ai::movement::word_at_34(e, crate::word_as(this))
                        );
                        typed_call!(
                            crate::ai::FAMILY,
                            0x008d_7dc0,
                            crate::ai::records::low_process_set_item_being_used(
                                e,
                                crate::word_as(next),
                                crate::word_as(previous)
                            )
                        );
                    }
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0048_6b80,
                        crate::scene::containers::words_remove_at(
                            e,
                            crate::word_as(roots),
                            crate::word_as(index)
                        )
                    );
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(roots)); registers roots);
                }
            }
        }
    }
    if e.mem.u32(base + 0x2c) != 0 {
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0058_b600,
            crate::forms::methods::get_form_array(e, crate::word_as(this))
        );
        if count != 0 {
            let mut i = 0u32;
            while i < count {
                let child = typed_call!(
                    crate::forms::FAMILY,
                    0x0058_b630,
                    crate::forms::methods::ni_form_array_get_form_at(
                        e,
                        crate::word_as(this),
                        crate::word_as(i)
                    )
                )
                .addr();
                typed_call!(
                    crate::animation::FAMILY,
                    0x005f_4bb0,
                    crate::animation::anim_group::set_parent_name(e, crate::word_as(child), 0u32)
                );
                if child != 0 {
                    e.vcall(child, 0x10, &args![1u32]);
                }
                i += 1;
            }
        }
        let children = e.mem.u32(base + 0x2c);
        if children != 0 {
            e.vcall(children, 0, &args![1u32]);
        }
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(base + 0x20))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(base + 0x18))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0058a620
pub fn fn_0058a620(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + DATA_OFFSET, 0);
    e.mem.set_u32(this.addr() + PARENT_OFFSET, 0);
    e.mem.set_u32(this.addr() + PREVIOUS_OFFSET, 0);
}

// Typed from 0058a650
pub fn fn_0058a650(e: &mut Engine, this: Ptr) {
    let conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0068_0fe0,
        crate::forms::conditions::clear(e, crate::word_as(conditions))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(this.addr() + 0x20))
    );
}

// Typed from 0058a9e0
/// `BGSCameraPath::Load` (Xbox PDB, matched by the engine map): false unless the record's form
/// type is 0x5C. The default path (`0058b960`) is first taken out of the root array
/// (`011ca700`); then `TESForm::LoadForm` and the chunks: `OBND` (virtual slot 0xE0), `CTDA`
/// (`TESCondition::Load`), `DATA` (`TESForm::LoadData` into +0x28, 1 byte), `EDID` (a stack
/// buffer of the chunk's size, at most 0x200 bytes, to slot 0x134), `ANAM` (8 bytes,
/// byte-swapped for a big-endian file, to `pParentPath`/`pPrevPath` as form IDs, then
/// `005ffbf0` adds the path to the root array), `SNAM` (a shot ID added to the shot list,
/// `00905820`). True at the end.
///
/// The `/GS` cookie check (`00ec408c`) of its frame is not translated.
pub fn bgs_camera_path_load(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ) != 0x5c
    {
        return false;
    }
    if base
        == typed_call!(
            crate::forms::FAMILY,
            0x0058_b960,
            crate::forms::bgscamerapathmanager::fn_0058b960(e)
        )
    {
        let roots = e.mem.u32(ROOT_PATHS);
        let roots = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots));
        let index = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_6100,
            crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
                e,
                crate::word_as(roots),
                crate::word_as(this)
            )
        ))
        .u32();
        if index != 0xffff_ffff {
            typed_call!(
                crate::scene::FAMILY,
                0x0048_6b80,
                crate::scene::containers::words_remove_at(
                    e,
                    crate::word_as(roots),
                    crate::word_as(index)
                )
            );
            engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(roots)); registers roots);
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_OBND => {
                e.vcall(base, 0xe0, &args![file]);
            }
            CHUNK_CTDA => {
                let conditions = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(this))
                );
                typed_call!(
                    crate::scripts::FAMILY,
                    0x0068_0960,
                    crate::scripts::condition::condition_load(
                        e,
                        crate::word_as(conditions),
                        crate::word_as(file)
                    )
                );
            }
            CHUNK_DATA => {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(base + DATA_OFFSET),
                        crate::word_as(1u32)
                    )
                );
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                // `__alloca_probe_16` (`00ec5ec0`): the buffer on the stack.
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text), crate::word_as(0x200u32)); registers file, text, 0x200u32);
                    e.vcall(base, 0x134, &args![text]);
                });
            }
            CHUNK_ANAM => {
                e.with_stack(8, |e, ids| {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x0040_3d30,
                        crate::crt::mem::memset_wrapper(
                            e,
                            crate::word_as(ids),
                            crate::word_as(0u32),
                            8u32
                        )
                    );
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(ids), crate::word_as(8u32)); registers file, ids, 8u32);
                    if (typed_call!(
                        crate::forms::FAMILY,
                        0x0040_1680,
                        crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                            e,
                            crate::word_as(file)
                        )
                    ) != 0)
                    {
                        typed_call!(
                            crate::forms::FAMILY,
                            0x0046_2230,
                            crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                                e,
                                crate::word_as(ids)
                            )
                        );
                    }
                    let parent = e.mem.u32(ids.addr());
                    let previous = e.mem.u32(ids.addr() + 4);
                    e.mem.set_u32(base + PARENT_OFFSET, parent);
                    e.mem.set_u32(base + PREVIOUS_OFFSET, previous);
                });
                let roots = e.mem.u32(ROOT_PATHS);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x005f_fbf0,
                    crate::forms::idle_manager::add_loaded_idle(
                        e,
                        crate::word_as(roots),
                        crate::word_as(this)
                    )
                );
            }
            CHUNK_SNAM => {
                e.with_stack(8, |e, words| {
                    e.mem.set_u32(words.addr(), 0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(words)
                        )
                    );
                    let shot = e.mem.u32(words.addr());
                    e.mem.set_u32(words.addr() + 4, shot);
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5820,
                        crate::ai::actor_state::highprocess_update_operator_new(
                            e,
                            crate::word_as(base + 0x20),
                            crate::word_as(words.addr() + 4)
                        )
                    );
                });
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 0058ad90
pub fn bgs_camera_path_init_item(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x0068_0a20,
        crate::scripts::condition::condition_init_item(
            e,
            crate::word_as(conditions),
            crate::word_as(this)
        )
    );
    let mut node = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let id = e.mem.u32(item);
        let (shot, id) = resolve(e, this, id, TYPE_CAMERA_SHOT);
        if shot == 0 {
            if previous != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
            if e.call(0x0047_4cb0, &args![this]).u32() != 0 {
                let name = e.vcall(this.addr(), 0x130, &args![]).u32();
                e.call(WARN, &args![0x0103_25e8u32, id, name]);
            } else {
                let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
                e.call(WARN, &args![0x0103_2598u32, id, form_id]);
            }
        } else {
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), shot);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(node),
                        crate::word_as(slot)
                    )
                );
            });
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
}

// Typed from 0058aef0
/// `BGSCameraPath::InitParents` (Xbox PDB, matched by the engine map): resolves `pParentPath`
/// (+0x30) and `pPrevPath` (+0x34) from their form IDs (a `DEFAULT` warning and a false answer
/// for one not found; the pointer is stored either way), then inserts the path into its parent's
/// child array (`0058b350`) or the root array (`011ca700`): right after its previous path, or at
/// the end (count + 1) without one or when `00440d80` says so, and fixes the order
/// (`0058b190`). Without an array: a warning and false.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef8048`) are not translated.
pub fn bgs_camera_path_init_parents(e: &mut Engine, this: Ptr) -> bool {
    let mut ok = true;
    let mut parent = 0u32;
    let id = e.mem.u32(this.addr() + PARENT_OFFSET);
    if id != 0 {
        let (found, id) = resolve(e, this, id, TYPE_CAMERA_PATH);
        parent = found;
        if parent == 0 {
            warn_with_name(e, this, 0x0103_269c, Some(id));
            ok = false;
        }
        typed_call!(
            crate::animation::FAMILY,
            0x005f_4bb0,
            crate::animation::anim_group::set_parent_name(
                e,
                crate::word_as(this),
                crate::word_as(parent)
            )
        );
    }
    let mut previous = 0u32;
    let id = e.mem.u32(this.addr() + PREVIOUS_OFFSET);
    if id != 0 {
        let (found, id) = resolve(e, this, id, TYPE_CAMERA_PATH);
        previous = found;
        if previous == 0 {
            warn_with_name(e, this, 0x0103_2664, Some(id));
            ok = false;
        }
        typed_call!(
            crate::ai::FAMILY,
            0x008d_7dc0,
            crate::ai::records::low_process_set_item_being_used(
                e,
                crate::word_as(this),
                crate::word_as(previous)
            )
        );
    }
    let mut index = 0u32;
    let array = if parent != 0 {
        typed_call!(FAMILY, 0x0058_b350, fn_0058b350(e, Ptr::new(parent)))
    } else {
        let roots = e.mem.u32(ROOT_PATHS);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, roots))
    };
    if array == 0 {
        warn_with_name(e, this, 0x0103_2634, None);
        return false;
    }
    if previous != 0 {
        let mut at = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_6100,
            crate::cell_refs::niformarray::ni_form_array_get_index_for_form(
                e,
                crate::word_as(array),
                crate::word_as(previous)
            )
        ))
        .u32();
        if at != 0xffff_ffff {
            at = at.wrapping_add(1);
        }
        index = at;
    }
    if index == 0xffff_ffff || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        index = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array)).wrapping_add(1);
    }
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bc10, crate::forms::unplaced_a_006::large_array_insert(e, crate::word_as(array), crate::word_as(index), crate::word_as(this)); registers array, index, this);
    typed_call!(
        FAMILY,
        0x0058_b190,
        bgs_camera_path_fix_next_paths(e, this, array)
    );
    ok
}

// Typed from 0058b190
/// `BGSCameraPath::FixNextPaths` (Xbox PDB, matched by the engine map): in `array`, finds this
/// path, the paths that are not camera paths (counted) and the one path whose previous path is
/// this one (a second one gives a `DEFAULT` warning); when that next path is not right after
/// this one, it is taken out and inserted after it (the index corrected for the non-paths before
/// it) and the order fixed again from it.
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef8078`) are not translated.
pub fn bgs_camera_path_fix_next_paths(e: &mut Engine, this: Ptr, array: u32) {
    if array == 0 {
        return;
    }
    let mut skipped = 0u32;
    let mut self_index = 0xffff_ffffu32;
    let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, array));
    let mut next_index = 0xffff_ffffu32;
    let mut next = 0u32;
    let mut i = 0u32;
    while i < count {
        let entry = typed_call!(leaf::FAMILY, 0x0087_7a30, leaf::array_element(e, array, i));
        let form = e.mem.u32(entry);
        let path = cast(e, form, TYPE_CAMERA_PATH);
        if path == 0 {
            skipped = skipped.wrapping_add(1);
        } else if path == this.addr() {
            self_index = i;
        } else if typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(path))
        ) == this.addr()
        {
            if next == 0 {
                next = path;
                next_index = i;
            } else {
                warn_with_name(e, this, 0x0103_26d0, None);
            }
        }
        i += 1;
    }
    if self_index == 0xffff_ffff
        || next_index == 0xffff_ffff
        || next_index == self_index.wrapping_add(1)
    {
        return;
    }
    e.with_stack(4, |e, taken| {
        e.mem.set_u32(taken.addr(), 0);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bd20, crate::forms::unplaced_a_006::large_array_set_at(e, crate::word_as(array), crate::word_as(next_index), crate::word_as(taken)); registers array, next_index, taken);
    });
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(array)); registers array);
    if next_index < self_index {
        skipped = skipped.wrapping_add(1);
    }
    self_index = self_index.wrapping_sub(skipped);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bc10, crate::forms::unplaced_a_006::large_array_insert(e, crate::word_as(array), crate::word_as(self_index.wrapping_add(1)), crate::word_as(next)); registers array, self_index.wrapping_add(1), next);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(array)); registers array);
    typed_call!(
        FAMILY,
        0x0058_b190,
        bgs_camera_path_fix_next_paths(e, Ptr::new(next), array)
    );
}

// Typed from 0058b350
/// The child array (`pChildPaths`, +0x2C), made on first use (no Xbox PDB name): a 0x18-byte
/// block constructed by `0058b3f0` (null when the allocation fails).
///
/// The C++ exception unwinding states (`FS:[0]` frame, handler `00ef80ab`) are not translated.
pub fn fn_0058b350(e: &mut Engine, this: Ptr) -> u32 {
    if e.mem.u32(this.addr() + CHILDREN_OFFSET) != 0 {
        return e.mem.u32(this.addr() + CHILDREN_OFFSET);
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x18u32)
    )
    .addr();
    let array = if block == 0 {
        0
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0058_b3f0,
            crate::forms::lifecycle::ni_form_array_construct(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(this.addr() + CHILDREN_OFFSET, array);
    array
}

// Typed from 0058a680
pub fn fn_0058a680(e: &mut Engine, this: Ptr, other: Ptr) {
    let source = cast(e, other.addr(), TYPE_CAMERA_PATH);
    if source == 0 {
        return;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
    let their_conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(source))
    );
    let our_conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x0068_0a70,
        crate::scripts::condition::condition_list_copy(
            e,
            crate::word_as(our_conditions),
            crate::word_as(their_conditions),
            0u32
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(this.addr() + DATA_OFFSET),
            crate::word_as(source + DATA_OFFSET),
            1u32
        )
    );
    let shots = this.addr() + 0x20;
    typed_call!(
        crate::scene::FAMILY,
        0x0047_0470,
        crate::scene::containers::list_clear(e, crate::word_as(shots))
    );
    let mut node = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(source))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(shots),
                    crate::word_as(local)
                )
            );
        });
    }
}

// Typed from 0058a750
pub fn fn_0058a750(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let source = cast(e, other.addr(), TYPE_CAMERA_PATH);
    if source == 0 {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(source)
        )
    ) != 0
    {
        return true;
    }
    let their_conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(source))
    );
    let our_conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    if u8::from(typed_call!(
        crate::scripts::FAMILY,
        0x0068_0b70,
        crate::scripts::condition::condition_lists_differ(
            e,
            crate::word_as(our_conditions),
            crate::word_as(their_conditions)
        )
    )) != 0
    {
        return true;
    }
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + DATA_OFFSET),
            crate::word_as(source + DATA_OFFSET),
            1u32
        )
    ))
    .u32()
        != 0
    {
        return true;
    }
    let mut ours = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    let mut theirs = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(source))
    );
    while theirs != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs)) {
        if ours == 0 {
            return true;
        }
        let our_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ours));
        let their_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        if e.mem.u32(our_slot) != e.mem.u32(their_slot) {
            return true;
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        ours = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, ours));
    }
    ours != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, ours))
}

/// The form `map` gives for `form` (`00853130` into a cleared local), or `form` itself when the
/// lookup fails or answers null.
fn mapped_form(e: &mut Engine, map: u32, form: u32) -> u32 {
    e.with_stack(4, |e, answer| {
        e.mem.set_u32(answer.addr(), 0);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(map),
                crate::word_as(form),
                crate::word_as(answer)
            )
        ) != 0;
        let mapped = e.mem.u32(answer.addr());
        if !found || mapped == 0 {
            form
        } else {
            mapped
        }
    })
}

// Typed from 0058a870
pub fn fn_0058a870(e: &mut Engine, this: Ptr, flag: u8, map: u32) -> u32 {
    let form = e
        .call(FORM_DUPLICATE, &args![this, u32::from(flag), map])
        .u32();
    let duplicate = cast(e, form, TYPE_CAMERA_PATH);
    let parent = e.mem.u32(this.addr() + PARENT_OFFSET);
    let parent = mapped_form(e, map, parent);
    typed_call!(
        crate::animation::FAMILY,
        0x005f_4bb0,
        crate::animation::anim_group::set_parent_name(
            e,
            crate::word_as(duplicate),
            crate::word_as(parent)
        )
    );
    let previous = e.mem.u32(this.addr() + PREVIOUS_OFFSET);
    let previous = mapped_form(e, map, previous);
    typed_call!(
        crate::ai::FAMILY,
        0x008d_7dc0,
        crate::ai::records::low_process_set_item_being_used(
            e,
            crate::word_as(duplicate),
            crate::word_as(previous)
        )
    );
    if e.mem.u32(this.addr() + CHILDREN_OFFSET) != 0 {
        let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bdc0, crate::forms::unplaced_a_006::large_array_compact(e, crate::word_as(children)); registers children);
        let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, children));
        let array = typed_call!(FAMILY, 0x0058_b350, fn_0058b350(e, Ptr::new(duplicate)));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0086_4280,
            crate::dispatch::unplaced_b_g2::large_array_set_size(
                e,
                crate::word_as(array),
                crate::word_as(count)
            )
        );
        let mut index = 0u32;
        while index < count {
            let children = e.mem.u32(this.addr() + CHILDREN_OFFSET);
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, children, index)
            );
            let child = e.mem.u32(slot);
            let copy = e
                .vcall(child, SLOT_DUPLICATE, &args![u32::from(flag), map])
                .u32();
            e.with_stack(4, |e, local| {
                e.mem.set_u32(local.addr(), copy);
                engine_core::typed_call!(crate::forms::FAMILY, 0x0061_bd20, crate::forms::unplaced_a_006::large_array_set_at(e, crate::word_as(array), crate::word_as(index), crate::word_as(local)); registers array, index, local);
            });
            index += 1;
        }
    }
    duplicate
}

// Typed from 0058ac10
pub fn fn_0058ac10(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let conditions = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    typed_call!(
        crate::scripts::FAMILY,
        0x0068_0910,
        crate::scripts::condition::condition_save(e, crate::word_as(conditions))
    );
    e.with_stack(8, |e, ids| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(e, crate::word_as(ids), crate::word_as(0u32), 8u32)
        );
        if typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this)) != 0 {
            let parent = typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, this));
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, parent));
            e.mem.set_u32(ids.addr(), id);
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
            .into_ret()
            .u8()
            == 0
        {
            let mut previous = typed_call!(
                crate::ai::FAMILY,
                0x005f_36f0,
                crate::ai::movement::word_at_34(e, crate::word_as(this))
            );
            while previous != 0
                && typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, previous))
                    .into_ret()
                    .u8()
                    != 0
            {
                previous = typed_call!(
                    crate::ai::FAMILY,
                    0x005f_36f0,
                    crate::ai::movement::word_at_34(e, crate::word_as(previous))
                );
            }
            if previous != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, previous));
                e.mem.set_u32(ids.addr() + 4, id);
            }
        }
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(ids))
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5990,
            crate::forms::tesform::add_chunk_data(
                e,
                crate::word_as(CHUNK_ANAM),
                crate::word_as(ids),
                8u32
            )
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x0040_1500,
            crate::forms::fields::read_byte_order_flag(e)
        ) != 0
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(ids))
            );
        }
    });
    let data = this.addr() + DATA_OFFSET;
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(data))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(e, crate::word_as(this), crate::word_as(data), 1u32)
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(data))
        );
    }
    let mut node = typed_call!(
        crate::scene::FAMILY,
        0x0089_1170,
        crate::scene::frame::member_at_20(e, crate::word_as(this))
    );
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let shot = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, shot));
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5910,
            crate::forms::tesform::add_chunk_word(
                e,
                crate::word_as(CHUNK_SNAM),
                crate::word_as(id)
            )
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 0058b730
pub fn fn_0058b730(e: &mut Engine, this: Ptr, child: u32) {
    if child == 0 || e.mem.u32(this.addr() + CHILDREN_OFFSET) == 0 {
        return;
    }
    let index = typed_call!(
        crate::forms::FAMILY,
        0x0058_b680,
        crate::forms::methods::ni_form_array_get_index_for_form(
            e,
            crate::word_as(this),
            crate::word_as(child)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0058_b6c0,
        crate::forms::operations::invoke_setter(e, crate::word_as(this), crate::word_as(index))
    );
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_a380, fn_0058a380(Ptr) -> Ptr),
        entry!(0x0058_a420, fn_0058a420(Ptr, u32) -> Ptr),
        entry!(0x0058_a450, fn_0058a450(Ptr)),
        entry!(0x0058_a620, fn_0058a620(Ptr)),
        entry!(0x0058_a650, fn_0058a650(Ptr)),
        entry!(0x0058_a9e0, bgs_camera_path_load(Ptr, Ptr) -> bool),
        entry!(0x0058_ad90, bgs_camera_path_init_item(Ptr)),
        entry!(0x0058_aef0, bgs_camera_path_init_parents(Ptr) -> bool),
        entry!(0x0058_b190, bgs_camera_path_fix_next_paths(Ptr, u32)),
        entry!(0x0058_b350, fn_0058b350(Ptr) -> u32),
        entry!(0x0058_a680, fn_0058a680(Ptr, Ptr)),
        entry!(0x0058_a750, fn_0058a750(Ptr, Ptr) -> bool),
        entry!(0x0058_a870, fn_0058a870(Ptr, u8, u32) -> u32),
        entry!(0x0058_ac10, fn_0058ac10(Ptr)),
        entry!(0x0058_b730, fn_0058b730(Ptr, u32)),
    ]
}
