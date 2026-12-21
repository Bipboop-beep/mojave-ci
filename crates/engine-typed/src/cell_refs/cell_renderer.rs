use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};
/// The two renderer words passed first to it.
const SHADER_MANAGER_WORD_A: u32 = 0x0118_9468;
const SHADER_MANAGER_WORD_B: u32 = 0x0118_946c;
/// `00717e50`: `this + 4`.
const ADAPTER_SECOND_NAME: u32 = 0x0071_7e50;
const IMPORT_GET_CLASS_LONG: u32 = 0x00fd_f2ec;
const IMPORT_GET_WINDOW_LONG: u32 = 0x00fd_f2e8;
const IMPORT_ADJUST_WINDOW_RECT: u32 = 0x00fd_f310;
const IMPORT_SET_WINDOW_POS: u32 = 0x00fd_f2a4;
const IMPORT_GET_SYSTEM_METRICS: u32 = 0x00fd_f2b0;
const IMPORT_LOAD_LIBRARY: u32 = 0x00fd_f0b0;
const IMPORT_GET_PROC_ADDRESS: u32 = 0x00fd_f0ac;
const IMPORT_FREE_LIBRARY: u32 = 0x00fd_f0a8;
const INTERFACE_SHUTDOWN: u32 = 0x0070_2330;
const INTERFACE_INIT: u32 = 0x0070_2250;
const AFTER_RESIZE_F: u32 = 0x0070_22c0;
const AFTER_RESIZE_G: u32 = 0x0070_53f0;
/// `0.75` (`double`): the 4:3 height-to-width ratio.
const FOUR_BY_THREE: u32 = 0x0101_de30;
/// `"Failed to Recreate Gamebryo Render in desired dimensions."`.
const MESSAGE_RECREATE: u32 = 0x0102_15c4;
const SM_CXSCREEN: u32 = 0;
const SM_CYSCREEN: u32 = 1;
/// `GetClassLongA` index `-8` and `GetWindowLongA` index `-16`.
const CLASS_LONG_INDEX: i32 = -8;
const WINDOW_STYLE_INDEX: i32 = -0x10;
/// Flags (`0x40`) of the `SetWindowPos` calls.
const SET_WINDOW_POS_FLAGS: u32 = 0x40;
/// `"iSize H:Display"`.
const I_SIZE_H: u32 = 0x011c_718c;
/// `"fGamma:Display"`.
const F_GAMMA: u32 = 0x011c_71ac;
/// The renderer's smart pointer.
const RENDERER_POINTER: u32 = 0x011c_73b4;
/// `"iSize W:Display"`.
const I_SIZE_W: u32 = 0x011c_73dc;
/// `"bForce1XShaders:Display"`.
const B_FORCE_1X_SHADERS: u32 = 0x011c_74e0;
/// `"iLocation X:Display"`.
const I_LOCATION_X: u32 = 0x011c_75d4;
/// `"iLocation Y:Display"`.
const I_LOCATION_Y: u32 = 0x011c_7654;
/// The window the renderer draws to (the parent itself when full screen).
const RENDER_WINDOW: u32 = 0x011c_6fbc;
/// Window and back buffer width and height.
const RENDER_WIDTH: u32 = 0x0118_947c;
const RENDER_HEIGHT: u32 = 0x0118_9480;
/// Gamma last applied, its "changed" flag and the copy next to the shader
/// constants.
const GAMMA: u32 = 0x0118_945c;
const GAMMA_CHANGED: u32 = 0x011c_6fb8;
/// Set when the render window is not 4:3.
const NOT_FOUR_BY_THREE: u32 = 0x011c_70eb;
/// Byte tested before the object at `renderer + 0x288` is adjusted at the
/// end of the renderer set-up.
const RENDER_TARGET_ADJUST_FLAG: u32 = 0x011c_6fba;
/// Flag byte at `011c70ec` and its copy; the offscreen rectangle it enables.
const OFFSCREEN_ENABLED: u32 = 0x011c_70ec;
/// Pixel width / height requested for the display-mode change (`004dc360`).
const REQUESTED_WIDTH: u32 = 0x011c_70e0;
const REQUESTED_HEIGHT: u32 = 0x011c_70e4;
/// The window object whose `+8` is the native handle (`0044ddc0`).
const WINDOW_OBJECT: u32 = 0x011d_ea0c;
/// Movie player stopped by `004dc360` (`MoviePlayer::Stop`, Xbox PDB).
const MOVIE_PLAYER: u32 = 0x0126_fac4;

/// The `int` value getter (`004503f0`).
fn setting_value(e: &mut Engine, setting: u32) -> i32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_03f0,
        crate::cell_refs::methods::tes_query_setting_value_address_int(e, crate::word_as(setting))
    )
    .into_ret()
    .i32()
}

/// Places and sizes the window as `Renderer::Init` and `004dc360` do:
/// `AdjustWindowRect` for the client size `(right, bottom)` with the style
/// of `window` and the menu flag of the render window's class, then
/// `SetWindowPos` at (`iLocation X`, `iLocation Y`).
fn place_window(e: &mut Engine, window: u32, right: i32, bottom: i32) {
    e.with_stack(16, |e, rect| {
        e.mem.set_i32(rect.addr(), 0);
        e.mem.set_i32(rect.addr() + 4, 0);
        e.mem.set_i32(rect.addr() + 8, right);
        e.mem.set_i32(rect.addr() + 12, bottom);
        let render_window = e.global::<u32>(RENDER_WINDOW);
        let menu = e
            .call(
                IMPORT_GET_CLASS_LONG,
                &args![render_window, CLASS_LONG_INDEX],
            )
            .u32();
        let style = e
            .call(IMPORT_GET_WINDOW_LONG, &args![window, WINDOW_STYLE_INDEX])
            .u32();
        e.call(IMPORT_ADJUST_WINDOW_RECT, &args![rect, style, menu]);
        let left = e.mem.i32(rect.addr());
        let top = e.mem.i32(rect.addr() + 4);
        let right = e.mem.i32(rect.addr() + 8);
        let bottom = e.mem.i32(rect.addr() + 12);
        let width = right.wrapping_sub(left);
        let height = bottom.wrapping_sub(top);
        let y = setting_value(e, I_LOCATION_Y);
        let x = setting_value(e, I_LOCATION_X);
        e.call(
            IMPORT_SET_WINDOW_POS,
            &args![window, 0u32, x, y, width, height, SET_WINDOW_POS_FLAGS],
        );
    });
}

// Typed from 004dc120
/// `004dc160(selector)` followed by `00717e50` (`+4`) when it found a
/// device information object, null otherwise.
pub fn fn_004dc120(e: &mut Engine, this: Ptr, selector: u32) -> Ptr {
    let info = e
        .inline_helper()
        .call(0x004d_c160, &args![this, selector])
        .ptr::<()>();
    if info.is_null() {
        Ptr::NULL
    } else {
        e.call_as(ADAPTER_SECOND_NAME, &args![info])
    }
}

// Typed from 004dc360
/// Changes the display mode to `011c70e0` x `011c70e4` on a running
/// renderer: stops the movie, resizes the renderer through `00e73eb0`, moves
/// the window (or records the failure with `004dc330`) and re-initializes
/// the interface. Does nothing without a renderer or a requested size.
pub fn fn_004dc360(e: &mut Engine) {
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32()
        == 0
    {
        return;
    }
    let requested_width = e.global::<i32>(REQUESTED_WIDTH);
    let requested_height = e.global::<i32>(REQUESTED_HEIGHT);
    if requested_width == 0 || requested_height == 0 {
        return;
    }
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b6_31d0,
        crate::dispatch::unplaced_b_g4_a::fn_00b631d0(e, crate::word_as(accumulator))
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(I_SIZE_W),
            crate::word_as(requested_width)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(I_SIZE_H),
            crate::word_as(requested_height)
        )
    );
    // FILD / FIDIV: signed 32-bit operands.
    let ratio = requested_height as f64 / requested_width as f64;
    let four_by_three: f64 = e.global(FOUR_BY_THREE);
    e.set_global(NOT_FOUR_BY_THREE, (ratio != four_by_three) as u8);
    let movie_player = e.global::<u32>(MOVIE_PLAYER);
    typed_call!(
        crate::draw::FAMILY,
        0x00ec_25e0,
        crate::draw::movie::stop(e, crate::word_as(movie_player))
    );
    e.call(INTERFACE_SHUTDOWN, &args![]);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c560,
        crate::cell_refs::methods::renderer_read_global(e)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c590,
        crate::cell_refs::methods::renderer_read_global_2(e)
    );
    let renderer = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x004d_c540,
        crate::scene::frame::assign_at_8(e, crate::word_as(renderer), crate::word_as(0u32))
    );
    let renderer = typed_call!(
        crate::forms::FAMILY,
        0x004b_c3f0,
        crate::forms::methods::read_global_global_pointer_slot(e)
    )
    .into_ret()
    .u32();
    let rebuilt = typed_call!(
        crate::shader::FAMILY,
        0x00e7_3eb0,
        crate::shader::dx9_renderer_ops::recreate(
            e,
            crate::word_as(renderer),
            crate::word_as(requested_width),
            crate::word_as(requested_height)
        )
    )
    .into_ret()
    .u32()
        != 0;
    if rebuilt {
        let window_object = e.global::<u32>(WINDOW_OBJECT);
        let window = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, window_object));
        let right = setting_value(e, I_SIZE_W);
        let bottom = setting_value(e, I_SIZE_H);
        place_window(e, window, right, bottom);
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_RECREATE))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a6_2030,
        crate::dispatch::unplaced_b_g2::texture_palette_clear_all(e)
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_78a0,
        crate::shader::manager::restore_device(e)
    );
    let accumulator = typed_call!(
        crate::render::FAMILY,
        0x00b4_f5c0,
        crate::render::passes::shader_accumulator(e)
    )
    .into_ret()
    .u32();
    let renderer = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, RENDERER_POINTER)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004d_c540,
        crate::scene::frame::assign_at_8(e, crate::word_as(renderer), crate::word_as(accumulator))
    );
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::culling::FAMILY,
        0x00c5_2520,
        crate::culling::scene_graph::reset_port(e, crate::word_as(object))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c5c0,
        crate::cell_refs::components::renderer_invoke_menu_scene_graph(e)
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c650,
        crate::cell_refs::components::renderer_invoke_menu_3d_scene_graph(e)
    );
    e.call(INTERFACE_INIT, &args![0u32]);
    e.call(AFTER_RESIZE_F, &args![]);
    e.call(AFTER_RESIZE_G, &args![]);
}
/// Eyefinity flags (`004de070` returns the first, `004de080` both).
const EYEFINITY_FLAG: u32 = 0x011c_70ed;
const EYEFINITY_SECOND_FLAG: u32 = 0x011c_70ee;
/// `00446e10`: the `bFull Screen:Display` byte (through `00408d60`).
const FULL_SCREEN_MODE: u32 = 0x0044_6e10;
/// `0.01` (the `float` widened to `double`), `1.25` and `1.3333334` (the
/// `float` widened), all `double`.
const ASPECT_TOLERANCE: u32 = 0x0101_6408;
const ASPECT_FIVE_BY_FOUR: u32 = 0x0102_1798;
const ASPECT_FOUR_BY_THREE: u32 = 0x0102_1790;
/// Error texts of `004dc710`.
const MESSAGE_NO_DEVICE: u32 = 0x0102_1610;
const MESSAGE_BAD_ADAPTER: u32 = 0x0102_1634;
const MESSAGE_NO_WINDOWED: u32 = 0x0102_17a0;
const MESSAGE_RESOLUTION: u32 = 0x0102_16f8;
const MESSAGE_SHADER_VERSIONS: u32 = 0x0102_1698;
const MESSAGE_NO_HARDWARE_TL: u32 = 0x0102_1660;
/// Device-capability words of the hardware device information (`+0x1C`
/// flags, `+0xC4` and `+0xCC` the vertex and pixel shader versions).
const CAPS_FLAGS_OFFSET: u32 = 0x1c;
const CAPS_VERTEX_SHADER_OFFSET: u32 = 0xc4;
const CAPS_PIXEL_SHADER_OFFSET: u32 = 0xcc;

// Typed from 004dc710
/// Prepares the display mode for `Renderer::Init` (cdecl; its argument is
/// not read). Needs the adapter list and the adapter of `iAdapter`
/// (otherwise an error text through `004dc330` and false); a windowed game
/// needs a windowed-capable adapter (`004dcd30(1)`). Full screen, it walks
/// the adapter's display modes from the last: a mode of at least 32 bits in
/// the display format is taken at once when windowed, or when it matches
/// the requested size with an aspect ratio within 0.01 of the screen's
/// (or the screen is 5:4 and the mode 4:3); else the nearest larger mode is
/// remembered, whose size then becomes the render size (`OFFSCREEN_ENABLED`
/// set), or an error text when there is none. Then the hardware device
/// information must offer hardware T&L and the shader versions the shader
/// manager needs (`004dcd90`, `004dcd80`), whose versions it stores; with
/// shaders off (`bUse Shaders:Display`) or no device information the
/// versions are 0 and the shader manager is configured directly
/// (`00b4f710`). Returns whether the mode can be used.
pub fn fn_004dc710(e: &mut Engine, _unused_1: u32) -> u8 {
    let mut found = 0u8;
    let screen_width = e.call(IMPORT_GET_SYSTEM_METRICS, &args![SM_CXSCREEN]).u32();
    let screen_height = e.call(IMPORT_GET_SYSTEM_METRICS, &args![SM_CYSCREEN]).u32();
    let screen_aspect = x87_store32(x87_div(f64::from(screen_width), f64::from(screen_height)));
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_ce30,
        crate::cell_refs::methods::renderer_initialize_globals(e)
    ) == 0
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_NO_DEVICE))
        );
        return found;
    }
    let adapter_index = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_c210,
        crate::cell_refs::components::renderer_query_i_adapter(e)
    ) as u32;
    let adapter = typed_call!(
        crate::cell_refs::FAMILY,
        0x004d_cdb0,
        crate::cell_refs::operations::renderer_query_adapter_list_pointer(
            e,
            crate::word_as(adapter_index)
        )
    )
    .into_ret()
    .u32();
    if adapter == 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c330,
            crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_BAD_ADAPTER))
        );
        return found;
    }
    let adapter = Ptr::<()>::new(adapter);
    found = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6e10,
        crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
    );
    if found == 0 {
        found = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_cd30,
            crate::cell_refs::operations::renderer_query_in_order(
                e,
                crate::word_as(adapter),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u8();
        if found == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c330,
                crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_NO_WINDOWED))
            );
        }
    }
    if found != 0 {
        found = 0;
        let mut index = u32::from(
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_cce0,
                crate::cell_refs::lifecycle::renderer_query_callee(e, crate::word_as(adapter))
            )
            .into_ret()
            .u16(),
        );
        let mut best = index.wrapping_add(1);
        // A local the code compares mode heights with; never set but to 0.
        let floor = 0u32;
        let tolerance = e.global::<f64>(ASPECT_TOLERANCE);
        let near = |e: &mut Engine, bits: u32| -> bool {
            let distance = typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(x87_quiet_bits(bits)))
            )
            .into_ret()
            .st0;
            distance < tolerance
        };
        loop {
            let previous = index;
            index = index.wrapping_sub(1);
            if previous == 0 || found != 0 {
                break;
            }
            let mode = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_cd00,
                crate::cell_refs::components::renderer_get_step(
                    e,
                    crate::word_as(adapter),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .u32();
            if e.mem.u32(mode.wrapping_add(8)) < 0x20 {
                continue;
            }
            let format = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c270,
                crate::cell_refs::fields::renderer_read_renderer_arg_5(e)
            );
            let format = e
                .inline_helper()
                .call(0x004d_cbe0, &engine_core::args![format])
                .u32();
            if e.mem.u32(mode.wrapping_add(0xc)) != format {
                continue;
            }
            if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6e10,
                crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
            ) == 0
            {
                found = 1;
                break;
            }
            let mode_width = e.mem.u32(mode);
            let mode_height = e.mem.u32(mode.wrapping_add(4));
            let aspect = x87_store32(x87_div(f64::from(mode_width), f64::from(mode_height)));
            let five_by_four = e.global::<f64>(ASPECT_FIVE_BY_FOUR);
            let four_by_three = e.global::<f64>(ASPECT_FOUR_BY_THREE);
            let difference = x87_store32(x87_sub(x87_load32(aspect), x87_m32(screen_aspect)));
            let matched = if near(e, difference) {
                true
            } else {
                let difference = x87_store32(x87_sub(x87_load32(screen_aspect), five_by_four));
                if near(e, difference) {
                    let difference = x87_store32(x87_sub(x87_load32(aspect), four_by_three));
                    near(e, difference)
                } else {
                    false
                }
            };
            if matched {
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c1f0,
                    crate::cell_refs::fields::renderer_read_render_width(e)
                ) as u32
                    == e.mem.u32(mode)
                    && engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_c200,
                        crate::cell_refs::fields::renderer_read_render_height(e)
                    ) as u32
                        == e.mem.u32(mode.wrapping_add(4))
                {
                    found = 1;
                    break;
                }
                if engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_6e10,
                    crate::cell_refs::methods::modelloader_query_setting_value_pointer(e)
                ) != 0
                    && engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_c1f0,
                        crate::cell_refs::fields::renderer_read_render_width(e)
                    ) as u32
                        == e.mem.u32(mode)
                {
                    let difference = x87_store32(x87_sub(x87_load32(aspect), five_by_four));
                    let other_ratio = if near(e, difference) {
                        let difference = x87_store32(x87_sub(x87_load32(aspect), four_by_three));
                        !near(e, difference)
                    } else {
                        true
                    };
                    if other_ratio
                        && e.mem.u32(mode.wrapping_add(4))
                            > engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x004d_c200,
                                crate::cell_refs::fields::renderer_read_render_height(e)
                            ) as u32
                        && (best
                            > u32::from(
                                typed_call!(
                                    crate::cell_refs::FAMILY,
                                    0x004d_cce0,
                                    crate::cell_refs::lifecycle::renderer_query_callee(
                                        e,
                                        crate::word_as(adapter)
                                    )
                                )
                                .into_ret()
                                .u16(),
                            )
                            || e.mem.u32(mode.wrapping_add(4)) > floor)
                    {
                        best = index;
                    }
                }
            } else if engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c1f0,
                crate::cell_refs::fields::renderer_read_render_width(e)
            ) as u32
                == e.mem.u32(mode)
                && engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c200,
                    crate::cell_refs::fields::renderer_read_render_height(e)
                ) <= e.mem.u32(mode.wrapping_add(4)) as i32
                && best
                    > u32::from(
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004d_cce0,
                            crate::cell_refs::lifecycle::renderer_query_callee(
                                e,
                                crate::word_as(adapter)
                            )
                        )
                        .into_ret()
                        .u16(),
                    )
            {
                best = index;
            }
        }
        if found == 0
            && best
                > u32::from(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_cce0,
                        crate::cell_refs::lifecycle::renderer_query_callee(
                            e,
                            crate::word_as(adapter)
                        )
                    )
                    .into_ret()
                    .u16(),
                )
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c330,
                crate::cell_refs::methods::renderer_clear(e, crate::word_as(MESSAGE_RESOLUTION))
            );
        } else if found == 0
            && best
                <= u32::from(
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_cce0,
                        crate::cell_refs::lifecycle::renderer_query_callee(
                            e,
                            crate::word_as(adapter)
                        )
                    )
                    .into_ret()
                    .u16(),
                )
        {
            let mode = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_cd00,
                crate::cell_refs::components::renderer_get_step(
                    e,
                    crate::word_as(adapter),
                    crate::word_as(best)
                )
            )
            .into_ret()
            .u32();
            let width = e.mem.u32(mode);
            e.set_global(RENDER_WIDTH, width);
            let mode = typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_cd00,
                crate::cell_refs::components::renderer_get_step(
                    e,
                    crate::word_as(adapter),
                    crate::word_as(best)
                )
            )
            .into_ret()
            .u32();
            let height = e.mem.u32(mode.wrapping_add(4));
            e.set_global(RENDER_HEIGHT, height);
            found = 1;
            e.set_global(OFFSCREEN_ENABLED, 1u8);
        }
    }
    if found != 0 {
        found = 0;
        let caps = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c120,
            crate::cell_refs::cell_renderer::fn_004dc120(
                e,
                crate::word_as(adapter),
                crate::word_as(1)
            )
        )
        .into_ret()
        .ptr::<()>()
        .addr();
        if caps != 0
            && engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004d_cda0,
                crate::dispatch::forward::renderer_forward_setting_bool_value(e)
            ) as u8
                != 0
        {
            let flags = e.mem.u32(caps.wrapping_add(CAPS_FLAGS_OFFSET));
            found = u8::from(flags & 0x1_0000 != 0);
            if found != 0 {
                let vertex = e.mem.u32(caps.wrapping_add(CAPS_VERTEX_SHADER_OFFSET)) & 0xffff;
                let ok = if vertex
                    < engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_cd90,
                        crate::cell_refs::fields::renderer_read_shader_manager_word_b(e)
                    ) {
                    false
                } else {
                    let pixel = e.mem.u32(caps.wrapping_add(CAPS_PIXEL_SHADER_OFFSET)) & 0xffff;
                    pixel
                        >= engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004d_cd80,
                            crate::cell_refs::fields::renderer_read_shader_manager_word_a(e)
                        )
                };
                found = u8::from(ok);
                if ok {
                    let vertex = e.mem.u32(caps.wrapping_add(CAPS_VERTEX_SHADER_OFFSET)) & 0xffff;
                    e.set_global(SHADER_MANAGER_WORD_B, vertex);
                    let pixel = e.mem.u32(caps.wrapping_add(CAPS_PIXEL_SHADER_OFFSET)) & 0xffff;
                    e.set_global(SHADER_MANAGER_WORD_A, pixel);
                } else {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004d_c330,
                        crate::cell_refs::methods::renderer_clear(
                            e,
                            crate::word_as(MESSAGE_SHADER_VERSIONS)
                        )
                    );
                }
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c330,
                    crate::cell_refs::methods::renderer_clear(
                        e,
                        crate::word_as(MESSAGE_NO_HARDWARE_TL)
                    )
                );
            }
            let flags = e.mem.u32(caps.wrapping_add(CAPS_FLAGS_OFFSET));
            let patches = u32::from(flags & 0x100_0000 != 0);
            let many = u32::from(
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c2b0,
                    crate::cell_refs::components::renderer_query_i_n_patches(e)
                ) > 1,
            );
            e.set_global(RENDER_TARGET_ADJUST_FLAG, (patches & many) as u8);
        } else {
            e.set_global(SHADER_MANAGER_WORD_B, 0u32);
            e.set_global(SHADER_MANAGER_WORD_A, 0u32);
            let force = typed_call!(
                crate::game_update::FAMILY,
                0x0040_8d60,
                crate::game_update::readers::setting_byte(e, crate::word_as(B_FORCE_1X_SHADERS))
            )
            .into_ret()
            .u32();
            let force = u32::from(e.mem.u8(force));
            let word_b: u32 = e.global(SHADER_MANAGER_WORD_B);
            let word_a: u32 = e.global(SHADER_MANAGER_WORD_A);
            typed_call!(
                crate::shader::FAMILY,
                0x00b4_f710,
                crate::shader::manager::configure_device(
                    e,
                    crate::word_as(word_a),
                    crate::word_as(word_b),
                    crate::word_as(force),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            if engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004d_cda0,
                crate::dispatch::forward::renderer_forward_setting_bool_value(e)
            ) as u8
                == 0
            {
                found = 1;
            }
        }
    }
    found
}

// Typed from 004dd150
/// `powf` (Ghidra's name; no map name; cdecl): both `float`s widened to
/// `double` for `_pow` (`00ec9ac0`), the result stored to a `float` and
/// returned in ST0.
pub fn fn_004dd150(e: &mut Engine, base: f32, exponent: f32) -> f32 {
    let base = x87_load32(base.to_bits());
    let exponent = x87_load32(exponent.to_bits());
    let result = typed_call!(
        crate::crt::FAMILY,
        0x00ec_9ac0,
        crate::crt::math_a::pow(e, base, exponent)
    )
    .into_ret()
    .st0;
    f32::from_bits(x87_quiet_bits(x87_store32(result)))
}

// ---- The Eyefinity query (batch b000s) -------------------------------------

/// `004dd240` (this unit, called by address until it is translated): the
/// address the query gives `ADL_Main_Control_Create` as its callback, and
/// that it calls itself (`cdecl`, a size) for the blocks it fills.
const ADL_ALLOCATE: u32 = 0x004d_d240;
/// `"atiadlxx.dll"`, and `"atiadlxy.dll"` when that one does not load.
const ADL_LIBRARY: u32 = 0x0102_18dc;
const ADL_LIBRARY_FALLBACK: u32 = 0x0102_18cc;
/// The names the query looks up in the library, in its order (read in
/// Ghidra).
const ADL_MAIN_CONTROL_CREATE: u32 = 0x0102_18b4;
const ADL_MAIN_CONTROL_DESTROY: u32 = 0x0102_1898;
const ADL_ADAPTER_NUMBER_OF_ADAPTERS_GET: u32 = 0x0102_1874;
const ADL_ADAPTER_ADAPTER_INFO_GET: u32 = 0x0102_1858;
const ADL_DISPLAY_SLS_MAP_INDEX_GET: u32 = 0x0102_183c;
const ADL_DISPLAY_SLS_MAP_CONFIG_GET: u32 = 0x0102_181c;
const ADL_DISPLAY_MODES_GET: u32 = 0x0102_1804;
const ADL_DISPLAY_DISPLAY_MAP_CONFIG_GET: u32 = 0x0102_17e0;
/// Bytes of one adapter record the adapter-info call fills: the adapter's
/// index word at +4, the display index compared at +0x620.
const ADAPTER_RECORD_SIZE: u32 = 0x624;
/// Bytes of one entry of the array the query fills for its caller.
const DISPLAY_ENTRY_SIZE: u32 = 0x2c;
/// The query's stack frame below its frame pointer (`SUB ESP,0x10c`); the
/// slots the code passes by address, named by their offset below the frame
/// pointer as the disassembly addresses them.
const QUERY_FRAME: u32 = 0x10c;
const SLOT_ADAPTER_COUNT: u32 = 0x1c;
const SLOT_ADAPTER_RECORDS: u32 = 0x74;
const SLOT_DISPLAY_MAP_COUNT: u32 = 0x34;
const SLOT_DISPLAY_MAPS: u32 = 0x18;
const SLOT_TARGET_COUNT: u32 = 0xf8;
const SLOT_TARGETS: u32 = 0x10;
const SLOT_SLS_MAP_INDEX: u32 = 0x40;
/// The 0x50-byte SLS map record (its first word cleared by the code, the
/// other 0x4c bytes by `memset`); its words +0x10 (the rows: they divide
/// the height) and +0x14 (the columns: they divide the width).
const SLOT_SLS_MAP: u32 = 0xf0;
const SLOT_SLS_MAP_ROWS: u32 = 0xe0;
const SLOT_SLS_MAP_COLUMNS: u32 = 0xdc;
const SLOT_SLS_TARGET_COUNT: u32 = 0x64;
const SLOT_SLS_TARGETS: u32 = 0x98;
const SLOT_NATIVE_MODE_COUNT: u32 = 0x94;
const SLOT_NATIVE_MODES: u32 = 0x54;
const SLOT_BEZEL_MODE_COUNT: u32 = 0x60;
const SLOT_BEZEL_MODES: u32 = 0x84;
const SLOT_TRANSIENT_MODE_COUNT: u32 = 0x0c;
const SLOT_TRANSIENT_MODES: u32 = 0x3c;
const SLOT_OFFSET_COUNT: u32 = 0x5c;
const SLOT_OFFSETS: u32 = 0x2c;
const SLOT_MODE_COUNT: u32 = 0x08;
const SLOT_MODES: u32 = 0x70;

/// One bit per display target, as `SHL reg,CL` makes it (the count taken
/// modulo 32).
fn target_bit(target: i32) -> u32 {
    1u32.wrapping_shl(target as u32)
}

// Typed from 004dd2c0
/// Unnamed in the engine map (`renderer.cpp`): the Eyefinity (ADL) query for
/// one display, `cdecl`: display index, a 6-word description, the target
/// count word and the word that receives the entry array. Answers 1 or 0.
///
/// A null description, count or array word answers 0. The ADL library
/// (`atiadlxx.dll`, else `atiadlxy.dll`) is loaded and its eight entry
/// points looked up; a missing library or entry point, a failing
/// `ADL_Main_Control_Create` (given `004dd240` and 1),
/// `ADL_Adapter_NumberOfAdapters_Get` or `ADL_Adapter_AdapterInfo_Get`, no
/// adapters or no adapter block answer 0 at once (nothing released). The
/// adapter whose record has the display index gets its display map
/// (`ADL_Display_DisplayMapConfig_Get`, failing: result 0); with at least two
/// targets its SLS map (`ADL_Display_SLSMapIndex_Get`; failing, or fewer
/// targets, ends the search keeping result 1) and the map's configuration
/// (`ADL_Display_SLSMapConfig_Get`, failing: 0). The target count must be the
/// map's rows times columns (else 0). Per target, its modes
/// (`ADL_Display_Modes_Get`; failing marks the target failed) are matched
/// against the native modes, then the bezel modes (which sets the bezel
/// flag); a matched target gets its entry (the array allocated and cleared on
/// first use): its SLS column and row, its size (the mode's size divided by
/// columns and rows, swapped when the mode's orientation is neither 0 nor
/// 180), its position, its visible rectangle (from the SLS offsets for bezel
/// modes, else the same), and +0x28 set for the target at the middle-left
/// column (1 for 3 or 4 columns, 2 for 5 or 6, else 0) of the last row. Then
/// the description (1, columns, rows, the width and height, 1 at +0x14 for
/// bezel modes) and the count are written. Failed targets get entries
/// derived from the first target that did not fail. Every ADL block is
/// released (`004dd270`), `ADL_Main_Control_Destroy` runs (looked up again)
/// and the library is freed; on failure the array is released, the count
/// cleared and the description's first word cleared.
///
/// The "found" word (`EBP-4`), the rotated and bezel flags are never reset
/// between targets, and the SLS-target and bezel-mode indexes keep their
/// last values, as in the exe.
pub fn fn_004dd2c0(
    e: &mut Engine,
    display_index: u32,
    info: Ptr,
    count_out: Ptr,
    entries_out: Ptr,
) -> i32 {
    e.with_stack(QUERY_FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + QUERY_FRAME - offset;
        let word = |e: &Engine, offset: u32| e.mem.u32(at(offset));
        // The code clears every local first; the frame is zero already except
        // for the SLS map record, which it clears with memset.
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(at(SLOT_SLS_MAP - 4)),
                crate::word_as(0u32),
                crate::word_as(0x4cu32)
            )
        );
        if info.is_null() || count_out.is_null() || entries_out.is_null() {
            return 0;
        }
        let mut module = e.call(IMPORT_LOAD_LIBRARY, &args![ADL_LIBRARY]).u32();
        if module == 0 {
            module = e
                .call(IMPORT_LOAD_LIBRARY, &args![ADL_LIBRARY_FALLBACK])
                .u32();
        }
        if module == 0 {
            return 0;
        }
        let look_up =
            |e: &mut Engine, name: u32| e.call(IMPORT_GET_PROC_ADDRESS, &args![module, name]).u32();
        let create = look_up(e, ADL_MAIN_CONTROL_CREATE);
        let destroy = look_up(e, ADL_MAIN_CONTROL_DESTROY);
        let number_of_adapters = look_up(e, ADL_ADAPTER_NUMBER_OF_ADAPTERS_GET);
        let adapter_info = look_up(e, ADL_ADAPTER_ADAPTER_INFO_GET);
        let sls_map_index = look_up(e, ADL_DISPLAY_SLS_MAP_INDEX_GET);
        let sls_map_config = look_up(e, ADL_DISPLAY_SLS_MAP_CONFIG_GET);
        let display_modes = look_up(e, ADL_DISPLAY_MODES_GET);
        let display_map_config = look_up(e, ADL_DISPLAY_DISPLAY_MAP_CONFIG_GET);
        if [
            create,
            destroy,
            number_of_adapters,
            adapter_info,
            sls_map_index,
            sls_map_config,
            display_modes,
            display_map_config,
        ]
        .contains(&0)
        {
            return 0;
        }
        if e.call(create, &args![ADL_ALLOCATE, 1u32]).u32() != 0 {
            return 0;
        }
        if e.call(number_of_adapters, &args![at(SLOT_ADAPTER_COUNT)])
            .u32()
            != 0
        {
            return 0;
        }
        if word(e, SLOT_ADAPTER_COUNT) == 0 {
            return 0;
        }
        let records_size = word(e, SLOT_ADAPTER_COUNT).wrapping_mul(ADAPTER_RECORD_SIZE);
        let records = typed_call!(
            crate::dispatch::FAMILY,
            0x004d_d240,
            crate::dispatch::forward::renderer_forward(e, crate::word_as(records_size))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(at(SLOT_ADAPTER_RECORDS), records);
        if records == 0 {
            return 0;
        }
        let records_size = word(e, SLOT_ADAPTER_COUNT).wrapping_mul(ADAPTER_RECORD_SIZE);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(records),
                crate::word_as(0u32),
                crate::word_as(records_size)
            )
        );
        let records_size = word(e, SLOT_ADAPTER_COUNT).wrapping_mul(ADAPTER_RECORD_SIZE);
        if e.call(adapter_info, &args![records, records_size]).u32() != 0 {
            return 0;
        }

        let mut result: i32 = 1;
        let mut found = 0u32;
        let mut bezel = 0u32;
        let mut rotated = 0u32;
        let mut matched = 0u32;
        let mut failed = 0u32;
        let mut width = 0u32;
        let mut height = 0u32;
        let mut middle_column = 0u32;
        let mut last_row = 0u32;
        let mut entry = 0u32;
        let mut sls_target: i32;
        let mut bezel_mode: i32 = 0;
        let target_display = |e: &Engine, target: i32| {
            e.mem
                .u32(word(e, SLOT_TARGETS).wrapping_add((target as u32).wrapping_mul(0x1c)))
        };
        let sls_record = |e: &Engine, index: i32| {
            word(e, SLOT_SLS_TARGETS).wrapping_add((index as u32).wrapping_mul(0x70))
        };
        let columns = |e: &Engine| word(e, SLOT_SLS_MAP_COLUMNS);
        let rows = |e: &Engine| word(e, SLOT_SLS_MAP_ROWS);

        'search: {
            let mut adapter_index: i32 = 0;
            while adapter_index < word(e, SLOT_ADAPTER_COUNT) as i32 {
                let record = word(e, SLOT_ADAPTER_RECORDS)
                    .wrapping_add((adapter_index as u32).wrapping_mul(ADAPTER_RECORD_SIZE));
                if e.mem.u32(record.wrapping_add(0x620)) != display_index {
                    adapter_index += 1;
                    continue;
                }
                let adapter = e.mem.u32(record.wrapping_add(4));
                let status = e
                    .call(
                        display_map_config,
                        &args![
                            adapter,
                            at(SLOT_DISPLAY_MAP_COUNT),
                            at(SLOT_DISPLAY_MAPS),
                            at(SLOT_TARGET_COUNT),
                            at(SLOT_TARGETS),
                            1u32
                        ],
                    )
                    .u32();
                if status != 0 {
                    result = 0;
                    break 'search;
                }
                if (word(e, SLOT_TARGET_COUNT) as i32) < 2 {
                    break 'search;
                }
                let status = e
                    .call(
                        sls_map_index,
                        &args![
                            adapter,
                            word(e, SLOT_TARGET_COUNT),
                            word(e, SLOT_TARGETS),
                            at(SLOT_SLS_MAP_INDEX)
                        ],
                    )
                    .u32();
                if status != 0 {
                    break 'search;
                }
                let status = e
                    .call(
                        sls_map_config,
                        &args![
                            adapter,
                            word(e, SLOT_SLS_MAP_INDEX),
                            at(SLOT_SLS_MAP),
                            at(SLOT_SLS_TARGET_COUNT),
                            at(SLOT_SLS_TARGETS),
                            at(SLOT_NATIVE_MODE_COUNT),
                            at(SLOT_NATIVE_MODES),
                            at(SLOT_BEZEL_MODE_COUNT),
                            at(SLOT_BEZEL_MODES),
                            at(SLOT_TRANSIENT_MODE_COUNT),
                            at(SLOT_TRANSIENT_MODES),
                            at(SLOT_OFFSET_COUNT),
                            at(SLOT_OFFSETS),
                            2u32
                        ],
                    )
                    .u32();
                if status != 0 {
                    result = 0;
                    break 'search;
                }
                if word(e, SLOT_TARGET_COUNT) != columns(e).wrapping_mul(rows(e)) {
                    result = 0;
                    break 'search;
                }
                // The switch on columns - 3 (jump table at 004de060, read in
                // Ghidra): 0 and 1 give 1, 2 and 3 give 2, anything else 0.
                middle_column = match columns(e).wrapping_sub(3) {
                    0 | 1 => 1,
                    2 | 3 => 2,
                    _ => 0,
                };
                last_row = rows(e).wrapping_sub(1);
                'targets: {
                    let mut target: i32 = 0;
                    while target < word(e, SLOT_TARGET_COUNT) as i32 {
                        let bit = target_bit(target);
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x004d_d270,
                            crate::cell_refs::methods::renderer_update_free(
                                e,
                                crate::word_as(at(SLOT_MODES))
                            )
                        );
                        let display = target_display(e, target);
                        let status = e
                            .call(
                                display_modes,
                                &args![adapter, display, at(SLOT_MODE_COUNT), at(SLOT_MODES)],
                            )
                            .u32();
                        if status != 0 {
                            failed |= bit;
                            target += 1;
                            continue;
                        }
                        let modes = word(e, SLOT_MODES);
                        let mode_width = |e: &Engine| e.mem.u32(modes.wrapping_add(0x1c));
                        let mode_height = |e: &Engine| e.mem.u32(modes.wrapping_add(0x20));
                        let mut native: i32 = 0;
                        while native < word(e, SLOT_NATIVE_MODE_COUNT) as i32 {
                            let record = word(e, SLOT_NATIVE_MODES)
                                .wrapping_add((native as u32).wrapping_mul(0x50));
                            if mode_width(e) == e.mem.u32(record.wrapping_add(0x28))
                                && mode_height(e) == e.mem.u32(record.wrapping_add(0x2c))
                            {
                                matched |= bit;
                                break;
                            }
                            native += 1;
                        }
                        if matched & bit == 0 {
                            bezel_mode = 0;
                            while bezel_mode < word(e, SLOT_BEZEL_MODE_COUNT) as i32 {
                                let record = word(e, SLOT_BEZEL_MODES)
                                    .wrapping_add((bezel_mode as u32).wrapping_mul(0x58));
                                if mode_width(e) == e.mem.u32(record.wrapping_add(0x28))
                                    && mode_height(e) == e.mem.u32(record.wrapping_add(0x2c))
                                {
                                    matched |= bit;
                                    bezel = 1;
                                    break;
                                }
                                bezel_mode += 1;
                            }
                        }
                        if matched & bit != 0 {
                            if e.mem.u32(entries_out.addr()) == 0 {
                                let size =
                                    word(e, SLOT_TARGET_COUNT).wrapping_mul(DISPLAY_ENTRY_SIZE);
                                let block = typed_call!(
                                    crate::dispatch::FAMILY,
                                    0x004d_d240,
                                    crate::dispatch::forward::renderer_forward(
                                        e,
                                        crate::word_as(size)
                                    )
                                )
                                .into_ret()
                                .u32();
                                e.mem.set_u32(entries_out.addr(), block);
                                if e.mem.u32(entries_out.addr()) == 0 {
                                    result = 0;
                                    break 'targets;
                                }
                                let size =
                                    word(e, SLOT_TARGET_COUNT).wrapping_mul(DISPLAY_ENTRY_SIZE);
                                let block = e.mem.u32(entries_out.addr());
                                typed_call!(
                                    crate::crt::FAMILY,
                                    0x0040_3d30,
                                    crate::crt::mem::memset_wrapper(
                                        e,
                                        crate::word_as(block),
                                        crate::word_as(0u32),
                                        crate::word_as(size)
                                    )
                                );
                            }
                            sls_target = 0;
                            while sls_target < word(e, SLOT_SLS_TARGET_COUNT) as i32 {
                                let record = sls_record(e, sls_target);
                                if target_display(e, target) == e.mem.u32(record.wrapping_add(8)) {
                                    found = 1;
                                    break;
                                }
                                sls_target += 1;
                            }
                            if found == 0 {
                                result = 0;
                                break 'targets;
                            }
                            width = mode_width(e);
                            height = mode_height(e);
                            let orientation = e.mem.u32(modes.wrapping_add(0x2c));
                            if orientation != 0 && orientation != 0xb4 {
                                rotated = 1;
                            }
                            entry = e
                                .mem
                                .u32(entries_out.addr())
                                .wrapping_add((target as u32).wrapping_mul(DISPLAY_ENTRY_SIZE));
                            let record = sls_record(e, sls_target);
                            let column = e.mem.u32(record.wrapping_add(0x24));
                            e.mem.set_u32(entry, column);
                            let row = e.mem.u32(record.wrapping_add(0x28));
                            e.mem.set_u32(entry.wrapping_add(4), row);
                            let (across, down) = if rotated == 0 {
                                (mode_width(e), mode_height(e))
                            } else {
                                (mode_height(e), mode_width(e))
                            };
                            let tile_width = (across as i32) / (columns(e) as i32);
                            e.mem.set_u32(entry.wrapping_add(0x10), tile_width as u32);
                            let tile_height = (down as i32) / (rows(e) as i32);
                            e.mem.set_u32(entry.wrapping_add(0x14), tile_height as u32);
                            let x = e
                                .mem
                                .u32(entry.wrapping_add(0x10))
                                .wrapping_mul(e.mem.u32(record.wrapping_add(0x24)));
                            e.mem.set_u32(entry.wrapping_add(8), x);
                            let y = e
                                .mem
                                .u32(entry.wrapping_add(0x14))
                                .wrapping_mul(e.mem.u32(record.wrapping_add(0x28)));
                            e.mem.set_u32(entry.wrapping_add(0xc), y);
                            if bezel == 1 {
                                let bezel_record = word(e, SLOT_BEZEL_MODES)
                                    .wrapping_add((bezel_mode as u32).wrapping_mul(0x58));
                                let mut offset: i32 = 0;
                                while offset < word(e, SLOT_OFFSET_COUNT) as i32 {
                                    let record = word(e, SLOT_OFFSETS)
                                        .wrapping_add((offset as u32).wrapping_mul(0x34));
                                    if e.mem.u32(bezel_record.wrapping_add(8))
                                        == e.mem.u32(record.wrapping_add(0x18))
                                        && target_display(e, target)
                                            == e.mem.u32(record.wrapping_add(8))
                                    {
                                        found = 1;
                                        break;
                                    }
                                    offset += 1;
                                }
                                if found == 0 {
                                    result = 0;
                                    break 'targets;
                                }
                                let record = word(e, SLOT_OFFSETS)
                                    .wrapping_add((offset as u32).wrapping_mul(0x34));
                                for (to, from) in
                                    [(0x20, 0x24), (0x24, 0x28), (0x18, 0x1c), (0x1c, 0x20)]
                                {
                                    let value = e.mem.u32(record.wrapping_add(from));
                                    e.mem.set_u32(entry.wrapping_add(to), value);
                                }
                            } else {
                                for i in 0..4 {
                                    let value = e.mem.u32(entry.wrapping_add(8 + 4 * i));
                                    e.mem.set_u32(entry.wrapping_add(0x18 + 4 * i), value);
                                }
                            }
                            let record = sls_record(e, sls_target);
                            if middle_column == e.mem.u32(record.wrapping_add(0x24))
                                && last_row == e.mem.u32(record.wrapping_add(0x28))
                            {
                                e.mem.set_u32(entry.wrapping_add(0x28), 1);
                            }
                        }
                        target += 1;
                    }
                }
                if matched != 0 && result == 1 {
                    let info = info.addr();
                    e.mem.set_u32(info, 1);
                    e.mem.set_u32(info.wrapping_add(4), columns(e));
                    e.mem.set_u32(info.wrapping_add(8), rows(e));
                    if rotated == 0 {
                        e.mem.set_u32(info.wrapping_add(0xc), width);
                        e.mem.set_u32(info.wrapping_add(0x10), height);
                    } else {
                        e.mem.set_u32(info.wrapping_add(0xc), height);
                        e.mem.set_u32(info.wrapping_add(0x10), width);
                    }
                    if bezel == 1 {
                        e.mem.set_u32(info.wrapping_add(0x14), 1);
                    }
                    e.mem.set_u32(count_out.addr(), word(e, SLOT_TARGET_COUNT));
                }
                break 'search;
            }
        }

        if matched != 0 && failed != 0 {
            let mut reference = 0u32;
            let mut target: i32 = 0;
            while target < word(e, SLOT_TARGET_COUNT) as i32 {
                if target_bit(target) & failed == 0 {
                    reference = e
                        .mem
                        .u32(entries_out.addr())
                        .wrapping_add((target as u32).wrapping_mul(DISPLAY_ENTRY_SIZE));
                    break;
                }
                target += 1;
            }
            if entry == 0 {
                result = 0;
            } else {
                let reference_word =
                    |e: &Engine, offset: u32| e.mem.u32(reference.wrapping_add(offset));
                let mut target: i32 = 0;
                while target < word(e, SLOT_TARGET_COUNT) as i32 {
                    if target_bit(target) & failed == 0 {
                        target += 1;
                        continue;
                    }
                    sls_target = 0;
                    while sls_target < word(e, SLOT_SLS_TARGET_COUNT) as i32 {
                        let record = sls_record(e, sls_target);
                        if target_display(e, target) == e.mem.u32(record.wrapping_add(8)) {
                            found = 1;
                            break;
                        }
                        sls_target += 1;
                    }
                    if found == 0 {
                        result = 0;
                        break;
                    }
                    entry = e
                        .mem
                        .u32(entries_out.addr())
                        .wrapping_add((target as u32).wrapping_mul(DISPLAY_ENTRY_SIZE));
                    let record = sls_record(e, sls_target);
                    let column = e.mem.u32(record.wrapping_add(0x24));
                    e.mem.set_u32(entry, column);
                    let row = e.mem.u32(record.wrapping_add(0x28));
                    e.mem.set_u32(entry.wrapping_add(4), row);
                    let value = reference_word(e, 0x10);
                    e.mem.set_u32(entry.wrapping_add(0x10), value);
                    let value = reference_word(e, 0x14);
                    e.mem.set_u32(entry.wrapping_add(0x14), value);
                    let x =
                        reference_word(e, 0x10).wrapping_mul(e.mem.u32(record.wrapping_add(0x24)));
                    e.mem.set_u32(entry.wrapping_add(8), x);
                    let y =
                        reference_word(e, 0x14).wrapping_mul(e.mem.u32(record.wrapping_add(0x28)));
                    e.mem.set_u32(entry.wrapping_add(0xc), y);
                    if bezel == 1 {
                        let value = reference_word(e, 0x20);
                        e.mem.set_u32(entry.wrapping_add(0x20), value);
                        let value = reference_word(e, 0x24);
                        e.mem.set_u32(entry.wrapping_add(0x24), value);
                        let column = e.mem.u32(record.wrapping_add(0x24));
                        let visible_x = if column == 0 {
                            0
                        } else if column == columns(e).wrapping_sub(1) {
                            width.wrapping_sub(reference_word(e, 0x20))
                        } else {
                            let spare =
                                reference_word(e, 0x10).wrapping_sub(reference_word(e, 0x20));
                            (((spare as i32) / 2) as u32)
                                .wrapping_add(e.mem.u32(entry.wrapping_add(8)))
                        };
                        e.mem.set_u32(entry.wrapping_add(0x18), visible_x);
                        let row = e.mem.u32(record.wrapping_add(0x28));
                        let visible_y = if row == 0 {
                            0
                        } else if row == rows(e).wrapping_sub(1) {
                            height.wrapping_sub(reference_word(e, 0x24))
                        } else {
                            let spare =
                                reference_word(e, 0x14).wrapping_sub(reference_word(e, 0x24));
                            (((spare as i32) / 2) as u32)
                                .wrapping_add(e.mem.u32(entry.wrapping_add(0xc)))
                        };
                        e.mem.set_u32(entry.wrapping_add(0x1c), visible_y);
                    } else {
                        for i in 0..4 {
                            let value = e.mem.u32(entry.wrapping_add(8 + 4 * i));
                            e.mem.set_u32(entry.wrapping_add(0x18 + 4 * i), value);
                        }
                    }
                    if middle_column == e.mem.u32(record.wrapping_add(0x24))
                        && last_row == e.mem.u32(record.wrapping_add(0x28))
                    {
                        e.mem.set_u32(entry.wrapping_add(0x28), 1);
                    }
                    target += 1;
                }
            }
        }

        for slot in [
            SLOT_MODES,
            SLOT_SLS_TARGETS,
            SLOT_NATIVE_MODES,
            SLOT_BEZEL_MODES,
            SLOT_TRANSIENT_MODES,
            SLOT_OFFSETS,
            SLOT_DISPLAY_MAPS,
            SLOT_TARGETS,
            SLOT_ADAPTER_RECORDS,
        ] {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_d270,
                crate::cell_refs::methods::renderer_update_free(e, crate::word_as(at(slot)))
            );
        }
        let destroy = e
            .call(
                IMPORT_GET_PROC_ADDRESS,
                &args![module, ADL_MAIN_CONTROL_DESTROY],
            )
            .u32();
        if destroy != 0 {
            e.call(destroy, &args![]);
        }
        e.call(IMPORT_FREE_LIBRARY, &args![module]);
        if result == 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_d2a0,
                crate::cell_refs::lifecycle::renderer_query_adl_free_slot(
                    e,
                    crate::word_as(entries_out)
                )
            );
            e.mem.set_u32(count_out.addr(), 0);
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(info),
                    crate::word_as(0u32),
                    crate::word_as(4u32)
                )
            );
        }
        result
    })
}

/// `EnumDisplayDevicesA` (import slot) and `printf` (`00ec9d4a`, `cdecl`).
const IMPORT_ENUM_DISPLAY_DEVICES: u32 = 0x00fd_f2f0;
const PRINTF: u32 = 0x00ec_9d4a;
/// `"Eyefinity configuration query failed for display index %i.\n"`.
const EYEFINITY_QUERY_FAILED: u32 = 0x0102_18ec;
/// The byte `004de100` requires besides an Eyefinity description.
const EYEFINITY_GATE_01189484: u32 = 0x0118_9484;
/// The `float`s `004de100` sets: the description's width and height, their
/// ratio, the copies of width and height (the width divided by 3 for three
/// columns of one row when `011c70ee` is set), and the word that also gets
/// that third.
const EYEFINITY_TOTAL_WIDTH_0118948C: u32 = 0x0118_948c;
const EYEFINITY_TOTAL_HEIGHT_01189490: u32 = 0x0118_9490;
const EYEFINITY_RATIO_01189488: u32 = 0x0118_9488;
const EYEFINITY_VIEW_WIDTH_01189494: u32 = 0x0118_9494;
const EYEFINITY_VIEW_HEIGHT_01189498: u32 = 0x0118_9498;
const EYEFINITY_THIRD_WIDTH_011C70F0: u32 = 0x011c_70f0;
/// The flag set instead of `011c70ee` when the first entry's height
/// (+0x14) is above its width (+0x10).
const EYEFINITY_TALL_FLAG_011C70EF: u32 = 0x011c_70ef;
/// The `double` 3.0 the width is divided by (`01021928`).
const THREE_01021928: u32 = 0x0102_1928;
/// `004de100`'s frame below its frame pointer (`SUB ESP,0x1d8`), the
/// `DISPLAY_DEVICEA` at its bottom (`cb` 0x1a8, `StateFlags` at +0xa4), the
/// description (6 words at `EBP-0x24`), the count (`EBP-8`) and the entry
/// array word (`EBP-0xc`).
const SETUP_FRAME: u32 = 0x1d8;
const SETUP_DISPLAY_DEVICE: u32 = 0x1d8;
const SETUP_INFO: u32 = 0x24;
const SETUP_COUNT: u32 = 0x08;
const SETUP_ENTRIES: u32 = 0x0c;

// Typed from 004de100
/// Unnamed in the engine map (`renderer.cpp`): the Eyefinity set-up
/// `Renderer::Init` runs when `bEnableEyefinity` is set. The display index
/// starts at -1 and, being -1, is replaced by the first display device
/// (`EnumDisplayDevicesA(NULL, index, &device, 0)`, `cb` 0x1a8) whose state
/// flags have bit 2, or stays -1 when the enumeration ends first. Then the
/// query [`fn_004dd2c0`] runs for it. On success, when the description's
/// first word is 1 and the byte at `01189484` is set: width and height as
/// `float`s (`FILD`/`FSTP`), their copies, the ratio width / height, the flag
/// `011c70ed`, `011c70ef` when the first entry is taller than wide else
/// `011c70ee`, and with `011c70ee` set and a grid of 3 columns and 1 row the
/// view width becomes width / 3.0 (also stored at `011c70f0`) and the view
/// height is copied again. The entry array is released ([`fn_004dd2a0`]).
/// On failure `printf` reports the display index.
pub fn fn_004de100(e: &mut Engine) {
    e.with_stack(SETUP_FRAME, |e, frame| {
        let at = |offset: u32| frame.addr() + SETUP_FRAME - offset;
        let mut display = u32::MAX;
        // The exe tests the index it has just set to -1.
        if display == u32::MAX {
            let mut index = 0u32;
            let device = at(SETUP_DISPLAY_DEVICE);
            e.mem.set_u32(device, 0x1a8);
            loop {
                let more = e
                    .call(
                        IMPORT_ENUM_DISPLAY_DEVICES,
                        &args![0u32, index, device, 0u32],
                    )
                    .u32();
                if more == 0 {
                    break;
                }
                if e.mem.u32(device.wrapping_add(0xa4)) & 4 != 0 {
                    display = index;
                    break;
                }
                index = index.wrapping_add(1);
            }
        }
        let info = at(SETUP_INFO);
        let result = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_d2c0,
            crate::cell_refs::cell_renderer::fn_004dd2c0(
                e,
                crate::word_as(display),
                crate::word_as(Ptr::<()>::new(info)),
                crate::word_as(Ptr::<()>::new(at(SETUP_COUNT))),
                crate::word_as(Ptr::<()>::new(at(SETUP_ENTRIES)))
            )
        )
        .into_ret()
        .i32();
        if result != 1 {
            e.call(PRINTF, &args![EYEFINITY_QUERY_FAILED, display]);
            return;
        }
        if e.mem.u32(info) == 1 && e.global::<u8>(EYEFINITY_GATE_01189484) != 0 {
            let total_width = x87_store32(f64::from(e.mem.u32(info.wrapping_add(0xc)) as i32));
            e.set_global(EYEFINITY_TOTAL_WIDTH_0118948C, total_width);
            let total_height = x87_store32(f64::from(e.mem.u32(info.wrapping_add(0x10)) as i32));
            e.set_global(EYEFINITY_TOTAL_HEIGHT_01189490, total_height);
            let copy = x87_quiet_bits(e.global::<u32>(EYEFINITY_TOTAL_WIDTH_0118948C));
            e.set_global(EYEFINITY_VIEW_WIDTH_01189494, copy);
            let copy = x87_quiet_bits(e.global::<u32>(EYEFINITY_TOTAL_HEIGHT_01189490));
            e.set_global(EYEFINITY_VIEW_HEIGHT_01189498, copy);
            let ratio = x87_div(
                x87_load32(e.global::<u32>(EYEFINITY_TOTAL_WIDTH_0118948C)),
                x87_m32(e.global::<u32>(EYEFINITY_TOTAL_HEIGHT_01189490)),
            );
            e.set_global(EYEFINITY_RATIO_01189488, x87_store32(ratio));
            e.set_global(EYEFINITY_FLAG, 1u8);
            let entries = e.mem.u32(at(SETUP_ENTRIES));
            let entry_height = e.mem.u32(entries.wrapping_add(0x14)) as i32;
            let entry_width = e.mem.u32(entries.wrapping_add(0x10)) as i32;
            if entry_height > entry_width {
                e.set_global(EYEFINITY_TALL_FLAG_011C70EF, 1u8);
            } else {
                e.set_global(EYEFINITY_SECOND_FLAG, 1u8);
            }
            if e.global::<u8>(EYEFINITY_SECOND_FLAG) != 0
                && e.mem.u32(info.wrapping_add(4)) == 3
                && e.mem.u32(info.wrapping_add(8)) == 1
            {
                let third = x87_div(
                    x87_load32(e.global::<u32>(EYEFINITY_TOTAL_WIDTH_0118948C)),
                    e.global::<f64>(THREE_01021928),
                );
                e.set_global(EYEFINITY_VIEW_WIDTH_01189494, x87_store32(third));
                let copy = x87_quiet_bits(e.global::<u32>(EYEFINITY_TOTAL_HEIGHT_01189490));
                e.set_global(EYEFINITY_VIEW_HEIGHT_01189498, copy);
                let copy = x87_quiet_bits(e.global::<u32>(EYEFINITY_VIEW_WIDTH_01189494));
                e.set_global(EYEFINITY_THIRD_WIDTH_011C70F0, copy);
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_d2a0,
            crate::cell_refs::lifecycle::renderer_query_adl_free_slot(
                e,
                crate::word_as(Ptr::<()>::new(at(SETUP_ENTRIES)))
            )
        );
    })
}
/// `255.0` (`double`): the gamma ramp's step divisor.
const RAMP_STEPS_0101E568: u32 = 0x0101_e568;
/// `65535.0` (`double`): the ramp's full scale.
const RAMP_SCALE_010217D0: u32 = 0x0102_17d0;
/// `0.5` (`double`): added before the truncating store.
const HALF_01011588: u32 = 0x0101_1588;
/// The gamma ramp the code builds on its stack: 256 `u16` each for red, green and blue,
/// one after the other (0x600 bytes).
const GAMMA_RAMP_SIZE: u32 = 0x600;

/// One entry of the gamma ramp: `004dd130(i / 255.0, gamma) * 65535.0 + 0.5`, truncated
/// (`FISTP` under round toward zero) and kept as its low 16 bits.
fn gamma_ramp_entry(e: &mut Engine, index: u16) -> u16 {
    let gamma = f32::from_bits(x87_quiet_bits(e.global::<u32>(GAMMA)));
    let steps: f64 = e.global(RAMP_STEPS_0101E568);
    let level = x87_store32(x87_div(f64::from(index), steps));
    let curve = typed_call!(
        crate::dispatch::FAMILY,
        0x004d_d130,
        crate::dispatch::forward::renderer_forward_powf(
            e,
            crate::word_as(f32::from_bits(x87_quiet_bits(level))),
            crate::word_as(gamma)
        )
    )
    .into_ret()
    .f32();
    let scale: f64 = e.global(RAMP_SCALE_010217D0);
    let half: f64 = e.global(HALF_01011588);
    let value = x87_add(x87_mul(f64::from(curve), scale), half);
    engine_core::x87::fistp_chop(value) as u16
}

// Typed from 004dcef0
/// No map name: applies the gamma. Clears the gamma-changed byte (`011c6fb8`), hands the
/// gamma (`0118945c`) to the `fGamma:Display` setting (`004ed780`), builds the 256-entry
/// red, green and blue ramps on its stack (each entry computed three times, once per
/// colour, by the same expression), then gives the ramp to the renderer's Direct3D device
/// (`004dc020` of the renderer in `011c73b4`) through its vtable +0x54 with (0, 1, ramp),
/// in the COM form (the device is also the first stack word).
pub fn fn_004dcef0(e: &mut Engine) {
    e.set_global(GAMMA_CHANGED, 0u8);
    let gamma = x87_quiet_bits(e.global::<u32>(GAMMA));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d780,
        crate::cell_refs::lifecycle::teswater_query_setting_store_float(
            e,
            crate::word_as(F_GAMMA),
            crate::word_as(gamma)
        )
    );
    e.with_stack(GAMMA_RAMP_SIZE, |e, ramp| {
        let base = ramp.addr();
        let mut index = 0u16;
        while u32::from(index) < 0x100 {
            let slot = 2 * u32::from(index);
            let red = gamma_ramp_entry(e, index);
            e.mem.set_u16(base + slot, red);
            let green = gamma_ramp_entry(e, index);
            e.mem.set_u16(base + 0x200 + slot, green);
            let blue = gamma_ramp_entry(e, index);
            e.mem.set_u16(base + 0x400 + slot, blue);
            index = index.wrapping_add(1);
        }
        let renderer = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, RENDERER_POINTER)
        )
        .into_ret()
        .ptr::<()>();
        let device: Ptr = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c020,
            crate::cell_refs::fields::renderer_read_u32_at_288(e, crate::word_as(renderer))
        )
        .into_ret()
        .ptr();
        e.vcall(device.addr(), 0x54, &args![0u32, 1u32, ramp]);
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004d_c120, fn_004dc120(Ptr, u32) -> Ptr),
        entry!(0x004d_c360, fn_004dc360()),
        entry!(0x004d_c710, fn_004dc710(u32) -> u8),
        entry!(0x004d_cef0, fn_004dcef0()),
        entry!(0x004d_d150, fn_004dd150(f32, f32) -> f32),
        entry!(0x004d_d2c0, fn_004dd2c0(u32, Ptr, Ptr, Ptr) -> i32),
        entry!(0x004d_e100, fn_004de100()),
    ]
}
