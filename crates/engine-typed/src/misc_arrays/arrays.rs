//! The `NiTArray` and window array functions of `run_00869600.rs` (misc-016): the array
//! constructors and destructors, `SetAtGrow`, `SetSize`, the pointer-set bookkeeping, the
//! shut-down callback and the main window procedure.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`.

use super::FAMILY;
use crate::nimain::helpers::{ni_alloc, ni_free};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::types::{NiTArray, NiTPointerMap};
use engine_core::{args, entry, typed_call, Engine};

const REFERENCE_OBJECT_VTABLE: u32 = 0x0108_27e8;
const BIPED_ANIM_OBJECT_VTABLE: u32 = 0x0108_27f8;
const ANIMATION_OBJECT_VTABLE: u32 = 0x0108_2808;
const TEMP_EFFECT_OBJECT_VTABLE: u32 = 0x0108_2818;
const NAVMESH_ARRAY_VTABLE: u32 = 0x0106_ba6c;
/// The `NiTArray<T, NiTNewInterface<T>>` vtables of this unit (RTTI
/// `NiTArray<TESObjectREFR*, ..>`, `NiTArray<BipedAnim*, ..>`,
/// `NiTArray<Animation*, ..>`, `NiTArray<NiPointer<BSTempEffect>, ..>`).
const ARRAY_VTABLE_REFERENCES: u32 = 0x0108_27f0;
const ARRAY_VTABLE_BIPED_ANIMS: u32 = 0x0108_2800;
const ARRAY_VTABLE_ANIMATIONS: u32 = 0x0108_2810;
const ARRAY_VTABLE_TEMP_EFFECTS: u32 = 0x0108_2820;
/// `NiTNewInterface<NiPointer<NiAVObject>>::Allocate` (engine map,
/// `005e0ba0`, `cdecl`, one word: the count; the `NiPointer` arrays share it).
const POINTER_ARRAY_ALLOCATE: u32 = 0x005e_0ba0;
/// The function-local `static` empty element `00869870` compares with
/// (`011de95c`, 4 bytes) and the guard word whose bit 0 says it is made.
const EMPTY_ELEMENT: u32 = 0x011d_e95c;
const EMPTY_ELEMENT_GUARD: u32 = 0x011d_e960;
const EMPTY_ELEMENT_DESTRUCTOR: u32 = 0x00fd_8df0;
/// `00631820` (`thiscall`, `RET 4`): whether the pointer at `this` differs
/// from the one at its argument (true in `AL`).
/// The `Main` singleton (`011dea0c`, `Main*`; `0086a0a0` reads it at every
/// use).
const MAIN: u32 = 0x011d_ea0c;
/// Import slots of `DefWindowProcA` (4 words) and `ShowCursor` (1 word).
const DEF_WINDOW_PROC: u32 = 0x00fd_f2e0;
const SHOW_CURSOR: u32 = 0x00fd_f2ac;
/// The flag `0086a0a0` sets on `WM_NCACTIVATE` with a zero `wParam`.
const NC_DEACTIVATED: u32 = 0x011d_eef4;
/// Whether the window procedure has shown the cursor (`ShowCursor(1)`) over
/// the non-client area.
const CURSOR_SHOWN: u32 = 0x011a_3014;
const HUD_SYSTEM: u32 = 0x011d_eb30;
/// `00871d10` (`thiscall` on `Main`, `RET 8`): the mouse
/// position (x, y) of `WM_MOUSEMOVE`; true when it handled it.
const MAIN_MOUSE_MOVE: u32 = 0x0087_1d10;
/// The `IOManager` pointer (`01202d98`) and its calls `00c3e310`,
/// `00877d30`, `00c3e340`.
const IO_MANAGER: u32 = 0x0120_2d98;
/// The object at `011c3b3c` and its call `00449030`.
const SOUND_SYSTEM: u32 = 0x011c_3b3c;

// Typed from 0086a020
pub fn fn_0086a020(e: &mut Engine) -> u32 {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    ) != 0
    {
        let loader = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.vcall(loader, 0x8c, &args![]);
    }
    0
}

// Typed from 00869e10
pub fn fn_00869e10(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9e30,
        crate::misc_arrays::arrays::fn_00869e30(e, crate::word_as(this))
    );
}

// Typed from 00869c60
pub fn fn_00869c60(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9d40,
        crate::misc_arrays::arrays::fn_00869d40(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), ANIMATION_OBJECT_VTABLE);
    this
}

// Typed from 00869b10
pub fn fn_00869b10(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9bf0,
        crate::misc_arrays::arrays::fn_00869bf0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), BIPED_ANIM_OBJECT_VTABLE);
    this
}

// Typed from 00869de0
pub fn fn_00869de0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9e10, fn_00869e10(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869bc0
pub fn fn_00869bc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9b90, fn_00869b90(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869680
pub fn fn_00869680(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: Ptr) -> u32 {
    let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if index >= max {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_bef0,
            crate::scripts::quest::fn_0060bef0(
                e,
                crate::word_as(this),
                crate::word_as(grow_by.wrapping_add(index))
            )
        );
    }
    typed_call!(FAMILY, 0x0086_9870, fn_00869870(e, this, index, element));
    index
}

// Typed from 0086a0a0
pub fn fn_0086a0a0(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    match message {
        0x281 => default_window_proc(e, window, message, wparam, 0),
        0x6 => {
            let state = wparam & 0xffff;
            if state == 0 {
                deactivate(e);
            } else if state <= 2 && (wparam >> 16) & 0xffff == 0 && e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_1c90,
                    crate::main_unit::main_p2::main_set_active(e, crate::word_as(main), 1u8)
                );
                let main = e.global::<u32>(MAIN);
                let target = typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(main))
                );
                engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a2_3c00,
                    crate::dispatch::unplaced_b_g2::controls_recreate_mouse(
                        e,
                        crate::word_as(target),
                        0u8
                    )
                );
            }
            0
        }
        0x86 => {
            if wparam == 0 {
                e.set_global(NC_DEACTIVATED, 1u8);
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x84 => {
            let hit = default_window_proc(e, window, message, wparam, lparam);
            if e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                if typed_call!(
                    crate::game_update::FAMILY,
                    0x0087_7720,
                    crate::game_update::readers::controls(e, crate::word_as(main))
                ) != 0
                {
                    if hit != 1 {
                        if e.global::<u8>(CURSOR_SHOWN) == 0 {
                            e.call(SHOW_CURSOR, &args![1u32]);
                            e.set_global(CURSOR_SHOWN, 1u8);
                        }
                    } else if e.global::<u8>(CURSOR_SHOWN) != 0 {
                        while e.call(SHOW_CURSOR, &args![0u32]).i32() > 0 {}
                        e.set_global(CURSOR_SHOWN, 0u8);
                    }
                }
            }
            hit
        }
        0x200 => {
            let main = e.global::<u32>(MAIN);
            let handled = e
                .call(
                    MAIN_MOUSE_MOVE,
                    &args![main, lparam & 0xffff, (lparam >> 16) & 0xffff],
                )
                .bool();
            if handled {
                0
            } else {
                default_window_proc(e, window, message, wparam, lparam)
            }
        }
        0x5 | 0x105 => 0,
        0x47 => {
            if typed_call!(
                crate::forms::FAMILY,
                0x004b_c3f0,
                crate::forms::methods::read_global_global_pointer_slot(e)
            ) != 0
            {
                let x = e.mem.u32(lparam.wrapping_add(8));
                let y = e.mem.u32(lparam.wrapping_add(0xc));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c6e0,
                    crate::cell_refs::methods::renderer_invoke_full_screen_mode(
                        e,
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                );
            } else if !(typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6e10,
                crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
            ) != 0)
            {
                return 0;
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x2 => {
            if e.global::<u32>(MAIN) != 0 {
                let main = e.global::<u32>(MAIN);
                typed_call!(
                    crate::scripts::FAMILY,
                    0x005b_6cb0,
                    crate::scripts::fields::tesscriptfunctions_write_u8_at_1(
                        e,
                        crate::word_as(main)
                    )
                );
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x14 => {
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c1e0,
                crate::cell_refs::fields::renderer_read_render_window(e)
            ) == window
            {
                return 1;
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        0x112 => {
            typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            );
            if typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            ) {
                let command = wparam & 0xffff;
                if command == 0xf140 || command == 0xf170 {
                    return 1;
                }
            }
            default_window_proc(e, window, message, wparam, lparam)
        }
        _ => default_window_proc(e, window, message, wparam, lparam),
    }
}

// Typed from 00869e60
pub fn fn_00869e60(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9e30, fn_00869e30(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869b90
pub fn fn_00869b90(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_BIPED_ANIMS);
}

// Typed from 00869d40
pub fn fn_00869d40(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(
        e,
        this,
        max_size,
        grow_by,
        ARRAY_VTABLE_ANIMATIONS,
        new_slots,
    )
}

// Typed from 00869c90
pub fn fn_00869c90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9cc0, fn_00869cc0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00b57f20
pub fn next_word(e: &mut Engine, map: u32, position: u32, key: u32, value: u32) {
    next_map_item(
        e,
        Ptr::new(map),
        Ptr::new(position),
        Ptr::new(key),
        Ptr::new(value),
        false,
    );
}

pub(crate) fn next_map_item(
    e: &mut Engine,
    this: Ptr<NiTPointerMap>,
    position: Ptr,
    key: Ptr,
    value: Ptr,
    byte_value: bool,
) {
    const SLOT_HASH: u32 = 0x04;
    let item = e.mem.u32(position.addr());
    let item_key = e.mem.u32(item.wrapping_add(4));
    e.mem.set_u32(key.addr(), item_key);
    if byte_value {
        e.mem.set_u8(value.addr(), e.mem.u8(item.wrapping_add(8)));
    } else {
        e.mem.set_u32(value.addr(), e.mem.u32(item.wrapping_add(8)));
    }
    let next = e.mem.u32(item);
    if next != 0 {
        e.mem.set_u32(position.addr(), next);
        return;
    }
    let item_key = e.mem.u32(item.wrapping_add(4));
    let mut bucket = e
        .vcall(this.addr(), SLOT_HASH, &args![item_key])
        .u32()
        .wrapping_add(1);
    let size = e.get(this, NiTPointerMap::m_uiHashSize);
    if bucket < size {
        let table = e.get(this, NiTPointerMap::m_ppkHashTable);
        let mut slot = table.wrapping_add(bucket.wrapping_mul(4));
        while bucket < size {
            let first = e.mem.u32(slot);
            if first != 0 {
                e.mem.set_u32(position.addr(), first);
                return;
            }
            bucket += 1;
            slot = slot.wrapping_add(4);
        }
    }
    e.mem.set_u32(position.addr(), 0);
}

// Typed from 00a311e0
pub fn resize_word_set(e: &mut Engine, set: u32, size: u32) {
    set_realloc(e, set, size, 4);
}

pub(crate) fn set_realloc(e: &mut Engine, set: u32, size: u32, stride: u32) {
    if size == e.mem.u32(set + 4) {
        return;
    }
    let array = if size != 0 {
        let array = ni_alloc(e, size.wrapping_mul(stride));
        let mut index = 0u32;
        while index < e.mem.u32(set + 8) {
            let from = e.mem.u32(set).wrapping_add(index.wrapping_mul(stride));
            let bytes = e.mem.bytes(from, stride);
            e.mem
                .write(array.wrapping_add(index.wrapping_mul(stride)), &bytes);
            index += 1;
        }
        array
    } else {
        0
    };
    let old = e.mem.u32(set);
    ni_free(e, old);
    e.mem.set_u32(set, array);
    e.mem.set_u32(set + 4, size);
}

// Typed from 008699f0
pub fn fn_008699f0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9a20, fn_00869a20(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869e30
pub fn fn_00869e30(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ARRAY_VTABLE_TEMP_EFFECTS);
    let base = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, crate::word_as(base))
    );
}

// Typed from 00869e90
pub fn fn_00869e90(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(
        e,
        this,
        max_size,
        grow_by,
        ARRAY_VTABLE_TEMP_EFFECTS,
        |e, max| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x005e_0ba0,
                crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(max))
            )
            .addr()
        },
    )
}

// Typed from 00869a20
pub fn fn_00869a20(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9a40,
        crate::misc_arrays::arrays::fn_00869a40(e, crate::word_as(this))
    );
}

// Typed from 00869f30
pub fn fn_00869f30(e: &mut Engine, kind: u32) {
    if kind != 2 {
        return;
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    ) != 0
    {
        let loader = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(loader))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0086_7090,
        crate::dispatch::methods::initialize_globals_held_object(e)
    );
    if e.global::<u32>(IO_MANAGER) != 0 {
        let io = e.global::<u32>(IO_MANAGER);
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e310,
            crate::io_tasks::fn_00c3e310(e, crate::word_as(io))
        );
    }
    let object = e.global::<u32>(SOUND_SYSTEM);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9030,
        crate::cell_refs::loader_members::clone_thread_call(e, crate::word_as(object))
    );
    let io = e.global::<u32>(IO_MANAGER);
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7d30,
        crate::main_unit::main_p2::fn_00877d30(e, crate::word_as(io))
    );
    let io = e.global::<u32>(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e340,
        crate::io_tasks::fn_00c3e340(e, crate::word_as(io))
    );
    let instance = typed_call!(
        crate::archives::FAMILY,
        0x00af_f100,
        crate::archives::search_paths::file_cache_singleton(e)
    );
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_1130,
        crate::archives::file_cache::stop_worker(e, crate::word_as(instance))
    );
    let instance = typed_call!(
        crate::archives::FAMILY,
        0x00af_f100,
        crate::archives::search_paths::file_cache_singleton(e)
    );
    e.vcall(instance, 8, &args![]);
    typed_call!(
        crate::audio::FAMILY,
        0x0083_04a0,
        crate::audio::media::fallout_audio_media_media_close(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0082_f9c0,
        crate::audio::media::fn_0082f9c0(e)
    );
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    e.vcall(audio, 8, &args![]);
    typed_call!(
        crate::interface::FAMILY,
        0x0078_d050,
        crate::interface::operations::loadingmenu_initialize_globals(e)
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_ad30,
        crate::interface::components::interfacemanager_destruct(e)
    );
    let tasklets = typed_call!(
        crate::archives::FAMILY,
        0x00b0_0a00,
        crate::archives::tasklets::q_instance(e)
    );
    e.vcall(tasklets, 8, &args![]);
    if e.global::<u32>(IO_MANAGER) != 0 {
        let io = e.global::<u32>(IO_MANAGER);
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e310,
            crate::io_tasks::fn_00c3e310(e, crate::word_as(io))
        );
    }
}

// Typed from 008699c0
pub fn fn_008699c0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9aa0,
        crate::misc_arrays::arrays::fn_00869aa0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), REFERENCE_OBJECT_VTABLE);
    this
}

// Typed from 00869d10
pub fn fn_00869d10(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9ce0, fn_00869ce0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869600
pub fn fn_00869600(e: &mut Engine, this: Ptr) -> u32 {
    let count = e.mem.u32(this.addr().wrapping_add(0xc));
    if count > 0x800 {
        count.wrapping_sub(0x400)
    } else {
        count >> 1
    }
}

// Typed from 008696e0
pub fn fn_008696e0(e: &mut Engine, this: Ptr<NiTArray>, new_max: u32) {
    resize_slots(e, this, new_max, new_slots, |e, old| {
        typed_call!(FAMILY, 0x0086_96c0, fn_008696c0(e, old))
    });
}

fn new_slots(e: &mut Engine, count: u32) -> u32 {
    typed_call!(FAMILY, 0x0086_9840, fn_00869840(e, count))
}

pub(crate) fn resize_slots(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    new_max: u32,
    make_slots: fn(&mut Engine, u32) -> u32,
    discard_slots: fn(&mut Engine, u32),
) {
    if new_max == u32::from(e.get(this, NiTArray::m_usMaxSize)) {
        return;
    }
    let slot = |e: &Engine, index: u16| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(u32::from(index).wrapping_mul(4))
    };
    if new_max < u32::from(e.get(this, NiTArray::m_usSize)) {
        let mut index = crate::crt::low_half(new_max);
        while index < e.get(this, NiTArray::m_usSize) {
            let at = slot(e, index);
            if e.mem.u32(at) != 0 {
                e.mem.set_u32(at, 0);
                let count = e.get(this, NiTArray::m_usESize);
                e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
            }
            index = index.wrapping_add(1);
        }
        e.set(this, NiTArray::m_usSize, crate::crt::low_half(new_max));
    }
    let old = e.get(this, NiTArray::m_pBase);
    e.set(this, NiTArray::m_usMaxSize, crate::crt::low_half(new_max));
    if new_max != 0 {
        let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let base = make_slots(e, max);
        e.set(this, NiTArray::m_pBase, base);
        let mut index = 0u16;
        while index < e.get(this, NiTArray::m_usSize) {
            let value = e
                .mem
                .u32(old.wrapping_add(u32::from(index).wrapping_mul(4)));
            let at = slot(e, index);
            e.mem.set_u32(at, value);
            index = index.wrapping_add(1);
        }
        let mut index = e.get(this, NiTArray::m_usSize);
        while index < e.get(this, NiTArray::m_usMaxSize) {
            let at = slot(e, index);
            e.mem.set_u32(at, 0);
            index = index.wrapping_add(1);
        }
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    discard_slots(e, old);
}

// Typed from 00869b40
pub fn fn_00869b40(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9b70, fn_00869b70(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869aa0
pub fn fn_00869aa0(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(
        e,
        this,
        max_size,
        grow_by,
        ARRAY_VTABLE_REFERENCES,
        new_slots,
    )
}

// Typed from 00869cc0
pub fn fn_00869cc0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9ce0,
        crate::misc_arrays::arrays::fn_00869ce0(e, crate::word_as(this))
    );
}

// Typed from 00869840
pub fn fn_00869840(e: &mut Engine, count: u32) -> u32 {
    let bytes = u64::from(count) * 4;
    let size = if bytes > u64::from(u32::MAX) {
        u32::MAX
    } else {
        crate::crt::low_word(bytes)
    };
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr()
}

// Typed from 00869b70
pub fn fn_00869b70(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9b90,
        crate::misc_arrays::arrays::fn_00869b90(e, crate::word_as(this))
    );
}

// Typed from 00869a40
pub fn fn_00869a40(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_REFERENCES);
}

// Typed from 00869db0
pub fn fn_00869db0(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(
        crate::misc_arrays::FAMILY,
        0x0086_9e90,
        crate::misc_arrays::arrays::fn_00869e90(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), TEMP_EFFECT_OBJECT_VTABLE);
    this
}

// Typed from 008696c0
pub fn fn_008696c0(e: &mut Engine, block: u32) {
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(block))
    );
}

// Typed from 00869bf0
pub fn fn_00869bf0(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
) -> Ptr<NiTArray> {
    construct_array(
        e,
        this,
        max_size,
        grow_by,
        ARRAY_VTABLE_BIPED_ANIMS,
        new_slots,
    )
}

// Typed from 00869f00
pub fn fn_00869f00(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NAVMESH_ARRAY_VTABLE);
    typed_call!(
        crate::pathing::FAMILY,
        0x006b_3eb0,
        crate::pathing::search::init_vertices(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    this
}

// Typed from 00869640
pub fn fn_00869640(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: u32) -> u32 {
    let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
    if index >= max {
        let grow_by = u32::from(e.get(this, NiTArray::m_usGrowBy));
        typed_call!(
            FAMILY,
            0x0086_96e0,
            fn_008696e0(e, this, grow_by.wrapping_add(index))
        );
    }
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(this),
            crate::word_as(index),
            crate::word_as(element)
        )
    );
    index
}

// Typed from 0086a460
pub fn fn_0086a460(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(3))
}

// Typed from 00869870
pub fn fn_00869870(e: &mut Engine, this: Ptr<NiTArray>, index: u32, element: Ptr) {
    if e.global::<u32>(EMPTY_ELEMENT_GUARD) & 1 == 0 {
        let guard = e.global::<u32>(EMPTY_ELEMENT_GUARD);
        e.set_global(EMPTY_ELEMENT_GUARD, guard | 1);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(EMPTY_ELEMENT),
                engine_core::Ptr::new(0)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(EMPTY_ELEMENT_DESTRUCTOR))
        );
    }
    let slot = |e: &Engine| {
        e.get(this, NiTArray::m_pBase)
            .wrapping_add(index.wrapping_mul(4))
    };
    if index >= u32::from(e.get(this, NiTArray::m_usSize)) {
        e.set(
            this,
            NiTArray::m_usSize,
            crate::crt::low_half(index.wrapping_add(1)),
        );
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(e, element, Ptr::new(EMPTY_ELEMENT))
        ) & 0xff
            != 0
        {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_1820,
        crate::env::water_listener::first_words_differ(e, element, Ptr::new(EMPTY_ELEMENT))
    ) & 0xff
        != 0
    {
        let old = slot(e);
        if typed_call!(
            crate::scene::FAMILY,
            0x004b_0460,
            crate::scene::containers::pointer_equals(
                e,
                crate::word_as(old),
                crate::word_as(EMPTY_ELEMENT)
            )
        ) {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else {
        let old = slot(e);
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(
                e,
                Ptr::new(old),
                Ptr::new(EMPTY_ELEMENT)
            )
        ) & 0xff
            != 0
        {
            let count = e.get(this, NiTArray::m_usESize);
            e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
        }
    }
    let target = slot(e);
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, crate::word_as(target), crate::word_as(element))
    );
}

// Typed from 00869a70
pub fn fn_00869a70(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0086_9a40, fn_00869a40(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00869ce0
pub fn fn_00869ce0(e: &mut Engine, this: Ptr) {
    destruct_array(e, this, ARRAY_VTABLE_ANIMATIONS);
}

pub(crate) fn construct_array(
    e: &mut Engine,
    this: Ptr<NiTArray>,
    max_size: u32,
    grow_by: u32,
    vtable: u32,
    make_slots: fn(&mut Engine, u32) -> u32,
) -> Ptr<NiTArray> {
    e.mem.set_u32(this.addr(), vtable);
    e.set(this, NiTArray::m_usMaxSize, crate::crt::low_half(max_size));
    e.set(this, NiTArray::m_usGrowBy, crate::crt::low_half(grow_by));
    e.set(this, NiTArray::m_usSize, 0);
    e.set(this, NiTArray::m_usESize, 0);
    if e.get(this, NiTArray::m_usMaxSize) != 0 {
        let max = u32::from(e.get(this, NiTArray::m_usMaxSize));
        let base = make_slots(e, max);
        e.set(this, NiTArray::m_pBase, base);
    } else {
        e.set(this, NiTArray::m_pBase, 0);
    }
    this
}

fn destruct_array(e: &mut Engine, this: Ptr, vtable: u32) {
    e.mem.set_u32(this.addr(), vtable);
    let base = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(FAMILY, 0x0086_96c0, fn_008696c0(e, base));
}

fn default_window_proc(e: &mut Engine, window: u32, message: u32, wparam: u32, lparam: u32) -> u32 {
    e.call(DEF_WINDOW_PROC, &args![window, message, wparam, lparam])
        .u32()
}

fn deactivate(e: &mut Engine) {
    if e.global::<u32>(MAIN) == 0 {
        return;
    }
    let main = e.global::<u32>(MAIN);
    if typed_call!(FAMILY, 0x0086_a460, fn_0086a460(e, Ptr::new(main))) == 0 {
        return;
    }
    let main = e.global::<u32>(MAIN);
    if (typed_call!(
        crate::dispatch::FAMILY,
        0x004f_1540,
        crate::dispatch::refs::extra_kind(e, crate::word_as(main))
    ) != 0)
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_ec00,
            crate::interface::unplaced_a_012::is_interface_state_nonzero(e)
        ) == 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3f5u32))
        ) == 0
        && engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3efu32))
        ) == 0
    {
        typed_call!(crate::interface::FAMILY, 0x0070_9470, crate::interface::interface_cpp_p2::interface_queue_menu_create(e, 6u32, 0u32, 0u32, 0u32, 1u32); words 6u32, 0u32, 0u32, 0u32, 1u32; unused 0u32);
    }
    if e.global::<u32>(MAIN) != 0
        && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, HUD_SYSTEM)) == 0
    {
        let main = e.global::<u32>(MAIN);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_1c90,
            crate::main_unit::main_p2::main_set_active(e, crate::word_as(main), 0u8)
        );
    }
}

/// The family's functions in this file, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x00b5_7f20, next_word(u32, u32, u32, u32)),
        entry!(0x00a3_11e0, resize_word_set(u32, u32)),
        entry!(0x0086_99f0, fn_008699f0(Ptr, u32) -> Ptr),
        entry!(0x0086_9a70, fn_00869a70(Ptr, u32) -> Ptr),
        entry!(0x0086_9b40, fn_00869b40(Ptr, u32) -> Ptr),
        entry!(0x0086_9bc0, fn_00869bc0(Ptr, u32) -> Ptr),
        entry!(0x0086_9c90, fn_00869c90(Ptr, u32) -> Ptr),
        entry!(0x0086_9d10, fn_00869d10(Ptr, u32) -> Ptr),
        entry!(0x0086_9de0, fn_00869de0(Ptr, u32) -> Ptr),
        entry!(0x0086_9e60, fn_00869e60(Ptr, u32) -> Ptr),
        entry!(0x0086_9f30, fn_00869f30(u32)),
        entry!(0x0086_a020, fn_0086a020() -> u32),
        entry!(0x0086_9600, fn_00869600(Ptr) -> u32),
        entry!(0x0086_9640, fn_00869640(Ptr<NiTArray>, u32, u32) -> u32),
        entry!(0x0086_9680, fn_00869680(Ptr<NiTArray>, u32, Ptr) -> u32),
        entry!(0x0086_96c0, fn_008696c0(u32)),
        entry!(0x0086_96e0, fn_008696e0(Ptr<NiTArray>, u32)),
        entry!(0x0086_9840, fn_00869840(u32) -> u32),
        entry!(0x0086_9870, fn_00869870(Ptr<NiTArray>, u32, Ptr)),
        entry!(0x0086_9a40, fn_00869a40(Ptr)),
        entry!(
            0x0086_9aa0,
            fn_00869aa0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9b90, fn_00869b90(Ptr)),
        entry!(
            0x0086_9bf0,
            fn_00869bf0(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9ce0, fn_00869ce0(Ptr)),
        entry!(
            0x0086_9d40,
            fn_00869d40(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_9e30, fn_00869e30(Ptr)),
        entry!(
            0x0086_9e90,
            fn_00869e90(Ptr<NiTArray>, u32, u32) -> Ptr<NiTArray>
        ),
        entry!(0x0086_a0a0, fn_0086a0a0(u32, u32, u32, u32) -> u32),
        entry!(0x0086_a460, fn_0086a460(Ptr) -> u8),
        entry!(0x0086_9a20, fn_00869a20(Ptr)),
        entry!(0x0086_9b70, fn_00869b70(Ptr)),
        entry!(0x0086_9cc0, fn_00869cc0(Ptr)),
        entry!(0x0086_9e10, fn_00869e10(Ptr)),
        entry!(0x0086_99c0, fn_008699c0(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9b10, fn_00869b10(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9c60, fn_00869c60(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9db0, fn_00869db0(Ptr, u32, u32) -> Ptr),
        entry!(0x0086_9f00, fn_00869f00(Ptr, u32, u32) -> Ptr),
    ]
}
