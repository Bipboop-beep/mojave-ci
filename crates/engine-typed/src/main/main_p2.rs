//! The `fallout_misc/main` unit, part 2, native: the per-frame draw sequence of the main loop
//! (world, menu and 1st-person passes), its render-target and window helpers, the frame
//! housekeeping, the archive/start-cell/player-placement set-up, the teardown to the main menu,
//! the sky set-up, and the small `NiTArray`, message-queue and registry-setting helpers.
//!
//! Each function keeps the translation's body; a call of a function of this family goes through
//! `typed_call!` (or `e.call` for an overridable one), the rest by address with `e.call`.
//!
//! **Threads and floats.** The family is [`Threads::Both`](engine_core::typed::Threads): the draw
//! sequence runs on the main thread, but the family is switched on and off as a whole and some of
//! its helpers can be reached from the game's other threads. Float maths keeps the translation's
//! shape (f64 locals rounded once where the exe stores a float).

use engine_core::abi::RetVal;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_step;

use crate::native::to_float;
use engine_core::stage_time::{self, Column, Point};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

use crate::shader::layout::NiTArray;

use super::unit::FREE_OBJECT;
use super::FAMILY;

// ---------------------------------------------------------------------------------------------
// Callees and globals, by exe address (as the translation names them).
// ---------------------------------------------------------------------------------------------

/// The constant colour the draw routines hand to `00712e60`.
const CONSTANT_COLOR: u32 = 0x011a_d840;

/// `BSTimer::Enable` / `BSTimer::Disable`.
const CONTROLS_POLL: u32 = 0x00a2_3010;
const CONTROLS_CLEAR_USER_ACTIONS: u32 = 0x00a2_53d0;

/// `GetActiveWindow` import slot.
const IMPORT_GET_ACTIVE_WINDOW: u32 = 0x00fd_f2fc;
/// `GetWindowLongA`, `AdjustWindowRectEx`, `SetWindowPos` import slots.
const IMPORT_GET_WINDOW_LONG: u32 = 0x00fd_f2e8;
const IMPORT_ADJUST_WINDOW_RECT_EX: u32 = 0x00fd_f2f8;
const IMPORT_SET_WINDOW_POS: u32 = 0x00fd_f2a4;
/// `DebugBreak` import slot.
const IMPORT_DEBUG_BREAK: u32 = 0x00fd_f0c8;

/// The source file name the scope guards pass (`0x010829c4`).
const SOURCE_FILE_NAME: u32 = 0x0108_29c4;

/// The `Main` object and the world / cell grid owner.
const MAIN_OBJECT: u32 = 0x011d_ea0c;
const WORLD_OBJECT: u32 = 0x011d_ea10;
/// The player-character pointer.
const PLAYER_OBJECT: u32 = 0x011d_ea3c;
/// The 3 floats at `0x011f426c` (a zero vector the code resets nodes to).
const ZERO_VECTOR: u32 = 0x011f_426c;
/// Reads a node's flag byte (`00456610`).
/// The `NiPointer` global `0x011deb38`: the offscreen render target of the 1st-person pass.
const FIRST_PERSON_TARGET_POINTER: u32 = 0x011d_eb38;
/// The `NiPointer` holding the root object (`0x011deb7c`).
const ROOT_POINTER: u32 = 0x011d_eb7c;
/// The global holding the registry-settings collection (`RegSettingCollection`).
const REG_SETTING_COLLECTION: u32 = 0x0120_4368;
const MAIN_GAME_ACTIVE: u32 = 0x03;
const MAIN_WINDOW: u32 = 0x08;
const MAIN_WORLD_ACCUM: u32 = 0x88;
const MAIN_FIRST_PERSON_ACCUM: u32 = 0x8c;
const MAIN_MENU_ACCUM: u32 = 0x98;
const MAIN_RENDERING_MENU: u32 = 0x9c;
/// Integer setting; above 1, the extra worker threads run.
const SETTING_THREADS: u32 = 0x011c_3ea4;
/// The `NiPointer` holding the menu-background render target.
const MENU_TARGET_POINTER: u32 = 0x011d_ed3c;
/// The `NiPointer` holding the offscreen-interface render target.
const OFFSCREEN_TARGET_POINTER: u32 = 0x011d_ec64;

// ---------------------------------------------------------------------------------------------
// Small helpers (the translation's, kept native).
// ---------------------------------------------------------------------------------------------

/// The object held by the `NiPointer` at `slot`.
fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// The int value of a game setting.
fn setting_dword(e: &mut Engine, setting: u32) -> i32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.i32(value)
}

/// The byte value of a game setting.
fn setting_byte(e: &mut Engine, setting: u32) -> u8 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(setting))
    );
    e.mem.u8(value)
}

/// `MTRenderingSystem::SetThreadStage(thread, stage)` on the system object.
fn mt_set_stage(e: &mut Engine, thread: u32, stage: u32) {
    let system = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_30f0,
        crate::shader::tasks::set_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(thread),
            crate::word_as(stage)
        )
    );
}

/// The `00ba3130` call on the same system object.
fn mt_advance_stage(e: &mut Engine, thread: u32, stage: u32) {
    let system = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_a970,
        crate::cell_refs::fields::teswater_return_constant_2(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00ba_3130,
        crate::shader::tasks::wait_thread_stage(
            e,
            crate::word_as(system),
            crate::word_as(thread),
            crate::word_as(stage)
        )
    );
}

/// Both calls, for thread 0 then thread 1, as the draw sequence does per stage.
fn mt_both_threads(e: &mut Engine, stage: u32) {
    mt_set_stage(e, 0, stage);
    mt_advance_stage(e, 1, stage);
}

fn is_menu_visible(e: &mut Engine, menu_id: u32) -> bool {
    (typed_call!(
        crate::interface::FAMILY,
        0x0070_2680,
        crate::interface::interface_cpp::interface_is_menu_id_visible(
            e,
            crate::word_as(menu_id),
            0u32
        )
    ) != 0)
}

/// Runs `body` between a profiler scope guard's constructor and destructor.
fn with_profile_scope<R>(
    e: &mut Engine,
    kind: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(0x10, |e, guard| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                crate::word_as(kind),
                1u8,
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
        result
    })
}

/// `body` timed into the step `column` (`NV_STAGE_TIME`; off, one load).
fn timed<R>(column: Column, body: impl FnOnce() -> R) -> R {
    let _time = stage_time::scope(column);
    body()
}

/// Builds a four-float value at `at` with `00414430`.
fn color_ctor(e: &mut Engine, at: u32, a: f32, b: f32, c: f32, d: f32) {
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(at),
            crate::word_as(a),
            crate::word_as(b),
            crate::word_as(c),
            crate::word_as(d)
        )
    );
}

// ---------------------------------------------------------------------------------------------
// The translated functions.
// ---------------------------------------------------------------------------------------------

// Typed from 008705c0
/// Reads the byte flag in the global `0x01189184`.
pub fn fn_008705c0(e: &mut Engine) -> u8 {
    e.global::<u8>(0x0118_9184)
}

// Typed from 008705d0
/// An idle-time step: `0086f640`, `Main::OnIdle_UpdateProcessLists` (`0086f890`), `00552570`
/// when the thread setting is above 1, then `0086f670`.
pub fn fn_008705d0(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_f640,
        crate::main_unit::unit::fn_0086f640(e, crate::word_as(this))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_f890,
        crate::main_unit::unit::main_on_idle_update_process_lists(e, crate::word_as(this))
    );
    if setting_dword(e, SETTING_THREADS) > 1 {
        typed_call!(
            crate::scene::FAMILY,
            0x0055_2570,
            crate::scene::queue::run_queued(e)
        );
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0086_f670,
        crate::game_update::scripts::frame_scripts(e, crate::word_as(this))
    );
}

fn active_task_queue(e: &mut Engine) -> engine_core::Ptr {
    engine_core::Ptr::new(typed_call!(
        crate::ai::FAMILY,
        0x0045_37b0,
        crate::ai::actor_update::current_object(e)
    ))
}

// Typed from 00870610
/// An idle-time step: delayed script actions (`005aa720`); with more than one thread, three
/// methods (`0087a710`, `0087a850`, `0087a6f0`) of the object in the global `0x011df1a8`;
/// `007094f0`; `00870680` on the object in `0x011d8a80`; `DebugText::Instance(1)` and its
/// `HandleQueuedPrints`.
pub fn fn_00870610(e: &mut Engine, _this: Ptr) {
    use stage_time::{tail_mark, TailMark};
    typed_call!(
        crate::scripts::FAMILY,
        0x005a_a720,
        crate::scripts::tesscript::script_run_delayed_script_actions_on_references(e)
    );
    tail_mark(TailMark::DelayedScripts);
    if setting_dword(e, SETTING_THREADS) > 1 {
        let queue = active_task_queue(e);
        typed_call!(
            super::FAMILY,
            0x0087_a710,
            super::lifecycle::end_secondary_queue_input(e, queue)
        );
        tail_mark(TailMark::QueueEndInput);
        let queue = active_task_queue(e);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0087_a850,
            crate::main_unit::task_pump::fn_0087a850(e, crate::word_as(queue))
        );
        tail_mark(TailMark::QueueDrain);
        let queue = active_task_queue(e);
        typed_call!(
            super::FAMILY,
            0x0087_a6f0,
            super::lifecycle::begin_secondary_queue_input(e, queue)
        );
        tail_mark(TailMark::QueueBeginInput);
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_94f0,
        crate::interface::interface_cpp_p2::interface_handle_queued_menu_open(e)
    );
    let interface = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::interface_manager_singleton(e)
    );
    typed_call!(FAMILY, 0x0087_0680, fn_00870680(e, Ptr::new(interface)));
    let debug_text = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_d9e0,
        crate::dispatch::debug_text::instance(e, 1u8)
    )
    .addr();
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_e770,
        crate::dispatch::debug_queue::drain(e, crate::word_as(debug_text))
    );
}

// Typed from 00870680
/// If the byte at `+0x4cc` is set, closes all support menus (`00706320`) and clears the byte.
pub fn fn_00870680(e: &mut Engine, this: Ptr) {
    if e.mem.u8(this.addr() + 0x4cc) != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6320,
            crate::interface::interface_cpp_p2::interface_close_all_support_menus(e, 0u32)
        );
        e.mem.set_u8(this.addr() + 0x4cc, 0);
    }
}

// Typed from 008706b0
/// Picks the frame's draw routine. First copies the three words at `+0x8c` of the root's child
/// into the `+0x1f0` triple of the indexed global 0 (`00870790`), after reading the byte `+0x131`
/// of that object (`00870770`). Then draws the menu-background frame (`008707c0`) when
/// `menu_background` is set and menu `0x3f5` is not visible, otherwise the frame `00870bd0`
/// (byte clear) or `00870a00` (byte set).
///
/// Overridable (`overridable.tsv`): callers reach it with `e.call`.
pub fn fn_008706b0(e: &mut Engine, this: Ptr, target: u32, menu_background: u8, flag: u8) {
    stage_time::point(Point::DrawIn);
    engine_core::draw_thread::finish_at(e, 0x0087_06b0);
    let first = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    let byte_131 = typed_call!(FAMILY, 0x0087_0770, fn_00870770(e, Ptr::new(first)));
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let child = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(root))
    );
    let position = typed_call!(
        crate::draw::FAMILY,
        0x0045_bb80,
        crate::draw::packet::world_translate(e, crate::word_as(child))
    );
    let words = [
        e.mem.u32(position),
        e.mem.u32(position + 4),
        e.mem.u32(position + 8),
    ];
    let second = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        FAMILY,
        0x0087_0790,
        fn_00870790(e, Ptr::new(second), words[0], words[1], words[2])
    );
    if menu_background != 0 && !is_menu_visible(e, 0x3f5) {
        typed_call!(FAMILY, 0x0087_07c0, fn_008707c0(e, this, target, byte_131));
    } else if byte_131 == 0 {
        typed_call!(
            crate::setup::FAMILY,
            0x0087_0bd0,
            crate::setup::world::world_frame(
                e,
                crate::word_as(this),
                crate::word_as(target),
                crate::word_as(flag)
            )
        );
    } else {
        typed_call!(FAMILY, 0x0087_0a00, fn_00870a00(e, this, target, flag));
    }
    stage_time::point(Point::DrawOut);
}

// Typed from 00870770
/// The byte at `+0x131`.
pub fn fn_00870770(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0x131)
}

// Typed from 00870790
/// Stores three words (a position) at `+0x1f0`, `+0x1f4`, `+0x1f8`.
pub fn fn_00870790(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0x1f0, first);
    e.mem.set_u32(this.addr() + 0x1f4, second);
    e.mem.set_u32(this.addr() + 0x1f8, third);
}

// Typed from 008707c0
/// The draw sequence of a frame with a menu background: resets the render stages `1` to `0x10`,
/// builds the frame (`00872f50`), draws the menu pass (`00874b90`), then, depending on the pipboy
/// menu, either hands the conversation target (`008d80e0`) the first-person accumulator and the
/// root child's sky object and draws the world (`00875110`), or only advances stage `0x16`; then
/// the overlays and `00876850`.
pub fn fn_008707c0(e: &mut Engine, this: Ptr, target: u32, flag: u8) {
    let global_91ac = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let byte_flag = typed_call!(crate::cell_refs::FAMILY, 0x004d_c310, crate::cell_refs::methods::renderer_read_global_multisample_type(e); registers ).u8();
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    let rendered = if menu != 0 {
        let menu = typed_call!(
            crate::interface::FAMILY,
            0x0070_7ad0,
            crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
        );
        typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(menu))
        )
    } else {
        0
    };
    typed_call!(
        crate::setup::FAMILY,
        0x0087_2ad0,
        crate::setup::world::frame_begin(e, crate::word_as(this))
    );
    for stage in 1..0x11u32 {
        mt_both_threads(e, stage);
    }
    typed_call!(
        crate::setup::FAMILY,
        0x0087_1290,
        crate::setup::shadows::prepare(e, crate::word_as(this))
    );
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, flag, byte_flag])
        .u32();
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_4b90,
        crate::main_unit::main_p2::fn_00874b90(
            e,
            crate::word_as(this),
            crate::word_as(global_91ac),
            crate::word_as(renderer),
            crate::word_as(byte_flag),
            crate::word_as(target)
        )
    );
    if setting_dword(e, SETTING_THREADS) > 1 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_80e0,
            crate::ai::run_008c7790::set_second_flag(e, 0u8)
        );
    }
    mt_both_threads(e, 0x15);
    if !(typed_call!(
        crate::interface::FAMILY,
        0x0070_5a00,
        crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
    ) != 0)
    {
        mt_both_threads(e, 0x16);
    } else {
        let sky = typed_call!(
            crate::forms::FAMILY,
            0x0052_4c90,
            crate::forms::methods::tesobjectweap_read_global(e)
        );
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let conversation_target = typed_call!(
            crate::ai::FAMILY,
            0x008d_80e0,
            crate::ai::operations::dialogue_package_get_target_of_conversation(
                e,
                crate::word_as(root)
            )
        )
        .addr();
        let accumulator = pointer_get(e, this.addr() + MAIN_FIRST_PERSON_ACCUM);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(
                e,
                crate::word_as(conversation_target),
                crate::word_as(accumulator)
            )
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(conversation_target),
                crate::word_as(sky)
            )
        );
        let indexed = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_e870,
            crate::scene_node::visible::pre_on_visible(
                e,
                crate::word_as(indexed),
                crate::word_as(conversation_target)
            )
        );
        timed(Column::FirstPersonSetup, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_4c10,
                crate::main_unit::main_p2::main_draw_world_mt_setup_1st_person(
                    e,
                    crate::word_as(this)
                )
            )
        });
        timed(Column::DrawRest, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_5110,
                crate::main_unit::main_p2::fn_00875110(
                    e,
                    crate::word_as(this),
                    crate::word_as(renderer),
                    crate::word_as(rendered),
                    0u32,
                    crate::word_as(frame)
                )
            )
        });
    }
    timed(Column::MenuPass, || {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_5bf0,
            crate::main_unit::main_p2::fn_00875bf0(e, crate::word_as(this))
        )
    });
    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 && flag == 0 {
        timed(Column::Interface, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_5fd0,
                crate::main_unit::main_p2::fn_00875fd0(
                    e,
                    crate::word_as(this),
                    crate::word_as(byte_flag),
                    crate::word_as(frame),
                    crate::word_as(renderer),
                    crate::word_as(target)
                )
            )
        });
        if rendered != 0 {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_61e0,
                crate::main_unit::main_p2::fn_008761e0(
                    e,
                    crate::word_as(this),
                    crate::word_as(rendered),
                    crate::word_as(renderer)
                )
            );
        }
    } else if target != 0 {
        timed(Column::InterfaceTarget, || {
            typed_call!(
                crate::setup::FAMILY,
                0x0087_6830,
                crate::setup::overlay::interface_target(
                    e,
                    crate::word_as(this),
                    crate::word_as(byte_flag),
                    crate::word_as(target)
                )
            )
        });
    }
    timed(Column::WindDown, || {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_6850,
            crate::main_unit::main_p2::fn_00876850(
                e,
                crate::word_as(this),
                crate::word_as(frame),
                crate::word_as(global_91ac),
                crate::word_as(renderer),
                0u32
            )
        )
    });
}

// Typed from 008709f0
/// Reads the byte flag in the global `0x011f91a4`.
pub fn fn_008709f0(e: &mut Engine) -> u8 {
    e.global::<u8>(0x011f_91a4)
}

/// The test `00870a00` and `00870bd0` make before drawing the world: false when `forced_off` or
/// `other` is set, when `005585e0` of the object from `00705910` is non-zero, or when `00705100`
/// is set.
fn world_draw_enabled(e: &mut Engine, forced_off: bool, other: u8) -> bool {
    if forced_off || other != 0 {
        return false;
    }
    let interface = typed_call!(
        crate::interface::FAMILY,
        0x0070_5910,
        crate::interface::interface_cpp::fn_00705910(e)
    );
    if typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(interface))
    ) != 0
    {
        return false;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_5100,
        crate::interface::interface_cpp::fn_00705100(e)
    ) == 0
}

// Typed from 00870a00
pub fn fn_00870a00(e: &mut Engine, this: Ptr, target: u32, skip_world: u8) {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let global_91ac = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    let player = e.mem.u32(PLAYER_OBJECT);
    let player_child = typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
    );
    let flag_a = u8::from(typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(player_child))
    ));
    let byte_flag = typed_call!(crate::cell_refs::FAMILY, 0x004d_c310, crate::cell_refs::methods::renderer_read_global_multisample_type(e); registers ).u8();
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8480,
        crate::shader::state::set_fill_mode(e, 1u8, 1u32)
    );
    typed_call!(
        crate::setup::FAMILY,
        0x0087_2ad0,
        crate::setup::world::frame_begin(e, crate::word_as(this))
    );
    let accumulator = typed_call!(
        crate::setup::FAMILY,
        0x0087_2b00,
        crate::setup::world::camera_setup(e, crate::word_as(this))
    );
    typed_call!(
        crate::setup::FAMILY,
        0x0087_27d0,
        crate::setup::world::water_stages(e, crate::word_as(this))
    );
    let accumulator_flag = typed_call!(
        crate::setup::FAMILY,
        0x0087_49b0,
        crate::setup::overlay::overlay_target(e, crate::word_as(this))
    );
    typed_call!(
        crate::setup::FAMILY,
        0x0087_1290,
        crate::setup::shadows::prepare(e, crate::word_as(this))
    );
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, 0u8, byte_flag])
        .u32();
    let draw_world = world_draw_enabled(e, flag_a != 0, skip_world);
    typed_call!(
        crate::setup::FAMILY,
        0x0087_3200,
        crate::setup::pass::world_pass(
            e,
            crate::word_as(this),
            crate::word_as(accumulator),
            draw_world as u32,
            1u8,
            crate::word_as(accumulator_flag)
        )
    );
    // Port-added: the world is drawn (`engine_core::world_drawn`; after the world pass's call at
    // 00870ae8).
    engine_core::world_drawn::world_drawn(e);
    if draw_world {
        timed(Column::FirstPersonSetup, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_4c10,
                crate::main_unit::main_p2::main_draw_world_mt_setup_1st_person(
                    e,
                    crate::word_as(this)
                )
            )
        });
        timed(Column::Targets, || {
            typed_call!(
                crate::setup::FAMILY,
                0x0087_4b50,
                crate::setup::overlay::texture_group(
                    e,
                    crate::word_as(this),
                    crate::word_as(frame),
                    crate::word_as(byte_flag),
                    0u32
                )
            )
        });
        timed(Column::DrawRest, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_5110,
                crate::main_unit::main_p2::fn_00875110(
                    e,
                    crate::word_as(this),
                    crate::word_as(renderer),
                    0u32,
                    crate::word_as(accumulator),
                    crate::word_as(frame)
                )
            )
        });
    } else {
        mt_both_threads(e, 0x16);
    }
    if target != 0 {
        timed(Column::InterfaceTarget, || {
            typed_call!(
                crate::setup::FAMILY,
                0x0087_6830,
                crate::setup::overlay::interface_target(
                    e,
                    crate::word_as(this),
                    crate::word_as(byte_flag),
                    crate::word_as(target)
                )
            )
        });
    }
    timed(Column::LightUpdate, || {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_4c20,
            crate::interface::components::interfacemanager_update_render_state_2(e, 1u32)
        )
    });
    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 {
        timed(Column::Interface, || {
            typed_call!(
                crate::main_unit::FAMILY,
                0x0087_5fd0,
                crate::main_unit::main_p2::fn_00875fd0(
                    e,
                    crate::word_as(this),
                    crate::word_as(byte_flag),
                    crate::word_as(frame),
                    crate::word_as(renderer),
                    crate::word_as(target)
                )
            )
        });
    } else if target != 0 {
        timed(Column::InterfaceTarget, || {
            typed_call!(
                crate::setup::FAMILY,
                0x0087_6830,
                crate::setup::overlay::interface_target(
                    e,
                    crate::word_as(this),
                    crate::word_as(byte_flag),
                    crate::word_as(target)
                )
            )
        });
    }
    timed(Column::WindDown, || {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_6850,
            crate::main_unit::main_p2::fn_00876850(
                e,
                crate::word_as(this),
                crate::word_as(frame),
                crate::word_as(global_91ac),
                crate::word_as(renderer),
                0u32
            )
        )
    });
}

// Typed from 00871a10
/// The byte value of the game setting at `0x011c74d4`.
pub fn fn_00871a10(e: &mut Engine) -> u8 {
    setting_byte(e, 0x011c_74d4)
}

// Typed from 00871a30
/// The address of the member at `+0x88`.
pub fn fn_00871a30(_e: &mut Engine, this: Ptr) -> Ptr {
    Ptr::new(this.addr() + 0x88)
}

/// Builds the four-float value `(0, width_ratio, height_ratio, 0)` and hands it to `00712e60` on
/// the root's child.
fn set_ratio_color(e: &mut Engine, width_ratio: f32, height_ratio: f32) {
    e.with_stack(0x10, |e, color| {
        let at = color.addr();
        color_ctor(e, at, 0.0, width_ratio, height_ratio, 0.0);
        let child = typed_call!(
            crate::forms::FAMILY,
            0x0052_4c90,
            crate::forms::methods::tesobjectweap_read_global(e)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(e, crate::word_as(child), crate::word_as(at))
        );
    });
}

// Typed from 00871a50
/// `Main::UpdateOffscreenInterface`: when in menu mode, one of the byte settings `0x011db2cc` /
/// `0x011d8ba0` is set and a rendered menu is up: creates the offscreen target (`00b6e110`) if it
/// does not exist, unless in the pipboy sets the pipboy's screen texture to 0, and, when the
/// rendered menu is topmost or one of the menus `0x3e9`, `0x3f8`, `0x423` exists, calls slot
/// `0x0c` of the rendered menu with the target. Otherwise runs `Interface::LastMinuteUpdate` when
/// in menu mode.
pub fn main_update_offscreen_interface(e: &mut Engine, _this: Ptr) {
    let enabled = typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) && (setting_byte(e, 0x011d_b2cc) != 0 || setting_byte(e, 0x011d_8ba0) != 0)
        && typed_call!(
            crate::interface::FAMILY,
            0x0070_79b0,
            crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
        );
    if !enabled {
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_2360,
            crate::interface::interface_cpp::interface_is_in_menu_mode(e)
        ) {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_58e0,
                crate::interface::interface_cpp::interface_last_minute_update(e)
            );
        }
        return;
    }
    with_profile_scope(e, 0xd, 0x1ade, |e| {
        let in_pipboy = (typed_call!(
            crate::interface::FAMILY,
            0x0070_5a00,
            crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
        ) != 0);
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_2360,
            crate::interface::interface_cpp::interface_is_in_menu_mode(e)
        ) {
            typed_call!(
                crate::interface::FAMILY,
                0x0070_58e0,
                crate::interface::interface_cpp::interface_last_minute_update(e)
            );
        }
        if pointer_get(e, OFFSCREEN_TARGET_POINTER) == 0 {
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let factory = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0ea0,
                crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
            );
            let target = engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_e110,
                crate::shader::texture_lists::by_kind(
                    e,
                    crate::word_as(factory),
                    crate::word_as(renderer),
                    0x2d,
                    0,
                    0,
                    0
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(OFFSCREEN_TARGET_POINTER),
                    crate::word_as(target)
                )
            );
        }
        if !in_pipboy {
            let pipboy = typed_call!(
                crate::interface::FAMILY,
                0x0070_5990,
                crate::interface::interface_cpp::interface_get_pipboy(e)
            );
            typed_call!(
                crate::interface::FAMILY,
                0x007f_ae70,
                crate::interface::methods::fo_rendered_menu_set_screen_texture(
                    e,
                    crate::word_as(pipboy),
                    0u32
                )
            );
        }
        let wanted = typed_call!(
            crate::interface::FAMILY,
            0x0070_7b30,
            crate::interface::interface_cpp_p2::interface_is_current_rendered_menu_topmost(e)
        ) || engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3e9u32))
        ) != 0
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9030,
                crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3f8u32))
            ) != 0
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_9030,
                crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x423u32))
            ) != 0;
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_79b0,
            crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
        ) && wanted
        {
            let marked = in_pipboy && is_menu_visible(e, 0x3e9);
            let mut reference = 0u32;
            let mut reference_flag = 0u8;
            if marked {
                let menu = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_9030,
                    crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3e9u32))
                );
                reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_c7f0,
                    crate::scene::helpers::held_at_2c(e, crate::word_as(menu))
                );
                reference_flag = u8::from(typed_call!(
                    crate::forms::FAMILY,
                    0x0045_6610,
                    crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(reference))
                ));
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(e, crate::word_as(reference), 1u8)
                );
            }
            let rendered_menu = typed_call!(
                crate::interface::FAMILY,
                0x0070_7ad0,
                crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
            );
            let target = pointer_get(e, OFFSCREEN_TARGET_POINTER);
            e.vcall(rendered_menu, 0x0c, &args![target, 1u32, 0u32]);
            if marked {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(reference),
                        crate::word_as(reference_flag as u32)
                    )
                );
            }
        }
    });
}

// Typed from 00871c90
/// `Main::SetActive`: with the byte setting `0x011deed8` set, `active` becomes 1. When the
/// controls object exists, clears keystrokes, polls and clears the user actions; enables
/// (active) or disables the timer at `0x011f6394`; stores `active` at `+0x03`.
pub fn main_set_active(e: &mut Engine, this: Ptr, active: u8) {
    let mut active = active;
    if setting_byte(e, 0x011d_eed8) != 0 {
        active = 1;
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    ) != 0
    {
        let controls = typed_call!(
            crate::interface::FAMILY,
            0x007f_df30,
            crate::interface::fields::controls_get_instance(e)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_37b0,
            crate::dispatch::runtime_objects::controls_clear_keystrokes(
                e,
                crate::word_as(controls)
            )
        );
        for method in [CONTROLS_POLL, CONTROLS_CLEAR_USER_ACTIONS] {
            let controls = typed_call!(
                crate::interface::FAMILY,
                0x007f_df30,
                crate::interface::fields::controls_get_instance(e)
            );
            if method == CONTROLS_POLL {
                typed_call!(
                    crate::bs_core::FAMILY,
                    0x00a2_3010,
                    crate::bs_core::xcontrols::controls_poll(e, crate::word_as(controls))
                );
            } else {
                typed_call!(
                    crate::bs_core::FAMILY,
                    0x00a2_53d0,
                    crate::bs_core::xcontrols::controls_clear_user_actions(
                        e,
                        crate::word_as(controls)
                    )
                );
            }
        }
    }
    if active != 0 {
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_5040,
            crate::bs_core::bstimer::bs_timer_enable(e, crate::word_as(0x011f_6394u32))
        );
    } else {
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00aa_50a0,
            crate::bs_core::bstimer::bs_timer_disable(e, crate::word_as(0x011f_6394u32))
        );
    }
    e.mem.set_u8(this.addr() + MAIN_GAME_ACTIVE, active);
}

// Typed from 00871d10
/// False unless `GetActiveWindow()` is the window at `+0x08`, the game is in menu mode and
/// `00711e00` of the controls object is non-zero. Then, unless menu `0x41e` is on top, calls
/// `00703080` with the two ints divided by the display's width / height as floats; with menu
/// `0x41e` on top calls `00706230(x, y)`. Returns true.
pub fn fn_00871d10(e: &mut Engine, this: Ptr, x: i32, y: i32) -> bool {
    let window = e.call(IMPORT_GET_ACTIVE_WINDOW, &args![]).u32();
    if window != e.mem.u32(this.addr() + MAIN_WINDOW) {
        return false;
    }
    if !typed_call!(
        crate::interface::FAMILY,
        0x0070_2360,
        crate::interface::interface_cpp::interface_is_in_menu_mode(e)
    ) {
        return false;
    }
    let controls = typed_call!(
        crate::interface::FAMILY,
        0x007f_df30,
        crate::interface::fields::controls_get_instance(e)
    );
    if typed_call!(
        crate::interface::FAMILY,
        0x0071_1e00,
        crate::interface::unplaced_a_012::has_flag_bit3_at_4(e, Ptr::new(controls))
    ) == 0
    {
        return false;
    }
    if !(typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(0x41eu32))
    ) != 0)
    {
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        );
        let fraction_y = to_float(f64::from(y) / f64::from(height));
        let width = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        );
        let fraction_x = to_float(f64::from(x) / f64::from(width));
        typed_call!(
            crate::interface::FAMILY,
            0x0070_3080,
            crate::interface::interface_cpp::fn_00703080(
                e,
                crate::word_as(fraction_x),
                crate::word_as(fraction_y)
            )
        );
    } else {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6230,
            crate::interface::interface_cpp_p2::fn_00706230(
                e,
                crate::word_as(x),
                crate::word_as(y)
            )
        );
    }
    true
}

// Typed from 00871dc0
/// `Main::RenderMenuBackground`: needs the player object (`0x011dea3c`) to pass `008d6f30` and
/// to return a non-zero from its vtable slot `0x1d0`. Marks the `Main` object as rendering the
/// menu, re-creates the menu-background target (`00b6e110`), and when its width or height differs
/// from the renderer group's sets the root child's value to the (clamped) size ratios; draws the
/// frame through `008706b0`; while menu `0x40c` is visible and `004a4040` holds, accumulates the
/// rendered menu's scene (`00b6bee0`, `00b6c0d0`); and restores the state.
pub fn main_render_menu_background(e: &mut Engine, this: Ptr) {
    engine_core::draw_thread::finish_at(e, 0x0087_1dc0);
    with_profile_scope(e, 0xd, 0x1c19, |e| {
        let player = e.mem.u32(PLAYER_OBJECT);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        ) == 0
            || e.vcall(player, 0x1d0, &args![]).u32() == 0
        {
            return;
        }
        let saved_flag = e.global::<u8>(0x011a_d884);
        e.set_global(0x011a_d884, 1u8);
        e.mem.set_u8(this.addr() + MAIN_RENDERING_MENU, 1);
        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(0x004a_0370, &args![renderer]);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_44f0,
            crate::dispatch::tile::lock(e)
        );
        let system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_2f30,
            crate::shader::tasks::start_threads(e, crate::word_as(system))
        );

        if pointer_get(e, MENU_TARGET_POINTER) != 0 {
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let factory = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0ea0,
                crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_da10,
                crate::shader::texture_pool::give_back(
                    e,
                    crate::word_as(factory),
                    crate::word_as(target)
                )
            );
        }
        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        let factory = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        let new_target = engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_e110,
            crate::shader::texture_lists::by_kind(
                e,
                crate::word_as(factory),
                crate::word_as(renderer),
                6,
                0,
                0,
                0
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(MENU_TARGET_POINTER),
                crate::word_as(new_target)
            )
        );

        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        let group = e.vcall(renderer, 0xc8, &args![]).u32();
        let target = pointer_get(e, MENU_TARGET_POINTER);
        let target_width = typed_call!(FAMILY, 0x0087_2370, fn_00872370(e, Ptr::new(target), 0));
        let group_width = e.vcall(group, 0x8c, &args![0u32]).u32();
        let mut changed = group_width != target_width;
        if !changed {
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_height =
                typed_call!(FAMILY, 0x0087_23d0, fn_008723d0(e, Ptr::new(target), 0));
            let group_height = e.vcall(group, 0x90, &args![0u32]).u32();
            changed = group_height != target_height;
        }
        if changed {
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_width =
                typed_call!(FAMILY, 0x0087_2370, fn_00872370(e, Ptr::new(target), 0));
            let group_width = e.vcall(group, 0x8c, &args![0u32]).u32();
            let ratio = to_float(f64::from(group_width) / f64::from(target_width));
            let width_ratio = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(ratio), 1.0f32)
            );
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );
            let group = e.vcall(renderer, 0xc8, &args![]).u32();
            let target = pointer_get(e, MENU_TARGET_POINTER);
            let target_height =
                typed_call!(FAMILY, 0x0087_23d0, fn_008723d0(e, Ptr::new(target), 0));
            let group_height = e.vcall(group, 0x90, &args![0u32]).u32();
            let ratio = to_float(f64::from(group_height) / f64::from(target_height));
            let height_ratio = typed_call!(
                crate::draw_f::FAMILY,
                0x0040_ebd0,
                crate::draw_f::helpers::float_min(e, crate::word_as(ratio), 1.0f32)
            );
            set_ratio_color(e, width_ratio, height_ratio);
        } else if e.global::<u8>(0x011f_9426) != 0 {
            let child = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(child),
                    engine_core::Ptr::new(0x011a_d840)
                )
            );
        }

        let interface = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::interface_manager_singleton(e)
        );
        let image_space = typed_call!(
            crate::interface::FAMILY,
            0x0071_8ab0,
            crate::interface::framed::interface_manager_get_current_imagespace_mod(
                e,
                crate::word_as(interface)
            )
        );
        let modifier = e.call(0x005d_2860, &args![]).u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0052_9c90,
            crate::cell_refs::scene_effects::form_stop(e, crate::word_as(modifier))
        );
        if image_space != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_99a0,
                crate::cell_refs::scene_effects::form_trigger(
                    e,
                    crate::word_as(image_space),
                    crate::word_as(1.0f32),
                    crate::word_as(0u32)
                )
            ));
            typed_call!(
                crate::game_update::FAMILY,
                0x0086_fd90,
                crate::game_update::image_space::update_image_space(e, crate::word_as(this), 0u8)
            );
        }
        let mut in_pipboy = typed_call!(
            crate::interface::FAMILY,
            0x0070_5a00,
            crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
        );
        if is_menu_visible(e, 0x3f5) {
            in_pipboy = 0;
        }
        let target = pointer_get(e, MENU_TARGET_POINTER);
        e.call(0x0087_06b0, &args![this, target, 0u32, in_pipboy as u32]);

        if is_menu_visible(e, 0x40c)
            && typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_4040,
                crate::cell_refs::operations::interface_manager_read_global(e)
            )
        {
            // 004a0eb0 builds a 0xc8-byte object (its base 00a69400 fills 0x90 bytes, then
            // +0x90, +0xbc, +0xc0 and the pointer at +0xc4); the exe keeps it at EBP-0xec
            // (`EBP + 0xffffff14`) of 00871dc0.
            e.with_stack(0xc8, |e, guard| {
                let at = guard.addr();
                typed_call!(crate::cell_refs::FAMILY, 0x004a_0eb0, crate::cell_refs::lifecycle::culling_process_construct(e, crate::word_as(at), 0u32));
                let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
                let scene = typed_call!(crate::ai::FAMILY, 0x008b_6200, crate::ai::actor_limbs::part_path(e, crate::word_as(menu)));
                typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(at), crate::word_as(scene)));
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(at), crate::word_as(accumulator)));
                let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                typed_call!(crate::cell_refs::FAMILY, 0x004a_1020, crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(e, crate::word_as(accumulator), crate::word_as(indexed)));
                let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
                let cell = typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(menu)));
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(scene), crate::word_as(cell), crate::word_as(at)));
                let accumulator = pointer_get(e, this.addr() + MAIN_MENU_ACCUM);
                typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(scene), crate::word_as(accumulator)); words scene, accumulator; unused 0u32);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(at), engine_core::Ptr::new(0)));
                typed_call!(crate::scene::FAMILY, 0x004a_0f60, crate::scene::frame::culling_process_destruct(e, crate::word_as(at)));
            });
        }
        if image_space != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0052_9c90,
                crate::cell_refs::scene_effects::form_stop(e, crate::word_as(image_space))
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0086_fd90,
                crate::game_update::image_space::update_image_space(e, crate::word_as(this), 0u8)
            );
        }
        mt_both_threads(e, 0x17);
        let system = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_a970,
            crate::cell_refs::fields::teswater_return_constant_2(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_2fa0,
            crate::shader::tasks::wait_threads(e, crate::word_as(system))
        );
        e.set_global(0x011d_ea29, 1u8);
        e.with_stack(0x10, |e, color| {
            let at = color.addr();
            color_ctor(e, at, 0.0, 1.0, 1.0, 0.0);
            let child = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(e, crate::word_as(child), crate::word_as(at))
            );
        });
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4500,
            crate::dispatch::tile::unlock(e)
        );
        let renderer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4b0,
            crate::cell_refs::fields::model_loader_renderer(e)
        );
        e.call(0x004a_03c0, &args![renderer]);
        e.mem.set_u8(this.addr() + MAIN_RENDERING_MENU, 0);
        e.set_global(0x011a_d884, saved_flag);
    });
}

// Typed from 00872370
pub fn fn_00872370(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let object = pointer_get(e, this.addr() + 0x30 + 4 * index);
    if object != 0 {
        e.vcall(object, 0x94, &args![]).u32()
    } else {
        0
    }
}

// Typed from 008723d0
pub fn fn_008723d0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let object = pointer_get(e, this.addr() + 0x30 + 4 * index);
    if object != 0 {
        e.vcall(object, 0x98, &args![]).u32()
    } else {
        0
    }
}

// Typed from 00872430
/// Reads the text file named by two strings (`directory` then `name`, joined into a 260-byte
/// buffer, opened with the mode string at `0x01082cb8`) line by line, up to 512 bytes a line. A
/// line that does not start with `#` and is longer than one character loses a trailing newline
/// and is looked up (`00462f40`) in the object in the global `0x011c3f2c`; a hit is passed to
/// `00471d00` with 1. Returns 1 if any line hit.
pub fn fn_00872430(e: &mut Engine, _this: Ptr, directory: u32, name: u32) -> u8 {
    let mut found = 0u8;
    e.with_stack(0x104, |e, path| {
        let path = path.addr();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path),
                0x104u32,
                crate::word_as(directory)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(path),
                0x104u32,
                crate::word_as(name)
            )
        );
        let file = typed_call!(
            crate::crt::FAMILY,
            0x00ec_9a47,
            crate::crt::stdio::fopen(e, crate::word_as(path), engine_core::Ptr::new(0x0108_2cb8))
        )
        .addr();
        if file == 0 {
            return;
        }
        e.with_stack(0x200, |e, line| {
            let line = line.addr();
            while typed_call!(
                crate::crt::FAMILY,
                0x00ec_c104,
                crate::crt::stdio_b::fgets(
                    e,
                    crate::word_as(line),
                    crate::word_as(0x200u32),
                    crate::word_as(file)
                )
            )
            .addr()
                != 0
            {
                let length = typed_call!(
                    crate::forms::FAMILY,
                    0x0044_a670,
                    crate::forms::debug_string::text_length(e, crate::word_as(line))
                );
                if e.mem.i8(line) as i32 != 0x23 && length > 1 {
                    if e.mem.i8(line + length - 1) as i32 == 0xa {
                        e.mem.set_u8(line + length - 1, 0);
                    }
                    let list = e.mem.u32(0x011c_3f2c);
                    let entry = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_2f40, crate::forms::record_values::tes_data_handler_get_list_file(e, crate::word_as(list), crate::word_as(line)))).u32();
                    if entry != 0 {
                        typed_call!(crate::forms::FAMILY, 0x0047_1d00, crate::forms::components::tesfile_clear_flag_bit_4(e, crate::word_as(entry), true); words entry, 1u32);
                        found = 1;
                    }
                }
            }
        });
        e.call(0x00ec_9907, &args![file]);
    });
    found
}

/// The window resize of `00872570`: a rectangle `(0, 0, width, height)` (`0x0118947c`,
/// `0x01189480`) is grown for the window style and the window set to it.
fn resize_window_to_display(e: &mut Engine) {
    e.with_stack(0x10, |e, rect| {
        let rect = rect.addr();
        e.mem.set_i32(rect, 0);
        e.mem.set_i32(rect + 4, 0);
        let width = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        ))
        .u32();
        e.mem.set_u32(rect + 8, width);
        let height = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c200,
            crate::cell_refs::fields::renderer_read_render_height(e)
        ))
        .u32();
        e.mem.set_u32(rect + 12, height);
        let main_object = e.mem.u32(MAIN_OBJECT);
        let window = e.mem.u32(main_object + MAIN_WINDOW);
        let style = e
            .call(IMPORT_GET_WINDOW_LONG, &args![window, -0x10i32])
            .u32();
        e.call(
            IMPORT_ADJUST_WINDOW_RECT_EX,
            &args![rect, style, 0u32, 0u32],
        );
        let left = e.mem.i32(rect);
        let top = e.mem.i32(rect + 4);
        let right = e.mem.i32(rect + 8);
        let bottom = e.mem.i32(rect + 12);
        let main_object = e.mem.u32(MAIN_OBJECT);
        let window = e.mem.u32(main_object + MAIN_WINDOW);
        // As compiled: X = left, Y = bottom, cx = right - left, cy = top - bottom.
        e.call(
            IMPORT_SET_WINDOW_POS,
            &args![
                window,
                0u32,
                left,
                bottom,
                right.wrapping_sub(left),
                top.wrapping_sub(bottom),
                0u32
            ],
        );
    });
}

// Typed from 00872570
/// Frame housekeeping, cdecl; always returns 1. With `release` set: waits until `0086bdf0` is
/// true (sleeping `0040fca0(5)` between checks), stops the movie player and clears the cell
/// slots' out values, calls `Main::KillMenuBGTexture` (`00877430`), and resizes the window when
/// `00446e10`. Without it: `00bad4a0` when the byte `0x011f941e` is set, and the water system
/// calls when `005d2a40`.
pub fn fn_00872570(e: &mut Engine, release: u8) -> u8 {
    if release != 0 {
        while !(typed_call!(
            crate::main_unit::FAMILY,
            0x0086_bdf0,
            crate::main_unit::unit::fn_0086bdf0(e)
        ) != 0)
        {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_fca0,
                crate::dispatch::forward::forward_sleep_import(e, 5u32)
            );
        }
        let movie_player = e.mem.u32(0x0126_fac4);
        if engine_core::typed_call!(
            crate::draw::FAMILY,
            0x00ec_17c0,
            crate::draw::movie::sequence_active(e, crate::word_as(movie_player))
        ) {
            engine_core::typed_call!(
                crate::draw::FAMILY,
                0x00ec_29b0,
                crate::draw::movie::stop_sequence(e, crate::word_as(movie_player))
            );
            engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00ec_1800,
                crate::bs_core::xcontrols::wait_for_handle(e, crate::word_as(movie_player))
            );
        }
        let movie_player = e.mem.u32(0x0126_fac4);
        if typed_call!(FAMILY, 0x0087_2780, fn_00872780(e, Ptr::new(movie_player))) != 0 {
            engine_core::typed_call!(
                crate::draw::FAMILY,
                0x00ec_25e0,
                crate::draw::movie::stop(e, crate::word_as(movie_player))
            );
        }
        let accumulator = typed_call!(
            crate::render::FAMILY,
            0x00b4_f5c0,
            crate::render::passes::shader_accumulator(e)
        );
        if accumulator != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00b6_31d0,
                crate::dispatch::unplaced_b_g4_a::fn_00b631d0(e, Ptr::new(accumulator))
            );
        }
        let world = e.mem.u32(WORLD_OBJECT);
        let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
        let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, grid))
            .into_ret()
            .i32();
        for x in 0..size {
            for y in 0..size {
                let world = e.mem.u32(WORLD_OBJECT);
                let slot = typed_call!(
                    crate::game_update::FAMILY,
                    0x0045_7050,
                    crate::game_update::tes_helpers::grid_cell(
                        e,
                        crate::word_as(world),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                );
                let cell = e.mem.u32(slot);
                if cell != 0 {
                    let (first, second) = e.with_stack(8, |e, out| {
                        let at = out.addr();
                        typed_call!(crate::cell_refs::FAMILY, 0x0054_77f0, crate::cell_refs::components::tesobjectcell_query_extra_list_get_canopy_mask(e, crate::word_as(cell), crate::word_as(at), crate::word_as(at + 4)));
                        (e.mem.u32(at), e.mem.u32(at + 4))
                    });
                    if first != 0 && second != 0 && e.mem.u32(second + 4) != 0 {
                        e.mem.set_u32(second + 4, 0);
                    }
                }
            }
        }
        let main_object = e.mem.u32(MAIN_OBJECT);
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_7430,
            crate::main_unit::main_p2::main_kill_menu_bg_texture(e, crate::word_as(main_object))
        );
        if (typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6e10,
            crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
        ) != 0)
        {
            resize_window_to_display(e);
        }
    } else {
        if e.global::<u8>(0x011f_941e) != 0 {
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00ba_d4a0,
                crate::shader::hdr::clear_adapted_light(e)
            );
        }
        let world = e.mem.u32(WORLD_OBJECT);
        if typed_call!(
            crate::multibound::FAMILY,
            0x0070_ec90,
            crate::multibound::getters::word_at_64(e, crate::word_as(world))
        ) != 0
            && (typed_call!(
                crate::scripts::FAMILY,
                0x005d_2a40,
                crate::scripts::water::fn_005d2a40(e)
            ) != 0)
        {
            let world = e.mem.u32(WORLD_OBJECT);
            let water = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(world))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6620,
                crate::cell_refs::water::fn_004e6620(
                    e,
                    crate::word_as(water),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            let world = e.mem.u32(WORLD_OBJECT);
            let water = typed_call!(
                crate::multibound::FAMILY,
                0x0070_ec90,
                crate::multibound::getters::word_at_64(e, crate::word_as(world))
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_65d0,
                crate::cell_refs::components::tes_water_system_enable_water_system(
                    e,
                    crate::word_as(water)
                )
            );
        }
    }
    1
}

// Typed from 00872780
/// True when the object at `+0x0c` exists and `008727b0` holds for it.
pub fn fn_00872780(e: &mut Engine, this: Ptr) -> u8 {
    let inner = e.mem.u32(this.addr() + 0x0c);
    if inner != 0 {
        typed_call!(FAMILY, 0x0087_27b0, fn_008727b0(e, Ptr::new(inner)))
    } else {
        0
    }
}

// Typed from 008727b0
/// True when the word at `+0x20` is non-zero.
pub fn fn_008727b0(e: &mut Engine, this: Ptr) -> u8 {
    (e.mem.u32(this.addr() + 0x20) != 0) as u8
}

// Typed from 00872930
/// Stores the byte in the global `0x011c7a59` (cdecl).
pub fn fn_00872930(e: &mut Engine, value: u8) {
    e.set_global(0x011c_7a59, value);
}

// Typed from 00872940
pub fn fn_00872940(e: &mut Engine, this: Ptr, target: u32) {
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let global_91ac = typed_call!(
        crate::game_update::FAMILY,
        0x004e_3270,
        crate::game_update::image_space::image_space_manager(e)
    );
    let byte_flag = typed_call!(crate::cell_refs::FAMILY, 0x004d_c310, crate::cell_refs::methods::renderer_read_global_multisample_type(e); registers ).u8();
    typed_call!(
        crate::setup::FAMILY,
        0x0087_2ad0,
        crate::setup::world::frame_begin(e, crate::word_as(this))
    );
    let frame = e
        .call(0x0087_2f50, &args![this, renderer, target, 0u8, byte_flag])
        .u32();
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_4b90,
        crate::main_unit::main_p2::fn_00874b90(
            e,
            crate::word_as(this),
            crate::word_as(global_91ac),
            crate::word_as(renderer),
            crate::word_as(byte_flag),
            crate::word_as(target)
        )
    );
    if is_menu_visible(e, 0x41e) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9ae0,
            crate::interface::interface_cpp_p2::fn_00709ae0(e)
        );
    }
    if is_menu_visible(e, 0x3f6) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9af0,
            crate::interface::interface_cpp_p2::fn_00709af0(e)
        );
    }
    if is_menu_visible(e, 0x438) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9b00,
            crate::interface::interface_cpp_p2::fn_00709b00(e)
        );
    }
    if is_menu_visible(e, 0x439) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9b10,
            crate::interface::interface_cpp_p2::fn_00709b10(e)
        );
    }
    if is_menu_visible(e, 0x43a) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9b20,
            crate::interface::interface_cpp_p2::fn_00709b20(e)
        );
    }
    if is_menu_visible(e, 0x43b) {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_9b30,
            crate::interface::interface_cpp_p2::fn_00709b30(e)
        );
    }
    if is_menu_visible(e, 0x432) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_48d0,
            crate::interface::lovetestermenu::fn_007948d0(e)
        );
    }

    if typed_call!(FAMILY, 0x0087_09f0, fn_008709f0(e)) != 0 {
        typed_call!(
            crate::main_unit::FAMILY,
            0x0087_5fd0,
            crate::main_unit::main_p2::fn_00875fd0(
                e,
                crate::word_as(this),
                crate::word_as(byte_flag),
                crate::word_as(frame),
                crate::word_as(renderer),
                crate::word_as(target)
            )
        );
    } else if target != 0 {
        typed_call!(
            crate::setup::FAMILY,
            0x0087_6830,
            crate::setup::overlay::interface_target(
                e,
                crate::word_as(this),
                crate::word_as(byte_flag),
                crate::word_as(target)
            )
        );
    }
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_6850,
        crate::main_unit::main_p2::fn_00876850(
            e,
            crate::word_as(this),
            crate::word_as(frame),
            crate::word_as(global_91ac),
            crate::word_as(renderer),
            0u32
        )
    );
    if is_menu_visible(e, 0x424) {
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x007c_9ca0,
            crate::interface::character_menus::render_book_scene(e)
        );
    }
}

// Typed from 00872e00
pub fn fn_00872e00(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_8b10,
        crate::scripts::lifecycle::tesscriptfunctions_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0108_2cc0);
    typed_call!(
        FAMILY,
        0x0087_2ea0,
        fn_00872ea0(e, Ptr::new(this.addr() + 0x08), 0)
    );
    for offset in [0x98, 0x9c, 0xa0] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(this.addr() + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    this
}

// Typed from 00872ea0
pub fn fn_00872ea0(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9400,
        crate::culling::process::process_new(e, crate::word_as(this), crate::word_as(size))
    );
    e.mem.set_u32(this.addr(), 0x0108_2ccc);
    this
}

// Typed from 00872ed0
/// `NiCullingProcess::AppendVirtual`: the body is a single `DebugBreak()`; the one stack
/// argument is not read.
pub fn ni_culling_process_append_virtual(e: &mut Engine, _this: Ptr, _unused_0: u32) {
    e.call(IMPORT_DEBUG_BREAK, &args![]);
}

// Typed from 00872ef0
/// `BSFadeNodeCuller::GetRTTI`: the address `0x01201f7c`.
pub fn bs_fade_node_culler_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_1f7c
}

// Typed from 00872f00
/// `BSFadeNodeCuller::_scalar_deleting_destructor_`: runs the destructor body (`00872f30`) and,
/// with bit 0 of `flags` set, frees the object (`00401030`, cdecl). Returns `this`.
pub fn bs_fade_node_culler_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0087_2f30, fn_00872f30(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00872f30
pub fn fn_00872f30(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a6_93e0,
        crate::scene::frame::culling_process_base(e, crate::word_as(this))
    );
}

// Typed from 008731a0
/// Cdecl float helper: the smaller of `value` and `limit` (`limit` when they are equal or
/// unordered), returned as a double in `ST0`.
pub fn fn_008731a0(_e: &mut Engine, value: f64, limit: f32) -> f64 {
    if f64::from(limit) > value {
        value
    } else {
        f64::from(limit)
    }
}

// Typed from 008731d0
/// If the `NiPointer` at `+0x20` holds an object, passes it to `006e5cc0` on the member at
/// `+0x08`.
pub fn fn_008731d0(e: &mut Engine, this: Ptr) {
    if pointer_get(e, this.addr() + 0x20) != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(
                e,
                crate::word_as(this.addr() + 0x08),
                crate::word_as(this.addr() + 0x20)
            )
        );
    }
}

// Typed from 00874b90
pub fn fn_00874b90(e: &mut Engine, _this: Ptr, first: u32, second: u32, skip_mask: u8, mask: u32) {
    if pointer_get(e, MENU_TARGET_POINTER) != 0 {
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_8380,
            crate::shader::state::set_color_write(e, 7u32, 1u32)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00b9_7fa0,
            crate::shader::state::set_alpha_blend_enable(e, 0u8, 1u32)
        );
        let mask = if skip_mask != 0 { 0 } else { mask };
        let target = pointer_get(e, MENU_TARGET_POINTER);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b9_7550,
            crate::shader::image_manager::render_indexed(
                e,
                crate::word_as(first),
                0x22,
                crate::word_as(second),
                crate::word_as(target),
                crate::word_as(mask),
                0,
                1
            )
        );
        typed_call!(
            crate::draw::FAMILY,
            0x0071_4ae0,
            crate::draw::group_c::release_alpha_blend(e, 1u32)
        );
        typed_call!(
            crate::draw::FAMILY,
            0x004e_ced0,
            crate::draw::group_c::release_color_write(e, 1u32)
        );
    }
}

// Typed from 008750e0
/// Stores three words (a position) at `+0x1e4`, `+0x1e8`, `+0x1ec`.
pub fn fn_008750e0(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    e.mem.set_u32(this.addr() + 0x1e4, first);
    e.mem.set_u32(this.addr() + 0x1e8, second);
    e.mem.set_u32(this.addr() + 0x1ec, third);
}

// Typed from 00875bd0
/// The object held by the `NiPointer` at `this + 0xf4 + index * 4`.
pub fn fn_00875bd0(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    pointer_get(e, this.addr() + 0xf4 + index * 4)
}

// Typed from 00876810
/// `00456630(this, 0x800)`: a flag query on the node with the mask `0x800`.
pub fn fn_00876810(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, this, 0x800u32)
    )
    .into_ret()
    .u8()
}

// Typed from 00876850
/// The wind-down of the frame: gives `object` (if set) to `00642890`, finishes the root's child
/// (`00ba9420`), returns `render_target` (if set) to the object `004a0ea0` returns
/// (`00b6da10`), resets the accumulators (`+0x88` with `00b65660`, `+0x94` with `00b630c0`) and
/// the shader state (`00b540b0`, `00b4f510`), returns the rendered texture borrowed from `water`
/// (`004ebbc0` with 4, `00876a00`), calls the stdcall slots `0x1a0` and `0x190` of the object
/// `004dc020` returns for the one of `004a0e90` and, when the `NiPointer` global `0x011fa008`
/// holds a value, builds a `0x30`-byte object with it and drops the pointer. The third stack
/// word is not read.
pub fn fn_00876850(
    e: &mut Engine,
    this: Ptr,
    render_target: u32,
    water: u32,
    _unused_2: u32,
    object: u32,
) {
    engine_core::draw_thread::finish_at(e, 0x0087_6850);
    let this_addr = this.addr();
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root))
    );
    if object != 0 {
        typed_call!(
            crate::sky::FAMILY,
            0x0064_2890,
            crate::sky::unplaced_a_009::disable_occlusion_tests(e, crate::word_as(object))
        );
    }
    let child = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(root))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00ba_9420,
        crate::shader::base_property::capture_transforms(e, crate::word_as(child))
    );
    if render_target != 0 {
        let factory = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(factory),
                crate::word_as(render_target)
            )
        );
    }
    let accumulator = pointer_get(e, this_addr + MAIN_WORLD_ACCUM);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_5660,
        crate::shader::accumulator_passes::clear_caches(e, crate::word_as(accumulator))
    );
    let accumulator = pointer_get(e, this_addr + 0x94);
    typed_call!(
        crate::shader::FAMILY,
        0x00b6_30c0,
        crate::shader::tasks::clear_passes(e, crate::word_as(accumulator))
    );
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b5_40b0,
        crate::shader::manager::return_depth_texture(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b4_f510,
        crate::dispatch::methods::initialize_globals_4(e)
    );
    let borrowed = typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_bbc0,
        crate::cell_refs::components::teswater_get_offset(e, crate::word_as(water), 4u32)
    );
    typed_call!(
        crate::setup::FAMILY,
        0x0087_6a00,
        crate::setup::overlay::return_texture(e, crate::word_as(borrowed))
    );
    if e.global::<u8>(0x011f_9440) != 0 {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00ba_d4a0,
            crate::shader::hdr::clear_adapted_light(e)
        );
    }
    let decal = typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0e90,
        crate::cell_refs::methods::bgsdecalmanager_read_global_query_texture_format(e)
    );
    let device = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c020,
        crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(decal))
    )
    .addr();
    e.vcall(device, 0x1a0, &args![0u32]);
    e.vcall(device, 0x190, &args![0u32, 0u32, 0u32, 0u32]);
    if typed_call!(
        crate::magic::FAMILY,
        0x0068_3a60,
        crate::magic::fields::bstempeffectgeometrydecal_read_global_u32(e)
    ) != 0
    {
        typed_call!(
            crate::interface::FAMILY,
            0x0071_4900,
            crate::interface::operations::interfacemanager_read_global(e)
        );
    }
    if pointer_get(e, 0x011f_a008) != 0 {
        let memory = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x30u32)
        )
        .addr();
        if memory != 0 {
            let held = pointer_get(e, 0x011f_a008);
            let first_value = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this_addr));
            let second_value =
                typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this_addr));
            typed_call!(
                crate::forms::FAMILY,
                0x004d_61b0,
                crate::forms::components::construct(
                    e,
                    crate::word_as(memory),
                    crate::word_as(second_value),
                    crate::word_as(first_value),
                    crate::word_as(held),
                    0x0108_2d28u32,
                    0x8000_0000u32,
                    0x8000_0000u32,
                    0x320u32,
                    0x258u32
                )
            );
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                engine_core::Ptr::new(0x011f_a008),
                engine_core::Ptr::new(0)
            )
        );
    }
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_88e0,
        crate::shader::batch::end_pass(e)
    );
}

// Typed from 00876a70
/// Cdecl. Reads the "Installed Path" value (name at `0x01082d38`) of the game's machine
/// registry key (`0x01082d48`): `RegOpenKeyExA` (import slot `0x00fdf00c`, key
/// `0x80000002`, access 1), `RegQueryValueExA` (`0x00fdf008`, into `buffer` with `size` as
/// the in/out size) and `RegCloseKey` (`0x00fdf004`). The key handle is closed even when the
/// open failed.
pub fn fn_00876a70(e: &mut Engine, buffer: u32, size: u32) {
    e.with_stack(0x10, |e, cells| {
        let cells = cells.addr();
        let handle = cells;
        let size_cell = cells + 4;
        e.mem.set_u32(size_cell, size);
        let status = e
            .call(
                0x00fd_f00c,
                &args![0x8000_0002u32, 0x0108_2d48u32, 0u32, 1u32, handle],
            )
            .u32();
        if status == 0 {
            let key = e.mem.u32(handle);
            e.call(
                0x00fd_f008,
                &args![key, 0x0108_2d38u32, 0u32, 0u32, buffer, size_cell],
            );
        }
        let key = e.mem.u32(handle);
        e.call(0x00fd_f004, &args![key]);
    });
}

// Typed from 00876d20
/// `Main_InitArchive`: initialises the archive manager from the game settings: `00af43a0` (a
/// byte setting, two strings, `0x200000`), `00af4460` (a byte setting), `00af4470` (three integer
/// settings), `00af4490` (a byte setting and a string), then
/// `ArchiveManager::OpenMasterArchives` (`00af4550`).
pub fn main_init_archive(e: &mut Engine) {
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_eb94u32)
    );
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011c_4030u32)
    );
    let flag = setting_byte(e, 0x011d_ee3c);
    typed_call!(
        crate::archives::FAMILY,
        0x00af_43a0,
        crate::archives::settings::set_archive_settings(
            e,
            crate::word_as(flag),
            crate::word_as(second),
            crate::word_as(first),
            0x20_0000u32
        )
    );
    let flag = setting_byte(e, 0x011d_ebdc);
    typed_call!(
        crate::archives::FAMILY,
        0x00af_4460,
        crate::archives::settings::set_collision_checks(e, crate::word_as(flag))
    );
    let a = setting_dword(e, 0x011d_ec40) as u32;
    let b = setting_dword(e, 0x011d_eaa0) as u32;
    let c = setting_dword(e, 0x011d_eb24) as u32;
    typed_call!(
        crate::archives::FAMILY,
        0x00af_4470,
        crate::archives::settings::set_three_words(
            e,
            crate::word_as(c),
            crate::word_as(b),
            crate::word_as(a)
        )
    );
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, 0x011d_ec68u32)
    );
    let flag = setting_byte(e, 0x011d_ec4c);
    typed_call!(
        crate::archives::FAMILY,
        0x00af_4490,
        crate::archives::settings::set_invalidation(e, crate::word_as(flag), crate::word_as(text))
    );
    typed_call!(
        crate::archives::FAMILY,
        0x00af_4550,
        crate::archives::opening::open_master_archives(e)
    );
}

/// The data handler global `0x011c3f2c`.
fn data_handler(e: &Engine) -> u32 {
    e.global(0x011c_3f2c)
}

/// The string `00403df0` returns for the setting at `setting`.
fn pooled_text(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(setting))
    )
}

/// Whether the string at `text` is not empty (its first byte, signed).
fn text_not_empty(e: &Engine, text: u32) -> bool {
    e.mem.i8(text) != 0
}

/// Stores the position `(x << 12) + d, (y << 12) + d, 0` (with `d` the double at `0x01016968`)
/// as floats at `position`.
fn place_at_cell_coordinates(e: &mut Engine, position: u32, x: i32, y: i32) {
    let bias: f64 = e.global(0x0101_6968);
    e.mem
        .set_f32(position, (x87_step(f64::from(x << 12)) + bias).single());
    e.mem
        .set_f32(position + 4, (x87_step(f64::from(y << 12)) + bias).single());
    e.mem.set_f32(position + 8, 0.0);
}

/// The log message of `main_init_start_cell` when no start cell was found.
fn report_missing_start_cell(e: &mut Engine) {
    let cell_text = pooled_text(e, 0x011d_ed5c);
    if cell_text != 0 && {
        let text = pooled_text(e, 0x011d_ed5c);
        text_not_empty(e, text)
    } {
        let text = pooled_text(e, 0x011d_ed5c);
        e.call(0x005b_5e40, &args![0x0108_2e94u32, text]);
        return;
    }
    let space_text = pooled_text(e, 0x011d_ee8c);
    let usable = space_text != 0
        && pooled_text(e, 0x011d_ebc4) != 0
        && {
            let text = pooled_text(e, 0x011d_ee8c);
            text_not_empty(e, text)
        }
        && {
            let text = pooled_text(e, 0x011d_ebc4);
            text_not_empty(e, text)
        };
    if !usable {
        e.call(0x005b_5e40, &args![0x0108_2dccu32]);
        return;
    }
    let name_text = pooled_text(e, 0x011d_eb48);
    if name_text != 0 && {
        let text = pooled_text(e, 0x011d_eb48);
        text_not_empty(e, text)
    } {
        let name = pooled_text(e, 0x011d_eb48);
        let coords = pooled_text(e, 0x011d_ebc4);
        let space = pooled_text(e, 0x011d_ee8c);
        e.call(0x005b_5e40, &args![0x0108_2e50u32, space, coords, name]);
    } else {
        let coords = pooled_text(e, 0x011d_ebc4);
        let space = pooled_text(e, 0x011d_ee8c);
        e.call(0x005b_5e40, &args![0x0108_2e00u32, space, coords]);
    }
}

// Typed from 00876dd0
/// `Main_InitStartCell`: finds the cell the game starts in and puts the player there. Cdecl:
/// `cell_name` (an editor id string or 0) and `position` (three floats it fills in).
pub fn main_init_start_cell(e: &mut Engine, cell_name: u32, position: u32) {
    let mut cell = 0u32;
    let mut message_wanted = true;
    let mut run = true;
    let named = cell_name != 0
        && typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(cell_name))
        ) != 0;
    let by_setting = named || {
        let text = pooled_text(e, 0x011d_ed5c);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        ) != 0
    };
    if by_setting {
        let named_again = cell_name != 0
            && typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(cell_name))
            ) != 0;
        if named_again {
            let handler = data_handler(e);
            cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1ae0,
                crate::forms::record_values::tes_data_handler_get_cell_by_editor_id(
                    e,
                    crate::word_as(handler),
                    crate::word_as(cell_name)
                )
            ))
            .u32();
        } else {
            let text = pooled_text(e, 0x011d_ed5c);
            let parsed = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
            let handler = data_handler(e);
            cell = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0046_1ae0,
                crate::forms::record_values::tes_data_handler_get_cell_by_editor_id(
                    e,
                    crate::word_as(handler),
                    crate::word_as(parsed)
                )
            ))
            .u32();
        }
        if cell == 0 {
            e.with_stack(0x10, |e, outputs| {
                let out_x = outputs.addr();
                let out_y = outputs.addr() + 4;
                e.mem.set_u32(out_x, 0);
                e.mem.set_u32(out_y, 0);
                let text = pooled_text(e, 0x011d_ed5c);
                let parsed = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
                let handler = data_handler(e);
                let space = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0046_1cf0, crate::forms::plugin_loading::get_ext_cell_data_from_file_by_editor_id(e, crate::word_as(handler), crate::word_as(parsed), crate::word_as(out_x), crate::word_as(out_y)))).u32();
                if space != 0 {
                    let world = e.mem.u32(WORLD_OBJECT);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_8200,
                        crate::cell_refs::tes_p2::tes_set_world_space(
                            e,
                            crate::word_as(world),
                            crate::word_as(space)
                        )
                    );
                    let x = e.mem.i32(out_x);
                    let y = e.mem.i32(out_y);
                    place_at_cell_coordinates(e, position, x, y);
                    let world = e.mem.u32(WORLD_OBJECT);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_4450,
                        crate::cell_refs::tes::fn_00454450(
                            e,
                            crate::word_as(world),
                            crate::word_as(position)
                        )
                    );
                    let handler = data_handler(e);
                    let x = e.mem.u32(out_x);
                    let y = e.mem.u32(out_y);
                    cell = e
                        .call(0x0046_1c20, &args![handler, x, y, space, 0u32])
                        .u32();
                    run = false;
                }
            });
        }
    } else {
        let space_text = pooled_text(e, 0x011d_ee8c);
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(space_text))
        ) != 0
            && {
                let coords_text = pooled_text(e, 0x011d_ebc4);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6130,
                    crate::crt::string::strlen(e, crate::word_as(coords_text))
                ) != 0
            }
        {
            let text = pooled_text(e, 0x011d_ee8c);
            let parsed = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
            let x = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_a6d3,
                crate::crt::str2::atol(e, crate::word_as(parsed))
            ))
            .u32();
            let text = pooled_text(e, 0x011d_ebc4);
            let parsed = typed_call!(crate::forms::FAMILY, 0x0046_4f30, crate::forms::fields::tesdatahandler_return_self(e, crate::word_as(text)); words text; unused 0u32);
            let y = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::crt::FAMILY,
                0x00ec_a6d3,
                crate::crt::str2::atol(e, crate::word_as(parsed))
            ))
            .u32();
            let handler = data_handler(e);
            let list = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(handler))
            )
            .addr();
            let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
            let mut world_space = e.mem.u32(link);
            let handler = data_handler(e);
            let mut current = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(handler))
            )
            .addr();
            while current != 0 {
                if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, current))
                    .into_ret()
                    .u8()
                    != 0
                {
                    break;
                }
                let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                let candidate = e.mem.u32(link);
                let wanted = pooled_text(e, 0x011d_eb48);
                let name = e.vcall(candidate, 0x130, &args![]).u32();
                if e.call(0x0040_4dc0, &args![name, wanted]).u32() == 0 {
                    world_space = candidate;
                    break;
                }
                current = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current));
            }
            if world_space != 0 {
                cell = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0058_5b30,
                    crate::cell_refs::reference_queries::tes_world_space_load_cell(
                        e,
                        crate::word_as(world_space),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                )
                .addr();
                if cell == 0 {
                    let handler = data_handler(e);
                    cell = e
                        .call(0x0046_1c20, &args![handler, x, y, world_space, 1u32])
                        .u32();
                }
            }
        } else {
            message_wanted = false;
            run = false;
        }
    }
    if !run {
        return;
    }
    if cell != 0 {
        if u8::from(typed_call!(
            crate::game_update::FAMILY,
            0x0042_5fd0,
            crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
        )) != 0
        {
            let world = e.mem.u32(WORLD_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_3dc0,
                crate::cell_refs::tes::fn_00453dc0(
                    e,
                    crate::word_as(world),
                    crate::word_as(cell),
                    crate::word_as(position)
                )
            );
        } else {
            let space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_ddd0,
                crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
            );
            let world = e.mem.u32(WORLD_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8200,
                crate::cell_refs::tes_p2::tes_set_world_space(
                    e,
                    crate::word_as(world),
                    crate::word_as(space)
                )
            );
            let x = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            );
            let y = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            );
            place_at_cell_coordinates(e, position, x, y);
            let world = e.mem.u32(WORLD_OBJECT);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_4450,
                crate::cell_refs::tes::fn_00454450(
                    e,
                    crate::word_as(world),
                    crate::word_as(position)
                )
            );
        }
        run = false;
    } else if message_wanted {
        report_missing_start_cell(e);
    }
    let handler = data_handler(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_50a0,
        crate::forms::record_values::tes_data_handler_set_master_file_large_buffer(
            e,
            crate::word_as(handler),
            crate::word_as(u32::MAX)
        )
    );
    if run {
        let world = e.mem.u32(WORLD_OBJECT);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_15a0,
            crate::cell_refs::tes_rest::fn_004515a0(
                e,
                crate::word_as(world),
                crate::word_as(position),
                crate::word_as(1u32)
            )
        );
        let world = e.mem.u32(WORLD_OBJECT);
        let grid = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, world));
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_a7d0,
            crate::game_update::grid_cell_array::fn_004ba7d0(e, crate::word_as(grid))
        );
    }
}

// Typed from 00877260
/// Cdecl, taking a position by value (three words). Moves the player to the position.
pub fn fn_00877260(e: &mut Engine, x: u32, y: u32, z: u32) {
    e.with_stack(0x80, |e, frame| {
        let frame = frame.addr();
        let position = frame;
        let rotation = frame + 0x10;
        let orientation = frame + 0x20;
        let point = frame + 0x30;
        let guard = frame + 0x40;
        e.mem.set_u32(position, x);
        e.mem.set_u32(position + 4, y);
        e.mem.set_u32(position + 8, z);
        for k in 0..3 {
            let word = e.global::<u32>(ZERO_VECTOR + 4 * k);
            e.mem.set_u32(rotation + 4 * k, word);
        }
        let world = e.mem.u32(WORLD_OBJECT);
        let mut cell = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(world))
        );
        if cell == 0 {
            let first = setting_dword(e, 0x011c_63cc) as u32 >> 1;
            let second = setting_dword(e, 0x011c_63cc) as u32 >> 1;
            let world = e.mem.u32(WORLD_OBJECT);
            let slot = typed_call!(
                crate::game_update::FAMILY,
                0x0045_7050,
                crate::game_update::tes_helpers::grid_cell(
                    e,
                    crate::word_as(world),
                    crate::word_as(second),
                    crate::word_as(first)
                )
            );
            cell = e.mem.u32(slot);
        }
        if cell != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_cfd0,
                crate::cell_refs::scene_effects::tes_object_cell_get_coc_placement_info(
                    e,
                    crate::word_as(cell),
                    crate::word_as(position),
                    crate::word_as(rotation)
                )
            );
        }
        let player_value = player(e);
        let height = e.mem.f32(rotation + 8);
        e.vcall(player_value, 0x2c4, &args![height]);
        let player_value = player(e);
        e.vcall(player_value, 0x2a8, &args![position]);
        if cell != 0 {
            let player_value = player(e);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_8230,
                crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                    e,
                    crate::word_as(cell),
                    crate::word_as(player_value),
                    crate::word_as(0u32)
                )
            );
            let loader: u32 = e.global(0x0120_2d98);
            engine_core::typed_call!(
                crate::io_tasks::FAMILY,
                0x0045_6520,
                crate::io_tasks::io_manager_load_queued_priority(e, crate::word_as(loader))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4eb0,
                crate::scene::helpers::scope_enter(
                    e,
                    crate::word_as(guard),
                    0x34u32,
                    1u8,
                    crate::word_as(SOURCE_FILE_NAME),
                    0x2612u32
                )
            );
            let node = player_node(e, 0);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(node))
            );
            let node = player_node(e, 0);
            let indexed = typed_call!(
                crate::multibound::FAMILY,
                0x0045_0b80,
                crate::multibound::getters::shadow_scene_node(e, 0u32)
            );
            typed_call!(
                crate::setup::FAMILY,
                0x00b5_cbd0,
                crate::setup::lists::shadow_light_of(
                    e,
                    crate::word_as(indexed),
                    crate::word_as(node)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(guard))
            );
        }
        let player_value = player(e);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_5730,
            crate::cell_refs::script::init_script(e, crate::word_as(player_value))
        );
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let child = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(root))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(child),
                crate::word_as(position)
            )
        );
        let player_value = player(e);
        let current = typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fa00,
            crate::refr_3d::collision::tes_object_refr_get_orientation(
                e,
                crate::word_as(player_value),
                crate::word_as(orientation)
            )
        )
        .addr();
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let child = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(root))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(child),
                crate::word_as(current)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(point),
                crate::word_as(0u32),
                0u8,
                0u8
            )
        );
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let child = typed_call!(
            crate::game_update::FAMILY,
            0x0055_8310,
            crate::game_update::readers::first_child(e, crate::word_as(root))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(child), crate::word_as(point))
        );
    });
}

fn player(e: &Engine) -> u32 {
    e.mem.u32(PLAYER_OBJECT)
}

/// `00950bb0(player, n)`.
fn player_node(e: &mut Engine, n: u32) -> u32 {
    let player = player(e);
    typed_call!(
        crate::ai::FAMILY,
        0x0095_0bb0,
        crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(n))
    )
}

// Typed from 00877430
/// `Main::KillMenuBGTexture`. If the `NiPointer` global `0x011ded3c` (the menu-background render
/// target) holds a texture, returns it to the texture manager (`00b6da10` on the object of
/// `004a0ea0`), clears the pointer (`0066b0d0`) and calls `007123f0` (a float, 0) and `007123a0`
/// (a word, 0) on the object `004e3270` returns. Always clears the byte at `0x011dea29`.
pub fn main_kill_menu_bg_texture(e: &mut Engine, _this: Ptr) {
    let texture = pointer_get(e, MENU_TARGET_POINTER);
    if texture != 0 {
        let manager = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(texture)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(MENU_TARGET_POINTER),
                engine_core::Ptr::new(0)
            )
        );
        let object = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_23f0,
            crate::interface::unplaced_a_012::entry15_set_float(e, Ptr::new(object), 0.0f32)
        );
        let object = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0071_23a0,
            crate::interface::unplaced_a_012::entry15_set_flag(e, Ptr::new(object), 0u8);
            words object, 0u32
        );
    }
    e.mem.set_u8(0x011d_ea29, 0);
}

// Typed from 008776e0
/// Clears the bytes at `+2` and `+5` of the `Main` object.
pub fn fn_008776e0(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 2, 0);
    e.mem.set_u8(this.addr() + 5, 0);
}

// Typed from 00877700
/// Fades out and releases the sound handle at `this + 0x77c` over 1000 milliseconds
/// (`BSSoundHandle::FadeOutAndRelease`, `00ad8da0`).
pub fn fn_00877700(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8da0,
        crate::bs_audio::handle::fade_out_and_release(
            e,
            crate::word_as(this.addr() + 0x77c),
            crate::word_as(0x3e8u32)
        )
    );
}

// ---------------------------------------------------------------------------------------------
// Draw helpers.
// ---------------------------------------------------------------------------------------------

/// Reads a node's flag byte (`00456610`).
fn node_flag(e: &mut Engine, node: u32) -> u8 {
    u8::from(typed_call!(
        crate::forms::FAMILY,
        0x0045_6610,
        crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
    ))
}

/// `007fa950` on the rendered menu `00707ad0` returns.
fn rendered_menu_screen(e: &mut Engine) -> u32 {
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    typed_call!(
        crate::ai_queries::FAMILY,
        0x007f_a950,
        crate::ai_queries::queries::held_package(e, crate::word_as(menu))
    )
}

/// Whether the renderer test of the draw routines holds: the global `0x011f9426` is set and the
/// renderer's vtable slot `0xcc` answers 0 or the same as its slot `0xc8`.
fn renderer_color_applies(e: &mut Engine) -> bool {
    if e.global::<u8>(0x011f_9426) == 0 {
        return false;
    }
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    if e.vcall(renderer, 0xcc, &args![]).u32() == 0 {
        return true;
    }
    let first = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let second = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let wanted = e.vcall(second, 0xc8, &args![]).u32();
    e.vcall(first, 0xcc, &args![]).u32() == wanted
}

/// The field of view the draw routines pass to `SetCameraFOV`.
fn camera_fov(e: &mut Engine) -> f32 {
    let player = player(e);
    typed_call!(
        crate::setup::FAMILY,
        0x0087_4900,
        crate::setup::overlay::fov(e, crate::word_as(player))
    )
}

/// `SetCameraFOV(root, fov, 0, 0, 0)` then `00b54000(fov)`.
fn set_camera_fov(e: &mut Engine, root: u32) {
    let fov = camera_fov(e);
    typed_call!(
        crate::culling::FAMILY,
        0x00c5_2020,
        crate::culling::scene_graph::set_camera_fov(
            e,
            crate::word_as(root),
            crate::word_as(fov),
            false,
            engine_core::Ptr::new(0),
            false
        )
    );
    let fov = camera_fov(e);
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_4000,
        crate::shader::tasks::fov_ratio(e, crate::word_as(fov))
    );
}

/// The family's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0087_05c0, fn_008705c0() -> u8),
        entry!(0x0087_05d0, fn_008705d0(Ptr)),
        entry!(0x0087_0610, fn_00870610(Ptr)),
        entry!(0x0087_0680, fn_00870680(Ptr)),
        entry!(0x0087_06b0, fn_008706b0(Ptr, u32, u8, u8)),
        entry!(0x0087_0770, fn_00870770(Ptr) -> u8),
        entry!(0x0087_0790, fn_00870790(Ptr, u32, u32, u32)),
        entry!(0x0087_07c0, fn_008707c0(Ptr, u32, u8)),
        entry!(0x0087_09f0, fn_008709f0() -> u8),
        entry!(0x0087_0a00, fn_00870a00(Ptr, u32, u8)),
        entry!(0x0087_1a10, fn_00871a10() -> u8),
        entry!(0x0087_1a30, fn_00871a30(Ptr) -> Ptr),
        entry!(0x0087_1a50, main_update_offscreen_interface(Ptr)),
        entry!(0x0087_1c90, main_set_active(Ptr, u8)),
        entry!(0x0087_1d10, fn_00871d10(Ptr, i32, i32) -> bool),
        entry!(0x0087_1dc0, main_render_menu_background(Ptr)),
        entry!(0x0087_2370, fn_00872370(Ptr, u32) -> u32),
        entry!(0x0087_23d0, fn_008723d0(Ptr, u32) -> u32),
        entry!(0x0087_2430, fn_00872430(Ptr, u32, u32) -> u8),
        entry!(0x0087_2570, fn_00872570(u8) -> u8),
        entry!(0x0087_2780, fn_00872780(Ptr) -> u8),
        entry!(0x0087_27b0, fn_008727b0(Ptr) -> u8),
        entry!(0x0087_2930, fn_00872930(u8)),
        entry!(0x0087_2940, fn_00872940(Ptr, u32)),
        entry!(0x0087_2e00, fn_00872e00(Ptr) -> Ptr),
        entry!(0x0087_2ea0, fn_00872ea0(Ptr, u32) -> Ptr),
        entry!(0x0087_2ed0, ni_culling_process_append_virtual(Ptr, u32)),
        entry!(0x0087_2ef0, bs_fade_node_culler_get_rtti(Ptr) -> u32),
        entry!(
            0x0087_2f00,
            bs_fade_node_culler_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0087_2f30, fn_00872f30(Ptr)),
        entry!(0x0087_31a0, fn_008731a0(f64, f32) -> f64),
        entry!(0x0087_31d0, fn_008731d0(Ptr)),
        entry!(0x0087_4b90, fn_00874b90(Ptr, u32, u32, u8, u32)),
        entry!(0x0087_50e0, fn_008750e0(Ptr, u32, u32, u32)),
        entry!(0x0087_5bd0, fn_00875bd0(Ptr, u32) -> u32),
        entry!(0x0087_6810, fn_00876810(Ptr) -> u8),
        entry!(0x0087_6850, fn_00876850(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_6a70, fn_00876a70(u32, u32)),
        entry!(0x0087_6ad0, fn_00876ad0(u32)),
        entry!(0x0087_6d20, main_init_archive()),
        entry!(0x0087_6dd0, main_init_start_cell(u32, u32)),
        entry!(0x0087_7260, fn_00877260(u32, u32, u32)),
        entry!(0x0087_7430, main_kill_menu_bg_texture(Ptr)),
        entry!(0x0087_76e0, fn_008776e0(Ptr)),
        entry!(0x0087_7700, fn_00877700(Ptr)),
        entry!(0x0087_4c10, main_draw_world_mt_setup_1st_person(Ptr)),
        entry!(0x0087_5110, fn_00875110(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_5bf0, fn_00875bf0(Ptr)),
        entry!(0x0087_5fd0, fn_00875fd0(Ptr, u32, u32, u32, u32)),
        entry!(0x0087_61e0, fn_008761e0(Ptr, u32, u32)),
        entry!(0x0087_74a0, fn_008774a0(Ptr, u8)),
        entry!(0x0087_7730, main_init_sky()),
        entry!(0x0087_7950, fn_00877950() -> u32),
        entry!(0x0087_7960, fn_00877960()),
        entry!(0x0087_79f0, fn_008779f0(Ptr) -> Ptr),
        entry!(0x0087_7a10, fn_00877a10(Ptr) -> u32),
        entry!(0x0087_7a50, fn_00877a50(Ptr<NiTArray>, u32) -> u32),
        entry!(0x0087_7a80, fn_00877a80(Ptr, u32) -> Ptr),
        entry!(0x0087_7ac0, fn_00877ac0(Ptr)),
        entry!(0x0087_7b40, fn_00877b40(Ptr)),
        entry!(0x0087_7b60, fn_00877b60(Ptr)),
        entry!(0x0087_7b80, fn_00877b80(Ptr, u32) -> Ptr),
        entry!(0x0087_7bb0, fn_00877bb0(Ptr, u32) -> Ptr),
        entry!(0x0087_7be0, fn_00877be0(Ptr, u32) -> bool),
        entry!(0x0087_7cc0, fn_00877cc0(Ptr, u32) -> bool),
        entry!(0x0087_7d30, fn_00877d30(Ptr)),
        entry!(0x0087_7d50, fn_00877d50(Ptr, u32) -> Ptr),
        entry!(0x0087_7d80, fn_00877d80(Ptr) -> Ptr),
        entry!(0x0087_7db0, fn_00877db0(Ptr) -> Ptr),
        entry!(0x0087_7df0, fn_00877df0(Ptr) -> Ptr),
        entry!(0x0087_7e10, fn_00877e10(Ptr<NiTArray>, u32, u32) -> u32),
        entry!(0x0087_7e50, fn_00877e50(Ptr<NiTArray>, u32, u32)),
        entry!(0x0087_7f10, fn_00877f10(Ptr, u32, u32) -> Ptr),
        entry!(0x0087_7f90, fn_00877f90(Ptr, u32) -> Ptr),
    ]
}

// ---------------------------------------------------------------------------------------------
// The draw passes, native. Their long helper bodies are the translation's, with every call of
// this family's functions through `typed_call!`.
// ---------------------------------------------------------------------------------------------

/// Calls this family's `00870790` (a plain call would skip the native version).
fn store_draw_position(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    typed_call!(
        FAMILY,
        0x0087_0790,
        fn_00870790(e, this, first, second, third)
    );
}

/// Calls this family's `008750e0`.
fn store_first_person_position(e: &mut Engine, this: Ptr, first: u32, second: u32, third: u32) {
    typed_call!(
        FAMILY,
        0x0087_50e0,
        fn_008750e0(e, this, first, second, third)
    );
}

/// Calls this family's `00875bd0`.
fn pipboy_array_object(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    typed_call!(FAMILY, 0x0087_5bd0, fn_00875bd0(e, this, index))
}

/// Calls this family's `00876810`.
fn node_flags_800(e: &mut Engine, this: Ptr) -> u8 {
    typed_call!(FAMILY, 0x0087_6810, fn_00876810(e, this))
}

fn draw_rest_in(
    e: &mut Engine,
    this: Ptr,
    interface_arg: u32,
    menu_node: u32,
    overlay_node: u32,
    target_texture: u32,
) {
    let this_addr = this.addr();
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let target = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root))
    )
    .addr();
    let node = player_node(e, 1);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8)
    );
    let root_child = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(root))
    );
    mt_advance_stage(e, 1, 0x16);
    let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
    e.mem.set_u8(accumulator + 0x3a, 0);
    e.with_stack(0x200, |e, frame| {
        let frame = frame.addr();
        let guard = frame;
        let color = frame + 0x10;
        let pointer_a = frame + 0x20;
        let pointer_b = frame + 0x24;
        let pointer_c = frame + 0x28;
        let guard_b = frame + 0x30;
        let zero = frame + 0x50;
        let vector = frame + 0x60;
        let out_a = frame + 0x70;
        let out_b = frame + 0x80;
        let temp = frame + 0x90;
        typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), 0x34u32, 1u8, crate::word_as(SOURCE_FILE_NAME), 0x221fu32));
        // The depth clear (0x8751C6). JIP's `ToggleDepthClear` (G128) puts its hook on this call
        // whenever JIP is in: the seam's answer skips it. Port-added: a skipped clear still marks
        // the world as drawn for the platform (`engine_core::world_drawn::depth_clear_skipped`;
        // the clear is where the new lighting and the sun shadows take that mark).
        let skip_clear = e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0
            && e.site(0x0087_51c6, &[]).is_some();
        if skip_clear {
            engine_core::world_drawn::depth_clear_skipped(e);
        } else {
            typed_call!(crate::interface::FAMILY, 0x0071_48c0, crate::interface::methods::interfacemanager_invoke_object_is_kind(e, crate::word_as(interface_arg), 0u32, 4u32));
        }
        if renderer_color_applies(e) {
            let camera = pointer_get(e, this_addr + 0xa0);
            typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(CONSTANT_COLOR)));
        } else {
            color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
            let camera = pointer_get(e, this_addr + 0xa0);
            typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(color)));
        }
        set_camera_fov(e, root);
        let frustum = typed_call!(crate::draw::FAMILY, 0x0045_bbe0, crate::draw::packet::camera_port(e, crate::word_as(root_child)));
        let camera = pointer_get(e, this_addr + 0xa0);
        typed_call!(crate::culling::FAMILY, 0x00a6_faf0, crate::culling::camera::set_view_frustum(e, crate::word_as(camera), crate::word_as(frustum)));

        if menu_node != 0 {
            let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
            typed_call!(crate::interface::FAMILY, 0x007f_ae70, crate::interface::methods::fo_rendered_menu_set_screen_texture(e, crate::word_as(menu), 0u32));
            typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(menu_node), 0u8));
            if u8::from(typed_call!(crate::interface::FAMILY, 0x0070_79b0, crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e))) != 0 {
                if typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0 {
                    let player_value = player(e);
                    if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0 {
                        let screen = rendered_menu_screen(e);
                        typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(screen), 1u8));
                    }
                }
                let memory = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x280u32));
                let accumulator = if memory != 0 {
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_60d0, crate::shader::accumulator_passes::construct(e, crate::word_as(memory), 0x63, 1, 0x2f7)).addr()
                } else {
                    0
                };
                typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(pointer_a), crate::word_as(accumulator)));
                engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f270, crate::culling::bscullingprocess::fn_00c4f270(e,crate::word_as(target),crate::word_as(1u32)));
                let property = {
                    let zero_arg = typed_call!(crate::magic::FAMILY, 0x0040_df90, crate::magic::fields::return_zero_1(e));
                    let screen = rendered_menu_screen(e);
                    typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(screen), crate::word_as(zero_arg)))
                };
                if property != 0 {
                    typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(property), 0u8));
                }
                let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
                typed_call!(crate::interface::FAMILY, 0x007f_ae70, crate::interface::methods::fo_rendered_menu_set_screen_texture(e, crate::word_as(menu), 0u32));
                let held = pointer_get(e, pointer_a);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), crate::word_as(held)));
                if typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0 {
                    let player_value = player(e);
                    if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0 {
                        for index in 0..3u32 {
                            let pipboy = typed_call!(crate::interface::FAMILY, 0x0070_5990, crate::interface::interface_cpp::interface_get_pipboy(e));
                            let element = pipboy_array_object(e, Ptr::new(pipboy), index);
                            let camera = pointer_get(e, this_addr + 0xa0);
                            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(element), crate::word_as(target)));
                        }
                    }
                }
                let screen = rendered_menu_screen(e);
                let camera = pointer_get(e, this_addr + 0xa0);
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(camera), crate::word_as(screen), crate::word_as(target)));
                let held = pointer_get(e, pointer_a);
                let camera = pointer_get(e, this_addr + 0xa0);
                typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(held)); words camera, held; unused 0u32);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), engine_core::Ptr::new(0)));
                typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(pointer_a), engine_core::Ptr::new(0)));
                engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(target)));
                if typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0 {
                    let player_value = player(e);
                    if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0 {
                        let screen = rendered_menu_screen(e);
                        typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(screen), 0u8));
                    }
                }
                typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer_a)));
            }
        }

        // The pass for the 1st-person node, unless another rendered menu
        // than the pipboy is current.
        let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
        let other_menu = menu != 0 && {
            let again = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
            let pipboy = typed_call!(crate::interface::FAMILY, 0x0070_5990, crate::interface::interface_cpp::interface_get_pipboy(e));
            again != pipboy
        };
        let skipped = other_menu || {
            typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0 && {
                let player_value = player(e);
                u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0
            }
        };
        if !skipped {
            typed_call!(crate::shader::FAMILY, 0x00b9_8380, crate::shader::state::set_color_write(e, 0xfu32, 1u32));
            mt_advance_stage(e, 1, 0x16);
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            let camera = pointer_get(e, this_addr + 0xa0);
            typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(accumulator)); words camera, accumulator; unused 0u32);
            typed_call!(crate::draw::FAMILY, 0x004e_ced0, crate::draw::group_c::release_color_write(e, 1u32));
            let group = typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, engine_core::Ptr::new(0x011e_0e80))).addr();
            if group != 0 && u8::from(typed_call!(crate::scene::FAMILY, 0x004a_4460, crate::scene::frame::list_is_empty(e, crate::word_as(group)))) == 0 {
                typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, zero, 0u32, 0u32, 0u32)
                );
                let player_value = player(e);
                if typed_call!(crate::interface::FAMILY, 0x0077_21a0, crate::interface::fields::hudmainmenu_read_u32_at_e34(e, crate::word_as(player_value))).addr() != 0 {
                    let player_value = player(e);
                    if u8::from(typed_call!(crate::ai::FAMILY, 0x008a_8870, crate::ai::actor_ammo::is_reload_action(e, crate::word_as(player_value)))) == 0
                        && u8::from(typed_call!(crate::game_update::FAMILY, 0x0052_5430, crate::game_update::readers::word_8_set(e, 0x011f_2250u32))) == 0
                    {
                        let other = e.mem.u32(0x011e_07d0);
                        let other_member = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(other)));
                        let player_value = player(e);
                        let held = typed_call!(crate::interface::FAMILY, 0x0077_21a0, crate::interface::fields::hudmainmenu_read_u32_at_e34(e, crate::word_as(player_value))).addr();
                        let held_member = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(held)));
                        let result = typed_call!(crate::pathing::FAMILY, 0x0043_9ef0, crate::pathing::point::subtract(e, crate::word_as(held_member), crate::word_as(out_a), crate::word_as(other_member))).addr();
                        for k in 0..3 {
                            let word = e.mem.u32(result + 4 * k);
                            e.mem.set_u32(zero + 4 * k, word);
                        }
                    }
                }
                let root_b = typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
                let child_b = typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(root_b)));
                let target_b = typed_call!(crate::ai::FAMILY, 0x008d_80e0, crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root_b))).addr();
                typed_call!(crate::scene::FAMILY, 0x0055_9a40, crate::scene::helpers::pointer_copy(e, crate::word_as(pointer_b), crate::word_as(this_addr + 0x88)));
                let member = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(child_b)));
                for k in 0..3 {
                    let word = e.mem.u32(member + 4 * k);
                    e.mem.set_u32(vector + 4 * k, word);
                }
                let sum = typed_call!(crate::pathing::FAMILY, 0x0043_9e90, crate::pathing::point::add(e, crate::word_as(vector), crate::word_as(out_b), crate::word_as(zero))).addr();
                typed_call!(crate::animation::FAMILY, 0x004f_00e0, crate::animation::bip::copy_bip_point(e, crate::word_as(child_b), crate::word_as(sum)));
                let held = pointer_get(e, pointer_b);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target_b), crate::word_as(held)));
                let held = pointer_get(e, pointer_b);
                typed_call!(crate::ai::FAMILY, 0x0093_6aa0, crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 1u8));
                let mut flagged = false;
                let mut current = group;
                while current != 0 {
                    let link = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, current));
                    let entry = pointer_get(e, link);
                    current = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current));
                    if entry != 0 && e.vcall(entry, 0xc0, &args![]).u8() != 0 {
                        flagged = true;
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(screen), 0u8));
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(child_b), crate::word_as(screen), crate::word_as(target_b)));
                        let screen = e.vcall(entry, 0x98, &args![]).u32();
                        typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(screen), 1u8));
                    }
                }
                if flagged {
                    let held = pointer_get(e, pointer_b);
                    typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(child_b), crate::word_as(held)); words child_b, held; unused 0u32);
                }
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target_b), engine_core::Ptr::new(0)));
                let held = pointer_get(e, pointer_b);
                typed_call!(crate::ai::FAMILY, 0x0093_6aa0, crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 0u8));
                typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(pointer_b), engine_core::Ptr::new(0)));
                typed_call!(crate::animation::FAMILY, 0x004f_00e0, crate::animation::bip::copy_bip_point(e, crate::word_as(child_b), crate::word_as(vector)));
                typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer_b)));
            }
        }

        if typed_call!(crate::scripts::FAMILY, 0x005b_9b00, crate::scripts::methods::tesscriptfunctions_test_limit(e); registers ).u8() != 0 {
            typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard_b), 0x27u32, 1u8, crate::word_as(SOURCE_FILE_NAME), 0x22b5u32));
            if typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0
                && typed_call!(crate::scripts::FAMILY, 0x005b_9b00, crate::scripts::methods::tesscriptfunctions_test_limit(e); registers ).u8() != 0
            {
                let player_value = player(e);
                if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0 {
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b790, crate::shader::render_targets::leave_mode(e));
                    let held = e.mem.u32(0x011f_9438);
                    typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words held);
                    let group = typed_call!(crate::scene::FAMILY, 0x00b6_b260, crate::scene::frame::render_target_group(e, crate::word_as(target_texture)));
                    engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b8d0, crate::shader::render_targets::begin_default(e, 6, crate::word_as(group)));
                    if e.global::<u8>(0x011f_9426) != 0 {
                        let child = typed_call!(crate::forms::FAMILY, 0x0052_4c90, crate::forms::methods::tesobjectweap_read_global(e));
                        typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(child), crate::word_as(CONSTANT_COLOR)));
                    }
                }
            }
            typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
            let camera = pointer_get(e, this_addr + 0xa0);
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_4570, crate::shader::accumulator_passes::normals(e, crate::word_as(accumulator), crate::word_as(camera), crate::word_as(target_texture)));
            typed_call!(crate::setup::FAMILY, 0x0087_4b50, crate::setup::overlay::texture_group(e, crate::word_as(this), crate::word_as(target_texture), 0u32, 0u32));
            typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard_b)));
        }

        if e.global::<u8>(0x011d_e9d1) != 0 {
            typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(temp), crate::word_as(0u32), 0u8, 0u8));
            typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(node), crate::word_as(temp)));
            typed_call!(crate::cell_refs::FAMILY, 0x0054_6780, crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(e, crate::word_as(node), crate::word_as(0u32)));
            let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(root_child)));
            let position = typed_call!(crate::cell_refs::FAMILY, 0x0043_c490, crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(owner))).addr();
            let words = [
                e.mem.u32(position),
                e.mem.u32(position + 4),
                e.mem.u32(position + 8),
            ];
            let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            store_draw_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
            let words = [
                e.global::<u32>(ZERO_VECTOR),
                e.global::<u32>(ZERO_VECTOR + 4),
                e.global::<u32>(ZERO_VECTOR + 8),
            ];
            let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }

        if typed_call!(
            leaf::FAMILY,
            0x0044_ddc0,
            leaf::word_at_8(e, 0x011f_2250u32)
        ) != 4
        {
            let player_value = player(e);
            let fov = typed_call!(crate::scene::FAMILY, 0x0071_0ab0, crate::scene::frame::float_at_670(e, crate::word_as(player_value)));
            let root_now = typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
            typed_call!(crate::culling::FAMILY, 0x00c5_2020, crate::culling::scene_graph::set_camera_fov(e, crate::word_as(root_now), crate::word_as(fov), false, engine_core::Ptr::new(0), false));
        }
        let player_value = player(e);
        let fov = typed_call!(crate::scene::FAMILY, 0x0071_0ab0, crate::scene::frame::float_at_670(e, crate::word_as(player_value)));
        typed_call!(crate::shader::FAMILY, 0x00b5_4000, crate::shader::tasks::fov_ratio(e, crate::word_as(fov)));

        if overlay_node != 0 {
            let holder = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(overlay_node))).addr();
            if node_flag(e, holder) == 0 {
                let holder = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(overlay_node))).addr();
                let saved_flag = node_flag(e, holder);
                let holder = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(overlay_node))).addr();
                typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(holder), 0u8));
                let root_c = typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
                let child_c = typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(root_c)));
                let target_c = typed_call!(crate::ai::FAMILY, 0x008d_80e0, crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root_c))).addr();
                typed_call!(crate::scene::FAMILY, 0x0055_9a40, crate::scene::helpers::pointer_copy(e, crate::word_as(pointer_c), crate::word_as(this_addr + 0x88)));
                let held = pointer_get(e, pointer_c);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target_c), crate::word_as(held)));
                let held = pointer_get(e, pointer_c);
                typed_call!(crate::ai::FAMILY, 0x0093_6aa0, crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 1u8));
                let holder = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(overlay_node))).addr();
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(child_c), crate::word_as(holder), crate::word_as(target_c)));
                let held = pointer_get(e, pointer_c);
                typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(child_c), crate::word_as(held)); words child_c, held; unused 0u32);
                typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target_c), engine_core::Ptr::new(0)));
                let held = pointer_get(e, pointer_c);
                typed_call!(crate::ai::FAMILY, 0x0093_6aa0, crate::ai::mobile_object_dialogue::set_callback_success(e, crate::word_as(held), 0u8));
                typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(pointer_c), engine_core::Ptr::new(0)));
                let holder = typed_call!(crate::dispatch::FAMILY, 0x0043_b230, crate::dispatch::scene::first_controller(e, crate::word_as(overlay_node))).addr();
                typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(holder), crate::word_as(saved_flag as u32)));
                typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(pointer_c)));
            }
        }
        if overlay_node != 0 {
            let root_pointer = pointer_get(e, ROOT_POINTER);
            let child = typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(root_pointer)));
            let accumulator = pointer_get(e, this_addr + MAIN_WORLD_ACCUM);
            typed_call!(
                crate::sky::FAMILY,
                0x0064_26a0,
                crate::sky::unplaced_a_009::sun_occlusion_query(
                    e,
                    crate::word_as(overlay_node),
                    2u32,
                    crate::word_as(accumulator),
                    crate::word_as(child)
                )
            );
        }
        set_camera_fov(e, root);
        typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

fn menu_pass_in(e: &mut Engine, this: Ptr) {
    let this_addr = this.addr();
    let root = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let target = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root))
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(target),
            crate::word_as(1u32)
        )
    );
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    let menu_node = if typed_call!(
        crate::ai::FAMILY,
        0x008b_6200,
        crate::ai::actor_limbs::part_path(e, crate::word_as(menu))
    ) != 0
    {
        let menu = typed_call!(
            crate::interface::FAMILY,
            0x0070_7ad0,
            crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
        );
        typed_call!(
            crate::ai::FAMILY,
            0x008b_6200,
            crate::ai::actor_limbs::part_path(e, crate::word_as(menu))
        )
    } else {
        typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(root))
        )
    };
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(target),
            crate::word_as(menu_node)
        )
    );
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(
            e,
            crate::word_as(target),
            crate::word_as(accumulator)
        )
    );
    let indexed = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1020,
        crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(
            e,
            crate::word_as(accumulator),
            crate::word_as(indexed)
        )
    );
    if renderer_color_applies(e) {
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(
                e,
                crate::word_as(menu_node),
                crate::word_as(CONSTANT_COLOR)
            )
        );
    } else {
        e.with_stack(0x10, |e, color| {
            let color = color.addr();
            color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(menu_node),
                    crate::word_as(color)
                )
            );
        });
    }
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    // The pushed target is the third word of the cdecl `00b6bee0` (`ADD ESP,0xc` after it, at
    // 00875d72 and 00875df5); the menu's +8 takes none (00875d6b, 00875dee).
    let scene = e.vcall(menu, 0x8, &args![]).u32();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_bee0,
        crate::shader::shader_util::accumulate_scene(
            e,
            crate::word_as(menu_node),
            crate::word_as(scene),
            crate::word_as(target)
        )
    );
    typed_call!(
        crate::draw::FAMILY,
        0x00b4_f450,
        crate::draw::own::select_shader_mode(e, 0xfu32)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_7e30,
        crate::shader::state::set_z_write_enable(e, 0u8, 1u32)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b9_8380,
        crate::shader::state::set_color_write(e, 8u32, 1u32)
    );
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(menu_node), crate::word_as(accumulator)); words menu_node, accumulator; unused 0u32);
    typed_call!(
        crate::draw::FAMILY,
        0x00b4_f450,
        crate::draw::own::select_shader_mode(e, 0u32)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x004e_ced0,
        crate::draw::group_c::release_color_write(e, 1u32)
    );
    typed_call!(
        crate::draw::FAMILY,
        0x0071_4a60,
        crate::draw::group_c::release_z_write(e, 1u32)
    );
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    // The pushed target is the third word of the cdecl `00b6bee0` (`ADD ESP,0xc` after it, at
    // 00875d72 and 00875df5); the menu's +8 takes none (00875d6b, 00875dee).
    let scene = e.vcall(menu, 0x8, &args![]).u32();
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_bee0,
        crate::shader::shader_util::accumulate_scene(
            e,
            crate::word_as(menu_node),
            crate::word_as(scene),
            crate::word_as(target)
        )
    );
    let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
    typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(menu_node), crate::word_as(accumulator)); words menu_node, accumulator; unused 0u32);
    typed_call!(
        crate::scene::FAMILY,
        0x004a_0fd0,
        crate::scene::frame::set_accumulator(e, crate::word_as(target), engine_core::Ptr::new(0))
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f2d0,
        crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(target))
    );
}

fn rendered_menu_pass_in(e: &mut Engine, this: Ptr, interface_arg: u32) {
    let this_addr = this.addr();
    e.with_stack(0x1a0, |e, frame| {
        let frame = frame.addr();
        let saved_transform = frame;
        let transform = frame + 0x34;
        let point = frame + 0x68;
        let color = frame + 0x78;
        let out_a = frame + 0x88;
        let controls = frame + 0x98;
        let root = typed_call!(crate::game_update::FAMILY, 0x0045_c670, crate::game_update::readers::world_root(e));
        let target = typed_call!(crate::ai::FAMILY, 0x008d_80e0, crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(root))).addr();
        let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
        let menu_scene = typed_call!(crate::ai::FAMILY, 0x008b_6200, crate::ai::actor_limbs::part_path(e, crate::word_as(menu)));
        typed_call!(crate::interface::FAMILY, 0x0071_48c0, crate::interface::methods::interfacemanager_invoke_object_is_kind(e, crate::word_as(interface_arg), 0u32, 4u32));
        let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
        let menu_screen = typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(menu)));
        typed_call!(crate::forms::FAMILY, 0x004f_b0b0, crate::forms::bgs_explosion::set_word_90(e, crate::word_as(target), 1u32));
        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(point), crate::word_as(0u32), 0u8, 0u8));
        typed_call!(crate::dispatch::FAMILY, 0x0047_6a80, crate::dispatch::math::transform_new(e, crate::word_as(transform)));
        let flag = node_flags_800(e, Ptr::new(menu_screen));
        let scene_node = if menu_scene != 0 {
            menu_scene
        } else {
            typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(root)))
        };
        let player_value = player(e);
        if u8::from(typed_call!(crate::ai::FAMILY, 0x0096_7ae0, crate::ai::playercharacter_p4::player_character_is_pipboy_active(e, crate::word_as(player_value)))) != 0 {
            let source = typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(menu_screen)));
            for k in 0..13 {
                let word = e.mem.u32(source + 4 * k);
                e.mem.set_u32(saved_transform + 4 * k, word);
            }
            typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(menu_screen), crate::word_as(ZERO_VECTOR)));
            typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(menu_screen), crate::word_as(point)));
            // The translation of the saved copy (offset 0x24 of the transform).
            typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(menu_screen), crate::word_as(saved_transform + 0x24)));
            typed_call!(crate::dispatch::FAMILY, 0x00a8_6bf0, crate::dispatch::math::make_identity(e, crate::word_as(transform)));
            if scene_node != 0 {
                let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                if owner != 0 {
                    let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                    let source = typed_call!(crate::pathing::FAMILY, 0x006a_9540, crate::pathing::search::at_34(e, crate::word_as(owner)));
                    for k in 0..13 {
                        let word = e.mem.u32(source + 4 * k);
                        e.mem.set_u32(transform + 4 * k, word);
                    }
                    let other = e.mem.u32(0x011e_07d0);
                    let member = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(other)));
                    let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                    typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(owner), crate::word_as(member)));
                    let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                    typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(owner), crate::word_as(point)));
                }
            }
            // Still inside the Pip-Boy test (00876295 jumps past it to 00876376): the menu
            // screen's position becomes the scene node's offset only while the Pip-Boy is up.
            let member = typed_call!(crate::draw::FAMILY, 0x0045_bb80, crate::draw::packet::world_translate(e, crate::word_as(menu_screen)));
            let result = typed_call!(crate::pathing::FAMILY, 0x004a_0bd0, crate::pathing::point::negated(e, crate::word_as(member), crate::word_as(out_a))).addr();
            let words = [
                e.mem.u32(result),
                e.mem.u32(result + 4),
                e.mem.u32(result + 8),
            ];
            let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }
        if typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0 {
            let positions = controls;
            e.mem.set_u32(positions + 8, 0);
            let object = typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(this_addr)));
            let first = i32::from(typed_call!(crate::game_update::FAMILY, 0x00a2_3a50, crate::game_update::controls::mouse_state(e, crate::word_as(object), crate::word_as(0u32), 2u32))) > 0;
            let object = typed_call!(crate::game_update::FAMILY, 0x0087_7720, crate::game_update::readers::controls(e, crate::word_as(this_addr)));
            let second = i32::from(typed_call!(crate::game_update::FAMILY, 0x00a2_3a50, crate::game_update::controls::mouse_state(e, crate::word_as(object), crate::word_as(0u32), 1u32))) > 0;
            let pipboy = typed_call!(crate::interface::FAMILY, 0x0070_5990, crate::interface::interface_cpp::interface_get_pipboy(e));
            let result = typed_call!(
                crate::interface::FAMILY,
                0x007f_8720,
                crate::interface::pipboy::pick_screen(
                    e, Ptr::new(pipboy), u8::from(second), u8::from(first),
                    positions, positions + 4, positions + 8
                )
            );
            let x = e.mem.f32(positions);
            let y = e.mem.f32(positions + 4);
            let z = e.mem.u32(positions + 8);
            typed_call!(crate::interface::FAMILY, 0x0070_9b50, crate::interface::interface_cpp_p3::fn_00709b50(e, crate::word_as(result), crate::word_as(x), crate::word_as(y), crate::word_as(z)));
        }
        let scene = if menu_scene != 0 {
            menu_scene
        } else {
            typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(root)))
        };
        let mut scene = scene;
        if scene == 0 {
            scene = pointer_get(e, this_addr + 0xa0);
        }
        let color_source = typed_call!(crate::draw::FAMILY, 0x004a_0d10, crate::draw::packet::camera_frustum(e, crate::word_as(scene)));
        for k in 0..4 {
            let word = e.mem.u32(color_source + 4 * k);
            e.mem.set_u32(color + 4 * k, word);
        }
        if e.global::<u8>(0x011f_9426) != 0 {
            let first = typed_call!(crate::cell_refs::FAMILY, 0x0043_c4b0, crate::cell_refs::fields::model_loader_renderer(e));
            let second = typed_call!(crate::cell_refs::FAMILY, 0x0043_c4b0, crate::cell_refs::fields::model_loader_renderer(e));
            let wanted = e.vcall(second, 0xc8, &args![]).u32();
            if e.vcall(first, 0xcc, &args![]).u32() == wanted {
                typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(scene), crate::word_as(CONSTANT_COLOR)));
            }
        }
        typed_call!(crate::shader::FAMILY, 0x00b9_8380, crate::shader::state::set_color_write(e, 0u32, 1u32));
        typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(target), crate::word_as(scene)));
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), crate::word_as(accumulator)));
        let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        typed_call!(crate::cell_refs::FAMILY, 0x004a_1020, crate::cell_refs::fields::bgsdecalmanager_write_u32_at_194(e, crate::word_as(accumulator), crate::word_as(indexed)));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(scene), crate::word_as(menu_screen), crate::word_as(target)));
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(scene), crate::word_as(accumulator)); words scene, accumulator; unused 0u32);
        let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_3b90, crate::shader::accumulator_passes::reset_groups(e, crate::word_as(accumulator), 6));
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), engine_core::Ptr::new(0)));
        typed_call!(crate::draw::FAMILY, 0x004e_ced0, crate::draw::group_c::release_color_write(e, 1u32));
        let zero_arg = typed_call!(crate::magic::FAMILY, 0x0040_df90, crate::magic::fields::return_zero_1(e));
        let screen = rendered_menu_screen(e);
        let property = typed_call!(crate::cell_refs::FAMILY, 0x00a5_9d30, crate::cell_refs::scenegraph::get_property(e, crate::word_as(screen), crate::word_as(zero_arg)));
        if property != 0 {
            typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(property), 1u8));
            typed_call!(crate::cell_refs::FAMILY, 0x0043_9340, crate::cell_refs::operations::ni_alpha_property_set_field_1(e, crate::word_as(property), crate::word_as(6u32)); words property, 6u32);
            typed_call!(crate::cell_refs::FAMILY, 0x0043_9390, crate::cell_refs::operations::ni_alpha_property_set_field_5(e, crate::word_as(property), crate::word_as(0u32)); words property, 0u32);
            let screen = rendered_menu_screen(e);
            typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(screen)));
        }
        let render_target = pointer_get(e, OFFSCREEN_TARGET_POINTER);
        let texture = typed_call!(crate::scene::FAMILY, 0x004b_c320, crate::scene::helpers::rendered_texture(e, crate::word_as(render_target), 0u32));
        let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
        typed_call!(crate::interface::FAMILY, 0x007f_ae70, crate::interface::methods::fo_rendered_menu_set_screen_texture(e, crate::word_as(menu), crate::word_as(texture)));
        typed_call!(crate::magic::FAMILY, 0x0041_fd00, crate::magic::fields::non_actor_magic_caster_set_current_spell(e, crate::word_as(target), crate::word_as(scene)));
        let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), crate::word_as(accumulator)));
        typed_call!(crate::shader::FAMILY, 0x00b9_7e30, crate::shader::state::set_z_write_enable(e, 0u8, 1u32));
        let player_value = player(e);
        if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0
            && typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0
        {
            for index in 0..3u32 {
                let pipboy = typed_call!(crate::interface::FAMILY, 0x0070_5990, crate::interface::interface_cpp::interface_get_pipboy(e));
                let element = pipboy_array_object(e, Ptr::new(pipboy), index);
                engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(scene), crate::word_as(element), crate::word_as(target)));
            }
            typed_call!(crate::shader::FAMILY, 0x00b9_7de0, crate::shader::state::set_z_enable(e, 0u8, 1u32));
        }
        let screen = rendered_menu_screen(e);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(scene), crate::word_as(screen), crate::word_as(target)));
        let accumulator = pointer_get(e, this_addr + MAIN_MENU_ACCUM);
        typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(scene), crate::word_as(accumulator)); words scene, accumulator; unused 0u32);
        typed_call!(crate::draw::FAMILY, 0x0071_4a60, crate::draw::group_c::release_z_write(e, 1u32));
        let player_value = player(e);
        if u8::from(typed_call!(crate::ai::FAMILY, 0x008c_51c0, crate::ai::actor_magic::is_refractive(e, crate::word_as(player_value)))) != 0
            && typed_call!(crate::interface::FAMILY, 0x0070_5a00, crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)) != 0
        {
            typed_call!(crate::draw::FAMILY, 0x0071_4a40, crate::draw::group_c::release_z_enable(e, 1u32));
        }
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(target), engine_core::Ptr::new(0)));
        let menu = typed_call!(crate::interface::FAMILY, 0x0070_7ad0, crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e));
        typed_call!(crate::interface::FAMILY, 0x007f_ae70, crate::interface::methods::fo_rendered_menu_set_screen_texture(e, crate::word_as(menu), 0u32));
        if property != 0 {
            typed_call!(crate::dispatch::FAMILY, 0x0049_ed90, crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(property), 0u8));
        }
        typed_call!(crate::scene::FAMILY, 0x0071_2e60, crate::scene::frame::set_viewport(e, crate::word_as(scene), crate::word_as(color)));
        let player_value = player(e);
        if u8::from(typed_call!(crate::ai::FAMILY, 0x0096_7ae0, crate::ai::playercharacter_p4::player_character_is_pipboy_active(e, crate::word_as(player_value)))) != 0 {
            typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(menu_screen), crate::word_as(point)));
            typed_call!(crate::cell_refs::FAMILY, 0x0054_6780, crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(e, crate::word_as(menu_screen), crate::word_as(flag as u32)));
            if scene_node != 0 {
                let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                if owner != 0 {
                    let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                    // The translation of the identity-reset transform.
                    typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(owner), crate::word_as(transform + 0x24)));
                    let owner = typed_call!(crate::ai::FAMILY, 0x0096_11e0, crate::ai::actor_frame::word_at_18(e, crate::word_as(scene_node)));
                    typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(owner), crate::word_as(point)));
                }
            }
            let words = [
                e.global::<u32>(ZERO_VECTOR),
                e.global::<u32>(ZERO_VECTOR + 4),
                e.global::<u32>(ZERO_VECTOR + 8),
            ];
            let indexed = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 0u32));
            store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
        }
        typed_call!(crate::forms::FAMILY, 0x004f_b0b0, crate::forms::bgs_explosion::set_word_90(e, crate::word_as(target), 0u32));
    });
}

// Typed from 00875110
pub fn fn_00875110(
    e: &mut Engine,
    this: Ptr,
    interface_arg: u32,
    menu_node: u32,
    overlay_node: u32,
    target_texture: u32,
) {
    // The drawing thread's job may still walk the world accumulator (+0x88): the screens' and the overlay's blocks
    // below accumulate into it. No earlier join covers every frame: the sun query's (`006426a0`) needs a sky, the
    // water pass's (`008746d0`, `00875e40`) water, and the refraction normals' (`00b63a90`, `00874920`) `005b9b00`
    // (`measure/draw-thread/PLAN-C.md`, "Latent race in #551"). Off, or with nothing posted, one load.
    engine_core::draw_thread::finish_at(e, 0x0087_5110);
    // The rest as the first person's pass, after the join (no pass opens a section with the drawing thread on).
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::FirstPerson, |e| {
        draw_rest_in(
            e,
            this,
            interface_arg,
            menu_node,
            overlay_node,
            target_texture,
        );
    });
}

// Typed from 00875bf0
pub fn fn_00875bf0(e: &mut Engine, this: Ptr) {
    if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
        return;
    }
    let menu = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    if menu == 0 {
        return;
    }
    let again = typed_call!(
        crate::interface::FAMILY,
        0x0070_7ad0,
        crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
    );
    let pipboy = typed_call!(
        crate::interface::FAMILY,
        0x0070_5990,
        crate::interface::interface_cpp::interface_get_pipboy(e)
    );
    if again == pipboy {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        menu_pass_in(e, this)
    });
}

// Typed from 008761e0
pub fn fn_008761e0(e: &mut Engine, this: Ptr, _unused_0: u32, interface_arg: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        rendered_menu_pass_in(e, this, interface_arg)
    });
}

// Typed from 00875fd0
pub fn fn_00875fd0(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    texture: u32,
    scene_a: u32,
    scene_b: u32,
) {
    let this_addr = this.addr();
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let guard = frame;
        let color = frame + 0x20;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x27u32,
                1u8,
                crate::word_as(SOURCE_FILE_NAME),
                0x2362u32
            )
        );
        if typed_call!(crate::cell_refs::FAMILY, 0x004e_9510, crate::cell_refs::methods::teswater_test_render_global_object(e); registers ).u8() == 0 {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_b790, crate::shader::render_targets::leave_mode(e));
        }
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_5a00,
            crate::interface::interface_cpp::interface_is_in_pipboy_menu(e)
        ) == 0
            && u8::from(typed_call!(
                crate::interface::FAMILY,
                0x0070_2360,
                crate::interface::interface_cpp::interface_is_in_menu_mode(e)
            )) == 0
            && typed_call!(
                crate::interface::FAMILY,
                0x0070_5e80,
                crate::interface::interface_cpp_p2::interface_get_loading_menu_visible(e)
            ) == 0
        {
            let camera_owner = e.mem.u32(0x011d_df38);
            if u8::from(typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(camera_owner))
            )) == 0
            {
                let camera_owner = e.mem.u32(0x011d_df38);
                if u8::from(typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_21d0,
                    crate::cell_refs::fields::tesobjectrefr_test_bit_2_at_244(
                        e,
                        crate::word_as(camera_owner)
                    )
                )) == 0
                    && e.mem.u8(this_addr + MAIN_RENDERING_MENU) == 0
                {
                    typed_call!(
                        crate::interface::FAMILY,
                        0x0070_2870,
                        crate::interface::interface_cpp::fn_00702870(e)
                    );
                }
            }
        }
        if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
            let held = pointer_get(e, FIRST_PERSON_TARGET_POINTER);
            let interface = typed_call!(
                crate::interface::FAMILY,
                0x0070_5910,
                crate::interface::interface_cpp::fn_00705910(e)
            );
            typed_call!(crate::dispatch::FAMILY, 0x0080_1a60, crate::dispatch::operations::invoke_check(e, crate::word_as(interface), crate::word_as(texture), crate::word_as(held), 0u32, 0u8); words interface, texture, held, 0u32, 0u32);
        }
        let rendering_menu = u8::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_79b0,
            crate::interface::interface_cpp_p2::interface_is_in_rendered_menu(e)
        )) != 0
            && e.mem.u8(this_addr + MAIN_RENDERING_MENU) == 0
            && e.global::<u8>(0x011d_ea29) != 0;
        if rendering_menu {
            e.set_global(0x0120_05a2, 1u8);
            let menu = typed_call!(
                crate::interface::FAMILY,
                0x0070_7ad0,
                crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
            );
            let value = e.vcall(menu, 0x2c, &args![]).f32();
            e.set_global(0x011a_dd08, value);
        }
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let child = typed_call!(
            crate::multibound::FAMILY,
            0x0066_29f0,
            crate::multibound::getters::multibound_of(e, crate::word_as(root))
        );
        e.set_global(0x011f_917c, child);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5ac0, crate::shader::manager::select_effect(e, crate::word_as(scene_a), crate::word_as(texture), crate::word_as(scene_b)));
        if pointer_get(e, FIRST_PERSON_TARGET_POINTER) != 0 {
            let interface = typed_call!(
                crate::interface::FAMILY,
                0x0070_5910,
                crate::interface::interface_cpp::fn_00705910(e)
            );
            typed_call!(crate::dispatch::FAMILY, 0x0080_19d0, crate::dispatch::components::update_switch(e, crate::word_as(interface)));
            let held = pointer_get(e, FIRST_PERSON_TARGET_POINTER);
            let factory = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_0ea0,
                crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
            );
            engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_da10, crate::shader::texture_pool::give_back(e, crate::word_as(factory), crate::word_as(held)));
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(FIRST_PERSON_TARGET_POINTER),
                    engine_core::Ptr::new(0)
                )
            );
        }
        if rendering_menu {
            e.set_global(0x0120_05a2, 0u8);
            e.set_global(0x011a_dd08, 1.0f32);
        }
        color_ctor(e, color, 0.0, 1.0, 1.0, 0.0);
        let child = typed_call!(crate::forms::FAMILY, 0x0052_4c90, crate::forms::methods::tesobjectweap_read_global(e));
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(e, crate::word_as(child), crate::word_as(color))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

// Typed from 00874c10
pub fn main_draw_world_mt_setup_1st_person(e: &mut Engine, this: Ptr) {
    let this_addr = this.addr();
    with_profile_scope(e, 0x34, 0x21b1, |e| {
        let root = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let root_child = typed_call!(
            crate::forms::FAMILY,
            0x0052_4c90,
            crate::forms::methods::tesobjectweap_read_global(e)
        );
        let node = player_node(e, 1);
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8)
        );
        if renderer_color_applies(e) {
            let child = typed_call!(
                crate::forms::FAMILY,
                0x0052_4c90,
                crate::forms::methods::tesobjectweap_read_global(e)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0071_2e60,
                crate::scene::frame::set_viewport(
                    e,
                    crate::word_as(child),
                    crate::word_as(CONSTANT_COLOR)
                )
            );
        }
        let fov = camera_fov(e);
        typed_call!(
            crate::culling::FAMILY,
            0x00c5_2020,
            crate::culling::scene_graph::set_camera_fov(
                e,
                crate::word_as(root),
                crate::word_as(fov),
                false,
                engine_core::Ptr::new(0),
                false
            )
        );
        let first = {
            let n = player_node(e, 0);
            node_flag(e, n)
        };
        let enter = if first == 0 && {
            let n = player_node(e, 1);
            node_flag(e, n) != 0
        } {
            true
        } else {
            let y = {
                let n = player_node(e, 0);
                node_flag(e, n)
            };
            if y == 0 {
                false
            } else {
                let n = player_node(e, 1);
                node_flag(e, n) == 0
            }
        };
        let main_object = e.mem.u32(MAIN_OBJECT);
        if enter
            && typed_call!(
                crate::scripts::FAMILY,
                0x005b_b4d0,
                crate::scripts::fields::tesscriptfunctions_read_u8_at_6(
                    e,
                    crate::word_as(main_object)
                )
            ) == 0
        {
            e.with_stack(0x100, |e, frame| {
                let frame = frame.addr();
                let out_a = frame;
                let point = frame + 0x10;
                let block = frame + 0x20;
                let sum_a = frame + 0x60;
                let sum_b = frame + 0x70;
                let sum_c = frame + 0x80;
                let saved = frame + 0x90;
                let member = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(node))
                );
                typed_call!(
                    crate::pathing::FAMILY,
                    0x004a_0bd0,
                    crate::pathing::point::negated(
                        e,
                        crate::word_as(member),
                        crate::word_as(out_a)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0043_d410,
                    crate::game_update::frame::update_data_new(
                        e,
                        crate::word_as(point),
                        crate::word_as(0u32),
                        0u8,
                        0u8
                    )
                );
                e.set_global(0x011d_e9d1, 1u8);
                let value = typed_call!(
                    crate::forms::FAMILY,
                    0x0064_47f0,
                    crate::forms::fields::combatformulas_read_f32_at_fc(
                        e,
                        crate::word_as(root_child)
                    )
                );
                let camera = pointer_get(e, this_addr + 0xa0);
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0050_7700,
                    crate::forms::unplaced_a_004::set_float_fc(
                        e,
                        crate::word_as(camera),
                        crate::word_as(value)
                    )
                );
                let frustum = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bbe0,
                    crate::draw::packet::camera_port(e, crate::word_as(root_child))
                );
                let camera = pointer_get(e, this_addr + 0xa0);
                typed_call!(
                    crate::culling::FAMILY,
                    0x00a6_faf0,
                    crate::culling::camera::set_view_frustum(
                        e,
                        crate::word_as(camera),
                        crate::word_as(frustum)
                    )
                );
                let color = typed_call!(
                    crate::draw::FAMILY,
                    0x004a_0d10,
                    crate::draw::packet::camera_frustum(e, crate::word_as(root_child))
                );
                let camera = pointer_get(e, this_addr + 0xa0);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0071_2e60,
                    crate::scene::frame::set_viewport(
                        e,
                        crate::word_as(camera),
                        crate::word_as(color)
                    )
                );
                let source = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(root_child))
                );
                for k in 0..13 {
                    let word = e.mem.u32(source + 4 * k);
                    e.mem.set_u32(block + 4 * k, word);
                }
                let other = e.mem.u32(0x011e_07d0);
                let member = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(other))
                );
                let sum = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(member),
                        crate::word_as(sum_a),
                        crate::word_as(out_a)
                    )
                )
                .addr();
                let camera = pointer_get(e, this_addr + 0xa0);
                typed_call!(
                    crate::animation::FAMILY,
                    0x004f_00e0,
                    crate::animation::bip::copy_bip_point(
                        e,
                        crate::word_as(camera),
                        crate::word_as(sum)
                    )
                );
                let camera = pointer_get(e, this_addr + 0xa0);
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0068_8430,
                    crate::magic::effect_processing::bstempeffectgeometrydecal_initialize_count(
                        e,
                        crate::word_as(camera),
                        crate::word_as(block)
                    )
                );
                let player_value = player(e);
                if typed_call!(
                    crate::interface::FAMILY,
                    0x0077_21a0,
                    crate::interface::fields::hudmainmenu_read_u32_at_e34(
                        e,
                        crate::word_as(player_value)
                    )
                )
                .addr()
                    != 0
                {
                    let player_value = player(e);
                    if u8::from(typed_call!(
                        crate::ai::FAMILY,
                        0x008a_8870,
                        crate::ai::actor_ammo::is_reload_action(e, crate::word_as(player_value))
                    )) == 0
                        && u8::from(typed_call!(
                            crate::game_update::FAMILY,
                            0x0052_5430,
                            crate::game_update::readers::word_8_set(e, 0x011f_2250u32)
                        )) == 0
                    {
                        let player_value = player(e);
                        let held = typed_call!(
                            crate::interface::FAMILY,
                            0x0077_21a0,
                            crate::interface::fields::hudmainmenu_read_u32_at_e34(
                                e,
                                crate::word_as(player_value)
                            )
                        )
                        .addr();
                        let member = typed_call!(
                            crate::draw::FAMILY,
                            0x0045_bb80,
                            crate::draw::packet::world_translate(e, crate::word_as(held))
                        );
                        let sum = typed_call!(
                            crate::pathing::FAMILY,
                            0x0043_9e90,
                            crate::pathing::point::add(
                                e,
                                crate::word_as(member),
                                crate::word_as(sum_b),
                                crate::word_as(out_a)
                            )
                        )
                        .addr();
                        let camera = pointer_get(e, this_addr + 0xa0);
                        typed_call!(
                            crate::animation::FAMILY,
                            0x004f_00e0,
                            crate::animation::bip::copy_bip_point(
                                e,
                                crate::word_as(camera),
                                crate::word_as(sum)
                            )
                        );
                    }
                }
                let position = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_c490,
                    crate::cell_refs::fields::modelloader_member_address_at_58(
                        e,
                        crate::word_as(node)
                    )
                )
                .addr();
                for k in 0..3 {
                    let word = e.mem.u32(position + 4 * k);
                    e.mem.set_u32(saved + 4 * k, word);
                }
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(node),
                        crate::word_as(ZERO_VECTOR)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point))
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(node),
                        crate::word_as(saved)
                    )
                );
                let player_value = player(e);
                let pipboy_node = if u8::from(typed_call!(
                    crate::ai::FAMILY,
                    0x0096_7ae0,
                    crate::ai::playercharacter_p4::player_character_is_pipboy_active(
                        e,
                        crate::word_as(player_value)
                    )
                )) != 0
                {
                    let pipboy = typed_call!(
                        crate::interface::FAMILY,
                        0x0070_5990,
                        crate::interface::interface_cpp::interface_get_pipboy(e)
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0068_38b0,
                        crate::dispatch::scene::collision_word(e, crate::word_as(pipboy))
                    )
                } else {
                    0
                };
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0054_6780,
                    crate::cell_refs::reference_queries::tesobjectcell_invoke_node_set_flag_bits(
                        e,
                        crate::word_as(node),
                        crate::word_as(1u32)
                    )
                );
                if pipboy_node != 0 {
                    let member = typed_call!(
                        crate::draw::FAMILY,
                        0x0045_bb80,
                        crate::draw::packet::world_translate(e, crate::word_as(pipboy_node))
                    );
                    let difference = typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(member),
                            crate::word_as(sum_c),
                            crate::word_as(out_a)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::animation::FAMILY,
                        0x004f_00e0,
                        crate::animation::bip::copy_bip_point(
                            e,
                            crate::word_as(pipboy_node),
                            crate::word_as(difference)
                        )
                    );
                }
                let camera = pointer_get(e, this_addr + 0xa0);
                let words = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(camera))
                );
                let words = [e.mem.u32(words), e.mem.u32(words + 4), e.mem.u32(words + 8)];
                let indexed = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_0b80,
                    crate::multibound::getters::shadow_scene_node(e, 0u32)
                );
                store_draw_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
                let words = [e.mem.u32(out_a), e.mem.u32(out_a + 4), e.mem.u32(out_a + 8)];
                let indexed = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_0b80,
                    crate::multibound::getters::shadow_scene_node(e, 0u32)
                );
                store_first_person_position(e, Ptr::new(indexed), words[0], words[1], words[2]);
            });
        } else {
            e.set_global(0x011d_e9d1, 0u8);
        }
        let menu = typed_call!(
            crate::interface::FAMILY,
            0x0070_7ad0,
            crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
        );
        let queue = if menu == 0 {
            true
        } else {
            let again = typed_call!(
                crate::interface::FAMILY,
                0x0070_7ad0,
                crate::interface::interface_cpp_p2::interface_get_current_rendered_menu(e)
            );
            let pipboy = typed_call!(
                crate::interface::FAMILY,
                0x0070_5990,
                crate::interface::interface_cpp::interface_get_pipboy(e)
            );
            again == pipboy
        };
        if queue {
            let accumulator = pointer_get(e, this_addr + MAIN_FIRST_PERSON_ACCUM);
            let camera = pointer_get(e, this_addr + 0xa0);
            let system = typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_a970,
                crate::cell_refs::fields::teswater_return_constant_2(e)
            );
            typed_call!(
                crate::shader::FAMILY,
                0x00ba_3390,
                crate::shader::tasks::add_accum_task(
                    e,
                    crate::word_as(system),
                    crate::word_as(camera),
                    0u32,
                    crate::word_as(node),
                    0u32,
                    0u32,
                    crate::word_as(accumulator),
                    0u32,
                    0x16u32,
                    0u32
                )
            );
        }
        mt_set_stage(e, 0, 0x16);
    });
}
// Typed from 008774a0
pub fn fn_008774a0(e: &mut Engine, this: Ptr, call_interface_step: u8) {
    let saved_byte = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x004f_1540,
        crate::dispatch::refs::extra_kind(e, crate::word_as(this))
    )) & 0xff;
    e.call(0x004f_15a0, &args![this, 0u32]);
    let player = e.mem.u32(PLAYER_OBJECT);
    typed_call!(FAMILY, 0x0087_7700, fn_00877700(e, Ptr::new(player)));
    let object: u32 = e.global(0x011d_df38);
    let remembered = typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(object), false); registers object, 0u32).u32() & 0xff;
    let audio = typed_call!(
        crate::game_update::FAMILY,
        0x0045_3a70,
        crate::game_update::readers::audio(e)
    );
    typed_call!(
        crate::audio::FAMILY,
        0x00ad_8780,
        crate::audio::bsaudio::bs_audio_end_all_sounds_of_type(
            e,
            crate::word_as(audio),
            0xffff_ffffu32
        )
    );
    typed_call!(
        crate::audio::FAMILY,
        0x0083_24e0,
        crate::audio::radio::fallout_radio_pipboy_radio_enable(e, 0u32)
    );
    let player = e.mem.u32(PLAYER_OBJECT);
    if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
    ) != 0
    {
        let player = e.mem.u32(PLAYER_OBJECT);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ca90,
            crate::cell_refs::scene_effects::tes_object_cell_remove_reference(
                e,
                crate::word_as(cell),
                crate::word_as(player)
            )
        );
    }
    for flag in [1u32, 0] {
        let player = e.mem.u32(PLAYER_OBJECT);
        let node = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), crate::word_as(flag))
        );
        let owner = if node != 0 {
            e.vcall(node, 0xc, &args![]).u32()
        } else {
            0
        };
        if owner != 0
            && typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(owner))
            ) != 0
        {
            let target = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(owner))
            );
            e.vcall(target, 0xe8, &args![node]);
        }
    }
    let world = e.mem.u32(WORLD_OBJECT);
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_39a0,
        crate::game_update::tes_helpers::reset(e, crate::word_as(world), 0u8, 0u8)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_37c0,
        crate::dispatch::refs::set_date(e, crate::word_as(world), 0x7fff_ffffu32)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0061_cc40,
        crate::forms::records::set_tes_response_p_next(e, crate::word_as(world), 0x7fff_ffffu32)
    );
    let manager = typed_call!(
        crate::pathing::FAMILY,
        0x006c_0720,
        crate::pathing::obstacle_manager::instance(e)
    )
    .addr();
    typed_call!(
        crate::pathing::FAMILY,
        0x006c_09f0,
        crate::pathing::obstacle_manager::clear_all_obstacles(e, crate::word_as(manager))
    );
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x0086_8d70,
        crate::garbage::collect::garbage_collector_clear_all(e, crate::word_as(0u32))
    );
    engine_core::typed_call!(
        crate::garbage::FAMILY,
        0x00c4_59d0,
        crate::garbage::deferred::flush(e, false)
    );
    let player = e.mem.u32(PLAYER_OBJECT);
    e.vcall(player, 0x1cc, &args![0u32, 0u32]);
    let object: u32 = e.global(0x011d_df38);
    typed_call!(
        crate::save::FAMILY,
        0x0084_a840,
        crate::save::game::fn_0084a840(e, crate::word_as(object))
    );
    typed_call!(
        crate::ai::FAMILY,
        0x0097_0d50,
        crate::ai::process_lists::publish_calendar(e, engine_core::Ptr::new(0x011e_0e80))
    );
    let data_handler: u32 = e.global(0x011c_3f2c);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_14e0,
        crate::forms::record_values::initialize_npc_values(e, crate::word_as(data_handler))
    );
    let shader_manager = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_31d0,
        crate::dispatch::unplaced_b_g4_a::fn_00b631d0(e, Ptr::new(shader_manager))
    );
    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6320,
        crate::interface::interface_cpp_p2::interface_close_all_support_menus(e, 0u32)
    );
    let world = e.mem.u32(WORLD_OBJECT);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_ac80,
        crate::cell_refs::tes_p2::fn_0045ac80(e, crate::word_as(world))
    );
    if call_interface_step != 0 {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_53f0,
            crate::interface::interface_cpp::fn_007053f0(e)
        );
    }
    let object: u32 = e.global(0x011d_df38);
    typed_call!(crate::interface::FAMILY, 0x007d_6bd0, crate::interface::methods::startmenu_test_form_fn_570_f40(e, crate::word_as(object), crate::word_as(remembered)); words object, remembered);
    let main_object = e.mem.u32(MAIN_OBJECT);
    typed_call!(FAMILY, 0x0087_76e0, fn_008776e0(e, Ptr::new(main_object)));
    let main_object = e.mem.u32(MAIN_OBJECT);
    e.call(0x004f_15a0, &args![main_object, saved_byte]);
}

// Typed from 00877730
pub fn main_init_sky(e: &mut Engine) {
    with_profile_scope(e, 0x21, 0x26bd, |e| {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0108_2ec0u32);
        let node_a = pointer_get(e, 0x011d_eb00);
        let node_b = pointer_get(e, 0x011d_eb34);
        let sky: u32 = e.global(0x011d_ea20);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_a630,
            crate::sky::initialize::initialize(e, sky, node_b, node_a)
        );
        let sun = pointer_get(e, 0x011d_eda4);
        let sky: u32 = e.global(0x011d_ea20);
        let sky_part = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let light = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(sky_part))
        )
        .addr();
        e.vcall(sun, 0xdc, &args![light, 1u32]);
        let sky: u32 = e.global(0x011d_ea20);
        let sun_light = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_05a0,
            crate::cell_refs::methods::tes_query_offset_2(e, crate::word_as(sky))
        )
        .addr();
        let scene = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, 0u32)
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_aac0,
            crate::scene_node::node::set_sun_light(
                e,
                crate::word_as(scene),
                crate::word_as(sun_light)
            )
        );
        let node_b = pointer_get(e, 0x011d_eb34);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(node_b))
        );
        let setting = setting_byte(e, 0x011d_eadc);
        let target = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00b8_b200,
            crate::shader::image_space::set_effect_option(e, Ptr::new(target), setting as u32)
        );
        if setting_byte(e, 0x011d_eadc) != 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x24u32)
            );
            let property = if block != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0049_ec80,
                    crate::cell_refs::operations::bgsautowater_construct(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::dispatch::FAMILY,
                0x0049_ed90,
                crate::dispatch::forward::bgsautowater_forward(e, crate::word_as(property), 1u8)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0049_ede0,
                crate::dispatch::forward::bgsautowater_forward_3(
                    e,
                    crate::word_as(property),
                    crate::word_as(2u32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0050_f9a0,
                crate::forms::object::set_previous(e, crate::word_as(property), 0xffu32)
            );
            let node_b = pointer_get(e, 0x011d_eb34);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_9410,
                crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                    e,
                    crate::word_as(node_b),
                    crate::word_as(property)
                )
            );
        }
        e.with_stack(0x20, |e, frame| {
            let first = frame.addr();
            let second = frame.addr() + 0x10;
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(first),
                    0.0f32,
                    0u8,
                    0u8
                )
            );
            let node_b = pointer_get(e, 0x011d_eb34);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node_b), crate::word_as(first))
            );
            let sun = pointer_get(e, 0x011d_eda4);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_a040,
                crate::scene::properties::update_properties(e, crate::word_as(sun))
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(second),
                    0.0f32,
                    0u8,
                    0u8
                )
            );
            let sun = pointer_get(e, 0x011d_eda4);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(sun), crate::word_as(second))
            );
        });
        let node_b = pointer_get(e, 0x011d_eb34);
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(node_b), crate::word_as(0u32), crate::word_as(0u32)); words node_b, 0u32, 0u32);
        let sky: u32 = e.global(0x011d_ea20);
        let sky_part = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let light = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(sky_part))
        )
        .addr();
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(light), crate::word_as(0u32), crate::word_as(0u32)); words light, 0u32, 0u32);
    });
}

// Typed from 00877950
pub fn fn_00877950(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x0087_7960, fn_00877960(e));
    e.global(REG_SETTING_COLLECTION)
}

// Typed from 00877960
pub fn fn_00877960(e: &mut Engine) {
    if e.global::<u32>(REG_SETTING_COLLECTION) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x114u32)
        )
        .addr();
        let collection = if block != 0 {
            typed_call!(FAMILY, 0x0087_79f0, fn_008779f0(e, Ptr::new(block))).addr()
        } else {
            0
        };
        e.set_global(REG_SETTING_COLLECTION, collection);
    }
}

// Typed from 008779f0
pub fn fn_008779f0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f700,
        crate::cell_refs::lifecycle::modelloader_construct_6(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0108_2ed8);
    this
}

// Typed from 00877a10
pub fn fn_00877a10(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_f650,
        crate::cell_refs::lifecycle::modelloader_destruct(e, crate::word_as(this)); registers this)
    .u32()
}

// Typed from 00877a50
pub fn fn_00877a50(e: &mut Engine, this: Ptr<NiTArray>, value_slot: u32) -> u32 {
    let end = e.get(this, NiTArray::m_usSize) as u32;
    typed_call!(FAMILY, 0x0087_7e10, fn_00877e10(e, this, end, value_slot))
}

// Typed from 00877a80
pub fn fn_00877a80(e: &mut Engine, this: Ptr, scrap_heap: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7d80, fn_00877d80(e, this));
    let at = this.addr();
    e.mem.set_u32(at, 0x0108_2f04);
    e.mem.set_u32(at + 8, scrap_heap);
    e.mem.set_u32(at + 0xc, 0);
    e.mem.set_u32(at + 0x10, at + 0xc);
    this
}

// Typed from 00877ac0
pub fn fn_00877ac0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f04);
    e.with_stack(0x20, |e, task| {
        while engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_c390,
            crate::ai::combat_behavior::bst_common_message_queue_actor_pathing_message_try_pop(
                e,
                crate::word_as(this),
                crate::word_as(task)
            )
        ))
        .u32()
            & 0xff
            != 0
        {}
    });
    typed_call!(FAMILY, 0x0087_7b40, fn_00877b40(e, this));
}

// Typed from 00877b40
pub fn fn_00877b40(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f24);
    typed_call!(FAMILY, 0x0087_7b60, fn_00877b60(e, this));
}

// Typed from 00877b60
pub fn fn_00877b60(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), 0x0108_2f44);
}

// Typed from 00877b80
pub fn fn_00877b80(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7b40, fn_00877b40(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877bb0
pub fn fn_00877bb0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7b60, fn_00877b60(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877be0
pub fn fn_00877be0(e: &mut Engine, this: Ptr, task: u32) -> bool {
    let at = this.addr();
    let heap = e.mem.u32(at + 8);
    let alignment: u32 = e.global(0x010a_2720);
    let node = e.call(0x00aa_54a0, &args![heap, 0x24u32, alignment]).u32();
    let placed = typed_call!(
        crate::pathing::FAMILY,
        0x006e_6da0,
        crate::pathing::placement_new::placement_new(e, 0x24u32, crate::word_as(node))
    );
    if placed != 0 {
        typed_call!(FAMILY, 0x0087_7db0, fn_00877db0(e, Ptr::new(placed)));
    }
    for word in 0..8 {
        let value = e.mem.u32(task + word * 4);
        e.mem.set_u32(node + 4 + word * 4, value);
    }
    if e.mem.u32(at + 0xc) == 0 {
        e.mem.set_u32(at + 0x10, at + 0xc);
    }
    let tail = e.mem.u32(at + 0x10);
    e.mem.set_u32(tail, node);
    e.mem.set_u32(node, 0);
    e.mem.set_u32(at + 0x10, node);
    true
}

// Typed from 00877cc0
pub fn fn_00877cc0(e: &mut Engine, this: Ptr, out: u32) -> bool {
    let at = this.addr();
    let head = e.mem.u32(at + 0xc);
    if head == 0 {
        return false;
    }
    for word in 0..8 {
        let value = e.mem.u32(head + 4 + word * 4);
        e.mem.set_u32(out + word * 4, value);
    }
    let next = e.mem.u32(head);
    e.mem.set_u32(at + 0xc, next);
    typed_call!(
        crate::interface::FAMILY,
        0x007b_3fa0,
        crate::interface::methods::trivial_deleting_destructor(e, crate::word_as(head), 0u32)
    );
    let heap = e.mem.u32(at + 8);
    e.call(0x00aa_5610, &args![heap, head]);
    true
}

// Typed from 00877d30
/// Sets the byte at `+0x40` to 1.
pub fn fn_00877d30(e: &mut Engine, this: Ptr) {
    e.mem.set_u8(this.addr() + 0x40, 1);
}

// Typed from 00877d50
pub fn fn_00877d50(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0087_7ac0, fn_00877ac0(e, this));
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}

// Typed from 00877d80
pub fn fn_00877d80(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0087_7df0, fn_00877df0(e, this));
    e.mem.set_u32(this.addr(), 0x0108_2f24);
    e.mem.set_u32(this.addr() + 4, 0);
    this
}

// Typed from 00877db0
pub fn fn_00877db0(e: &mut Engine, this: Ptr) -> Ptr {
    for word in 0..9 {
        e.mem.set_u32(this.addr() + word * 4, 0);
    }
    this
}

// Typed from 00877df0
pub fn fn_00877df0(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0x0108_2f44);
    this
}

// Typed from 00877e10
pub fn fn_00877e10(e: &mut Engine, this: Ptr<NiTArray>, index: u32, value_slot: u32) -> u32 {
    let capacity = e.get(this, NiTArray::m_usMaxSize) as u32;
    if index >= capacity {
        let grow_by = e.get(this, NiTArray::m_usGrowBy) as u32;
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(this),
                crate::word_as(grow_by.wrapping_add(index))
            )
        );
    }
    typed_call!(FAMILY, 0x0087_7e50, fn_00877e50(e, this, index, value_slot));
    index
}

// Typed from 00877e50
#[allow(clippy::cast_possible_truncation)] // The 16-bit size store, as the exe's.
pub fn fn_00877e50(e: &mut Engine, this: Ptr<NiTArray>, index: u32, value_slot: u32) {
    let null: u32 = e.global(0x0101_1d78);
    let value = e.mem.u32(value_slot);
    let size = e.get(this, NiTArray::m_usSize) as u32;
    let base = e.get(this, NiTArray::m_pBase);
    let element = base.wrapping_add(index.wrapping_mul(4));
    let count = e.get(this, NiTArray::m_usESize);
    if index >= size {
        e.set(this, NiTArray::m_usSize, index.wrapping_add(1) as u16);
        if value != null {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if value != null {
        if e.mem.u32(element) == null {
            e.set(this, NiTArray::m_usESize, count.wrapping_add(1));
        }
    } else if e.mem.u32(element) != null {
        e.set(this, NiTArray::m_usESize, count.wrapping_sub(1));
    }
    e.mem.set_u32(element, value);
}

// Typed from 00877f10
pub fn fn_00877f10(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ptr {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_4920,
        crate::magic::lifecycle::effectitem_construct(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
    e.mem.set_u32(this.addr(), 0x0108_39ac);
    let collection = typed_call!(FAMILY, 0x0087_7950, fn_00877950(e));
    e.vcall(collection, 4, &args![this]);
    this
}

// Typed from 00877f90
pub fn fn_00877f90(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0087_7fc0,
        crate::main_unit::misc_018::setting_t_reg_setting_collection_destruct(
            e,
            crate::word_as(this)
        )
    );
    if flags & 1 != 0 {
        e.call(FREE_OBJECT, &args![this]);
    }
    this
}
// Typed from 00876ad0
pub fn fn_00876ad0(e: &mut Engine, buffer: u32) {
    e.with_stack(0x300, |e, frame| {
        let frame = frame.addr();
        let folder = frame;
        let default_file = frame + 0x110;
        let mut ok = true;
        let first: u32 = e.global(0x011a_2ff4);
        e.call(0x0040_6d00, &args![buffer, 0x104u32, 0x0108_2dc4u32, first]);
        if e.call(
            0x00fd_f0c4,
            &args![0x0105_d548u32, 0x0108_2dacu32, 1u32, buffer],
        )
        .u32()
            == 0
        {
            ok = false;
        }
        let second: u32 = e.global(0x011a_2ff0);
        e.call(
            0x0040_6d00,
            &args![buffer, 0x104u32, 0x0108_2dc4u32, second],
        );
        if ok
            && e.call(
                0x00fd_f0c4,
                &args![0x0105_d548u32, 0x0108_2dacu32, 1u32, buffer],
            )
            .u32()
                == 0
        {
            ok = false;
        }
        if ok {
            e.mem.set_u8(buffer, 0);
            e.call(0x00fd_f274, &args![0u32, 0x1cu32, 0u32, 0u32, folder]);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(folder),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2da0)
                )
            );
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            let target = typed_call!(
                crate::main_unit::FAMILY,
                0x0086_d480,
                crate::main_unit::unit::fn_0086d480(e)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(target),
                    0x104u32,
                    crate::word_as(folder)
                )
            );
            e.call(0x00fd_f274, &args![0u32, 5u32, 0u32, 0u32, folder]);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(folder),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2d94)
                )
            );
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(folder),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2d88)
                )
            );
            e.call(0x00fd_f0b8, &args![folder, 0u32]);
            let target = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c110,
                crate::cell_refs::fields::renderer_return_constant_1(e)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(target),
                    0x104u32,
                    crate::word_as(folder)
                )
            );
        } else {
            let target = typed_call!(
                crate::main_unit::FAMILY,
                0x0086_d480,
                crate::main_unit::unit::fn_0086d480(e)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(target),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2d84)
                )
            );
            let target = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c110,
                crate::cell_refs::fields::renderer_return_constant_1(e)
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(target),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2d84)
                )
            );
        }
        let source = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c110,
            crate::cell_refs::fields::renderer_return_constant_1(e)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                0x104u32,
                crate::word_as(source)
            )
        );
        let name: u32 = e.global(0x011a_2ff0);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                0x104u32,
                crate::word_as(name)
            )
        );
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00c3_bb80,
            crate::dispatch::answers::handler_path(e)
        );
        e.call(0x00fd_f0d4, &args![value]);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00c3_bbd0,
            crate::dispatch::answers::second_handler_path(e)
        );
        e.call(0x00fd_f0d4, &args![value]);
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00c3_bc20,
            crate::dispatch::answers::third_handler_path(e)
        );
        e.call(0x00fd_f0d4, &args![value]);
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_bf05,
            crate::crt::stdio::access(e, crate::word_as(buffer), 0u32)
        ) == -1
        {
            typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(default_file),
                    0x104u32,
                    engine_core::Ptr::new(0x0108_2d70)
                )
            );
            e.call(0x00fd_f1b8, &args![default_file, buffer, 1u32]);
        }
    });
}
