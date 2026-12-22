//! Native functions of the misc-018 batch that belong to the main family: the memory-level
//! manager and the memory-freeing scope around it, the small file-object constructor, the
//! screenshot code and the handle/file helpers of the XAPI layer.
//!
//! Each function keeps the translation's body; calls of functions typed in this family go through
//! `typed_call!` (or `e.call` for an overridable one), the rest by address with `e.call`.
//!
//! **Threads and floats.** The family is [`Threads::Both`](engine_core::typed::Threads). Float
//! maths keeps the translation's shape (x87 helpers, or `f64` locals rounded once where the exe
//! stores a float).

use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::x87::x87_step;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use crate::native::to_float;

use super::FAMILY;

// ---------------------------------------------------------------------------------------------
// run_00877fc0: the memory-level manager and the memory-freeing scope.
// ---------------------------------------------------------------------------------------------

/// The base class destructor of a setting.
/// The vtable installed while a setting is destroyed.
const SETTING_VTABLE: u32 = 0x0108_39ac;
/// The global limit word.
const LIMIT_WORD: u32 = 0x011a_95fc;
/// The I/O manager global and its begin/end callbacks.
const IO_MANAGER: u32 = 0x0120_2d98;
const PAIR_OBJECT_BEGIN: u32 = 0x004a_0370;
const PAIR_OBJECT_END: u32 = 0x004a_03c0;
const SCOPE_CLOSE_CALL_A: u32 = 0x00a5_b460;
const SCOPE_CLOSE_CALL_B: u32 = 0x00aa_7030;
/// The value the limit word holds while a scope is open.
const LIMIT_WHILE_OPEN: u32 = 0x7fff_ffff;

layout! {
    /// `MemoryLevelManager` (Xbox PDB), 0x2c bytes on the PC.
    pub struct MemoryLevelManager: 0x2c {
        0x00 iLowMemoryLevelLoading: u32,
        0x04 iLowMemoryLevelIdle: u32,
        0x08 iLowMemoryLevelIdleCritical: u32,
        0x0C iLowMemoryBufferSize: u32,
        0x10 iLastCheckedMemLevel: u32,
    }

    /// The record a memory-freeing scope keeps on the caller's stack.
    pub struct FreeScope: 0x0c {
        0x03 pair_started: u8,
        0x04 second_flag: u8,
        0x05 begin_result: u8,
        0x08 saved_limit: u32,
    }
}

// Typed from 00877fc0
/// `SettingT<RegSettingCollection>::~SettingT`: installs the vtable, has the collection singleton
/// drop the setting through its vtable slot `+8`, then runs the base setting destructor.
pub fn setting_t_reg_setting_collection_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SETTING_VTABLE);
    let collection = typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7950,
        crate::main_unit::main_p2::fn_00877950(e)
    );
    e.vcall(collection, 8, &args![this]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_4950,
        crate::magic::effect_processing::effectitem_destruct(e, crate::word_as(this))
    );
}

// Typed from 00878030
/// `MemoryLevelManager::MemoryLevelManager`: initializes the critical section at `+0x14`, then
/// sets the four limits and the last checked level.
pub fn memory_level_manager_construct(
    e: &mut Engine,
    this: Ptr<MemoryLevelManager>,
) -> Ptr<MemoryLevelManager> {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_fae0,
        crate::forms::lifecycle::initialize_critical_section_construct(
            e,
            crate::word_as(this.addr().wrapping_add(0x14))
        )
    );
    e.set(
        this,
        MemoryLevelManager::iLowMemoryLevelLoading,
        0x0140_0000,
    );
    e.set(this, MemoryLevelManager::iLowMemoryLevelIdle, 0x00f0_0000);
    e.set(
        this,
        MemoryLevelManager::iLowMemoryLevelIdleCritical,
        0x00a0_0000,
    );
    e.set(this, MemoryLevelManager::iLowMemoryBufferSize, 0x0020_0000);
    e.set(this, MemoryLevelManager::iLastCheckedMemLevel, 0xffff_ffff);
    this
}

// Typed from 00878110
/// The word at `+0x134`.
pub fn fn_00878110(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x134))
}

// Typed from 00878130
/// Clears the word at `+0x134` and returns it (zero).
pub fn fn_00878130(e: &mut Engine, this: Ptr) -> u32 {
    let address = this.addr().wrapping_add(0x134);
    e.mem.set_u32(address, 0);
    e.mem.u32(address)
}

// Typed from 00878080
/// When the lock at `+0x14` is free and the memory manager's word at `+0x134` is not zero, frees
/// every level up to and including that word (re-read each time), clears it and leaves the lock.
pub fn fn_00878080(e: &mut Engine, this: Ptr<MemoryLevelManager>, _unused_1: u32) {
    let lock = this.addr().wrapping_add(0x14);
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b130,
        crate::cell_refs::methods::modelloader_test_try_enter_critical_section(
            e,
            crate::word_as(lock)
        )
    ) {
        return;
    }
    let manager = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1020,
        crate::draw_f::memory::memory_manager(e)
    ))
    .ptr::<()>();
    if typed_call!(FAMILY, 0x0087_8110, fn_00878110(e, manager)) != 0 {
        e.with_stack(1, |e, flag| {
            e.mem.set_u8(flag.addr(), 1);
            let mut level = 0u32;
            loop {
                let manager = engine_core::abi::RetVal::into_ret(typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1020,
                    crate::draw_f::memory::memory_manager(e)
                ))
                .ptr::<()>();
                if level > typed_call!(FAMILY, 0x0087_8110, fn_00878110(e, manager)) {
                    break;
                }
                let manager = typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_1020,
                    crate::draw_f::memory::memory_manager(e)
                )
                .addr();
                engine_core::typed_call!(
                    crate::main_unit::FAMILY,
                    0x0086_6a90,
                    crate::main_unit::app_memory::fn_00866a90(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0u32),
                        crate::word_as(level),
                        crate::word_as(flag.addr())
                    )
                );
                level += 1;
            }
        });
        let manager = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1020,
            crate::draw_f::memory::memory_manager(e)
        ))
        .ptr::<()>();
        typed_call!(FAMILY, 0x0087_8130, fn_00878130(e, manager));
    }
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(e, crate::word_as(lock))
    );
}

// Typed from 008781e0
/// Stores `value` in the global limit word.
pub fn fn_008781e0(e: &mut Engine, value: u32) {
    e.set_global(LIMIT_WORD, value);
}

// Typed from 008781f0
/// The global limit word.
pub fn fn_008781f0(e: &mut Engine) -> u32 {
    e.global::<u32>(LIMIT_WORD)
}

// Typed from 00878160
/// Opens a memory-freeing scope in the 0xc-byte record `scope`: runs the begin callback of the I/O
/// manager; keeps the pair's byte when `begin_pair` is not zero; starts the pair when `first_flag`
/// is not zero; stores both flags, saves the limit word, raises it and calls `00703980`.
pub fn fn_00878160(
    e: &mut Engine,
    scope: Ptr<FreeScope>,
    first_flag: u8,
    second_flag: u8,
    begin_pair: u8,
) {
    let io_manager = e.global::<u32>(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e310,
        crate::io_tasks::fn_00c3e310(e, crate::word_as(io_manager))
    );
    if begin_pair != 0 {
        let result = typed_call!(
            crate::facegen::FAMILY,
            0x0065_2160,
            crate::facegen::manager::try_lock(e)
        );
        e.set(scope, FreeScope::begin_result, result);
    } else {
        e.set(scope, FreeScope::begin_result, 0);
    }
    if first_flag != 0 {
        let object = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(PAIR_OBJECT_BEGIN, &args![object]);
    }
    e.set(scope, FreeScope::pair_started, first_flag);
    e.set(scope, FreeScope::second_flag, second_flag);
    let limit = typed_call!(FAMILY, 0x0087_81f0, fn_008781f0(e); inline);
    e.set(scope, FreeScope::saved_limit, limit);
    typed_call!(FAMILY, 0x0087_81e0, fn_008781e0(e, LIMIT_WHILE_OPEN); inline);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_3980,
        crate::interface::interface_cpp::fn_00703980(e)
    );
}

// Typed from 00878200
/// Closes the scope `00878160` opened: the two close calls, ends the pair when `+5` is not zero,
/// restores the limit word from `+8`, ends the object pair when `+3` is not zero, and runs the end
/// callback of the I/O manager.
pub fn fn_00878200(e: &mut Engine, scope: Ptr<FreeScope>) {
    e.call(SCOPE_CLOSE_CALL_A, &[]);
    e.call(SCOPE_CLOSE_CALL_B, &[]);
    if e.get(scope, FreeScope::begin_result) != 0 {
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_2190,
            crate::facegen::manager::unlock(e)
        );
    }
    let limit = e.get(scope, FreeScope::saved_limit);
    typed_call!(FAMILY, 0x0087_81e0, fn_008781e0(e, limit); inline);
    if e.get(scope, FreeScope::pair_started) != 0 {
        let object = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(PAIR_OBJECT_END, &args![object]);
    }
    let io_manager = e.global::<u32>(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e340,
        crate::io_tasks::fn_00c3e340(e, crate::word_as(io_manager))
    );
}

// ---------------------------------------------------------------------------------------------
// run_008782b0: the memory-freeing callers and the file object.
// ---------------------------------------------------------------------------------------------

/// The player pointer.
const PLAYER_POINTER: u32 = 0x011d_ea3c;
/// The vtable the file object installs.
const FILE_VTABLE: u32 = 0x0108_3ae8;
/// The range at most this long is small.
const SMALL_RANGE: u32 = 0x0050_0000;

// Typed from 008782b0
/// Opens a memory-freeing scope with all three flags set, has the released objects freed, acts
/// on the checked object when the player's byte is set and the object passes its tests, then
/// closes the scope.
pub fn fn_008782b0(e: &mut Engine) {
    e.with_stack(0xc, |e, scope| {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8160,
            crate::main_unit::misc_018::fn_00878160(e, crate::word_as(scope), 1u8, 1u8, 1u8)
        );
        let begin_result = e.get(scope.cast::<FreeScope>(), FreeScope::begin_result);
        typed_call!(
            crate::save::FAMILY,
            0x0087_8250,
            crate::save::memory::memory_level_manager_free_released_objects(
                e,
                crate::word_as(begin_result)
            )
        );
        let player = Ptr::new(e.global::<u32>(PLAYER_POINTER));
        if typed_call!(FAMILY, 0x0087_8340, fn_00878340(e, player)) != 0
            && typed_call!(
                crate::facegen::FAMILY,
                0x0065_2110,
                crate::facegen::manager::get_model_cache(e)
            ) != 0
        {
            let object = typed_call!(
                crate::facegen::FAMILY,
                0x0065_2110,
                crate::facegen::manager::get_model_cache(e)
            );
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_9ea0,
                crate::cell_refs::fields::imagespacemodifierinstance_read_u8_at_20(
                    e,
                    crate::word_as(object)
                )
            ) != 0
                && engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x40cu32))
                ) == 0
            {
                let object = typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_2110,
                    crate::facegen::manager::get_model_cache(e)
                );
                typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_0a30,
                    crate::facegen::unplaced_a_009::model_map_cleanup(
                        e,
                        crate::word_as(object),
                        0u8
                    );
                    words object, 0u32
                );
            }
        }
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_8200,
            crate::main_unit::misc_018::fn_00878200(e, crate::word_as(scope))
        );
    });
}

// Typed from 00878340
/// The byte at `+0x75d`.
pub fn fn_00878340(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(0x75d))
}

// Typed from 00878360
/// 1 unless the word at `+0x10` is above the word at `+0x8` by more than 5 MB (both unsigned).
pub fn fn_00878360(e: &mut Engine, this: Ptr) -> u8 {
    let high = e.mem.u32(this.addr().wrapping_add(0x10));
    let low = e.mem.u32(this.addr().wrapping_add(0x8));
    if high > low && high.wrapping_sub(low) > SMALL_RANGE {
        0
    } else {
        1
    }
}

// Typed from 008783a0
/// Calls `0044fb00` on `this + 0x14` and returns what it returns.
pub fn fn_008783a0(e: &mut Engine, this: Ptr) -> u32 {
    const LOCK: u32 = 0x14;
    let section = Ptr::new(this.addr().wrapping_add(LOCK));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0044_fb00,
        crate::dispatch::forward::forward_delete_critical_section(e,section);
        registers section
    )
    .u32()
}

// Typed from 008783c0
/// Constructor of the file object: runs the base constructor, installs the vtable and opens the
/// file at `this + 4`. Returns `this`.
pub fn fn_008783c0(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    typed_call!(
        crate::save::FAMILY,
        0x0087_84b0,
        crate::save::memory::fn_008784b0(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), FILE_VTABLE);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0900,
        crate::archives::file_cache::construct_system_file(
            e,
            crate::word_as(this.addr().wrapping_add(4)),
            crate::word_as(name),
            1u32,
            2u32,
            0u32
        )
    );
    this
}

// ---------------------------------------------------------------------------------------------
// run_00878860 and run_008798e0: the screenshot and the seen-data constructor.
// ---------------------------------------------------------------------------------------------

/// The form id of the object held at `+0x10`.
const HOLDER: u32 = 0x10;
/// The renderer and its device.
const PIXEL_FORMAT_WORDS: u32 = 0x11;
/// The device's `GetBackBuffer` slot and the surface's `GetDesc`, `LockRect`, `UnlockRect` and
/// `Release` slots.
const GET_BACK_BUFFER: u32 = 0x48;
const SURFACE_GET_DESC: u32 = 0x30;
const SURFACE_LOCK_RECT: u32 = 0x34;
const SURFACE_UNLOCK_RECT: u32 = 0x38;
const SURFACE_RELEASE: u32 = 0x8;
/// `D3DLOCK_READONLY`.
const LOCK_READ_ONLY: u32 = 0x800;
/// The debug log and its messages.
const LOG: u32 = 0x005b_5e40;
const NO_BACK_BUFFER_MESSAGE: u32 = 0x0108_3e24;
const NO_DESCRIPTION_MESSAGE: u32 = 0x0108_3de4;
const MULTISAMPLED_MESSAGE: u32 = 0x0108_3d88;
const NOT_ENABLED_MESSAGE: u32 = 0x0108_3d18;
const CANNOT_CREATE_MESSAGE: u32 = 0x0108_3cb4;
const PIXEL_DATA_SIZE: u32 = 0x74;
/// The pixel data's width, bytes per pixel and pixels.
const PIXEL_DATA_WIDTH: u32 = 0x0064_da80;
const FORMAT_SIZED: u32 = 0x0040_6d00;
const FORMAT: u32 = 0x00ec_623a;
const NAME_FORMAT: u32 = 0x0108_3d08;
const CREATED_MESSAGE: u32 = 0x0108_3ce8;
/// The screenshot index setting and the base name setting.
const SCREEN_SHOT_INDEX: u32 = 0x011d_f124;
const SCREEN_SHOT_BASE_NAME: u32 = 0x011d_f0f8;
/// The interface message and its float (2.0).
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
/// The size of the BMP file and information headers.
const BMP_HEADER_SIZE: u32 = 0x36;
/// The screenshot's frame.
const FRAME_SIZE: u32 = 0x340;

// Typed from 00878f20
/// The form id of the object held at `+0x10`: null gives 0.
pub fn fn_00878f20(e: &mut Engine, this: Ptr) -> u32 {
    let holder = this.addr() + HOLDER;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) == 0 {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
    typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
}

// Typed from 00878860
/// The screenshot (cdecl, a file name or null): copies the back buffer row by row into new pixel
/// data, converts it to 24-bit, writes a BMP, shows the message for a numbered shot and deletes the
/// pixel data. Each failure is logged and releases what it took.
pub fn fn_00878860(e: &mut Engine, name: u32) {
    e.with_stack(FRAME_SIZE, |e, frame| {
        let at = |offset: u32| frame.addr() + FRAME_SIZE - offset;
        let format = at(0x84);
        let surface_slot = at(0xac);
        let description = at(0x34);
        let locked = at(0x3c);
        let file_name = at(0x1bc);
        let file = at(0xa4);
        let header = at(0x20c);
        let written = at(0x1cc);
        let message = at(0x334);

        let renderer = typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_cca0,
            crate::nimain::pixel_format::default(e, crate::word_as(format))
        );
        let device = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c020,
            crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
        )
        .addr();
        let holder = e.vcall(renderer, 0xd4, &args![]).u32();
        let source = typed_call!(FAMILY, 0x0087_8f20, fn_00878f20(e, Ptr::new(holder)));
        for word in 0..PIXEL_FORMAT_WORDS {
            let value = e.mem.u32(source.wrapping_add(4 * word));
            e.mem.set_u32(format + 4 * word, value);
        }
        let _ = typed_call!(
            crate::shader::FAMILY,
            0x00e7_bd20,
            crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, Ptr::new(format))
        );
        if e.vcall(
            device,
            GET_BACK_BUFFER,
            &args![0u32, 0u32, 0u32, surface_slot],
        )
        .u32()
            != 0
        {
            e.call(LOG, &args![NO_BACK_BUFFER_MESSAGE]);
            return;
        }
        let surface = e.mem.u32(surface_slot);
        if e.vcall(surface, SURFACE_GET_DESC, &args![description])
            .u32()
            != 0
        {
            e.call(LOG, &args![NO_DESCRIPTION_MESSAGE]);
            let surface = e.mem.u32(surface_slot);
            e.vcall(surface, SURFACE_RELEASE, &args![]);
            return;
        }
        let surface = e.mem.u32(surface_slot);
        if e.vcall(
            surface,
            SURFACE_LOCK_RECT,
            &args![locked, 0u32, LOCK_READ_ONLY],
        )
        .u32()
            != 0
        {
            let text = if typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c310,
                crate::cell_refs::methods::renderer_read_global_multisample_type(e)
            ) {
                MULTISAMPLED_MESSAGE
            } else {
                NOT_ENABLED_MESSAGE
            };
            e.call(LOG, &args![text]);
            let surface = e.mem.u32(surface_slot);
            e.vcall(surface, SURFACE_RELEASE, &args![]);
            return;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(PIXEL_DATA_SIZE))
        );
        let pixel_data = if block != 0 {
            let height = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            ))
            .u32();
            let width = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c1f0,
                crate::cell_refs::fields::renderer_read_render_width(e)
            ))
            .u32();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    crate::word_as(block),
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(format),
                    1u32,
                    1u32
                )
            )
            .addr()
        } else {
            0
        };
        let width = e
            .call(PIXEL_DATA_WIDTH, &args![pixel_data, 0u32, 0u32])
            .u32();
        let row_bytes = width.wrapping_mul(typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(pixel_data))
        ));
        let mut destination = typed_call!(
            crate::facegen::FAMILY,
            0x0064_dac0,
            crate::facegen::image::pixel_bytes(e, crate::word_as(pixel_data), 0u32, 0u32)
        );
        let mut source = e.mem.u32(locked + 4);
        let mut row = 0i32;
        while row
            < typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            )
        {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(destination),
                    crate::word_as(source),
                    crate::word_as(row_bytes)
                )
            );
            destination = destination.wrapping_add(row_bytes);
            source = source.wrapping_add(e.mem.u32(locked));
            row += 1;
        }
        let surface = e.mem.u32(surface_slot);
        e.vcall(surface, SURFACE_UNLOCK_RECT, &args![]);
        let surface = e.mem.u32(surface_slot);
        e.vcall(surface, SURFACE_RELEASE, &args![]);
        if name != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(file_name),
                    0x104u32,
                    crate::word_as(name)
                )
            );
        } else {
            let index_at = typed_call!(
                crate::multibound::FAMILY,
                0x0043_d4d0,
                crate::multibound::getters::setting_value(e, crate::word_as(SCREEN_SHOT_INDEX))
            );
            let index = e.mem.u32(index_at);
            let base_name = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(
                    e,
                    crate::word_as(SCREEN_SHOT_BASE_NAME)
                )
            );
            e.call(
                FORMAT_SIZED,
                &args![file_name, 0x104u32, NAME_FORMAT, base_name, index],
            );
        }
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_0900,
            crate::archives::file_cache::construct_system_file(
                e,
                crate::word_as(file),
                crate::word_as(file_name),
                2u32,
                2u32,
                0u32
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, file)) != 0 {
            e.call(LOG, &args![CANNOT_CREATE_MESSAGE, file_name]);
        } else {
            write_bitmap(e, pixel_data, file, header, written);
            if name == 0 {
                e.call(FORMAT, &args![message, CREATED_MESSAGE, file_name]);
                let time = x87_quiet_bits(e.global::<u32>(MESSAGE_SECONDS));
                e.call(SHOW_MESSAGE, &args![message, 0u32, 0u32, 0u32, time, 0u32]);
                let index_at = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(SCREEN_SHOT_INDEX))
                );
                let index = e.mem.u32(index_at).wrapping_add(1);
                let index_at = typed_call!(
                    crate::multibound::FAMILY,
                    0x0043_d4d0,
                    crate::multibound::getters::setting_value(e, crate::word_as(SCREEN_SHOT_INDEX))
                );
                e.mem.set_u32(index_at, index);
                let settings = typed_call!(
                    crate::forms::FAMILY,
                    0x004d_e490,
                    crate::forms::operations::ini_pref_setting_collection_read_global(e)
                )
                .addr();
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_98e0,
                    crate::main_unit::methods::query_running_package(e, crate::word_as(settings))
                );
            }
        }
        if pixel_data != 0 {
            e.vcall(pixel_data, 0, &args![1u32]);
        }
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_0950,
            crate::archives::file_cache::close_system_file(e, crate::word_as(file))
        );
    });
}

/// The BMP part of [`fn_00878860`]: the pixels' first three bytes, bottom row first, into a new
/// buffer, then the 0x36-byte header and the buffer written and the buffer deleted.
fn write_bitmap(e: &mut Engine, pixel_data: u32, file: u32, header: u32, written: u32) {
    let width = e
        .call(PIXEL_DATA_WIDTH, &args![pixel_data, 0u32, 0u32])
        .u32();
    let height = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c200,
        crate::cell_refs::fields::renderer_read_render_height(e)
    ))
    .u32();
    let pixel_size = typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(pixel_data))
    );
    let pixels = typed_call!(
        crate::facegen::FAMILY,
        0x0064_dac0,
        crate::facegen::image::pixel_bytes(e, crate::word_as(pixel_data), 0u32, 0u32)
    );
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(
            e,
            crate::word_as(width.wrapping_mul(height).wrapping_mul(3))
        )
    )
    .addr();
    let mut out = 0u32;
    let mut row = height.wrapping_sub(1) as i32;
    while row >= 0 {
        let mut column = 0u32;
        while column < width {
            let offset = width
                .wrapping_mul(pixel_size)
                .wrapping_mul(row as u32)
                .wrapping_add(column.wrapping_mul(pixel_size));
            for byte in 0..3u32 {
                let value = e.mem.u8(pixels.wrapping_add(offset).wrapping_add(byte));
                e.mem
                    .set_u8(buffer.wrapping_add(out).wrapping_add(byte), value);
            }
            out = out.wrapping_add(3);
            column += 1;
        }
        row -= 1;
    }
    let image_size = width.wrapping_mul(height).wrapping_mul(3);
    e.mem.set_u16(header, 0x4d42);
    e.mem
        .set_u32(header + 2, image_size.wrapping_add(BMP_HEADER_SIZE));
    e.mem.set_u16(header + 6, 0);
    e.mem.set_u16(header + 8, 0);
    e.mem.set_u32(header + 0xa, BMP_HEADER_SIZE);
    e.mem.set_u32(header + 0xe, 0x28);
    e.mem.set_u32(header + 0x12, width);
    e.mem.set_u32(header + 0x16, height);
    e.mem.set_u16(header + 0x1a, 1);
    e.mem.set_u16(header + 0x1c, 24);
    e.mem.set_u32(header + 0x1e, 0);
    e.mem.set_u32(header + 0x22, image_size);
    for word in 0..4u32 {
        e.mem.set_u32(header + 0x26 + 4 * word, 0);
    }
    typed_call!(
        crate::archives::FAMILY,
        0x0085_6350,
        crate::archives::search_paths::system_file_do_write(
            e,
            crate::word_as(file),
            crate::word_as(header),
            crate::word_as(BMP_HEADER_SIZE),
            0u32,
            crate::word_as(written)
        )
    );
    typed_call!(
        crate::archives::FAMILY,
        0x0085_6350,
        crate::archives::search_paths::system_file_do_write(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(image_size),
            0u32,
            crate::word_as(written)
        )
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
}

/// The `SeenData` vtable and the `memset`-shaped helper.
const SEEN_DATA_VTABLE: u32 = 0x0108_3fc4;

// Typed from 00879940
/// The `SeenData` constructor: stores the vtable, clears the 0x20 bytes of seen bits at +4 and
/// returns `this`.
pub fn fn_00879940(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), SEEN_DATA_VTABLE);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(this.addr().wrapping_add(4)),
            crate::word_as(0u32),
            0x20u32
        )
    );
    this
}

// ---------------------------------------------------------------------------------------------
// The XAPI layer: handles and file sizes.
// ---------------------------------------------------------------------------------------------

/// The import slot of `CloseHandle` (stdcall, one word).
const IMPORT_CLOSE_HANDLE: u32 = 0x00fd_f07c;

// Typed from 00d87920
/// `CloseHandle` (thiscall on the address of a handle word): a non-null handle is closed and the
/// word cleared; answers the close's result, or 0 for a null handle.
pub fn close_handle(e: &mut Engine, this: u32) -> u32 {
    let handle = e.mem.u32(this);
    if handle == 0 {
        return handle;
    }
    let closed = e.call(IMPORT_CLOSE_HANDLE, &args![handle]).u32();
    e.mem.set_u32(this, 0);
    closed
}

/// The import slot of `GetFileSizeEx` (stdcall: handle, the address of the 64-bit size).
const IMPORT_GET_FILE_SIZE_EX: u32 = 0x00fd_f13c;

// Typed from 00aff000
/// `GetFileSizeEx` (thiscall, the address of a 64-bit size): asks for the size of the handle at
/// `+0x10`. On success copies it out and answers 0; on failure zeroes it and answers 4.
pub fn get_file_size_ex(e: &mut Engine, this: u32, size: u32) -> u32 {
    e.with_stack(8, |e, local| {
        let handle = e.mem.u32(this.wrapping_add(0x10));
        if e.call(IMPORT_GET_FILE_SIZE_EX, &args![handle, local.addr()])
            .u32()
            != 0
        {
            let low = e.mem.u32(local.addr());
            let high = e.mem.u32(local.addr() + 4);
            e.mem.set_u32(size, low);
            e.mem.set_u32(size.wrapping_add(4), high);
            0
        } else {
            e.mem.set_u32(size, 0);
            e.mem.set_u32(size.wrapping_add(4), 0);
            4
        }
    })
}

const CONTENT_SUFFIX: u32 = 0x0107_fac4;

// Typed from 0084ff90
/// `XContentClose`-shaped (thiscall: a word, a destination of 0x104 bytes and a flag): fills two
/// local buffers and copies them into the destination, and the suffix too when the flag's low byte
/// is set.
pub fn fn_0084ff90(e: &mut Engine, this: u32, word: u32, destination: u32, flag: u32) {
    e.with_stack(0x21c, |e, frame| {
        let first = frame.addr().wrapping_add(0x21c - 0x218);
        let second = frame.addr().wrapping_add(0x21c - 0x110);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_fec0,
            crate::dispatch::methods::invoke_string_copy(
                e,
                crate::word_as(this),
                crate::word_as(word),
                crate::word_as(first)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_ff30,
            crate::dispatch::lifecycle::invoke_base_path(
                e,
                crate::word_as(this),
                crate::word_as(second)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(destination),
                0x104u32,
                crate::word_as(second)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(destination),
                0x104u32,
                crate::word_as(first)
            )
        );
        if flag & 0xff != 0 {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(destination),
                    0x104u32,
                    crate::word_as(CONTENT_SUFFIX)
                )
            );
        }
    });
}

// ---------------------------------------------------------------------------------------------
// screenshot.rs: the save-game screenshot of the render target.
// ---------------------------------------------------------------------------------------------

const SCOPE_TEXT: u32 = 0x0108_3f0c;
const SCOPE_LINE: u32 = 0x139;
/// The renderer and its device.
/// The renderer's description slot and its getter.
const RENDERER_SLOT_DESCRIPTION: u32 = 0xd4;
const DESCRIPTION_SIZE: u32 = 0x44;
const RENDER_TARGET_NAME: u32 = 0x0108_3efc;
/// The debug log and its messages.
const MESSAGE_NO_RENDER_TARGET: u32 = 0x0108_3ec4;
const MESSAGE_SURFACE_FAILED: u32 = 0x0108_3e8c;
const MESSAGE_FILE_FAILED: u32 = 0x0108_3e58;
const FTOL: u32 = 0x00ec_62c0;
/// The `Main` object, its draw method and a test.
const MAIN_OBJECT_POINTER: u32 = 0x011d_ea0c;
const MAIN_OBJECT_METHOD_8706B0: u32 = 0x0087_06b0;
/// The render target's texture, its owner and the owner's slots.
const RENDER_TARGET_TEXTURE: u32 = 0x004b_c320;
const OWNER_SLOT_A4: u32 = 0xa4;
const OWNER_SLOT_9C: u32 = 0x9c;
/// The device's two format slots, its surface creation and copy.
const DEVICE_SLOT_44: u32 = 0x44;
const DEVICE_SLOT_48: u32 = 0x48;
const DEVICE_CREATE_SURFACE: u32 = 0x90;
const DEVICE_COPY_SURFACE: u32 = 0x80;
/// The surfaces' lock, unlock and release.
const SURFACE_LOCK: u32 = 0x34;
const SURFACE_UNLOCK: u32 = 0x38;
const RELEASE: u32 = 8;
/// The lock flags.
const LOCK_FLAGS: u32 = 0x800;
/// The image description and the image object (0x74 bytes).
const IMAGE_DESCRIPTION: u32 = 0x011a_a2e8;
const IMAGE_SIZE: u32 = 0x74;
/// The file object's size, constructor, buffer size, open slot and write.
const FILE_SIZE: u32 = 0x158;
const FILE_BUFFER_SIZE: u32 = 0x4000;
const FILE_SLOT_IS_OPEN: u32 = 0x20;
/// The screenshot frame and its offsets.
const SHOT_FRAME_SIZE: u32 = 0x200;
const FRAME_SCOPE: u32 = 0x000;
const FRAME_DESCRIPTION: u32 = 0x040;
const FRAME_RECORD: u32 = 0x090;
const FRAME_NAME: u32 = 0x0a0;
const FRAME_POINTER: u32 = 0x0b0;
const FRAME_FORMAT_VALUE: u32 = 0x0c0;
const FRAME_RENDER_TARGET_SURFACE: u32 = 0x0c4;
const FRAME_STAGING_SURFACE: u32 = 0x0c8;
const FRAME_LOCKED_RECT: u32 = 0x0d0;
const FRAME_BMP_HEADER: u32 = 0x100;

/// The low 16 bits of a word (a 16-bit store).
#[inline]
fn low_u16(word: u32) -> u16 {
    #[allow(clippy::cast_possible_truncation)]
    {
        word as u16
    }
}

/// The failure exit of the screenshot: logs `message`, destroys the smart pointer and the scope,
/// and returns 0.
fn fail(e: &mut Engine, message: u32, smart_pointer: u32, scope: u32) -> u32 {
    e.call(LOG, &args![message]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(smart_pointer))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    0
}

/// Copies the 32-bit pixels at `source` into `destination` as red, green, blue, for
/// `width * height` pixels (the count is a signed 32-bit product).
fn convert_to_rgb(e: &mut Engine, source: u32, destination: u32, width: u32, height: u32) {
    let limit = (width as i32).wrapping_mul(height as i32).wrapping_mul(4);
    let mut offset = 0i32;
    let mut written = 0u32;
    while offset < limit {
        let pixel = source.wrapping_add(offset as u32);
        for channel in [2u32, 1, 0] {
            let byte = e.mem.u8(pixel.wrapping_add(channel));
            e.mem.set_u8(destination.wrapping_add(written), byte);
            written = written.wrapping_add(1);
        }
        offset = offset.wrapping_add(4);
    }
}

/// Writes the image's pixels as the rows of a BMP (last row first) into `buffer`.
fn flip_rows(e: &mut Engine, pixels: u32, buffer: u32, width: u32, height: u32, stride: u32) {
    let mut written = 0u32;
    let mut row = (height as i32).wrapping_sub(1);
    while row >= 0 {
        let mut column = 0u32;
        while column < width {
            let index = width
                .wrapping_mul(stride)
                .wrapping_mul(row as u32)
                .wrapping_add(column.wrapping_mul(stride));
            for channel in [2u32, 1, 0] {
                let byte = e.mem.u8(pixels.wrapping_add(index).wrapping_add(channel));
                e.mem.set_u8(buffer.wrapping_add(written), byte);
                written = written.wrapping_add(1);
            }
            column = column.wrapping_add(1);
        }
        row = row.wrapping_sub(1);
    }
}

/// Writes the 54-byte BMP headers at `header` and the image to the open file `file`.
fn write_bmp(e: &mut Engine, file: u32, image: u32, header: u32, width: u32, height: u32) {
    let stride = typed_call!(
        crate::multibound::FAMILY,
        0x0070_ec90,
        crate::multibound::getters::word_at_64(e, crate::word_as(image))
    );
    let pixels = typed_call!(
        crate::facegen::FAMILY,
        0x0064_dac0,
        crate::facegen::image::pixel_bytes(e, crate::word_as(image), 0u32, 0u32)
    );
    let byte_count = width.wrapping_mul(height).wrapping_mul(3);
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(byte_count))
    )
    .addr();
    flip_rows(e, pixels, buffer, width, height, stride);
    let stride = 3u32;
    e.mem.set_u16(header, 0x4d42);
    e.mem.set_u32(
        header + 2,
        width
            .wrapping_mul(height)
            .wrapping_mul(stride)
            .wrapping_add(BMP_HEADER_SIZE),
    );
    e.mem.set_u16(header + 6, 0);
    e.mem.set_u16(header + 8, 0);
    e.mem.set_u32(header + 10, BMP_HEADER_SIZE);
    e.mem.set_u32(header + 14, 0x28);
    e.mem.set_u32(header + 18, width);
    e.mem.set_u32(header + 22, height);
    e.mem.set_u16(header + 26, 1);
    e.mem.set_u16(header + 28, low_u16(stride << 3));
    e.mem.set_u32(header + 30, 0);
    e.mem
        .set_u32(header + 34, width.wrapping_mul(height).wrapping_mul(stride));
    for offset in [38, 42, 46, 50] {
        e.mem.set_u32(header + offset, 0);
    }
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3180,
        crate::forms::file_records::bs_file_update_bsfile_write(
            e,
            crate::word_as(file),
            crate::word_as(header),
            crate::word_as(BMP_HEADER_SIZE)
        )
    );
    let size = width.wrapping_mul(height).wrapping_mul(stride);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0047_3180,
        crate::forms::file_records::bs_file_update_bsfile_write(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    );
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
}

// Typed from 00878f60
/// `ScreenShot::TakeSaveGameScreenShot` (cdecl: pointers to the width and height, a file path or
/// 0): makes a render target of the given size, tells the settings objects, copies it into a
/// surface, converts it into the 24-bit image and writes it as a BMP when a path is accepted.
/// Answers the image object or 0.
pub fn screenshot_take_save_game_screen_shot(
    e: &mut Engine,
    width: Ptr,
    height: Ptr,
    path: u32,
) -> u32 {
    e.with_stack(SHOT_FRAME_SIZE, |e, frame| {
        let base = frame.addr();
        let scope = base + FRAME_SCOPE;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                0x11u32,
                1u8,
                crate::word_as(SCOPE_TEXT),
                crate::word_as(SCOPE_LINE)
            )
        );

        let renderer = typed_call!(
            crate::forms::FAMILY,
            0x004b_c3f0,
            crate::forms::methods::read_global_global_pointer_slot(e)
        );
        let rendering_system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_2f30,
            crate::shader::tasks::start_threads(e, crate::word_as(rendering_system))
        );
        let device = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c020,
            crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
        )
        .addr();
        let description_owner = e.vcall(renderer, RENDERER_SLOT_DESCRIPTION, &[]).u32();
        let description = typed_call!(
            FAMILY,
            0x0087_8f20,
            fn_00878f20(e, Ptr::new(description_owner))
        );
        let bytes = e.mem.bytes(description, DESCRIPTION_SIZE);
        e.mem.write(base + FRAME_DESCRIPTION, &bytes);

        let record = base + FRAME_RECORD;
        typed_call!(
            crate::forms::FAMILY,
            0x004f_31d0,
            crate::forms::region::construct_format_prefs(e, crate::word_as(record))
        );
        e.mem.set_u32(record + 4, 0);
        e.mem.set_u32(record + 8, 0);
        let name = base + FRAME_NAME;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(RENDER_TARGET_NAME)
            )
        );
        let requested_width = e.mem.u32(width.addr());
        let requested_height = e.mem.u32(height.addr());
        let target = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_b610,
            crate::shader::render_targets::create(
                e,
                crate::word_as(name),
                crate::word_as(requested_width),
                crate::word_as(requested_height),
                crate::word_as(record),
                0,
                1,
                0,
                0,
                0
            )
        )
        .addr();
        let smart_pointer = base + FRAME_POINTER;
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(smart_pointer),
                crate::word_as(target)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, smart_pointer)) == 0 {
            return fail(e, MESSAGE_NO_RENDER_TARGET, smart_pointer, scope);
        }

        let numerator = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        );
        let denominator = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        );
        let ratio = to_float(f64::from(numerator) / f64::from(denominator));
        let height_now = e.mem.i32(height.addr());
        let scaled_height = e
            .call(
                FTOL,
                &args![(x87_step(f64::from(height_now)) * f64::from(ratio)).value()],
            )
            .u32();
        let player = e.global::<u32>(PLAYER_POINTER);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0094_ae40,
            crate::ai::player_character::player_character_update_camera(
                e,
                crate::word_as(player),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let remaining = to_float(1.0 - f64::from(ratio));
        let float_owner = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        typed_call!(
            FAMILY,
            0x0087_9860,
            fn_00879860(e, Ptr::new(float_owner), 0.0, 1.0, 1.0, remaining)
        );
        let main_object = e.global::<u32>(MAIN_OBJECT_POINTER);
        let raw_target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, smart_pointer));
        e.call(
            MAIN_OBJECT_METHOD_8706B0,
            &args![main_object, raw_target, 0u32, 0u32],
        );
        let float_owner = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        typed_call!(FAMILY, 0x0087_98a0, fn_008798a0(e, Ptr::new(float_owner)));
        if typed_call!(
            crate::scripts::FAMILY,
            0x005b_b4d0,
            crate::scripts::fields::tesscriptfunctions_read_u8_at_6(e, crate::word_as(main_object))
        ) != 0
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0094_66d0,
                crate::ai::player_character::fn_009466d0(
                    e,
                    crate::word_as(player),
                    crate::word_as(0.0f32),
                    crate::word_as(1u32)
                )
            );
        }
        let rendering_system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_30f0,
            crate::shader::tasks::set_thread_stage(
                e,
                crate::word_as(rendering_system),
                crate::word_as(0u32),
                0x17u32
            )
        );
        let rendering_system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_3130,
            crate::shader::tasks::wait_thread_stage(
                e,
                crate::word_as(rendering_system),
                crate::word_as(1u32),
                crate::word_as(0x17u32)
            )
        );
        let rendering_system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_2fa0,
            crate::shader::tasks::wait_threads(e, crate::word_as(rendering_system))
        );

        let raw_target = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, smart_pointer));
        let texture = e
            .call(RENDER_TARGET_TEXTURE, &args![raw_target, 0u32])
            .u32();
        let owner = crate::forms::unplaced_a_005::read_word_24(e, texture);
        let inner = e.vcall(owner, OWNER_SLOT_A4, &[]).u32();
        let surface_device = e.vcall(inner, OWNER_SLOT_9C, &[]).u32();
        e.vcall(
            surface_device,
            DEVICE_SLOT_44,
            &args![0u32, base + FRAME_FORMAT_VALUE],
        );
        e.vcall(
            surface_device,
            DEVICE_SLOT_48,
            &args![0u32, base + FRAME_RENDER_TARGET_SURFACE],
        );
        let format_value = e.mem.u32(base + FRAME_FORMAT_VALUE);
        let current_width = e.mem.u32(width.addr());
        let current_height = e.mem.u32(height.addr());
        let failed = e
            .vcall(
                device,
                DEVICE_CREATE_SURFACE,
                &args![
                    current_height,
                    current_width,
                    format_value,
                    2u32,
                    base + FRAME_STAGING_SURFACE,
                    0u32
                ],
            )
            .u32();
        if failed != 0 {
            return fail(e, MESSAGE_SURFACE_FAILED, smart_pointer, scope);
        }
        let render_target_surface = e.mem.u32(base + FRAME_RENDER_TARGET_SURFACE);
        let staging_surface = e.mem.u32(base + FRAME_STAGING_SURFACE);
        engine_core::save_picture::allow(scaled_height <= current_height);
        e.vcall(
            device,
            DEVICE_COPY_SURFACE,
            &args![render_target_surface, staging_surface],
        );
        e.vcall(render_target_surface, RELEASE, &[]);
        let locked = base + FRAME_LOCKED_RECT;
        e.vcall(
            staging_surface,
            SURFACE_LOCK,
            &args![locked, 0u32, LOCK_FLAGS],
        );
        let bits = e.mem.u32(locked + 4);

        e.mem.set_u32(height.addr(), scaled_height);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(IMAGE_SIZE))
        );
        let image = if block != 0 {
            let image_width = e.mem.u32(width.addr());
            let image_height = e.mem.u32(height.addr());
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    crate::word_as(block),
                    crate::word_as(image_width),
                    crate::word_as(image_height),
                    crate::word_as(IMAGE_DESCRIPTION),
                    1u32,
                    1u32
                )
            )
            .addr()
        } else {
            0
        };
        let destination = typed_call!(
            crate::facegen::FAMILY,
            0x0064_dac0,
            crate::facegen::image::pixel_bytes(e, crate::word_as(image), 0u32, 0u32)
        );
        let image_width = e.mem.u32(width.addr());
        let image_height = e.mem.u32(height.addr());
        if engine_core::save_picture::is_deferred() {
            engine_core::save_picture::shot(image_width, image_height);
        } else {
            convert_to_rgb(e, bits, destination, image_width, image_height);
        }
        e.vcall(staging_surface, SURFACE_UNLOCK, &[]);
        e.vcall(staging_surface, RELEASE, &[]);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(smart_pointer),
                engine_core::Ptr::new(0)
            )
        );

        if path != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(path))
            ) != 0
        {
            typed_call!(
                crate::archives::FAMILY,
                0x00af_f0b0,
                crate::archives::search_paths::system_file_delete(e, crate::word_as(path))
            );
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(FILE_SIZE))
            )
            .addr();
            let file = if block != 0 {
                typed_call!(
                    crate::archives::FAMILY,
                    0x00b0_0260,
                    crate::archives::files::construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(path),
                        1u32,
                        crate::word_as(FILE_BUFFER_SIZE),
                        0u8
                    )
                )
                .addr()
            } else {
                0
            };
            if e.vcall(file, FILE_SLOT_IS_OPEN, &args![0u32, 0u32]).u8() != 0 {
                let file_width = e.mem.u32(width.addr());
                let file_height = e.mem.u32(height.addr());
                write_bmp(
                    e,
                    file,
                    image,
                    base + FRAME_BMP_HEADER,
                    file_width,
                    file_height,
                );
            } else {
                e.call(LOG, &args![MESSAGE_FILE_FAILED, path]);
            }
            if file != 0 {
                e.vcall(file, 0, &args![1u32]);
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(smart_pointer))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
        image
    })
}

// Typed from 00879860
/// Sets the four `float`s at `+0x308` to `+0x314` of `this` (through the x87, so a signalling NaN
/// is stored quiet).
pub fn fn_00879860(e: &mut Engine, this: Ptr, first: f32, second: f32, third: f32, fourth: f32) {
    for (offset, value) in [
        (0x308u32, first),
        (0x30c, second),
        (0x310, third),
        (0x314, fourth),
    ] {
        e.mem.set_u32(
            this.addr().wrapping_add(offset),
            x87_quiet_bits(value.to_bits()),
        );
    }
}

// Typed from 008798a0
/// Resets the four `float`s at `+0x308` to `+0x314` of `this` to 0.0, 1.0, 1.0 and 0.0.
pub fn fn_008798a0(e: &mut Engine, this: Ptr) {
    typed_call!(
        FAMILY,
        0x0087_9860,
        fn_00879860(e, this, 0.0, 1.0, 1.0, 0.0)
    );
}

/// The functions of this module, by exe address.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0087_7fc0, setting_t_reg_setting_collection_destruct(Ptr)),
        entry!(0x0087_8030, memory_level_manager_construct(Ptr<MemoryLevelManager>) -> Ptr<MemoryLevelManager>),
        entry!(0x0087_8080, fn_00878080(Ptr<MemoryLevelManager>, u32)),
        entry!(0x0087_8110, fn_00878110(Ptr) -> u32),
        entry!(0x0087_8130, fn_00878130(Ptr) -> u32),
        entry!(0x0087_8160, fn_00878160(Ptr<FreeScope>, u8, u8, u8)),
        entry!(0x0087_81e0, fn_008781e0(u32)),
        entry!(0x0087_81f0, fn_008781f0() -> u32),
        entry!(0x0087_8200, fn_00878200(Ptr<FreeScope>)),
        entry!(0x0087_82b0, fn_008782b0()),
        entry!(0x0087_8340, fn_00878340(Ptr) -> u8),
        entry!(0x0087_8360, fn_00878360(Ptr) -> u8),
        entry!(0x0087_83a0, fn_008783a0(Ptr) -> u32),
        entry!(0x0087_83c0, fn_008783c0(Ptr, u32) -> Ptr),
        entry!(0x0087_8f20, fn_00878f20(Ptr) -> u32),
        entry!(0x0087_8860, fn_00878860(u32)),
        entry!(0x0087_9940, fn_00879940(Ptr) -> Ptr),
        entry!(0x00d8_7920, close_handle(u32) -> u32),
        entry!(0x00af_f000, get_file_size_ex(u32, u32) -> u32),
        entry!(0x0084_ff90, fn_0084ff90(u32, u32, u32, u32)),
        entry!(0x0087_8f60, screenshot_take_save_game_screen_shot(Ptr, Ptr, u32) -> u32),
        entry!(0x0087_9860, fn_00879860(Ptr, f32, f32, f32, f32)),
        entry!(0x0087_98a0, fn_008798a0(Ptr)),
    ]
}
