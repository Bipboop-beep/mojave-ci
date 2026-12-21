//! `MagicBoltProjectile` (the Xbox PDB unit `fallout/magic/magicboltprojectile`, translated in
//! `magicboltprojectile.rs`), native: the bolt projectile's constructor and destructor, its
//! segments and shader, its 3D setup, controller, aiming, flight, hit and collision, its save
//! and load, and the position getter it shares.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `MagicProjectile` base
//! methods, the node, Havok, shader and audio calls and the settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::magic_ball_projectile::actor_layer;
use super::magic_ball_projectile::caster_reference;
use super::magic_ball_projectile::node as projectile_node;
use super::magic_ball_projectile::node_layer;
use super::magic_ball_projectile::setting_bits;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `MagicBoltProjectile`'s two vtables (`0107a8f4` at +0, `0107a8e8` at +0x18).
const MAGIC_BOLT_PROJECTILE_VTABLE: u32 = 0x0107_a8f4;
const MAGIC_BOLT_PROJECTILE_SECOND_VTABLE: u32 = 0x0107_a8e8;
/// `MagicProjectile::MagicProjectile` (`0081dd00`, `RET 0x28`) and `~MagicProjectile`
/// (`0081de70`).
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
/// `MagicProjectile::Clone3D` (`0081e440`, `cdecl`, one word), `CheckShotBehindWall`
/// (`0081eba0`), `SaveGame` (`0081e8c0`, `RET 4`), the load body (`0081e980`, `RET 8`),
/// `InitLoadGame` (`0081ea40`, `RET 8`) and the save size body (`0081e830`, `RET 4`).
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
const MAGIC_PROJECTILE_SAVE_SIZE: u32 = 0x0081_e830;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
/// Settings: the speed scale (`011d16f8`), the running-total part (`011d1758`), the
/// value given to [`fn_00811e00`] (`011d16ec`), the height added for the player (`011d1ae4`),
/// the distance limit (`011d1d00`), `fMagicAreaScale` / `Max` / `Min`, an integer limit
/// (`011d1afc`).
const SPEED_SETTING: u32 = 0x011d_16f8;
const COUNT_SETTING: u32 = 0x011d_1758;
const GLOBAL_SETTING: u32 = 0x011d_16ec;
const PLAYER_HEIGHT_SETTING: u32 = 0x011d_1ae4;
const DISTANCE_SETTING: u32 = 0x011d_1d00;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;
const SEGMENT_LIMIT_SETTING: u32 = 0x011d_1afc;
/// The word [`fn_00811e00`] stores (`011ae61c`) and a byte that stops the aiming
/// (`011dc55c`).
const BOLT_GLOBAL: u32 = 0x011a_e61c;
const AIM_DISABLED: u32 = 0x011d_c55c;
/// The player (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// `00570f70` (`RET 4`), `TESObjectREFR::SetLocationOnReference` (`00575830`, `RET 4`) and
/// `00436aa0` (the reference's position, +0x30).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// The process lists (`011e0e80`): `004610f0` its list at +0x70, `005ae3d0` adds (`RET 4`),
/// `00905330` removes (`RET 4`).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const COLOR_SET: u32 = 0x0041_4430;
const SHADER_SET_821620: u32 = 0x0082_1620;
const SHADER_SET_507780: u32 = 0x0050_7780;
const SHADER_SET_5F9B10: u32 = 0x005f_9b10;
const SHADER_SET_A90: u32 = 0x0080_3a90;
const SHADER_SET_5077A0: u32 = 0x0050_77a0;
const SHADER_SET_B50: u32 = 0x0080_3b50;
const TRANSFORM_APPLY: u32 = 0x004b_4500;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;
const TEMP_EFFECT_SET_IDLE: u32 = 0x0068_9920;
/// `"Bip01 Spine2"`, `"SpecialIdle_AreaEffect"`; fixed strings (`00438170` / `004381b0`).
const TEXT_SPINE: u32 = 0x0101_f618;
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// Constants: `3.4028235e38` (`float`, `0107a8b0`), the default point (`011f426c`, three
/// words), `0.5` (`double`, `01011588`), `0.0` (`double`, `01012060`), `3.0` (`double`,
/// `01021928`), `8.0` (`double`, `010240b0`), `-3.4028235e38` (`float`, `01015f5c`), `0.01`
/// (`float`, `01013ea4`), `5.0` (`float`, `0101712c`), the four words at `011a9ea4`.
const FLOAT_MAX: u32 = 0x0107_a8b0;
const DEFAULT_POINT: u32 = 0x011f_426c;
const HALF: u32 = 0x0101_1588;
const ZERO: u32 = 0x0101_2060;
const THREE: u32 = 0x0102_1928;
const EIGHT: u32 = 0x0102_40b0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const HUNDREDTH: u32 = 0x0101_3ea4;
const FIVE: u32 = 0x0101_712c;
const LEGACY_ROTATION: u32 = 0x011a_9ea4;
fn read_point(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

pub(super) fn write_point(e: &mut Engine, point: u32, words: [u32; 3]) {
    for (i, word) in words.iter().enumerate() {
        e.mem
            .set_u32(point.wrapping_add(4 * crate::crt::small(i)), *word);
    }
}

/// The three words of the point the reference's slot +0x1F4 answers.
fn position_words(e: &mut Engine, this: Ptr) -> [u32; 3] {
    let point = e.vcall(this.addr(), 0x1f4, &[]).u32();
    read_point(e, point)
}

fn setting_int(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(setting))
    );
    e.mem.u32(value)
}

// Typed from 00812b00
/// `bhkCharacterController::GetPosition` (Xbox PDB; the engine map files this address under
/// this unit): `this` is the controller, `out` the one stack argument. Runs
/// `006815c0` on a local, has `GetPosition_ov2` (`00c6e300`) fill it, and copies its first
/// three floats to `out` with `00458620` (a vector copy that leaves the fourth word alone).
pub fn bhk_character_controller_get_position(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0x20, |e, local| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, local));
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_e300,
            crate::havok::character_controller::bhk_character_controller_get_position_ov2(
                e,
                crate::word_as(this),
                crate::word_as(local)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(out), crate::word_as(local))
        );
    });
}

// Typed from 008133b0
pub fn fn_008133b0(e: &mut Engine, this: Ptr) -> f64 {
    x87_load32(e.mem.u32(this.addr() + 0x144))
}

/// A shader configuration: the settings the bolt shader's setters read.
struct ShaderSettings {
    int_a70: u32,
    value_821620: u32,
    value_507780: u32,
    value_5f9b10: u32,
    value_a90: u32,
    color_ab0: [u32; 3],
    color_ae0: [u32; 3],
    value_b30: u32,
    int_8126e0: u32,
    value_5077a0: u32,
    value_b50: u32,
    word_a50: u32,
}

/// The settings [`magic_bolt_projectile_init_3d`] uses.
const INIT_3D_SHADER: ShaderSettings = ShaderSettings {
    int_a70: 0x011d_186c,
    value_821620: 0x011d_1628,
    value_507780: 0x011d_1bec,
    value_5f9b10: 0x011d_1610,
    value_a90: 0x011d_1b2c,
    color_ab0: [0x011d_1be0, 0x011d_1908, 0x011d_18f0],
    color_ae0: [0x011d_1c4c, 0x011d_19d8, 0x011d_1cdc],
    value_b30: 0x011d_174c,
    int_8126e0: 0x011d_1800,
    value_5077a0: 0x011d_16c8,
    value_b50: 0x011d_17c4,
    word_a50: 1,
};

/// The settings [`fn_008139f0`] uses for a chained segment.
const SEGMENT_SHADER: ShaderSettings = ShaderSettings {
    int_a70: 0x011d_1a48,
    value_821620: 0x011d_168c,
    value_507780: 0x011d_17a0,
    value_5f9b10: 0x011d_1610,
    value_a90: 0x011d_1b2c,
    color_ab0: [0x011d_1be0, 0x011d_1908, 0x011d_18f0],
    color_ae0: [0x011d_1c4c, 0x011d_19d8, 0x011d_1cdc],
    value_b30: 0x011d_16b0,
    int_8126e0: 0x011d_1b50,
    value_5077a0: 0x011d_18c0,
    value_b50: 0x011d_1974,
    word_a50: 0,
};

/// A four-float colour (`00414430` on a local with the three settings, read last first,
/// and `1.0`), passed on by value.
fn shader_color(e: &mut Engine, settings: [u32; 3]) -> [u32; 4] {
    let third = setting_bits(e, settings[2]);
    let second = setting_bits(e, settings[1]);
    let first = setting_bits(e, settings[0]);
    e.with_stack(0x10, |e, local| {
        let color = e
            .call(COLOR_SET, &args![local, first, second, third, 1.0f32])
            .u32();
        [
            e.mem.u32(color),
            e.mem.u32(color.wrapping_add(4)),
            e.mem.u32(color.wrapping_add(8)),
            e.mem.u32(color.wrapping_add(12)),
        ]
    })
}

/// Configures a bolt shader with the settings; `shader` answers the shader before each
/// setter (the exe reads it again each time in `Init3D`).
fn configure_shader(
    e: &mut Engine,
    settings: &ShaderSettings,
    shader: &dyn Fn(&mut Engine) -> u32,
) {
    let value = setting_int(e, settings.int_a70);
    let target = shader(e);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3a70,
        crate::magic::absorb_effect::fn_00803a70(e, crate::word_as(target), crate::word_as(value))
    );
    for (setter, setting) in [
        (SHADER_SET_821620, settings.value_821620),
        (SHADER_SET_507780, settings.value_507780),
        (SHADER_SET_5F9B10, settings.value_5f9b10),
        (SHADER_SET_A90, settings.value_a90),
    ] {
        let value = setting_bits(e, setting);
        let target = shader(e);
        super::absorb_effect::set_shader_value(e, setter, target, value);
    }
    let color = shader_color(e, settings.color_ab0);
    let target = shader(e);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3ab0,
        crate::magic::absorb_effect::fn_00803ab0(
            e,
            crate::word_as(target),
            crate::word_as(color[0]),
            crate::word_as(color[1]),
            crate::word_as(color[2]),
            crate::word_as(color[3])
        )
    );
    let color = shader_color(e, settings.color_ae0);
    let target = shader(e);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3ae0,
        crate::magic::absorb_effect::fn_00803ae0(
            e,
            crate::word_as(target),
            crate::word_as(color[0]),
            crate::word_as(color[1]),
            crate::word_as(color[2]),
            crate::word_as(color[3])
        )
    );
    let value = setting_bits(e, settings.value_b30);
    let target = shader(e);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3b30,
        crate::magic::absorb_effect::fn_00803b30(e, crate::word_as(target), crate::word_as(value))
    );
    let value = setting_int(e, settings.int_8126e0);
    let target = shader(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0081_26e0,
        crate::dispatch::lifecycle::set_field_140(e, crate::word_as(target), crate::word_as(value))
    );
    for (setter, setting) in [
        (SHADER_SET_5077A0, settings.value_5077a0),
        (SHADER_SET_B50, settings.value_b50),
    ] {
        let value = setting_bits(e, setting);
        let target = shader(e);
        super::absorb_effect::set_shader_value(e, setter, target, value);
    }
    let target = shader(e);
    typed_call!(
        crate::magic::FAMILY,
        0x0080_3a50,
        crate::magic::absorb_effect::fn_00803a50(
            e,
            crate::word_as(target),
            crate::word_as(settings.word_a50)
        )
    );
    let target = shader(e);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_2360,
        crate::shader::bolt_property::reset(e, crate::word_as(target))
    );
}

/// Points the matrix along the difference at `difference` (three `float`s; its z is
/// cleared): `FromEulerAnglesZYX(atan2(x, y), 0.0, -atan2(z, length of (x, y, 0)))`.
fn aim_matrix(e: &mut Engine, matrix: u32, difference: u32) {
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    let z = x87_quiet_bits(e.mem.u32(difference.wrapping_add(8)));
    e.mem.set_u32(difference.wrapping_add(8), 0.0f32.to_bits());
    let length = x87_store32(f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(difference))
    )));
    let pitch = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x004b_5550,
        crate::crt::misc4::atan2_float(
            e,
            crate::word_as(z),
            crate::word_as(x87_quiet_bits(length))
        )
    ));
    let pitch = x87_store32(-pitch);
    let x = x87_quiet_bits(e.mem.u32(difference));
    let y = x87_quiet_bits(e.mem.u32(difference.wrapping_add(4)));
    let yaw = x87_store32(f64::from(typed_call!(
        crate::crt::FAMILY,
        0x004b_5550,
        crate::crt::misc4::atan2_float(e, crate::word_as(x), crate::word_as(y))
    )));
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9780, crate::nimain::matrix3::from_euler_angles_zyx(e, crate::word_as(matrix), crate::word_as(yaw), crate::word_as(0.0f32), crate::word_as(pitch)); registers matrix, yaw, 0.0f32, pitch);
}

/// The impact sound at the projectile's position (`008ce390` of the projectile form).
fn play_impact_sound(e: &mut Engine, this: Ptr) {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    let sound = typed_call!(
        crate::ai::FAMILY,
        0x008c_e390,
        crate::ai::run_008ce180::word_at_8c(e, crate::word_as(form))
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    e.with_stack(0x0c, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        typed_call!(
            crate::audio::FAMILY,
            0x00ad_73b0,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                e,
                crate::word_as(audio),
                crate::word_as(handle),
                crate::word_as(id),
                0x102u32
            )
        );
        let [x, y, z] = position_words(e, this);
        e.call(
            SOUND_HANDLE_SET_POSITION,
            &args![
                handle,
                x87_quiet_bits(x),
                x87_quiet_bits(y),
                x87_quiet_bits(z)
            ],
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// Sets bit `0x4000` of the controller's filter word (`0070c440`, `00810f90`, `00810ff0`).
fn flag_controller_filter(e: &mut Engine, this: Ptr) {
    e.with_stack(4, |e, filter| {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        );
        e.call(CONTROLLER_FILTER, &args![controller, filter]);
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0f90,
            crate::magic::magic_ball_projectile::fn_00810f90(e, crate::word_as(filter), 1u8)
        );
        let word = e.mem.u32(filter.addr());
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0ff0,
            crate::magic::magic_ball_projectile::bhk_character_controller_set_collision_filter(
                e,
                crate::word_as(controller),
                crate::word_as(word)
            )
        );
    });
}

/// The target reference's `"Bip01 Spine2"` node (slot +0x9C of its node), or null.
fn spine_node(e: &mut Engine, node: u32) -> u32 {
    e.with_stack(4, |e, name| {
        let name_pointer = e
            .call(FIXED_STRING_CONSTRUCT, &args![name, TEXT_SPINE])
            .u32();
        let child = e.vcall(node, 0x9c, &args![name_pointer]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        child
    })
}

/// Makes the flight sound handle (+0xC8) for the sound id, places it at the reference's
/// position (`00436aa0`, or the slot +0x1F4 point when `from_slot`), has it follow the
/// node at +0xC0 and plays it (`Play(1)`).
fn start_flight_sound(e: &mut Engine, this: Ptr, id: u32, from_slot: bool) {
    let base = this.addr();
    e.with_stack(0x0c, |e, temporary| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        );
        let made = typed_call!(
            crate::audio::FAMILY,
            0x00ad_73b0,
            crate::audio::bsaudio::bs_audio_get_sound_handle_by_numeric_id(
                e,
                crate::word_as(audio),
                crate::word_as(temporary),
                crate::word_as(id),
                0x102u32
            )
        )
        .addr();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(base.wrapping_add(0xc8)),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
    let [x, y, z] = if from_slot {
        position_words(e, this)
    } else {
        let position = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(this))
        )
        .addr();
        read_point(e, position)
    };
    e.call(
        SOUND_HANDLE_SET_POSITION,
        &args![
            base.wrapping_add(0xc8),
            x87_quiet_bits(x),
            x87_quiet_bits(y),
            x87_quiet_bits(z)
        ],
    );
    let follow = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xc0))
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8f20,
        crate::bs_audio::handle::set_object_to_follow(
            e,
            crate::word_as(base.wrapping_add(0xc8)),
            crate::word_as(follow)
        )
    );
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(
            e,
            crate::word_as(base.wrapping_add(0xc8)),
            crate::word_as(1u32)
        )
    );
}

// Typed from 00811980
#[allow(clippy::too_many_arguments)]
pub fn magic_bolt_projectile_constructor(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    first_x: u32,
    first_y: u32,
    first_z: u32,
    second_x: u32,
    second_y: u32,
    second_z: u32,
) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_dd00,
        crate::magic::magicprojectile::magic_projectile_magic_projectile(
            e,
            crate::word_as(this),
            crate::word_as(caster),
            crate::word_as(word_2),
            crate::word_as(word_3),
            crate::word_as(word_4),
            crate::word_as(first_x),
            crate::word_as(first_y),
            crate::word_as(first_z),
            crate::word_as(second_x),
            crate::word_as(second_y),
            crate::word_as(second_z)
        )
    );
    e.mem.set_u32(base, MAGIC_BOLT_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BOLT_PROJECTILE_SECOND_VTABLE);
    for offset in [0xa8u32, 0xb4, 0xb8, 0xbc, 0xc0] {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base.wrapping_add(offset)),
                engine_core::Ptr::new(0)
            )
        );
    }
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base.wrapping_add(0xc8)))
    );
    let value = setting_int(e, GLOBAL_SETTING);
    typed_call!(FAMILY, 0x0081_1e00, fn_00811e00(e, value));
    typed_call!(FAMILY, 0x0081_33d0, fn_008133d0(e, this, 0));
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    let speed = f64::from(typed_call!(
        crate::ai::FAMILY,
        0x009b_0bd0,
        crate::ai::fields::explosion_read_f32_at_74(e, crate::word_as(form))
    ));
    let scale = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SPEED_SETTING))
    );
    let value = x87_store32(x87_mul(x87_load32(e.mem.u32(scale)), speed));
    e.mem.set_u32(base.wrapping_add(0x88), value);
    e.mem.set_u32(base.wrapping_add(0xb0), 0);
    e.mem.set_u32(base.wrapping_add(0xc4), 0);
    e.mem.set_u32(base.wrapping_add(0xd4), 0.0f32.to_bits());
    let player = e.mem.u32(PLAYER);
    if e.vcall(caster, 0x2c, &[]).u32() == player
        && typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
        ) != 0
    {
        let player = e.mem.u32(PLAYER);
        let node = typed_call!(
            crate::ai::FAMILY,
            0x0095_0bb0,
            crate::ai::actor_update::player_3d(e, crate::word_as(player), 1u8)
        );
        if !typed_call!(
            crate::forms::FAMILY,
            0x0045_6610,
            crate::forms::unplaced_members::flag_bit_0(e, crate::word_as(node))
        ) {
            let position = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(this))
            )
            .addr();
            let [x, y, z] = read_point(e, position);
            let height = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(PLAYER_HEIGHT_SETTING)
                )
            );
            let z = x87_store32(x87_add(x87_load32(z), x87_m32(e.mem.u32(height))));
            e.with_stack(0x0c, |e, point| {
                write_point(e, point.addr(), [x, y, z]);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_5830,
                    crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                        e,
                        crate::word_as(this),
                        crate::word_as(point)
                    )
                );
            });
        }
    }
    e.with_stack(4, |e, clone| {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
        );
        let cloned = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_e440,
            crate::magic::effect_processing::magic_projectile_clone3_d(e, crate::word_as(form))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(clone),
                crate::word_as(cloned)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(clone),
                engine_core::Ptr::new(0)
            )
        );
        typed_call!(FAMILY, 0x0081_2220, magic_bolt_projectile_init_3d(e, this));
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xb4))
        );
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_0f70,
            crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(this), crate::word_as(node))
        );
        typed_call!(FAMILY, 0x0081_3f30, fn_00813f30(e, this));
        e.with_stack(0x10, |e, velocity| {
            let lowest = x87_store32(-x87_load32(e.mem.u32(FLOAT_MAX)));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005532a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(velocity), crate::word_as(lowest), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(0.0f32)); registers velocity, lowest, 0.0f32, 0.0f32, 0.0f32);
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0080_fb00,
                crate::magic::magic_ball_projectile::fn_0080fb00(
                    e,
                    crate::word_as(controller),
                    crate::word_as(velocity)
                )
            );
        });
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_8230,
            crate::cell_refs::scene_effects::tes_object_cell_add_reference(
                e,
                crate::word_as(cell),
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
        typed_call!(FAMILY, 0x0081_33d0, fn_008133d0(e, this, 0));
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x004f_d3c0,
            crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
        ) != 0
        {
            let form = typed_call!(
                crate::forms::FAMILY,
                0x004f_d400,
                crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
            );
            let sound = typed_call!(
                crate::forms::FAMILY,
                0x004f_d3c0,
                crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
            );
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
            let handle = base.wrapping_add(0xc8);
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8ce0, crate::bs_audio::handle::is_valid(e,crate::word_as(handle)))).bool() {
                engine_core::typed_call!(crate::bs_audio::FAMILY, 0x00ad_8d10, crate::bs_audio::handle::release(e,crate::word_as(handle)));
            }
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xc0))
            ) != 0
            {
                start_flight_sound(e, this, id, false);
            }
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0081_eba0, crate::magic::magicprojectile::magic_projectile_check_shot_behind_wall(e, crate::word_as(this)));
        if caster_reference(e, this) != e.mem.u32(PLAYER) {
            let value = setting_bits(e, COUNT_SETTING);
            typed_call!(
                crate::magic::FAMILY,
                0x0080_fae0,
                crate::magic::magic_ball_projectile::fn_0080fae0(e, crate::word_as(value))
            );
        } else {
            let list = typed_call!(
                crate::forms::FAMILY,
                0x0046_10f0,
                crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
            );
            if list != 0 {
                e.with_stack(4, |e, item| {
                    e.mem.set_u32(item.addr(), base);
                    crate::forms::unplaced_a_005::prepend(e, list, item);
                });
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(clone))
        );
    });
    this
}

// Typed from 00811e00
/// Unnamed in the engine map (`cdecl`, one word): stores it at `011ae61c`.
pub fn fn_00811e00(e: &mut Engine, value: u32) {
    e.mem.set_u32(BOLT_GLOBAL, value);
}

/// Releases a bolt segment's shader and node: `BoltShader::Stop(node, shader)` (the node at
/// `segment + node_offset`, the shader at `segment + shader_offset`), the shader pointer
/// assigned null, and the node detached from its parent (the parent's slot +0xE8).
fn release_segment(e: &mut Engine, shader_slot: u32, node_slot: u32) {
    let shader = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, shader_slot));
    let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node_slot));
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_1470,
        crate::shader::bolt::stop(e, crate::word_as(node), crate::word_as(shader))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(shader_slot),
            engine_core::Ptr::new(0)
        )
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node_slot)) != 0 {
        let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node_slot));
        let parent = typed_call!(
            crate::ai::FAMILY,
            0x0096_11e0,
            crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
        );
        if parent != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node_slot));
            e.vcall(parent, 0xe8, &args![node]);
        }
    }
}

// Typed from 00811e10
pub fn magic_bolt_projectile_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_BOLT_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BOLT_PROJECTILE_SECOND_VTABLE);
    let player = e.mem.u32(PLAYER);
    let player_caster = if player != 0 {
        player.wrapping_add(0x88)
    } else {
        0
    };
    if typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    ) != player_caster
    {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fc90,
            crate::magic::magic_ball_projectile::fn_0080fc90(e, crate::word_as(value))
        );
    }
    let list = typed_call!(
        crate::forms::FAMILY,
        0x0046_10f0,
        crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
    );
    if list != 0 {
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), base);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(item)
                )
            );
        });
    }
    release_segment(e, base.wrapping_add(0xa8), base.wrapping_add(0xb4));
    for offset in [0xc0u32, 0xb4, 0xb8, 0xbc] {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base.wrapping_add(offset)),
                engine_core::Ptr::new(0)
            )
        );
    }
    while e.mem.u32(base.wrapping_add(0xb0)) != 0 {
        let segment = e.mem.u32(base.wrapping_add(0xb0));
        let next = e.mem.u32(segment.wrapping_add(0x1c));
        release_segment(e, segment, segment.wrapping_add(4));
        for offset in [4u32, 0x14, 0x18] {
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(segment.wrapping_add(offset)),
                    engine_core::Ptr::new(0)
                )
            );
        }
        let segment = e.mem.u32(base.wrapping_add(0xb0));
        if segment != 0 {
            typed_call!(FAMILY, 0x0081_2170, fn_00812170(e, Ptr::new(segment), 1));
        }
        e.mem.set_u32(base.wrapping_add(0xb0), next);
    }
    let handle = base.wrapping_add(0xc8);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    for offset in [0xc0u32, 0xbc, 0xb8, 0xb4, 0xa8] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(base.wrapping_add(offset)))
        );
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_de70,
        crate::magic::effect_processing::magic_projectile_destructor(e, crate::word_as(this))
    );
}

// Typed from 00812170
pub fn fn_00812170(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0081_21a0, fn_008121a0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 008121a0
pub fn fn_008121a0(e: &mut Engine, this: Ptr) {
    for offset in [0x18u32, 0x14, 4, 0] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(
                e,
                crate::word_as(this.addr().wrapping_add(offset))
            )
        );
    }
}

/// A new `NiNode` (0xAC bytes through `00aa13e0`, `00a5ecb0(0)`), or null.
fn new_node(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    } else {
        0
    }
}

// Typed from 00812220
/// `MagicBoltProjectile::Init3D` (Xbox PDB): a new node at +0xC0 placed at the slot +0x1F4
/// point (`004f00e0`); a new node at +0xB4 moved there, with `BSXFlags` extra data (made and
/// added when missing) given `00519230(1, 1)`; the shader pointer +0xA8 cleared; the +0xB4
/// node rotated to the reference's angles (`00a59660(z, x, y)`); a bolt shader started on it
/// (`BoltShader::Start(node, 1)`) into +0xA8 and, when there is one, configured from the
/// settings and finished (`00bc2360`).
pub fn magic_bolt_projectile_init_3d(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let follow = new_node(e);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0xc0)),
            crate::word_as(follow)
        )
    );
    let position = e.vcall(base, 0x1f4, &[]).u32();
    let follow = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xc0))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x004f_00e0,
        crate::animation::bip::copy_bip_point(e, crate::word_as(follow), crate::word_as(position))
    );
    let node = new_node(e);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0xb4)),
            crate::word_as(node)
        )
    );
    let position = e.vcall(base, 0x1f4, &[]).u32();
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xb4))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    let key = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xb4))
    );
    let mut flags = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(node), crate::word_as(key))
    )
    .addr();
    if flags == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x10u32)
        );
        flags = if block != 0 {
            engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c4_2f70,
                crate::nimain::flags::construct(e, engine_core::Ptr::new(block))
            )
            .addr()
        } else {
            0
        };
        let key = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a80,
            crate::cell_refs::fields::modelloader_read_addon_node_name(e)
        );
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xb4))
        );
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_bc40, crate::nimain::object_net::add_extra_data(e, crate::word_as(node), crate::word_as(key), crate::word_as(flags)); registers node, key, flags);
    }
    typed_call!(crate::forms::FAMILY, 0x0051_9230, crate::forms::operations::clear_2(e, crate::word_as(flags), 1u32, 1u8); words flags, 1u32, 1u32);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0xa8)),
            engine_core::Ptr::new(0)
        )
    );
    let angles = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this))
    );
    let [x, y, z] = read_point(e, angles);
    e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9660, crate::nimain::matrix3::from_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(x87_quiet_bits(z)), crate::word_as(x87_quiet_bits(x)), crate::word_as(x87_quiet_bits(y))); registers matrix, x87_quiet_bits(z), x87_quiet_bits(x), x87_quiet_bits(y));
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xb4))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(matrix)
            )
        );
    });
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xb4))
    );
    let shader = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_18d0,
        crate::shader::bolt::start(e, crate::word_as(node)); words node; unused 1u32
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(base.wrapping_add(0xa8)),
            crate::word_as(shader)
        )
    );
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xa8))
    ) == 0
    {
        return;
    }
    let slot = base.wrapping_add(0xa8);
    configure_shader(e, &INIT_3D_SHADER, &|e: &mut Engine| {
        typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
    });
}

// Typed from 00812700
pub fn fn_00812700(e: &mut Engine, this: Ptr, time: f32, segment: u32) {
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, segment.wrapping_add(4))
    );
    let start = segment.wrapping_add(8);
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, segment.wrapping_add(0x14))
    ) != 0
    {
        let source = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, segment.wrapping_add(0x14))
        );
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(source))
        );
        let words = read_point(e, position);
        write_point(e, start, words);
    }
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(start))
    );
    e.with_stack(0x30, |e, locals| {
        let difference = locals.addr();
        let matrix = difference.wrapping_add(0x0c);
        let target = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, segment.wrapping_add(0x18))
        );
        let target_position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(target))
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(target_position),
                crate::word_as(difference),
                crate::word_as(start)
            )
        );
        let age = x87_sub(
            f64::from(typed_call!(
                crate::ai::FAMILY,
                0x0081_2870,
                crate::ai::fields::low_process_get_essential_down_timer(e, crate::word_as(this))
            )),
            x87_m32(e.mem.u32(this.addr().wrapping_add(0xd4))),
        );
        let limit = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, 0x011d_1b14u32)
        );
        let limit = x87_load32(e.mem.u32(limit));
        // FCOMP / TEST AH,5 / JP: true when the setting is strictly below.
        let aged = limit < age;
        let speed = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0x88)));
        let length = x87_store32(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(difference))
        )));
        let shader = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, segment));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_2740,
            crate::shader::bolt_property::update(
                e,
                crate::word_as(shader),
                crate::word_as(x87_quiet_bits(time.to_bits())),
                crate::word_as(length),
                crate::word_as(speed),
                crate::word_as(u32::from(aged))
            )
        );
        aim_matrix(e, matrix, difference);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(node),
                crate::word_as(matrix)
            )
        );
    });
}

// Typed from 00812890
pub fn magic_bolt_projectile_post_process(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let caster = typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    );
    let reference = if caster != 0 {
        e.vcall(caster, 0x2c, &[]).u32()
    } else {
        0
    };
    let actor = if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
        reference
    } else {
        0
    };
    let magic_node = if actor != 0 {
        e.vcall(actor.wrapping_add(0x88), 0x30, &[]).u32()
    } else {
        0
    };
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    );
    if magic_node == 0
        || controller == 0
        || typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xb4))
        ) == 0
    {
        return true;
    }
    let value = f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x006c_a4e0,
        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(this))
    ));
    // FCOMP / TEST AH,5 / JP: on when strictly below.
    if value < e.mem.f64(HALF)
        && actor == e.mem.u32(PLAYER)
        && !{
            let player = e.mem.u32(PLAYER);
            (typed_call!(
                crate::game_update::FAMILY,
                0x004e_af60,
                crate::game_update::readers::third_person(e, crate::word_as(player))
            ) != 0)
        }
    {
        let position = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(magic_node))
        );
        let words = read_point(e, position);
        e.with_stack(0x0c, |e, point| {
            write_point(e, point.addr(), words);
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xb4))
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(point)
                )
            );
        });
    }
    let value = f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x006c_a4e0,
        crate::pathing::builder_accessors::initial_heading(e, crate::word_as(this))
    ));
    if value > e.mem.f64(ZERO) {
        e.with_stack(0x58, |e, locals| {
            let start = locals.addr();
            let controller_position = start.wrapping_add(0x0c);
            let difference = start.wrapping_add(0x1c);
            let matrix = start.wrapping_add(0x28);
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xb4))
            );
            let position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(node))
            );
            let words = read_point(e, position);
            write_point(e, start, words);
            typed_call!(
                leaf::FAMILY,
                0x0068_15c0,
                leaf::same_word(e, controller_position)
            );
            typed_call!(
                FAMILY,
                0x0081_2b00,
                bhk_character_controller_get_position(
                    e,
                    Ptr::new(controller),
                    Ptr::new(controller_position),
                )
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(controller_position),
                    crate::word_as(difference),
                    crate::word_as(start)
                )
            );
            aim_matrix(e, matrix, difference);
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xb4))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(matrix)
                )
            );
        });
    }
    e.with_stack(0x0c, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8)
        );
        let node = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xb4))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
        );
    });
    false
}

/// The default point's three words (`011f426c`), then the controller's position over them
/// when there is a controller ([`bhk_character_controller_get_position`]).
fn controller_position(e: &mut Engine, this: Ptr, out: u32) {
    let words = read_point(e, DEFAULT_POINT);
    write_point(e, out, words);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    ) != 0
    {
        let controller = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        ))
        .ptr();
        typed_call!(
            FAMILY,
            0x0081_2b00,
            bhk_character_controller_get_position(e, controller, Ptr::new(out))
        );
    }
}

/// `00bc28b0` on the main shader, or (while moving) only when `+0x140 * the shader's
/// float` of the shader is below `006ca4e0 * +0x88`.
fn update_main_shader(
    e: &mut Engine,
    this: Ptr,
    time: f32,
    moving: bool,
    length: &dyn Fn(&mut Engine) -> u32,
) {
    let base = this.addr();
    let update = if moving {
        let reach = x87_mul(
            f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x006c_a4e0,
                crate::pathing::builder_accessors::initial_heading(e, crate::word_as(this))
            )),
            x87_m32(e.mem.u32(base.wrapping_add(0x88))),
        );
        let shader = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xa8))
        );
        let count = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x008d_8b80,
            crate::ai::fields::middle_high_process_get_current_furniture(e, crate::word_as(shader))
        ))
        .i32();
        let shader = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xa8))
        );
        let per = typed_call!(FAMILY, 0x0081_33b0, fn_008133b0(e, Ptr::new(shader)));
        // FCOMP / TEST AH,5 / JP: on when strictly below.
        x87_mul(per, f64::from(count)) < reach
    } else {
        true
    };
    if update {
        let speed = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x88)));
        let length = length(e);
        let shader = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xa8))
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_28b0,
            crate::shader::bolt_property::dispatch(
                e,
                crate::word_as(shader),
                crate::word_as(x87_quiet_bits(time.to_bits())),
                crate::word_as(length),
                crate::word_as(speed),
                crate::word_as(u32::from(moving))
            )
        );
    }
}

// Typed from 00812b60
pub fn fn_00812b60(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let time_value = x87_load32(time.to_bits());
    // FCOMP / TEST AH,0x44 / JP: stops only when equal.
    if time_value == e.mem.f64(ZERO) {
        return;
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let node = projectile_node(e, this);
    let translate = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
    )
    .addr();
    let head = read_point(e, translate);
    let state = e.mem.u32(base.wrapping_add(0xac));
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xa8))
    ) != 0
        && state == 0
    {
        if !bolt_fly(e, this, time) {
            return;
        }
    } else if e.mem.u32(base.wrapping_add(0xac)) == 1 {
        update_segments(e, this, time);
    }
    let limit = setting_int(e, SEGMENT_LIMIT_SETTING) as i32;
    if !(limit > 0 || e.mem.u8(AIM_DISABLED) != 0) {
        aim_bolt(e, this, time, head);
    }
    if typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xc0))
    ) != 0
    {
        let position = e.vcall(base, 0x1f4, &[]).u32();
        let follow = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xc0))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x004f_00e0,
            crate::animation::bip::copy_bip_point(
                e,
                crate::word_as(follow),
                crate::word_as(position)
            )
        );
    }
    let shader = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xa8))
    );
    let finished = if typed_call!(FAMILY, 0x0081_3370, fn_00813370(e, Ptr::new(shader))) {
        true
    } else {
        if e.mem.u32(base.wrapping_add(0xac)) != 1 {
            return;
        }
        let age = x87_sub(
            f64::from(typed_call!(
                crate::ai::FAMILY,
                0x0081_2870,
                crate::ai::fields::low_process_get_essential_down_timer(e, crate::word_as(this))
            )),
            x87_m32(e.mem.u32(base.wrapping_add(0xd4))),
        );
        // FCOMP / TEST AH,0x41 / JNZ: on when above.
        age > e.mem.f64(THREE)
    };
    if !finished {
        return;
    }
    let handle = base.wrapping_add(0xc8);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_88f0,
            crate::bs_audio::handle::stop(e, crate::word_as(handle))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    if e.mem.u32(base.wrapping_add(0xb0)) == 0 {
        e.vcall(base, 0xc4, &args![1u32]);
    }
}

/// [`fn_00812b60`]'s flying state; answers whether the update goes on (slot +0x30C).
fn bolt_fly(e: &mut Engine, this: Ptr, time: f32) -> bool {
    let base = this.addr();
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    );
    let height = x87_store32(typed_call!(
        crate::magic::FAMILY,
        0x0081_0a80,
        crate::magic::magic_ball_projectile::fn_00810a80(e, crate::word_as(controller))
    ));
    let limit = f64::from(typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_87d0,
        crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(height))
    ));
    let position = e.vcall(base, 0x1f4, &[]).u32();
    let z = x87_load32(e.mem.u32(position.wrapping_add(8)));
    // TEST AH,0x41 / JP: on when below or equal (ordered).
    if z <= limit {
        let [x, y, z] = position_words(e, this);
        e.vcall(base, 0x304, &args![x, y, z, 0u32, 0u32, 1u32]);
    }
    e.with_stack(0x30, |e, locals| {
        let step = locals.addr();
        let before = step.wrapping_add(0x0c);
        let after = step.wrapping_add(0x18);
        let difference = step.wrapping_add(0x24);
        let speed = x87_store32(x87_mul(
            x87_load32(e.mem.u32(base.wrapping_add(0x88))),
            x87_m32(time.to_bits()),
        ));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, step, 0.0f32, speed, 0.0f32)
        );
        controller_position(e, this, before);
        e.vcall(
            base,
            0x250,
            &args![x87_quiet_bits(time.to_bits()), step, 0xfu32],
        );
        controller_position(e, this, after);
        let out = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(after),
                crate::word_as(difference),
                crate::word_as(before)
            )
        )
        .addr();
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(out))
        ));
        let travelled = base.wrapping_add(0x8c);
        let sum = x87_add(length, x87_m32(e.mem.u32(travelled)));
        e.mem.set_u32(travelled, x87_store32(sum));
    });
    let limit = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(DISTANCE_SETTING))
    );
    let distance = x87_load32(e.mem.u32(base.wrapping_add(0x8c)));
    let limit = x87_load32(e.mem.u32(limit));
    // FCOMPP (the limit against the distance) / TEST AH,5 / JP: on when the limit is below.
    if limit < distance {
        e.vcall(base, 0xc4, &args![1u32]);
    }
    e.vcall(base, 0x30c, &[]).bool()
}

/// [`fn_00812b60`]'s segment walk (state 1).
fn update_segments(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let mut previous = 0u32;
    let mut segment = e.mem.u32(base.wrapping_add(0xb0));
    while segment != 0 {
        typed_call!(FAMILY, 0x0081_2700, fn_00812700(e, this, time, segment));
        let next = e.mem.u32(segment.wrapping_add(0x1c));
        let shader = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, segment));
        if typed_call!(FAMILY, 0x0081_3370, fn_00813370(e, Ptr::new(shader))) {
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, segment.wrapping_add(4))
            );
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, crate::word_as(node))
            );
            if parent != 0 {
                let node = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, segment.wrapping_add(4))
                );
                e.vcall(parent, 0xe8, &args![node]);
            }
            let following = e.mem.u32(segment.wrapping_add(0x1c));
            if previous == 0 {
                e.mem.set_u32(base.wrapping_add(0xb0), following);
            } else {
                e.mem.set_u32(previous.wrapping_add(0x1c), following);
            }
            for offset in [4u32, 0, 0x14, 0x18] {
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(segment.wrapping_add(offset)),
                        engine_core::Ptr::new(0)
                    )
                );
            }
            typed_call!(FAMILY, 0x0081_2170, fn_00812170(e, Ptr::new(segment), 1));
        } else {
            previous = segment;
        }
        segment = next;
    }
}

/// [`fn_00812b60`]'s aiming of the main shader and node.
fn aim_bolt(e: &mut Engine, this: Ptr, time: f32, head: [u32; 3]) {
    let base = this.addr();
    let moving = e.mem.u32(base.wrapping_add(0xac)) != 0;
    e.with_stack(0x60, |e, locals| {
        let start = locals.addr();
        let difference = start.wrapping_add(0x0c);
        let matrix = start.wrapping_add(0x18);
        let other = start.wrapping_add(0x3c);
        write_point(e, start, head);
        if typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xbc))
        ) != 0
        {
            let target = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xbc))
            );
            let target_position = typed_call!(
                crate::draw::FAMILY,
                0x0045_bb80,
                crate::draw::packet::world_translate(e, crate::word_as(target))
            );
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(target_position),
                    crate::word_as(difference),
                    crate::word_as(start)
                )
            );
            update_main_shader(e, this, time, moving, &|e: &mut Engine| {
                x87_store32(f64::from(typed_call!(
                    crate::pathing::FAMILY,
                    0x0045_7990,
                    crate::pathing::point::length(e, crate::word_as(difference))
                )))
            });
            aim_matrix(e, matrix, difference);
            let node = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xb4))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(matrix)
                )
            );
        } else if typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        ) != 0
        {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
            let controller = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            ))
            .ptr();
            typed_call!(
                FAMILY,
                0x0081_2b00,
                bhk_character_controller_get_position(e, controller, Ptr::new(other))
            );
            let out = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(start),
                    crate::word_as(difference),
                    crate::word_as(other)
                )
            )
            .addr();
            let length = x87_store32(f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(out))
            )));
            update_main_shader(e, this, time, moving, &move |_: &mut Engine| length);
            let shader = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xa8))
            );
            if typed_call!(
                crate::particles::FAMILY,
                0x00ee_8990,
                crate::particles::data::answer_false(e, crate::word_as(shader))
            ) {
                typed_call!(FAMILY, 0x0081_33d0, fn_008133d0(e, this, 2));
                flag_controller_filter(e, this);
            }
        }
    });
}

// Typed from 00813370
pub fn fn_00813370(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    e.mem.u8(base.wrapping_add(0x174)) == 0
        && e.mem.i32(base.wrapping_add(0x78)) >= e.mem.i32(base.wrapping_add(0x7c))
}

// Typed from 008133d0
pub fn fn_008133d0(e: &mut Engine, this: Ptr, state: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0xac), state);
}

// Typed from 008133f0
#[allow(clippy::too_many_arguments)]
pub fn fn_008133f0(
    e: &mut Engine,
    this: Ptr,
    x: u32,
    y: u32,
    z: u32,
    passed: u32,
    reference: u32,
    flag: u8,
) {
    let base = this.addr();
    let actor = if reference != 0 && e.vcall(reference, 0x100, &[]).bool() {
        reference
    } else {
        0
    };
    if actor != 0
        && (typed_call!(
            crate::ai::FAMILY,
            0x008a_ce90,
            crate::ai::actor_life_state::is_ghost(e, crate::word_as(actor))
        ) != 0)
    {
        return;
    }
    let time = x87_store32(f64::from(typed_call!(
        crate::ai::FAMILY,
        0x0081_2870,
        crate::ai::fields::low_process_get_essential_down_timer(e, crate::word_as(this))
    )));
    e.mem.set_u32(base.wrapping_add(0xd4), time);
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    ) != 0
    {
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        );
        if typed_call!(
            crate::havok::FAMILY,
            0x0062_1270,
            crate::havok::bodies::flags_masked(
                e,
                crate::word_as(controller.wrapping_add(0x410)),
                0x8000u32
            )
        ) != 0
        {
            e.vcall(base, 0x310, &[]);
        }
        flag_controller_filter(e, this);
    }
    typed_call!(FAMILY, 0x0081_33d0, fn_008133d0(e, this, 1));
    let flag = flag != 0;
    // The point argument lives in the caller's stack; the difference below takes its
    // address.
    e.with_stack(0x0c, |e, point| {
        let point = point.addr();
        write_point(e, point, [x, y, z]);
        let node = projectile_node(e, this);
        if node != 0 {
            let transform = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(node))
            );
            let offset = e.with_stack(0x0c, |e, out| {
                let moved = e
                    .call(TRANSFORM_APPLY, &args![transform, out, EXPLOSION_OFFSET])
                    .u32();
                read_point(e, moved)
            });
            let at = read_point(e, point);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_f000,
                crate::magic::projectiles::apply_impulse(
                    e,
                    crate::word_as(this),
                    crate::word_as(at[0]),
                    crate::word_as(at[1]),
                    crate::word_as(at[2]),
                    crate::word_as(offset[0]),
                    crate::word_as(offset[1]),
                    crate::word_as(offset[2]),
                    crate::word_as(passed)
                )
            );
        }
        if reference != 0 {
            let player = e.mem.u32(PLAYER);
            if reference != player
                || (typed_call!(
                    crate::game_update::FAMILY,
                    0x004e_af60,
                    crate::game_update::readers::third_person(e, crate::word_as(player))
                ) != 0)
            {
                e.mem.set_u32(base.wrapping_add(0xc4), reference);
                let target = e.mem.u32(base.wrapping_add(0xc4));
                let target_node = e.vcall(target, 0x1d0, &[]).u32();
                if target_node != 0 {
                    let spine = spine_node(e, target_node);
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(base.wrapping_add(0xbc)),
                            crate::word_as(spine)
                        )
                    );
                }
            }
        }
        let node = projectile_node(e, this);
        let translate = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        let head = read_point(e, translate);
        let length = e.with_stack(0x18, |e, locals| {
            let start = locals.addr();
            let difference = start.wrapping_add(0x0c);
            write_point(e, start, head);
            let out = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(start),
                    crate::word_as(difference),
                    crate::word_as(point)
                )
            )
            .addr();
            x87_store32(f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(out))
            )))
        });
        let speed = x87_quiet_bits(e.mem.u32(base.wrapping_add(0x88)));
        let hundredth = x87_quiet_bits(e.mem.u32(HUNDREDTH));
        let shader = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, base.wrapping_add(0xa8))
        );
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00bc_28b0,
            crate::shader::bolt_property::dispatch(
                e,
                crate::word_as(shader),
                crate::word_as(hundredth),
                crate::word_as(x87_quiet_bits(length)),
                crate::word_as(speed),
                0
            )
        );
        if !flag {
            let [px, py, pz] = position_words(e, this);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            );
            let kind = typed_call!(
                crate::magic::FAMILY,
                0x0081_0fd0,
                crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
            );
            let caster = typed_call!(
                crate::ai::FAMILY,
                0x0091_85e0,
                crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_7160,
                crate::magic::magic_caster_targets::magic_caster_find_targets_ov2(
                    e,
                    crate::word_as(caster),
                    crate::word_as(kind),
                    crate::word_as(cell),
                    crate::word_as(px),
                    crate::word_as(py),
                    crate::word_as(pz),
                    crate::word_as(this),
                    crate::word_as(reference),
                    0u32,
                    1.0f32,
                    1.0f32
                )
            );
        }
        e.mem.set_u32(base.wrapping_add(0xc4), 0);
        let model = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
        )
        .wrapping_add(0x18);
        if e.vcall(model, 0x14, &[]).u32() == 0 {
            return;
        }
        let item = typed_call!(
            crate::cell_refs::FAMILY,
            0x0058_6150,
            crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
        )
        .addr();
        let area = typed_call!(
            crate::magic::FAMILY,
            0x0040_4420,
            crate::magic::operations::effect_item_get_area(e, crate::word_as(item))
        );
        let scale_value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(AREA_SCALE))
        );
        let mut scale = x87_store32(x87_mul(x87_load32(e.mem.u32(scale_value)), f64::from(area)));
        let max = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(AREA_SCALE_MAX))
        );
        // FCOMPP / TEST AH,5 / JP: lowered when the maximum is below.
        if x87_load32(e.mem.u32(max)) < x87_load32(scale) {
            scale = setting_bits(e, AREA_SCALE_MAX);
        } else {
            let min = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, crate::word_as(AREA_SCALE_MIN))
            );
            // FCOMPP / TEST AH,0x41 / JNZ: raised when the minimum is above.
            if x87_load32(e.mem.u32(min)) > x87_load32(scale) {
                scale = setting_bits(e, AREA_SCALE_MIN);
            }
        }
        // The exe keeps the scale in a local nothing reads afterwards.
        let _unused_scale = scale;
        let model = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
        )
        .wrapping_add(0x18);
        let path = e.vcall(model, 0x14, &[]).u32();
        let offset = if projectile_node(e, this) != 0 {
            let node = projectile_node(e, this);
            let transform = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            );
            e.with_stack(0x0c, |e, out| {
                let moved = e
                    .call(TRANSFORM_APPLY, &args![transform, out, EXPLOSION_OFFSET])
                    .u32();
                read_point(e, moved)
            })
        } else {
            read_point(e, EXPLOSION_OFFSET)
        };
        let five = x87_quiet_bits(e.mem.u32(FIVE));
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let effect = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_90b0,
            crate::magic::effect_updates::create_particle(
                e,
                crate::word_as(cell),
                crate::word_as(five),
                crate::word_as(path),
                crate::word_as(offset[0]),
                crate::word_as(offset[1]),
                crate::word_as(offset[2]),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(1.0f32),
                crate::word_as(7u32),
                crate::word_as(0u32)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0068_9920,
            crate::magic::temp_effects::bs_temp_effect_particle_play_sequence(
                e,
                crate::word_as(effect),
                crate::word_as(TEXT_SPECIAL_IDLE_AREA_EFFECT)
            )
        );
    });
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    if typed_call!(
        crate::ai::FAMILY,
        0x008c_e390,
        crate::ai::run_008ce180::word_at_8c(e, crate::word_as(form))
    ) != 0
        && !flag
    {
        play_impact_sound(e, this);
    }
}

// Typed from 008139f0
pub fn fn_008139f0(e: &mut Engine, this: Ptr, target: u32, item: u32) {
    let base = this.addr();
    if item != 0 {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, item));
        if id
            != typed_call!(
                crate::cell_refs::FAMILY,
                0x0058_6150,
                crate::cell_refs::records::get_tes_world_space_p_music_type(
                    e,
                    crate::word_as(this)
                )
            )
            .addr()
        {
            return;
        }
        if e.vcall(target, 4, &[]).u32() == e.mem.u32(base.wrapping_add(0xc4)) {
            return;
        }
    }
    let node = new_node(e);
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let root = typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_97a0,
        crate::cell_refs::components::tesobjectcell_query_argument(e, crate::word_as(cell))
    )
    .addr();
    e.vcall(root, 0xdc, &args![node, 1u32]);
    let shader = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00bc_18d0,
        crate::shader::bolt::start(e, crate::word_as(node)); words node; unused 0u32
    );
    if shader != 0 {
        configure_shader(e, &SEGMENT_SHADER, &move |_: &mut Engine| shader);
    }
    let position = e.with_stack(0x0c, |e, out| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out));
        let controller = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        ))
        .ptr();
        typed_call!(
            FAMILY,
            0x0081_2b00,
            bhk_character_controller_get_position(e, controller, out)
        );
        read_point(e, out.addr())
    });
    let current = e.mem.u32(base.wrapping_add(0xc4));
    let current_node = if current != 0 {
        e.vcall(current, 0x1d0, &[]).u32()
    } else {
        0
    };
    let source = if current_node != 0 {
        spine_node(e, current_node)
    } else {
        0
    };
    let reference = e.vcall(target, 4, &[]).u32();
    let target_node = e.vcall(reference, 0x1d0, &[]).u32();
    if target_node == 0 {
        return;
    }
    let mut destination = spine_node(e, target_node);
    if destination == 0 {
        destination = target_node;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x20u32)
    )
    .addr();
    let segment = if block != 0 {
        typed_call!(FAMILY, 0x0081_3ea0, fn_00813ea0(e, Ptr::new(block))).addr()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(segment), crate::word_as(shader))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(segment.wrapping_add(4)),
            crate::word_as(node)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(segment.wrapping_add(0x14)),
            crate::word_as(source)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(segment.wrapping_add(0x18)),
            crate::word_as(destination)
        )
    );
    write_point(e, segment.wrapping_add(8), position);
    let first = e.mem.u32(base.wrapping_add(0xb0));
    e.mem.set_u32(segment.wrapping_add(0x1c), first);
    typed_call!(FAMILY, 0x0081_2700, fn_00812700(e, this, 0.0, segment));
    e.mem.set_u32(base.wrapping_add(0xb0), segment);
}

// Typed from 00813ea0
pub fn fn_00813ea0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(base), engine_core::Ptr::new(0))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(4)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(8))
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(0x14)),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(base.wrapping_add(0x18)),
            engine_core::Ptr::new(0)
        )
    );
    this
}

// Typed from 00813f30
pub fn fn_00813f30(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let object = e.mem.u32(base.wrapping_add(0x68));
    if object == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, object)) != 0 {
        return;
    }
    let mut controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = if cell != 0 {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    } else {
        0
    };
    if controller == 0 {
        controller = e.with_stack(0xc8, |e, info| build_controller(e, this, info, world));
    }
    if controller == 0 {
        return;
    }
    if cell != 0 && world != 0 {
        let height = x87_store32(typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64());
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(height)
            )
        );
    } else {
        let lowest = x87_quiet_bits(e.mem.u32(LOWEST_FLOAT));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(lowest)
            )
        );
    }
    let old_world = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1ad0,
        crate::havok::camera_caster::controller_world(e, crate::word_as(controller))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0c90,
        crate::havok::character_controller::bhk_character_controller_set_world(
            e,
            crate::word_as(controller),
            crate::word_as(world)
        )
    );
    let node = projectile_node(e, this);
    let current = typed_call!(
        crate::magic::FAMILY,
        0x0081_0660,
        crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
    );
    let mut changed = true;
    if current != node {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d7a0,
            crate::havok::character_controller::bhk_character_controller_set_ni_object(
                e,
                crate::word_as(controller),
                crate::word_as(node)
            )
        );
        if world != 0
            && (typed_call!(
                crate::game_update::FAMILY,
                0x004b_ae00,
                crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))
            ) != 0)
        {
            e.vcall(controller, 0xd0, &args![0u32]);
            let object = typed_call!(
                crate::magic::FAMILY,
                0x0081_0660,
                crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_b910,
                crate::shader::shader_util::wireframe(e, crate::word_as(object), 1)
            );
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(node),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        changed = true;
    }
    let [x, y, mut z] = position_words(e, this);
    if old_world != world {
        if old_world != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9ee0,
                crate::havok::display_streams::bhk_world_remove_objects(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
        z = x87_store32(x87_add(x87_load32(z), e.mem.f64(EIGHT)));
        changed = true;
    }
    if world == 0 {
        return;
    }
    e.with_stack(0x0c, |e, position| {
        write_point(e, position.addr(), [x, y, z]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
    });
    if changed {
        let layer = e.with_stack(4, |e, filter| {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter))
            )
        });
        e.vcall(world, 0xd0, &args![node, 1u32, 0u32, layer, 0u32]);
    } else {
        // `changed` starts true and is only ever set true, so this is never reached; it is
        // translated as the exe has it.
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_9f50,
            crate::havok::display_streams::bhk_world_update_position(
                e,
                crate::word_as(node),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }
}

/// [`fn_00813f30`]'s controller construction on the local construction info.
fn build_controller(e: &mut Engine, this: Ptr, info: Ptr, world: u32) -> u32 {
    let base = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_da50,
        crate::havok::character_controller::fn_00c6da50(e, crate::word_as(info), 1u8)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0550,
        crate::magic::magic_ball_projectile::fn_00810550(e, crate::word_as(info), 1.0f32)
    );
    let node = projectile_node(e, this);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_c890,
        crate::ai::actor_life_state::set_word_80(e, crate::word_as(info), crate::word_as(node))
    );
    let position = e.vcall(base, 0x1f4, &[]).u32();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0510,
        crate::magic::magic_ball_projectile::fn_00810510(
            e,
            crate::word_as(info),
            crate::word_as(position)
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0085_7230,
        crate::forms::records::set_tes_save_load_game_m_p_currently_saving_form_header(
            e,
            crate::word_as(info),
            crate::word_as(world)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_7860,
        crate::magic::effect_setting::set_float_90(e, crate::word_as(info), 0.0f32)
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    let shape = if block != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(block), 1.0f32, 1u8); words block, 1.0f32, 1u32).addr()
    } else {
        0
    };
    typed_call!(
        crate::magic::FAMILY,
        0x0081_05c0,
        crate::magic::magic_ball_projectile::fn_008105c0(
            e,
            crate::word_as(info),
            crate::word_as(shape)
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0530,
        crate::magic::magic_ball_projectile::fn_00810530(e, crate::word_as(info), 0u8)
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(manager))
    ) {
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0590,
            crate::magic::magic_ball_projectile::fn_00810590(e, crate::word_as(info), 7u32, 0u32)
        );
    } else {
        let reference = caster_reference(e, this);
        let layer = if reference != 0 {
            if e.vcall(reference, 0x100, &[]).bool() {
                actor_layer(e, reference)
            } else {
                let reference_node = e.vcall(reference, 0x1d0, &[]).u32();
                node_layer(e, reference_node)
            }
        } else {
            let own_node = projectile_node(e, this);
            node_layer(e, own_node)
        };
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0590,
            crate::magic::magic_ball_projectile::fn_00810590(
                e,
                crate::word_as(info),
                7u32,
                crate::word_as(layer)
            )
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0570,
        crate::magic::magic_ball_projectile::fn_00810570(e, crate::word_as(info), 6u32)
    );
    let block = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3300,
        crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x660u32)
    );
    let made = if block != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_6eb0,
            crate::magic::effect_classes::character_listener_spell_construct(
                e,
                crate::word_as(block),
                crate::word_as(info),
                crate::word_as(this)
            )
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::magic::FAMILY,
        0x0081_06b0,
        crate::magic::magic_ball_projectile::fn_008106b0(e, crate::word_as(made), 1.0f32)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_05e0,
        crate::magic::magic_ball_projectile::fn_008105e0(e, crate::word_as(made), 1u8)
    );
    let flag = typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0610,
        crate::magic::magic_ball_projectile::fn_00810610(
            e,
            crate::word_as(made),
            crate::word_as(flag)
        )
    );
    // The argument is an `NiPointer` built in its stack slot; the callee owns it.
    let holder = e.with_stack(4, |e, slot| {
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(made))
        );
        e.mem.u32(slot.addr())
    });
    let object = e.mem.u32(base.wrapping_add(0x68));
    e.vcall(object, 0x290, &args![holder]);
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0640,
        crate::magic::magic_ball_projectile::fn_00810640(
            e,
            crate::word_as(made),
            crate::word_as(base)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_de10,
        crate::havok::character_controller::fn_00c6de10(e, crate::word_as(info))
    );
    made
}

// Typed from 00814590
pub fn fn_00814590(e: &mut Engine, this: Ptr, buffer: u32) -> u16 {
    let mut size = 0u16;
    let base_size = e
        .call(MAGIC_PROJECTILE_SAVE_SIZE, &args![this, buffer])
        .u16();
    size = size.wrapping_add(base_size);
    size = size.wrapping_add(4);
    size = size.wrapping_add(4);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x30
    {
        size = size.wrapping_add(0xc);
        size = size.wrapping_add(0x10);
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(4);
    size = size.wrapping_add(2);
    let mut segment = e.mem.u32(this.addr().wrapping_add(0xb0));
    while segment != 0 {
        size = size.wrapping_add(4);
        segment = e.mem.u32(segment.wrapping_add(0x1c));
    }
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x71
    {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 00814670
pub fn fn_00814670(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_e8c0,
        crate::magic::effect_processing::magic_projectile_save_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer)
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79b0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(0xac)),
            4u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0x88)),
            4u32
        )
    );
    e.with_stack(0x30, |e, locals| {
        let translate = locals.addr();
        let rotation = translate.wrapping_add(0x0c);
        let value = translate.wrapping_add(0x1c);
        let id = translate.wrapping_add(0x20);
        let count = translate.wrapping_add(0x24);
        let segment_id = translate.wrapping_add(0x28);
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) >= 0x30
        {
            let node = projectile_node(e, this);
            let world = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
            )
            .addr();
            let words = read_point(e, world);
            write_point(e, translate, words);
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(translate),
                    0xcu32
                )
            );
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
            let node = projectile_node(e, this);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d230,
                crate::cell_refs::placeable_water::local_rotation_quaternion(
                    e,
                    crate::word_as(node),
                    crate::word_as(rotation)
                )
            );
            let manager = e.mem.u32(SAVE_LOAD_MANAGER);
            typed_call!(
                crate::forms::FAMILY,
                0x0085_79b0,
                crate::forms::operations::tessaveloadgame_invoke_memcpy(
                    e,
                    crate::word_as(manager),
                    crate::word_as(rotation),
                    0x10u32
                )
            );
            e.mem.set_u32(value, 0.0f32.to_bits());
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, base.wrapping_add(0xa8))
            ) != 0
            {
                let shader = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, base.wrapping_add(0xa8))
                );
                let saved = x87_store32(f64::from(typed_call!(
                    crate::forms::FAMILY,
                    0x0051_b860,
                    crate::forms::fallout_shared::float_70(e, crate::word_as(shader))
                )));
                e.mem.set_u32(value, saved);
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(value),
                    4u32
                )
            );
        }
        e.mem.set_u32(id, 0);
        let target = e.mem.u32(base.wrapping_add(0xc4));
        if target != 0 {
            let form_id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, target));
            e.mem.set_u32(id, form_id);
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d20,
            crate::forms::tesform::save_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(id),
                4u32
            )
        );
        e.mem.set_u16(count, 0);
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        let slot = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(manager))
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(count),
                2u32
            )
        );
        let mut segment = e.mem.u32(base.wrapping_add(0xb0));
        while segment != 0 {
            e.mem.set_u32(segment_id, 0);
            if typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, segment.wrapping_add(0x18))
            ) != 0
            {
                let node = typed_call!(
                    leaf::FAMILY,
                    0x0055_9450,
                    leaf::word_at_0(e, segment.wrapping_add(0x18))
                );
                let reference = typed_call!(
                    crate::scene::FAMILY,
                    0x0056_f930,
                    crate::scene::helpers::reference_for_3d(e, crate::word_as(node))
                );
                if reference != 0 {
                    let form_id =
                        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, reference));
                    e.mem.set_u32(segment_id, form_id);
                }
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d20,
                crate::forms::tesform::save_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(segment_id),
                    4u32
                )
            );
            let counted = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, counted);
            segment = e.mem.u32(segment.wrapping_add(0x1c));
        }
        let counted = e.mem.u16(count);
        e.mem.set_u16(slot, counted);
    });
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x71
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(0xd4)),
                4u32
            )
        );
    }
}

// Typed from 00814870
pub fn fn_00814870(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
    let base = this.addr();
    e.vcall(base, 0x1c4, &[]);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_e980,
        crate::magic::effect_processing::magicprojectile_update_mobile_object_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(version)
        )
    );
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    typed_call!(
        crate::forms::FAMILY,
        0x0085_79e0,
        crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
            e,
            crate::word_as(manager),
            crate::word_as(base.wrapping_add(0xac)),
            4u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0x88)),
            4u32
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x24u32)
    )
    .addr();
    let record = if block != 0 {
        typed_call!(FAMILY, 0x0081_4aa0, fn_00814aa0(e, Ptr::new(block))).addr()
    } else {
        0
    };
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x30
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(record),
                0xcu32
            )
        );
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        typed_call!(
            crate::forms::FAMILY,
            0x0085_79e0,
            crate::forms::operations::tessaveloadgame_invoke_memcpy_2(
                e,
                crate::word_as(manager),
                crate::word_as(record.wrapping_add(0xc)),
                0x10u32
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(record.wrapping_add(0x1c)),
                4u32
            )
        );
    }
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) < 0x30
    {
        let player = e.mem.u32(PLAYER);
        let position = e.vcall(player, 0x1f4, &[]).u32();
        let words = read_point(e, position);
        write_point(e, record, words);
        for i in 0..4u32 {
            let word = e.mem.u32(LEGACY_ROTATION.wrapping_add(4 * i));
            e.mem
                .set_u32(record.wrapping_add(0xc).wrapping_add(4 * i), word);
        }
    }
    e.with_stack(8, |e, locals| {
        let id = locals.addr();
        let count = id.wrapping_add(4);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d40,
            crate::forms::tesform::load_numeric_id(
                e,
                crate::word_as(this),
                crate::word_as(id),
                4u32
            )
        );
        let target = e.mem.u32(id);
        e.mem.set_u32(base.wrapping_add(0xc4), target);
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(count),
                2u32
            )
        );
        let segments = u32::from(e.mem.u16(count));
        if segments != 0 {
            // `MUL` by 4 with the overflow flag turned into an all-ones size.
            let size = (segments + 1).saturating_mul(4);
            let array = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(size))
            )
            .addr();
            e.mem.set_u32(record.wrapping_add(0x20), array);
            let array = e.mem.u32(record.wrapping_add(0x20));
            e.mem.set_u32(array, segments);
            let array = e.mem.u32(record.wrapping_add(0x20));
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d40,
                crate::forms::tesform::load_numeric_id(
                    e,
                    crate::word_as(this),
                    crate::word_as(array.wrapping_add(4)),
                    crate::word_as(segments << 2)
                )
            );
        }
    });
    e.mem.set_u32(base.wrapping_add(0xb0), record);
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) >= 0x71
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(0xd4)),
                4u32
            )
        );
    }
}

// Typed from 00814aa0
pub fn fn_00814aa0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base));
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(0xc))
    );
    e.mem.set_u32(base.wrapping_add(0x20), 0);
    this
}

// Typed from 00814ad0
pub fn magic_bolt_projectile_init_load_game(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
    let base = this.addr();
    typed_call!(
        crate::magic::FAMILY,
        0x0081_ea40,
        crate::magic::methods::magic_projectile_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(version)
        )
    );
    let id = e.mem.u32(base.wrapping_add(0xc4));
    if id != 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        let reference = e
            .call(
                RT_DYNAMIC_CAST,
                &args![form, 0u32, TYPE_TES_FORM, TYPE_TES_OBJECT_REFR, 0u32],
            )
            .u32();
        e.mem.set_u32(base.wrapping_add(0xc4), reference);
        let reference = e.mem.u32(base.wrapping_add(0xc4));
        if reference != 0 {
            let node = e.vcall(reference, 0x1d0, &[]).u32();
            if node != 0 {
                let spine = spine_node(e, node);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(base.wrapping_add(0xbc)),
                        crate::word_as(spine)
                    )
                );
            }
        }
    }
    typed_call!(FAMILY, 0x0081_2220, magic_bolt_projectile_init_3d(e, this));
    let node = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, base.wrapping_add(0xb4))
    );
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_0f70,
        crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(this), crate::word_as(node))
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_8230,
        crate::cell_refs::scene_effects::tes_object_cell_add_reference(
            e,
            crate::word_as(cell),
            crate::word_as(this),
            crate::word_as(0u32)
        )
    );
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    if typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
    ) == 0
    {
        return;
    }
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    let sound = typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
    );
    let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, sound));
    let handle = base.wrapping_add(0xc8);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8d10,
            crate::bs_audio::handle::release(e, crate::word_as(handle))
        );
    }
    if projectile_node(e, this) != 0 {
        start_flight_sound(e, this, id, true);
    }
}

// Typed from 0081a760
#[allow(clippy::too_many_arguments)]
pub fn magic_bolt_projectile_collide(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    reference: u32,
    flag: u8,
) {
    let base = this.addr();
    flag_controller_filter(e, this);
    e.mem.set_u32(base.wrapping_add(0xb4), 1);
    let total = x87_load32(e.mem.u32(base.wrapping_add(0xac)));
    let left = x87_sub(total, x87_m32(e.mem.u32(base.wrapping_add(0xa8))));
    let strength = x87_store32(x87_div(left, x87_m32(e.mem.u32(base.wrapping_add(0xac)))));
    // FCOMP / TEST AH,0x41 / JNZ: on when above.
    if flag == 0 && x87_load32(strength) > e.mem.f64(ZERO) {
        let [px, py, pz] = position_words(e, this);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let kind = typed_call!(
            crate::magic::FAMILY,
            0x0081_0fd0,
            crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
        );
        let caster = typed_call!(
            crate::ai::FAMILY,
            0x0091_85e0,
            crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_7160,
            crate::magic::magic_caster_targets::magic_caster_find_targets_ov2(
                e,
                crate::word_as(caster),
                crate::word_as(kind),
                crate::word_as(cell),
                crate::word_as(px),
                crate::word_as(py),
                crate::word_as(pz),
                crate::word_as(this),
                crate::word_as(reference),
                0u32,
                crate::word_as(strength),
                1.0f32
            )
        );
    }
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    if typed_call!(
        crate::ai::FAMILY,
        0x008c_e390,
        crate::ai::run_008ce180::word_at_8c(e, crate::word_as(form))
    ) != 0
        && flag == 0
    {
        play_impact_sound(e, this);
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_1980, magic_bolt_projectile_constructor(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr),
        entry!(0x0081_1e00, fn_00811e00(u32)),
        entry!(0x0081_1e10, magic_bolt_projectile_destructor(Ptr)),
        entry!(0x0081_2170, fn_00812170(Ptr, u32) -> Ptr),
        entry!(0x0081_21a0, fn_008121a0(Ptr)),
        entry!(0x0081_2220, magic_bolt_projectile_init_3d(Ptr)),
        entry!(0x0081_2700, fn_00812700(Ptr, f32, u32)),
        entry!(0x0081_2890, magic_bolt_projectile_post_process(Ptr) -> bool),
        entry!(0x0081_2b00, bhk_character_controller_get_position(Ptr, Ptr)),
        entry!(0x0081_2b60, fn_00812b60(Ptr, f32)),
        entry!(0x0081_3370, fn_00813370(Ptr) -> bool),
        entry!(0x0081_33b0, fn_008133b0(Ptr) -> f64),
        entry!(0x0081_33d0, fn_008133d0(Ptr, u32)),
        entry!(0x0081_33f0, fn_008133f0(Ptr, u32, u32, u32, u32, u32, u8)),
        entry!(0x0081_39f0, fn_008139f0(Ptr, u32, u32)),
        entry!(0x0081_3ea0, fn_00813ea0(Ptr) -> Ptr),
        entry!(0x0081_3f30, fn_00813f30(Ptr)),
        entry!(0x0081_4590, fn_00814590(Ptr, u32) -> u16),
        entry!(0x0081_4670, fn_00814670(Ptr, u32)),
        entry!(0x0081_4870, fn_00814870(Ptr, u32, u32)),
        entry!(0x0081_4aa0, fn_00814aa0(Ptr) -> Ptr),
        entry!(
            0x0081_4ad0,
            magic_bolt_projectile_init_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0081_a760,
            magic_bolt_projectile_collide(Ptr, u32, u32, u32, u32, u32, u8)
        ),
    ]
}
