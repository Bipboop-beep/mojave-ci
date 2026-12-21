use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The scope guard's constructor (`00404eb0`, `thiscall(value, mode, source
/// file, line)`) and destructor (`00404ee0`).
const SCOPE_GUARD_CONSTRUCT: u32 = 0x0040_4eb0;
const SCOPE_GUARD_DESTRUCT: u32 = 0x0040_4ee0;
/// `"D:\_Fallout3\Platforms\Common\Code\Fallout Shared\ScreenSplatter.cpp"`.
const SCREEN_SPLATTER_FILE: u32 = 0x0102_2ab8;
/// `"D:\_Fallout3\...\Fallout Shared\TESWater.cpp"`.
const TES_WATER_FILE: u32 = 0x0102_301c;
/// `"WATER"`.
const WATER_NAME: u32 = 0x0102_3014;

/// Returns the address of a setting's value (`00408d60`, `thiscall`).
const SETTING_VALUE: u32 = 0x0040_8d60;
/// `NiPointer<T>` assign (`0066b0d0`, `thiscall(object)`).
const POINTER_SET: u32 = 0x0066_b0d0;
/// The game's allocators: `00aa13e0` (`cdecl(size)`) and `operator new`
/// (`00401000`, `cdecl(size)`).
const ALLOCATE: u32 = 0x00aa_13e0;
const OPERATOR_NEW: u32 = 0x0040_1000;
/// A four-float constructor (`00414430`, `thiscall(r, g, b, a)`).
const COLOR_CONSTRUCT: u32 = 0x0041_4430;
/// The 12-byte value constructor `004e0540` passes to `00a59c60`
/// (`0043d410`, `thiscall(float, word, word)`).
const VALUE_CONSTRUCT: u32 = 0x0043_d410;
/// `_ftol2_sse` (`00ec62c0`): truncates ST0 (here an `f64` argument).
const FTOL: u32 = 0x00ec_62c0;
/// An empty `thiscall` body (`00483710`).
const EMPTY_BODY: u32 = 0x0048_3710;

/// The screen splatter's enable setting (`011c784c`) and its copy
/// (`011c7834`).
const SPLATTER_SETTING: u32 = 0x011c_784c;
const SPLATTER_ENABLED: u32 = 0x011c_7834;
/// The splatter's camera (`011c7840`) and second object (`011c786c`)
/// pointers, and the three texture pointers (`011c7860`, `011c7864`,
/// `011c7868`).
const SPLATTER_CAMERA: u32 = 0x011c_7840;
const SPLATTER_OBJECT: u32 = 0x011c_786c;
const SPLATTER_TEXTURES: u32 = 0x011c_7860;
/// A word the set-up clears (`011c7828`).
const SPLATTER_WORD: u32 = 0x011c_7828;
/// The two floats the set-up copies the frustum's right and top into.
const SPLATTER_FRUSTUM_RIGHT: u32 = 0x0118_9550;
const SPLATTER_FRUSTUM_TOP: u32 = 0x0118_9554;
/// The world point the camera looks at (`011f426c`) and its up vector
/// (`011a9478`).
const LOOK_AT_POINT: u32 = 0x011f_426c;
const LOOK_AT_UP: u32 = 0x011a_9478;
/// The three texture names (`011ce284`, `011ce918`, `011cede8`) and the byte
/// that enables the third (`011f941e`).
const TEXTURE_NAME_FIRST: u32 = 0x011c_e284;
const TEXTURE_NAME_SECOND: u32 = 0x011c_e918;
const TEXTURE_NAME_THIRD: u32 = 0x011c_ede8;
const THIRD_TEXTURE_ENABLED: u32 = 0x011f_941e;

/// Float constants: 1.00001 (`01022960`), 0.5 (`01016248`), -0.5
/// (`0102295c`), 10000.0 (`01022958`), 0.1 (`0101e2bc`); doubles -0.5
/// (`01011598`), 0.5 (`01011588`), 100.0 (`01017a40`), 0.0 (`01012060`).
const CAMERA_Z: u32 = 0x0102_2960;
const HALF: u32 = 0x0101_6248;
const MINUS_HALF: u32 = 0x0102_295c;
const FAR_PLANE: u32 = 0x0102_2958;
const TENTH: u32 = 0x0101_e2bc;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HUNDRED_DOUBLE: u32 = 0x0101_7a40;
const ZERO_DOUBLE: u32 = 0x0101_2060;

/// The water system's globals.
const WATER_SETTING_A: u32 = 0x011c_7bbc;
const WATER_SETTING_A_COPY: u32 = 0x011f_f100;
const WATER_BYTE_86E: u32 = 0x011a_d86e;
const WATER_POINTER_C28: u32 = 0x011c_7c28;
const WATER_OWNER: u32 = 0x011d_ea10;
const WATER_COLORS: u32 = 0x011f_f3b8;
const WATER_WORD_A3C: u32 = 0x011c_7a3c;
const WATER_PAIR: u32 = 0x011f_4980;
const WATER_OBJECT: u32 = 0x011c_7a54;
const WATER_LIST_BEC: u32 = 0x011c_7bec;
const WATER_LIST_AFC: u32 = 0x011c_7afc;
const WATER_WORD_A44: u32 = 0x011c_7a44;
const WATER_WORD_A40: u32 = 0x011c_7a40;
const WATER_UNDERWATER: u32 = 0x011c_7a59;
/// The update's globals: the cell source (`011dea3c`), the object whose
/// +0x88 pointer gets the under-water state (`011dea0c`), the skip byte
/// (`011c7a5b`), the forced-under-water byte (`011c7a58`), the enable byte
/// (`01189624`), the LOD/placeable flag (`01189625`) and the two bytes that
/// force the placeable update (`011c7a66`, `011c7a67`).
const WATER_CELLS: u32 = 0x011d_ea3c;
const WATER_STATE_OWNER: u32 = 0x011d_ea0c;
const WATER_SKIP: u32 = 0x011c_7a5b;
const WATER_FORCE_UNDER: u32 = 0x011c_7a58;
const WATER_ENABLED: u32 = 0x0118_9624;
const WATER_REFRESH: u32 = 0x0118_9625;
const WATER_FORCE_A: u32 = 0x011c_7a66;
const WATER_FORCE_B: u32 = 0x011c_7a67;
const WATER_SCOPE: u32 = 0x011c_7b78;

// Typed from 004e0540
/// Screen splatter set-up (by the source file its scope guard is given):
/// copies the enable setting (`011c784c`) to `011c7834`; when it is set,
/// computes the renderer's aspect ratio (`004dee10` / `004dee70` of
/// `0043c4b0`'s result), makes the camera (0x114 bytes, `00a712f0`) into
/// `011c7840`, places it (`00440460` at (0, 0, 1.00001)), gives it two
/// values (`00a59c60`), points it at `011f426c` (`00a701b0`, up
/// `011a9478`), sets its view frustum (`00a6faf0`: left/right = aspect *
/// -0.5/0.5, top 0.5, bottom -0.5, near 1, far 10000, not orthographic),
/// keeps right and top in `01189550`/`01189554`, makes the second object
/// (0xAC bytes, `00a5ecb0(0)`) into `011c786c`, clears `011c7828` and loads
/// the textures (`0063fb70` with the names `00403df0` returns; the third
/// only when `011f941e` is set).
pub fn fn_004e0540(e: &mut Engine) {
    // The frame from EBP-0x80: the guard at EBP-0x10 (+0x70), the point at
    // EBP-0x60 (+0x20), the frustum at EBP-0x48 (+0x38) and the two values
    // at EBP-0x28 (+0x58) and EBP-0x1c (+0x64).
    e.with_stack(0x80, |e, frame| {
        let at = |offset: u32| frame.addr() + offset;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(at(0x70)),
                crate::word_as(7u32),
                crate::word_as(1u32),
                crate::word_as(SCREEN_SPLATTER_FILE),
                crate::word_as(0xb5u32)
            )
        );
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(SPLATTER_SETTING))
        )
        .into_ret()
        .u32();
        let enabled = e.mem.u8(setting);
        e.set_global(SPLATTER_ENABLED, enabled);
        if enabled != 0 {
            let renderer = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            )
            .into_ret()
            .u32();
            let width = typed_call!(
                crate::scene::FAMILY,
                0x004d_ee10,
                crate::scene::frame::renderer_width(e, crate::word_as(renderer))
            )
            .into_ret()
            .u32();
            let height = typed_call!(
                crate::scene::FAMILY,
                0x004d_ee70,
                crate::scene::frame::renderer_height(e, crate::word_as(renderer))
            )
            .into_ret()
            .u32();
            let aspect = x87_store32(x87_div(f64::from(width), f64::from(height)));

            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x114u32))
            )
            .into_ret()
            .u32();
            let camera = if block != 0 {
                typed_call!(
                    crate::culling::FAMILY,
                    0x00a7_12f0,
                    crate::culling::camera::camera_new(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(SPLATTER_CAMERA),
                    crate::word_as(camera)
                )
            );
            let z = x87_quiet_bits(e.global::<u32>(CAMERA_Z));
            let point = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, at(0x20), 0u32, 0u32, z)
            );
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(camera),
                    crate::word_as(point)
                )
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(at(0x58)),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(at(0x58)))
            );
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_01b0,
                crate::nimain::camera::look_at_world_point(
                    e,
                    crate::word_as(camera),
                    crate::word_as(LOOK_AT_POINT),
                    crate::word_as(LOOK_AT_UP)
                )
            );

            // NiFrustum (`00a71b70(false)`): left, right, top, bottom,
            // near, far, orthographic byte.
            let frustum = at(0x38);
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_1b70,
                crate::culling::camera::frustum_new(
                    e,
                    crate::word_as(frustum),
                    crate::word_as(0u32)
                )
            );
            e.mem.set_u8(frustum + 0x18, 0);
            let top = x87_quiet_bits(e.global::<u32>(HALF));
            e.mem.set_u32(frustum + 0x08, top);
            let bottom = x87_quiet_bits(e.global::<u32>(MINUS_HALF));
            e.mem.set_u32(frustum + 0x0c, bottom);
            let minus_half: f64 = e.global(MINUS_HALF_DOUBLE);
            let half: f64 = e.global(HALF_DOUBLE);
            let left = x87_store32(x87_mul(x87_load32(aspect), minus_half));
            e.mem.set_u32(frustum, left);
            let right = x87_store32(x87_mul(x87_load32(aspect), half));
            e.mem.set_u32(frustum + 0x04, right);
            let far = x87_quiet_bits(e.global::<u32>(FAR_PLANE));
            e.mem.set_u32(frustum + 0x14, far);
            e.mem.set_u32(frustum + 0x10, 1.0f32.to_bits());
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::culling::FAMILY,
                0x00a6_faf0,
                crate::culling::camera::set_view_frustum(
                    e,
                    crate::word_as(camera),
                    crate::word_as(frustum)
                )
            );

            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(at(0x64)),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, SPLATTER_CAMERA)
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(at(0x64)))
            );
            let right = x87_quiet_bits(e.mem.u32(frustum + 0x04));
            e.set_global(SPLATTER_FRUSTUM_RIGHT, right);
            let top = x87_quiet_bits(e.mem.u32(frustum + 0x08));
            e.set_global(SPLATTER_FRUSTUM_TOP, top);

            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
            )
            .into_ret()
            .u32();
            let object = if block != 0 {
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_ecb0,
                    crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
                )
                .addr()
            } else {
                0
            };
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(SPLATTER_OBJECT),
                    crate::word_as(object)
                )
            );
            e.set_global(SPLATTER_WORD, 0u32);
            let name = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(TEXTURE_NAME_SECOND))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::sky::FAMILY,
                0x0063_fb70,
                crate::sky::run_0063fb70::texture_request(
                    e,
                    crate::word_as(SPLATTER_TEXTURES + 4),
                    crate::word_as(name)
                )
            );
            let name = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3df0,
                crate::game_update::readers::setting_string(e, crate::word_as(TEXTURE_NAME_FIRST))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::sky::FAMILY,
                0x0063_fb70,
                crate::sky::run_0063fb70::texture_request(
                    e,
                    crate::word_as(SPLATTER_TEXTURES),
                    crate::word_as(name)
                )
            );
            if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
                let name = typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3df0,
                    crate::game_update::readers::setting_string(
                        e,
                        crate::word_as(TEXTURE_NAME_THIRD)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_fb70,
                    crate::sky::run_0063fb70::texture_request(
                        e,
                        crate::word_as(SPLATTER_TEXTURES + 8),
                        crate::word_as(name)
                    )
                );
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(at(0x70)))
        );
    });
}

/// Builds a colour at `slot` (`00414430`) and copies its four words to
/// `target`.
fn store_color(e: &mut Engine, slot: u32, rgba: [u32; 4], target: u32) {
    let color = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_4430,
        crate::extra_data::records::color_new(
            e,
            crate::word_as(slot),
            crate::word_as(rgba[0]),
            crate::word_as(rgba[1]),
            crate::word_as(rgba[2]),
            crate::word_as(rgba[3])
        )
    )
    .into_ret()
    .u32();
    for i in 0..4 {
        let word = e.mem.u32(color + 4 * i);
        e.set_global(target + 4 * i, word);
    }
}

// Typed from 004e1650
/// The water system's constructor (unnamed in the engine map; its object
/// is the one `004e1bc0` updates): builds the seven pointers at
/// +0x08..+0x20 (`00633c90(0)`), the members at +0x28 (`006815c0`), +0x3C
/// (`0048f200`), +0x4C/+0x5C (`004ed7a0(0x25)`), +0x6C (`004ed7d0(0x25)`),
/// +0x7C (`004ed800(0x25)`) and +0x8C (`0041a250`), clears the float at
/// +0x24, copies the setting `011c7bbc` to `011ff100`, clears `011ad86e`;
/// when `004e7ff0` returns 0 it makes an object (0xAC bytes, `00a5ecb0(0)`)
/// into `011c7c28` and hands it to slot 0xDC of what `0084e3a0` returns for
/// `011dea10` (with 1). Then sets the three colours at `011ff3b8` ((0,
/// 0.5, 0.5, 1), (0, 0, 0.1, 1), (1, 1, 1, 1)), clears `011c7a3c`, +0x30,
/// +0x38 (float), +0x34 (byte) and the pointer at +0x18, copies the pair at
/// `011f4980` to +0x28, clears +0x00, makes the `"WATER"` object (4 bytes,
/// `00438170`) into `011c7a54`, clears +0x48, +0x98 (float) and +0x9C
/// (byte), and copies the first words of `0043d4d0` of `011c7bec` and
/// `011c7afc` to `011c7a44` and `011c7a40`. Returns `this`.
pub fn fn_004e1650(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for offset in (0x08..=0x20).step_by(4) {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x28));
    typed_call!(
        crate::animation::FAMILY,
        0x0048_f200,
        crate::animation::anim_object::list_construct(e, crate::word_as(base + 0x3c))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d7a0,
        crate::cell_refs::operations::teswater_construct(
            e,
            crate::word_as(base + 0x4c),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d7a0,
        crate::cell_refs::operations::teswater_construct(
            e,
            crate::word_as(base + 0x5c),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d7d0,
        crate::cell_refs::operations::teswater_construct_2(
            e,
            crate::word_as(base + 0x6c),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_d800,
        crate::cell_refs::lifecycle::teswater_construct(
            e,
            crate::word_as(base + 0x7c),
            crate::word_as(0x25u32)
        )
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + 0x8c))
    );
    e.mem.set_u32(base + 0x24, 0);
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(WATER_SETTING_A))
    )
    .into_ret()
    .u32();
    let value = e.mem.u8(setting);
    e.set_global(WATER_SETTING_A_COPY, value);
    e.set_global(WATER_BYTE_86E, 0u8);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_7ff0,
        crate::cell_refs::methods::teswater_read_global_water_root_slot(e)
    )
    .into_ret()
    .u32()
        == 0
    {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
        )
        .into_ret()
        .u32();
        let object = if block != 0 {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
            )
            .addr()
        } else {
            0
        };
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(WATER_POINTER_C28),
                crate::word_as(object)
            )
        );
        let owner: u32 = e.global(WATER_OWNER);
        let target = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, owner));
        let object = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, WATER_POINTER_C28)
        );
        e.vcall(target, 0xdc, &args![object, 1u32]);
    }
    e.with_stack(0x30, |e, colors| {
        let half = x87_quiet_bits(e.global::<u32>(HALF));
        let tenth = x87_quiet_bits(e.global::<u32>(TENTH));
        let one = 1.0f32.to_bits();
        store_color(e, colors.addr(), [0, half, half, one], WATER_COLORS);
        store_color(
            e,
            colors.addr() + 0x10,
            [0, 0, tenth, one],
            WATER_COLORS + 0x10,
        );
        store_color(
            e,
            colors.addr() + 0x20,
            [one, one, one, one],
            WATER_COLORS + 0x20,
        );
    });
    e.set_global(WATER_WORD_A3C, 0u32);
    e.mem.set_u32(base + 0x30, 0);
    e.mem.set_u32(base + 0x38, 0);
    e.mem.set_u8(base + 0x34, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(base + 0x18), crate::word_as(0u32))
    );
    let first: u32 = e.global(WATER_PAIR);
    e.mem.set_u32(base + 0x28, first);
    let second: u32 = e.global(WATER_PAIR + 4);
    e.mem.set_u32(base + 0x2c, second);
    e.mem.set_u32(base, 0);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(4u32))
    )
    .into_ret()
    .u32();
    let water = if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(block),
                crate::word_as(WATER_NAME)
            )
        )
        .addr()
    } else {
        0
    };
    e.set_global(WATER_OBJECT, water);
    e.mem.set_u32(base + 0x48, 0);
    e.mem.set_u32(base + 0x98, 0);
    e.mem.set_u8(base + 0x9c, 0);
    let first = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(WATER_LIST_BEC))
    )
    .into_ret()
    .u32();
    let word = e.mem.u32(first);
    e.set_global(WATER_WORD_A44, word);
    let first = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(WATER_LIST_AFC))
    )
    .into_ret()
    .u32();
    let word = e.mem.u32(first);
    e.set_global(WATER_WORD_A40, word);
    this
}

/// Releases the texture a pointer holds: when it holds one,
/// `BSTextureManager::ReturnRenderedTexture` (`00b6da10`, Xbox PDB) on the
/// manager `004a0ea0` returns; then clears the pointer.
fn return_rendered_texture(e: &mut Engine, pointer: u32) {
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) != 0 {
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        let manager = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0ea0,
            crate::cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_da10,
            crate::shader::texture_pool::give_back(
                e,
                crate::word_as(manager),
                crate::word_as(texture)
            )
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(pointer), crate::word_as(0u32))
    );
}

// Typed from 004e19c0
/// The water system's destructor (it undoes `004e1650`): `004e6620(1, 1)`,
/// clears the pointers `011c7be8` and `011c7cb8`, returns the rendered
/// textures of `011c7c2c` and `011c7ad4`, clears `011c7b68`, empties the
/// lists `011c7bcc`, `011c7c30`, `011c7ce4` and `011c7b80` (`004ed900`),
/// deletes the `"WATER"` object (`004b9900(1)`) and clears `011c7a54`, then
/// destroys the members in reverse order (+0x8C `00483710`, +0x7C
/// `004edbd0`, +0x6C `004edad0`, +0x5C/+0x4C `004ed9d0`, +0x3C `004a1a30`,
/// the pointers +0x20..+0x08 `0045cec0`).
pub fn fn_004e19c0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004e_6620,
        crate::cell_refs::water::fn_004e6620(
            e,
            crate::word_as(this),
            crate::word_as(1u32),
            crate::word_as(1u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(0x011c_7be8u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(0x011c_7cb8u32),
            crate::word_as(0u32)
        )
    );
    return_rendered_texture(e, 0x011c_7c2c);
    return_rendered_texture(e, 0x011c_7ad4);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(0x011c_7b68u32),
            crate::word_as(0u32)
        )
    );
    for list in [0x011c_7bccu32, 0x011c_7c30, 0x011c_7ce4, 0x011c_7b80] {
        e.call(0x004e_d900, &args![list]);
    }
    let water: u32 = e.global(WATER_OBJECT);
    if water != 0 {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_9900,
            crate::forms::destroy::globalfunc_scalar_deleting_destructor(
                e,
                crate::word_as(water),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(WATER_OBJECT, 0u32);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(base + 0x8c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004e_dbd0,
        crate::scene::unplaced_a_004::wading_water_map_destruct(e, crate::word_as(base + 0x7c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004e_dad0,
        crate::scene::unplaced_a_004::map_destruct_3214(e, crate::word_as(base + 0x6c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004e_d9d0,
        crate::scene::unplaced_a_004::map_destruct_31f4(e, crate::word_as(base + 0x5c))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004e_d9d0,
        crate::scene::unplaced_a_004::map_destruct_31f4(e, crate::word_as(base + 0x4c))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_1a30,
        crate::cell_refs::operations::bgsdecalmanager_destruct(e, crate::word_as(base + 0x3c))
    );
    for offset in (0x08..=0x20).rev().step_by(4) {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base + offset))
        );
    }
}

/// The object `011dea0c` holds at +0x88 ([`fn_004e2190`]).
fn water_state(e: &mut Engine) -> Ptr {
    let owner: u32 = e.global(WATER_STATE_OWNER);
    typed_call!(
        crate::forms::FAMILY,
        0x004e_2190,
        crate::forms::methods::get_offset_5(e, crate::word_as(Ptr::<()>::new(owner)))
    )
    .into_ret()
    .ptr()
}

/// `TESObjectCELL::GetWaterHeight` (`005471e0`, Xbox PDB) of the cell
/// `008d6f30` gives for `011dea3c`.
fn water_height(e: &mut Engine) -> f64 {
    let cells: u32 = e.global(WATER_CELLS);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(cells))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_71e0,
        crate::cell_refs::reference_updates::tes_object_cell_get_water_height(
            e,
            crate::word_as(cell)
        )
    )
    .into_ret()
    .f64()
}

// Typed from 004e1bc0
/// The water system's per-frame update (`thiscall(camera, unused)`, `RET 8`;
/// the second word is never read): clears +0x00/+0x04 and stops unless
/// `008d6f30` of `011dea3c` gives something and the skip byte `011c7a5b` is
/// clear (a set skip byte is cleared and the update stops). Then clears
/// `011f91c4` ([`fn_004e20f0`]), stores the camera's position (`0045bb80`)
/// as colour 0x1E ([`fn_004e20c0`], alpha 0) and the camera in
/// `011c7a50`; stops there when `01189624` is clear. Otherwise clears
/// `011ad7b4`, decides whether the camera is under water (`011c7a58`, or
/// its height below the cell's water height) into `011c7a59`/`011ff8c4`
/// (keeping the height in `011ff8a8`) and passes it, the water height
/// (truncated) and the enable byte to the object at `011dea0c` +0x88
/// ([`fn_004e2120`], [`fn_004e2140`], [`fn_004e2100`]); copies the sky's
/// direction (normalized by `004a0c10`) to `011ff398`, a clamped value
/// (`006428b0` * 100 limited to 0..1) to `011ff3a4` and `011ff3b4` (0 when
/// it equals 0.0 or under water), the sky's colour to `011ff3a8`, whether
/// `005f36f0` of `011dea10` is set to `011ff101`; updates the LOD water
/// (`004e3320`) and, unless `0076b610(this + 0x3C)` holds with both
/// `011c7a66`/`011c7a67` clear, the placeable water (`004e21b0`), the
/// displacement simulation (`004e8950`/`004e8a00`/`004e8ec0`, when
/// `004e2160` is set, `004dc060(0)` is at least 2 and `0076b610` is clear)
/// and the sounds (`004e6a80`). Finally clears `011c7a66`/`011c7a67` and
/// sets `011ad7b4`.
///
/// Port-added: the whole update is one native section of the water (its groups' reflections and
/// depth maps) when the run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`).
pub fn fn_004e1bc0(e: &mut Engine, this: Ptr, camera: u32, _unused_2: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Water, |e| {
        water_update(e, this, camera);
    });
}

fn water_update(e: &mut Engine, this: Ptr, camera: u32) {
    let base = this.addr();
    // The frame from EBP-0x48: the colour at EBP-0x44 (+0x04), the guard at
    // EBP-0x28 (+0x20), the direction at EBP-0x24 (+0x24).
    e.with_stack(0x48, |e, frame| {
        let at = |offset: u32| frame.addr() + offset;
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(at(0x20)),
                crate::word_as(0x1du32),
                crate::word_as(1u32),
                crate::word_as(TES_WATER_FILE),
                crate::word_as(0x117u32)
            )
        );
        e.mem.set_u32(base, 0);
        e.mem.set_u32(base + 4, 0);
        let cells: u32 = e.global(WATER_CELLS);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(cells))
        )
        .into_ret()
        .u32()
            == 0
        {
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(at(0x20)))
            );
            return;
        }
        if e.global::<u8>(WATER_SKIP) != 0 {
            e.set_global(WATER_SKIP, 0u8);
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(at(0x20)))
            );
            return;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004e_20f0,
            crate::forms::fields::write_water_byte_1c4(e, crate::word_as(0u8))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(WATER_SCOPE))
        );
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(camera))
        )
        .into_ret()
        .u32();
        let x = x87_quiet_bits(e.mem.u32(position));
        let y = x87_quiet_bits(e.mem.u32(position + 4));
        let z = x87_quiet_bits(e.mem.u32(position + 8));
        let color = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(at(0x04)),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        let words = [0, 4, 8, 12].map(|i| e.mem.u32(color + i));
        e.call(
            0x004e_20c0,
            &args![0x1e, words[0], words[1], words[2], words[3]],
        );
        e.set_global(0x011c_7a50, camera);
        if e.global::<u8>(WATER_ENABLED) == 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0048_3710,
                crate::dispatch::refs::nothing_1(e, crate::word_as(WATER_SCOPE))
            );
            typed_call!(
                crate::scene::FAMILY,
                0x0040_4ee0,
                crate::scene::helpers::scope_leave(e, crate::word_as(at(0x20)))
            );
            return;
        }
        typed_call!(
            crate::forms::FAMILY,
            0x004e_20b0,
            crate::forms::fields::write_water_byte_7b4(e, crate::word_as(0u8))
        );
        let cells: u32 = e.global(WATER_CELLS);
        if cells != 0
            && typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(cells))
            )
            .into_ret()
            .u32()
                != 0
        {
            let under = if e.global::<u8>(WATER_FORCE_UNDER) != 0 {
                true
            } else {
                let position = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(camera))
                )
                .into_ret()
                .u32();
                let height = water_height(e);
                // FLD [z]; FCOMPP; TEST AH,5; JP: above water when z >= the
                // height or unordered.
                let z = x87_load32(e.mem.u32(position + 8));
                z < height
            };
            if under {
                e.set_global(WATER_UNDERWATER, 1u8);
                let state = water_state(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x004e_2120,
                    crate::forms::fields::write_u8_at_167(
                        e,
                        crate::word_as(state),
                        crate::word_as(1u8)
                    )
                );
                e.set_global(0x011f_f8c4u32, 1u8);
                let position = typed_call!(
                    crate::draw::FAMILY,
                    0x0045_bb80,
                    crate::draw::packet::world_translate(e, crate::word_as(camera))
                )
                .into_ret()
                .u32();
                let z = x87_quiet_bits(e.mem.u32(position + 8));
                e.set_global(0x011f_f8a8, z);
            } else {
                e.set_global(WATER_UNDERWATER, 0u8);
                let state = water_state(e);
                typed_call!(
                    crate::forms::FAMILY,
                    0x004e_2120,
                    crate::forms::fields::write_u8_at_167(
                        e,
                        crate::word_as(state),
                        crate::word_as(0u8)
                    )
                );
                e.set_global(0x011f_f8c4u32, 0u8);
            }
            let underwater: u8 = e.global(WATER_UNDERWATER);
            e.set_global(0x011f_f104, underwater);
            let height = water_height(e);
            let height = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, height)
            )
            .into_ret()
            .u32();
            let state = water_state(e);
            typed_call!(
                crate::forms::FAMILY,
                0x004e_2140,
                crate::forms::fields::write_u32_at_168(
                    e,
                    crate::word_as(state),
                    crate::word_as(height)
                )
            );
            let state = water_state(e);
            typed_call!(
                crate::forms::FAMILY,
                0x004e_2100,
                crate::forms::fields::write_u8_at_166(
                    e,
                    crate::word_as(state),
                    crate::word_as(1u8)
                )
            );
        } else {
            let state = water_state(e);
            typed_call!(
                crate::forms::FAMILY,
                0x004e_2100,
                crate::forms::fields::write_u8_at_166(
                    e,
                    crate::word_as(state),
                    crate::word_as(0u8)
                )
            );
        }
        let underwater: u8 = e.global(WATER_UNDERWATER);
        e.set_global(0x011f_f104, underwater);

        let sky = typed_call!(
            crate::game_update::FAMILY,
            0x0046_dd00,
            crate::game_update::cell_frame::sky_instance(e)
        )
        .into_ret()
        .u32();
        let first = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let second = typed_call!(
            crate::scene::FAMILY,
            0x0055_85e0,
            crate::scene::frame::held_at_8(e, crate::word_as(first))
        )
        .into_ret()
        .u32();
        let third = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(second))
        )
        .into_ret()
        .u32();
        let source = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(third))
        )
        .addr();
        let direction = at(0x24);
        for i in [0, 4, 8] {
            let word = e.mem.u32(source + i);
            e.mem.set_u32(direction + i, word);
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_0c10,
            crate::dispatch::math::normalize(e, crate::word_as(direction))
        );
        for i in [0, 4, 8] {
            let word = x87_quiet_bits(e.mem.u32(direction + i));
            e.set_global(0x011f_f398 + i, word);
        }

        let sky = typed_call!(
            crate::game_update::FAMILY,
            0x0046_dd00,
            crate::game_update::cell_frame::sky_instance(e)
        )
        .into_ret()
        .u32();
        let first = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, sky));
        let value = typed_call!(
            crate::sky::FAMILY,
            0x0064_28b0,
            crate::sky::unplaced_a_009::sun_glare_property_value(e, crate::word_as(first))
        )
        .into_ret()
        .f64();
        let hundred: f64 = e.global(HUNDRED_DOUBLE);
        let scaled = x87_mul(value, hundred);
        let low = typed_call!(
            crate::forms::FAMILY,
            0x004e_2080,
            crate::forms::run_004e0540::fn_004e2080(e, crate::word_as(0.0), scaled)
        )
        .into_ret()
        .f64();
        let clamped = typed_call!(
            crate::forms::FAMILY,
            0x004e_2050,
            crate::forms::run_004e0540::fn_004e2050(e, crate::word_as(1.0), low)
        )
        .into_ret()
        .f64();
        e.set_global(0x011f_f3a4, x87_store32(clamped));

        let sky = typed_call!(
            crate::game_update::FAMILY,
            0x0046_dd00,
            crate::game_update::cell_frame::sky_instance(e)
        )
        .into_ret()
        .u32();
        let color = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b5d0,
            crate::dispatch::scene::loaded_lock(e, crate::word_as(sky))
        )
        .addr();
        for i in [0, 4, 8] {
            let word = x87_quiet_bits(e.mem.u32(color + i));
            e.set_global(0x011f_f3a8 + i, word);
        }
        // FCOMP against 0.0; TEST AH,0x44; JP: copies unless equal.
        let stored = x87_load32(e.global::<u32>(0x011f_f3a4));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if stored == zero {
            e.set_global(0x011f_f3b4, 0u32);
        } else {
            let word = x87_quiet_bits(e.global::<u32>(0x011f_f3a4));
            e.set_global(0x011f_f3b4, word);
        }
        if engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004e_2180,
            crate::forms::fields::read_water_underwater(e)
        ) != 0
        {
            e.set_global(0x011f_f3b4, 0u32);
        }
        let owner: u32 = e.global(WATER_OWNER);
        let flag = typed_call!(
            crate::ai::FAMILY,
            0x005f_36f0,
            crate::ai::movement::word_at_34(e, crate::word_as(owner))
        )
        .into_ret()
        .u32()
            != 0;
        e.set_global(0x011f_f101, u8::from(flag));
        let refresh = u32::from(e.global::<u8>(WATER_REFRESH));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_3320,
            crate::cell_refs::water::tes_water_system_update_lod_water(
                e,
                crate::word_as(this),
                crate::word_as(camera),
                crate::word_as(refresh)
            )
        );
        let settled = typed_call!(
            crate::scene::FAMILY,
            0x0076_b610,
            crate::scene::helpers::word_8_is_zero(e, crate::word_as(base + 0x3c))
        )
        .into_ret()
        .u8()
            != 0;
        if !settled || e.global::<u8>(WATER_FORCE_B) != 0 || e.global::<u8>(WATER_FORCE_A) != 0 {
            let refresh = u32::from(e.global::<u8>(WATER_REFRESH));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_21b0,
                crate::cell_refs::water::tes_water_system_update_placeable_water(
                    e,
                    crate::word_as(this),
                    crate::word_as(camera),
                    crate::word_as(refresh)
                )
            );
            e.set_global(WATER_REFRESH, 0u8);
            if engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004e_2160,
                crate::forms::methods::query_setting_value(e)
            ) != 0
                && typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004d_c060,
                    crate::cell_refs::methods::renderer_get_value_when_set(e, crate::word_as(0u32))
                )
                .into_ret()
                .i32()
                    >= 2
                && typed_call!(
                    crate::scene::FAMILY,
                    0x0076_b610,
                    crate::scene::helpers::word_8_is_zero(e, crate::word_as(base + 0x3c))
                )
                .into_ret()
                .u8()
                    == 0
            {
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_8950,
                    crate::cell_refs::water::fn_004e8950(e, crate::word_as(this))
                )
                .into_ret()
                .u8()
                    != 0
                {
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004e_8a00,
                        crate::cell_refs::water::fn_004e8a00(e, crate::word_as(this))
                    );
                }
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004e_8ec0,
                    crate::cell_refs::water::tes_water_system_update_water_displacement_simulation(
                        e,
                        crate::word_as(this)
                    )
                );
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004e_6a80,
                crate::cell_refs::water::tes_water_system_update_water_sounds(
                    e,
                    crate::word_as(this)
                )
            );
        }
        e.set_global(WATER_FORCE_A, 0u8);
        e.set_global(WATER_FORCE_B, 0u8);
        typed_call!(
            crate::forms::FAMILY,
            0x004e_20b0,
            crate::forms::fields::write_water_byte_7b4(e, crate::word_as(1u8))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(WATER_SCOPE))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(at(0x20)))
        );
    });
}

// Typed from 004e2050
/// `cdecl(float a, double b)`, result in ST0: `b` when `a >= b` or the two
/// are unordered, otherwise `a` (the smaller of the two).
pub fn fn_004e2050(_e: &mut Engine, a: f32, b: f64) -> f64 {
    let first = x87_load32(a.to_bits());
    if !(first < b) {
        x87_load64(b.to_bits())
    } else {
        first
    }
}

// Typed from 004e2080
/// `cdecl(float a, double b)`, result in ST0: `b` when `a <= b` or the two
/// are unordered, otherwise `a` (the larger of the two).
pub fn fn_004e2080(_e: &mut Engine, a: f32, b: f64) -> f64 {
    let first = x87_load32(a.to_bits());
    if !(first > b) {
        x87_load64(b.to_bits())
    } else {
        first
    }
}

/// `00403e20` (`thiscall`): the address of a setting's value.
const SETTING_ADDRESS: u32 = 0x0040_3e20;
/// `RandomFloat` (Xbox PDB, `00476b70`, cdecl: low, high).
const RANDOM_FLOAT: u32 = 0x0047_6b70;
/// `004dfea0` (no arguments): a random float in `ST0`.
const RANDOM_UNIT: u32 = 0x004d_fea0;
/// The two-float constructor (`00452dc0`, `thiscall(x, y)`).
const POINT2_CONSTRUCT: u32 = 0x0045_2dc0;

/// An `operator new` block of `count` entries of `size` bytes (a size of `0xFFFFFFFF` when the
/// multiplication overflows) with each entry built by `006815c0` (the vector constructor
/// `00401050`), or null when the allocation fails.
fn new_splatter_array(e: &mut Engine, count: u32, size: u32) -> u32 {
    let bytes = count.checked_mul(size).unwrap_or(u32::MAX);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1050,
        crate::dispatch::math::construct_array(
            e,
            crate::word_as(block),
            crate::word_as(size),
            crate::word_as(count),
            crate::word_as(0x0068_15c0u32)
        )
    );
    block
}

/// The value at a setting's address (`00403e20`), as `FLD`/`FSTP` copy it.
fn setting_float(e: &mut Engine, setting: u32) -> u32 {
    let address = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    x87_quiet_bits(e.mem.u32(address))
}

/// `RandomFloat` between the values of the settings `low` and `high` (the high one is read
/// first, as the exe pushes it first), stored as a float.
fn random_between(e: &mut Engine, low: u32, high: u32) -> u32 {
    let high = setting_float(e, high);
    let low = setting_float(e, low);
    x87_store32(
        typed_call!(
            crate::forms::FAMILY,
            0x0047_6b70,
            crate::forms::operations::random_float(e, crate::word_as(low), crate::word_as(high))
        )
        .into_ret()
        .f64(),
    )
}

/// 0.5 (the double at `01011588`) when `004dfea0` is not above the double at `01012060`
/// (`TEST AH,0x41`: below, equal or unordered), else 0.0, stored as a float.
fn random_half(e: &mut Engine) -> u32 {
    let value = typed_call!(
        crate::scene::FAMILY,
        0x004d_fea0,
        crate::scene::unplaced_a_004::random_signed_unit(e)
    )
    .into_ret()
    .f64();
    let zero = e.global::<f64>(ZERO_DOUBLE);
    if value > zero {
        0
    } else {
        x87_store32(x87_load64(e.global::<u64>(HALF_DOUBLE)))
    }
}

/// One splatter corner: the point (`x`, `y`, `z` as pushed) turned by the rotation at `matrix`
/// (`004b4500`) and moved by `center` (`00439e90`), its three words copied to `target`. The
/// temporaries are the exe's (corner `k` at EBP-0xE0, -0xEC, -0xF8, each 0x24 lower).
#[allow(clippy::too_many_arguments)]
fn splatter_corner(
    e: &mut Engine,
    ebp: u32,
    k: u32,
    matrix: u32,
    center: u32,
    point: [u32; 3],
    target: u32,
) {
    let local = ebp - 0xe0 - 0x24 * k;
    let turned = ebp - 0xec - 0x24 * k;
    let moved = ebp - 0xf8 - 0x24 * k;
    let made = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, local, point[0], point[1], point[2])
    );
    let turned = typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(matrix),
            crate::word_as(turned),
            crate::word_as(made)
        )
    )
    .addr();
    let moved = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(turned),
            crate::word_as(moved),
            crate::word_as(center)
        )
    )
    .addr();
    for word in 0..3 {
        let value = e.mem.u32(moved + 4 * word);
        e.mem.set_u32(target + 4 * word, value);
    }
}

/// The four corners of one quad (`a` the half size, `depth` the third word): (-a, a), (a, a),
/// (-a, -a), (a, -a), at `base` .. `base + 3` of the 12-byte `array`.
#[allow(clippy::too_many_arguments)]
fn splatter_quad(
    e: &mut Engine,
    ebp: u32,
    first: u32,
    matrix: u32,
    center: u32,
    half: u32,
    depth: u32,
    array: u32,
    base: u32,
) {
    let plus = x87_quiet_bits(half);
    let minus = plus ^ 0x8000_0000;
    let depth = x87_quiet_bits(depth);
    for (k, x, y) in [
        (0u32, minus, plus),
        (1, plus, plus),
        (2, minus, minus),
        (3, plus, minus),
    ] {
        let target = base.wrapping_add(k).wrapping_mul(0xc).wrapping_add(array);
        splatter_corner(e, ebp, first + k, matrix, center, [x, y, depth], target);
    }
}

/// The six indices of a quad's two triangles (`base`, +2, +1, +1, +2, +3) at entry `quad`*6
/// of the 16-bit `indices`.
fn splatter_triangles(e: &mut Engine, indices: u32, quad: u32, base: u32) {
    let at = indices.wrapping_add(quad.wrapping_mul(6).wrapping_mul(2));
    for (offset, step) in [(0u32, 0u32), (2, 2), (4, 1), (6, 1), (8, 2), (0xa, 3)] {
        e.mem.set_u16(at + offset, base.wrapping_add(step) as u16);
    }
}

// Typed from 004e08a0
/// Builds the screen splatter's geometry for `count` splats (cdecl) and returns its node
/// (`00aa13e0(0xAC)`, constructor `00a5ecb0` with 0; null when the allocation fails): for
/// each splat a quad of 4 corners (12 bytes each), texture coordinates (8 bytes each) and 6
/// 16-bit indices, and with the third texture enabled (`011f941e`) a second set. Each splat's
/// centre is two random values (`004dfea0`) times the frustum floats `01189550`/`01189554`
/// (`00416870` with 0.0); its half size, depth and alternative depth are `RandomFloat`
/// between the settings `011cf9a4`/`011cfaa0`, `011cfae0`/`011cf980` and
/// `011ceca0`/`011cf920`, the alternative used when `004dff00` passes for the setting
/// `011cefe4`; its rotation is the local matrix `004dfdd0` fills; the texture offset is 0.5
/// or 0.0 per axis by two more random values (`00452dc0`), added (`004dfe30`) to (0.5, 0.5),
/// (0, 0.5), (0.5, 0), (0, 0); the second set's half size is the setting `011cf2c4` and its
/// coordinates (1, 1), (0, 1), (1, 0), (0, 0). Each set becomes a `NiTriShape` (`00a74410`,
/// `00aa13e0(0xC4)`) with a texturing property (`00aa13e0(0x70)`, `00b81200`) holding the
/// textures `011c7864` and `011c7860` (the second set: `011c7868`) through `004dfe80`,
/// attached (`00439410`), prepared (`00b57e30` with 0, 0) and added to the node (vtable slot
/// 0xDC with 1).
pub fn fn_004e08a0(e: &mut Engine, count: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0xacu32))
    )
    .into_ret()
    .u32();
    let node = if block == 0 {
        0
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), crate::word_as(0u32))
        )
        .addr()
    };
    let vertices = new_splatter_array(e, count << 2, 0xc);
    let coordinates = new_splatter_array(e, count << 2, 8);
    let index_bytes = count.wrapping_mul(6).checked_mul(2).unwrap_or(u32::MAX);
    let indices = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(index_bytes))
    )
    .into_ret()
    .u32();
    let mut second_vertices = 0;
    let mut second_coordinates = 0;
    let mut second_indices = 0;
    if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
        second_vertices = new_splatter_array(e, count << 2, 0xc);
        second_coordinates = new_splatter_array(e, count << 2, 8);
        let index_bytes = count.wrapping_mul(6).checked_mul(2).unwrap_or(u32::MAX);
        second_indices = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(index_bytes))
        )
        .into_ret()
        .u32();
    }
    // The frame below EBP: the rotation at EBP-0x7C, the centre at EBP-0x88, the texture
    // offset at EBP-0x50 and the temporaries below them.
    e.with_stack(0x2b0, |e, frame| {
        let ebp = frame.addr() + 0x2b0;
        let matrix = ebp - 0x7c;
        let center = ebp - 0x88;
        let offset = ebp - 0x50;
        let mut splat = 0u32;
        while splat < count {
            let random = typed_call!(
                crate::scene::FAMILY,
                0x004d_fea0,
                crate::scene::unplaced_a_004::random_signed_unit(e)
            )
            .into_ret()
            .f64();
            let right = x87_m32(e.global::<u32>(SPLATTER_FRUSTUM_RIGHT));
            let x = x87_store32(x87_mul(random, right));
            let random = typed_call!(
                crate::scene::FAMILY,
                0x004d_fea0,
                crate::scene::unplaced_a_004::random_signed_unit(e)
            )
            .into_ret()
            .f64();
            let top = x87_m32(e.global::<u32>(SPLATTER_FRUSTUM_TOP));
            let y = x87_store32(x87_mul(random, top));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, center, x87_quiet_bits(x), x87_quiet_bits(y), 0u32)
            );
            let half = random_between(e, 0x011c_f9a4, 0x011c_faa0);
            let mut depth = random_between(e, 0x011c_fae0, 0x011c_f980);
            let other_depth = random_between(e, 0x011c_eca0, 0x011c_f920);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
            typed_call!(
                crate::scene::FAMILY,
                0x004d_fdd0,
                crate::scene::unplaced_a_004::matrix3_set_identity(e, crate::word_as(matrix))
            );
            let chance = setting_float(e, 0x011c_efe4);
            if typed_call!(
                crate::scene::FAMILY,
                0x004d_ff00,
                crate::scene::unplaced_a_004::random_chance(e, crate::word_as(chance))
            )
            .into_ret()
            .bool()
            {
                depth = x87_quiet_bits(other_depth);
            }
            let u = random_half(e);
            let v = random_half(e);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(offset),
                    crate::word_as(x87_quiet_bits(u)),
                    crate::word_as(x87_quiet_bits(v))
                )
            );
            let second_half = setting_float(e, 0x011c_f2c4);
            let base = splat << 2;
            splatter_quad(e, ebp, 0, matrix, center, half, depth, vertices, base);
            if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
                splatter_quad(
                    e,
                    ebp,
                    4,
                    matrix,
                    center,
                    second_half,
                    depth,
                    second_vertices,
                    base,
                );
            }
            let half_value = x87_quiet_bits(e.global::<u32>(HALF));
            for (k, (cu, cv)) in [
                (half_value, half_value),
                (0, half_value),
                (half_value, 0),
                (0, 0),
            ]
            .into_iter()
            .enumerate()
            {
                let k = k as u32;
                let local = ebp - 0x1fc - 0x10 * k;
                let sum = ebp - 0x204 - 0x10 * k;
                let made = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(local),
                        crate::word_as(cu),
                        crate::word_as(cv)
                    )
                )
                .addr();
                let moved = typed_call!(
                    crate::scene::FAMILY,
                    0x004d_fe30,
                    crate::scene::unplaced_a_004::point2_add(
                        e,
                        crate::word_as(made),
                        crate::word_as(sum),
                        crate::word_as(offset)
                    )
                )
                .addr();
                let target = coordinates
                    .wrapping_add(base.wrapping_mul(8))
                    .wrapping_add(8 * k);
                let first = e.mem.u32(moved);
                let second = e.mem.u32(moved + 4);
                e.mem.set_u32(target, first);
                e.mem.set_u32(target + 4, second);
            }
            if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
                let one = 0x3f80_0000u32;
                for (k, (cu, cv)) in [(one, one), (0, one), (one, 0), (0, 0)]
                    .into_iter()
                    .enumerate()
                {
                    let k = k as u32;
                    let local = ebp - 0x23c - 8 * k;
                    let made = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0045_2dc0,
                        crate::dispatch::math::point2_new(
                            e,
                            crate::word_as(local),
                            crate::word_as(cu),
                            crate::word_as(cv)
                        )
                    )
                    .addr();
                    let target = second_coordinates
                        .wrapping_add(base.wrapping_mul(8))
                        .wrapping_add(8 * k);
                    let first = e.mem.u32(made);
                    let second = e.mem.u32(made + 4);
                    e.mem.set_u32(target, first);
                    e.mem.set_u32(target + 4, second);
                }
            }
            splatter_triangles(e, indices, splat, base);
            if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
                splatter_triangles(e, second_indices, splat, base);
            }
            splat += 1;
        }
    });
    add_splatter_shape(
        e,
        node,
        count,
        [vertices, coordinates, indices],
        &[SPLATTER_TEXTURES + 4, SPLATTER_TEXTURES],
    );
    if e.global::<u8>(THIRD_TEXTURE_ENABLED) != 0 {
        add_splatter_shape(
            e,
            node,
            count,
            [second_vertices, second_coordinates, second_indices],
            &[SPLATTER_TEXTURES + 8],
        );
    }
    node
}

/// The end of `004e08a0` for one set: the `NiTriShape` (`00aa13e0(0xC4)`, `00a74410` with
/// `count`*4 vertices, no normals or colours, one texture set, `count`*2 triangles; null when
/// the allocation fails), the texturing property (`00aa13e0(0x70)`, `00b81200`) with the
/// textures the pointers in `textures` hold in slots 0, 1, ... (`004dfe80`), attached
/// (`00439410`), prepared (`00b57e30` with 0, 0) and added to the node (vtable slot 0xDC
/// with 1).
fn add_splatter_shape(e: &mut Engine, node: u32, count: u32, set: [u32; 3], textures: &[u32]) {
    let [vertices, coordinates, indices] = set;
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0xc4u32))
    )
    .into_ret()
    .u32();
    let shape = if block == 0 {
        0
    } else {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_4410,
            crate::nimain::tri_shape::construct_from_arrays(
                e,
                crate::word_as(block),
                crate::word_as(count << 2),
                crate::word_as(vertices),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(coordinates),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(count << 1),
                crate::word_as(indices)
            )
        )
        .addr()
    };
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x70u32))
    )
    .into_ret()
    .u32();
    let property = if block == 0 {
        0
    } else {
        typed_call!(
            crate::shader::FAMILY,
            0x00b8_1200,
            crate::shader::splatter_property::construct(e, crate::word_as(block))
        )
        .addr()
    };
    for (slot, &holder) in textures.iter().enumerate() {
        let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            crate::scene::FAMILY,
            0x004d_fe80,
            crate::scene::unplaced_a_004::splatter_set_property_texture(
                e,
                crate::word_as(property),
                crate::word_as(slot as u32),
                crate::word_as(texture)
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9410,
        crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            crate::word_as(shape),
            crate::word_as(property)
        )
    );
    typed_call!(
        crate::shader::FAMILY,
        0x00b5_7e30,
        crate::shader::manager::prepare_object(
            e,
            crate::word_as(shape),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    e.vcall(node, 0xdc, &args![shape, 1u32]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004e_0540, fn_004e0540()),
        entry!(0x004e_08a0, fn_004e08a0(u32) -> u32),
        entry!(0x004e_1650, fn_004e1650(Ptr) -> Ptr),
        entry!(0x004e_19c0, fn_004e19c0(Ptr)),
        entry!(0x004e_1bc0, fn_004e1bc0(Ptr, u32, u32)),
        entry!(0x004e_2050, fn_004e2050(f32, f64) -> f64),
        entry!(0x004e_2080, fn_004e2080(f32, f64) -> f64),
    ]
}
