//! `MagicBallProjectile` (the Xbox PDB unit `fallout/magic/magicballprojectile`, translated in
//! `magicballprojectile.rs`), native: the ball projectile's constructor and destructor, its 3D
//! setup and per-frame update, its explosion, the controller setup it shares with the other
//! projectiles, the save and load bodies, and the small setters, getters and helpers they call.
//!
//! **Native.** Calls into this family go through `typed_call!`; the vtable slots, the Havok,
//! audio and node functions stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `MagicBallProjectile`'s two vtables (`0107a554` at +0, `0107a548` at +0x18).
const MAGIC_BALL_PROJECTILE_VTABLE: u32 = 0x0107_a554;
const MAGIC_BALL_PROJECTILE_SECOND_VTABLE: u32 = 0x0107_a548;
/// `MagicProjectile::MagicProjectile` (engine map, `0081dd00`, `thiscall`, `RET 0x28`).
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
/// `MagicProjectile::CheckShotBehindWall` (engine map, `0081eba0`, `thiscall`).
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
/// `MagicProjectile::SaveGame` (engine map, `0081e8c0`, `RET 4`), the load body `0081e980`
/// (`RET 8`), `MagicProjectile::InitLoadGame` (`0081ea40`, `RET 8`) and the save size body
/// `0081e830` (`RET 4`, a 16-bit size).
const MAGIC_PROJECTILE_SAVE_SIZE: u32 = 0x0081_e830;
/// `0081e570` (`thiscall`, `RET 4`) and `00570f70` (`thiscall`, `RET 4`): the constructor's
/// two alternatives for its eleventh word (zero or not).
const PROJECTILE_WITHOUT_LOCATION: u32 = 0x0081_e570;
const SOUND_HANDLE_SET_POSITION: u32 = 0x00ad_8b60;
/// `00933150` (`thiscall`, `RET 0x14`): makes a sound handle for the reference (the handle
/// to fill, the form id, 1, flags, 1); answers the handle.
const MAKE_SOUND_HANDLE: u32 = 0x0093_3150;
/// The `float` setting scaling the speed (`011d16f8`), the one added to and taken from the
/// running total at `011dc778` (`011d1c28`), the distance limit (`011d1d00`) and the area
/// scale settings `fMagicAreaScale`, `fMagicAreaScaleMax`, `fMagicAreaScaleMin` (names as
/// `magiccaster.rs` gives them).
const SPEED_SETTING: u32 = 0x011d_16f8;
const COUNT_SETTING: u32 = 0x011d_1c28;
const DISTANCE_SETTING: u32 = 0x011d_1d00;
const AREA_SCALE: u32 = 0x011d_1bbc;
const AREA_SCALE_MAX: u32 = 0x011d_1acc;
const AREA_SCALE_MIN: u32 = 0x011d_15a4;
/// A running `float` total (`011dc778`) that the ball projectiles of casters other than the
/// player add to and take from.
const RUNNING_TOTAL: u32 = 0x011d_c778;
/// `00404010` (`cdecl`, two `float`s): a `float` in `ST0` (taken from the running total).
const TOTAL_PART: u32 = 0x0040_4010;
/// The player (`011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The save/load manager (`011de45c`), its version byte (`008df040`), its word save
/// (`008579b0`, `RET 8`) and load (`008579e0`, `RET 8`), and a `bool` (`0047c850`).
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
const CONTROLLER_MANAGERS: u32 = 0x011f_36ac;
const FIND_SEQUENCE: u32 = 0x0047_a520;
/// `"SpecialIdle_Projectile"`, `"SpecialIdle_AreaEffect"` and `"AreaEffect"`.
const TEXT_SPECIAL_IDLE_PROJECTILE: u32 = 0x0107_a874;
const TEXT_SPECIAL_IDLE_AREA_EFFECT: u32 = 0x0102_054c;
const TEXT_AREA_EFFECT: u32 = 0x0107_a88c;
/// `3.4028235e38` (`float`, `0107a510`; negated before use), the frame time `float`
/// (`011c3c08`), `0.1` (`double`, `0101ffa0`), `0.75` (`double`, `0101de30`), `60.0`
/// (`double`, `01012638`), `0.0` (`double`, `01012060`), `8.0` (`double`, `010240b0`) and
/// `-3.4028235e38` (`float`, `01015f5c`).
const FLOAT_MAX: u32 = 0x0107_a510;
const FRAME_TIME: u32 = 0x011c_3c08;
const TENTH: u32 = 0x0101_ffa0;
const THREE_QUARTERS: u32 = 0x0101_de30;
const SIXTY: u32 = 0x0101_2638;
const ZERO: u32 = 0x0101_2060;
const EIGHT: u32 = 0x0102_40b0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
/// The controller's `0057b1d0` (`RET 4`, a `float`), `00621ad0` (its world),
/// `bhkCharacterController::SetWorld` (`00c70c90`, `RET 4`), `SetNiObject` (`00c6d7a0`,
/// `RET 4`), `SetPosition` (`005620e0`, `RET 4`), `0070c440` (`RET 4`, fills a word).
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
/// `00626cb0` (`RET 4`): sets the collision filter word on the controller's object.
/// The point helpers `00439ef0` (`RET 8`: a difference into an out point) and `00457990`
/// (the length, `ST0`).
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, `RET 4`, a point's address).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const TRANSFORM_APPLY: u32 = 0x004b_4500;
const EXPLOSION_OFFSET: u32 = 0x011a_9478;

/// The character proxy of an object: null when it is null, otherwise what `00620b80`
/// answers for it (the body of `004ae750`).
fn proxy_of(e: &mut Engine, this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(this))
        )
    }
}

/// The projectile caster's reference: null without a caster, otherwise its slot +0x2C.
pub(super) fn caster_reference(e: &mut Engine, this: Ptr) -> u32 {
    if typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    ) == 0
    {
        return 0;
    }
    let caster = typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
    );
    e.vcall(caster, 0x2c, &[]).u32()
}

/// The `float` value of a setting, as its bits (`FLD`, quiet).
pub(super) fn setting_bits(e: &mut Engine, setting: u32) -> u32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_quiet_bits(e.mem.u32(value))
}

pub(super) fn node(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), 0x1d0, &[]).u32()
}

/// Copies the three words of the point the reference's slot +0x1F4 answers.
fn position_words(e: &mut Engine, this: Ptr) -> [u32; 3] {
    let point = e.vcall(this.addr(), 0x1f4, &[]).u32();
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

/// The node's `NiControllerManager` (`00653270` on `0043b230` of the node, or of null).
pub(super) fn controller_manager(e: &mut Engine, node: u32) -> u32 {
    let source = if node != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(node))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CONTROLLER_MANAGERS),
            crate::word_as(source)
        )
    )
}

/// The manager's sequence named by the text (through a local fixed string).
pub(super) fn find_sequence(e: &mut Engine, manager: u32, text: u32) -> u32 {
    e.with_stack(4, |e, name| {
        let name_pointer = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(text)
            )
        )
        .addr();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(name_pointer)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        sequence
    })
}

/// Deactivates the manager's sequences and starts the sequence
/// (`0047aab0(sequence, 0, 0, 1.0, 0.0, 0)`, `0047aa40(1)`, the sequence's `0098adb0` with
/// `-3.4028235e38`).
pub(super) fn start_sequence(e: &mut Engine, manager: u32, sequence: u32, max_address: u32) {
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(e, crate::word_as(manager), 0.0f32)
    );
    typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 0u8, 1.0f32, 0.0f32, 0u32); words manager, sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32);
    typed_call!(
        crate::game_update::FAMILY,
        0x0047_aa40,
        crate::game_update::cell_frame::manager_set_active(e, crate::word_as(manager), 1u8)
    );
    let lowest = x87_store32(-x87_load32(e.mem.u32(max_address)));
    typed_call!(
        crate::ai::FAMILY,
        0x0098_adb0,
        crate::ai::fields::combatgroup_write_f32_at_48(
            e,
            crate::word_as(sequence),
            crate::word_as(lowest)
        )
    );
}

/// The collision layer word of a node: `004b5260`, `006fa820` and `0043b4f0` then
/// `004a3a20`, or `005dbe10` without a world object.
pub(super) fn node_layer(e: &mut Engine, node: u32) -> u32 {
    let collision = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    let object = if collision != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(collision))
        )
    } else {
        0
    };
    if object != 0 {
        e.with_stack(4, |e, out| {
            let filter = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(e, crate::word_as(object), crate::word_as(out))
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter))
            )
        })
    } else {
        typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        )
    }
}

/// The collision layer word of an actor (`00931ed0`, `004a3a20`).
pub(super) fn actor_layer(e: &mut Engine, actor: u32) -> u32 {
    e.with_stack(4, |e, out| {
        let info = typed_call!(
            crate::ai::FAMILY,
            0x0093_1ed0,
            crate::ai::movement::controller_word(e, crate::word_as(actor), crate::word_as(out))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(info))
        )
    })
}

/// Makes the flight sound handle again (when the projectile form has a flight sound):
/// releases a valid one, then assigns a new one from `00933150`.
fn restart_flight_sound(e: &mut Engine, this: Ptr) {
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
    let handle = this.addr().wrapping_add(0xb4);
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
    e.with_stack(0x0c, |e, temporary| {
        let made = e
            .call(
                MAKE_SOUND_HANDLE,
                &args![this, temporary, id, 1u32, 0x4000_0102u32, 1u32],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(made)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
    });
}

/// `0081c320` on the light (+0xC0) with the time, when there is one.
fn update_light(e: &mut Engine, this: Ptr, time: f32) {
    let light = e.mem.u32(this.addr().wrapping_add(0xc0));
    if light != 0 {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_c320,
            crate::magic::magiclight::fn_0081c320(
                e,
                crate::word_as(light),
                crate::word_as(x87_quiet_bits(time.to_bits()))
            )
        );
    }
}

// Typed from 0080f810
#[allow(clippy::too_many_arguments)]
pub fn magic_ball_projectile_constructor(
    e: &mut Engine,
    this: Ptr,
    word_1: u32,
    word_2: u32,
    word_3: u32,
    word_4: u32,
    first_x: u32,
    first_y: u32,
    first_z: u32,
    second_x: u32,
    second_y: u32,
    second_z: u32,
    location: u32,
    light: u32,
) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_dd00,
        crate::magic::magicprojectile::magic_projectile_magic_projectile(
            e,
            crate::word_as(this),
            crate::word_as(word_1),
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
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_BALL_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BALL_PROJECTILE_SECOND_VTABLE);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base.wrapping_add(0xb4)))
    );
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
    e.mem.set_u32(base.wrapping_add(0xac), 0);
    e.mem.set_u32(base.wrapping_add(0xa8), 0.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xb0), 1.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xc0), 0);
    if location != 0 {
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_0f70,
            crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(this), crate::word_as(location))
        );
    } else {
        engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0081_e570,
            crate::magic::magicprojectile::fn_0081e570(
                e,
                crate::word_as(this),
                crate::word_as(0u32)
            )
        );
    }
    typed_call!(FAMILY, 0x0080_fcf0, magic_ball_projectile_init_3d(e, this));
    typed_call!(FAMILY, 0x0080_feb0, fn_0080feb0(e, this));
    e.with_stack(0x10, |e, velocity| {
        let lowest = x87_store32(-x87_load32(e.mem.u32(FLOAT_MAX)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x005532a0, crate::cell_refs::cell_state::create_vector(e, crate::word_as(velocity), crate::word_as(lowest), crate::word_as(0.0f32), crate::word_as(0.0f32), crate::word_as(0.0f32)); registers velocity, lowest, 0.0f32, 0.0f32, 0.0f32);
        let controller = engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        ))
        .ptr();
        typed_call!(FAMILY, 0x0080_fb00, fn_0080fb00(e, controller, velocity));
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
    restart_flight_sound(e, this);
    if light != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0081_c4a0,
            crate::magic::operations::magic_light_transfer(
                e,
                crate::word_as(light),
                crate::word_as(this)
            )
        );
        e.mem.set_u32(base.wrapping_add(0xc0), light);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_eba0,
        crate::magic::magicprojectile::magic_projectile_check_shot_behind_wall(
            e,
            crate::word_as(this)
        )
    );
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fae0, fn_0080fae0(e, f32::from_bits(value)));
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4b60,
        crate::forms::tesform::add_change(e, crate::word_as(this), 0x1000_0000u32)
    );
    this
}

// Typed from 0080fae0
pub fn fn_0080fae0(e: &mut Engine, value: f32) {
    let total = x87_add(
        x87_load32(e.mem.u32(RUNNING_TOTAL)),
        x87_m32(value.to_bits()),
    );
    e.mem.set_u32(RUNNING_TOTAL, x87_store32(total));
}

// Typed from 0080fb30
pub fn fn_0080fb30(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_BALL_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_BALL_PROJECTILE_SECOND_VTABLE);
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fc90, fn_0080fc90(e, f32::from_bits(value)));
    }
    let handle = base.wrapping_add(0xb4);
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
    }
    // The exe tests the word, then its copy.
    let light = e.mem.u32(base.wrapping_add(0xc0));
    let object = light;
    if light != 0 && object != 0 {
        typed_call!(FAMILY, 0x0080_fcc0, fn_0080fcc0(e, Ptr::new(object), 1));
    }
    e.mem.set_u32(base.wrapping_add(0xc0), 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_de70,
        crate::magic::effect_processing::magic_projectile_destructor(e, crate::word_as(this))
    );
}

// Typed from 0080fb00
pub fn fn_0080fb00(e: &mut Engine, this: Ptr, vector: Ptr) {
    let proxy = proxy_of(e, this);
    if proxy != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_c960,
            crate::havok::world::proxy_set_velocity(
                e,
                crate::word_as(proxy),
                crate::word_as(vector)
            )
        );
    }
}

// Typed from 0080fc90
pub fn fn_0080fc90(e: &mut Engine, value: f32) {
    let part = e
        .call(TOTAL_PART, &args![0.0f32, x87_quiet_bits(value.to_bits())])
        .f64();
    let total = x87_sub(x87_m32(e.mem.u32(RUNNING_TOTAL)), part);
    e.mem.set_u32(RUNNING_TOTAL, x87_store32(total));
}

// Typed from 0080fcc0
pub fn fn_0080fcc0(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::magic::FAMILY,
        0x0081_c240,
        crate::magic::operations::magiclight_destruct(e, crate::word_as(this))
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

// Typed from 0080fcf0
pub fn magic_ball_projectile_init_3d(e: &mut Engine, this: Ptr) {
    let node = node(e, this);
    if node == 0 {
        return;
    }
    let scale = x87_quiet_bits(e.mem.u32(this.addr().wrapping_add(0xb0)));
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
    );
    let position = e.vcall(this.addr(), 0x1f4, &[]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(position))
    );
    let angles = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this))
    );
    let x = e.mem.u32(angles);
    let y = e.mem.u32(angles.wrapping_add(4));
    let z = e.mem.u32(angles.wrapping_add(8));
    e.with_stack(0x24, |e, matrix| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9660, crate::nimain::matrix3::from_euler_angles_zxy(e, crate::word_as(matrix), crate::word_as(x87_quiet_bits(z)), crate::word_as(x87_quiet_bits(x)), crate::word_as(x87_quiet_bits(y))); registers matrix, x87_quiet_bits(z), x87_quiet_bits(x), x87_quiet_bits(y));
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
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_b500,
        crate::geometry::utilities::selective_update(e, crate::word_as(node))
    );
    let manager = controller_manager(e, node);
    if manager == 0 {
        return;
    }
    let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_PROJECTILE);
    if sequence == 0 {
        return;
    }
    start_sequence(e, manager, sequence, FLOAT_MAX);
    let time = x87_store32(x87_sub(x87_load32(e.mem.u32(FRAME_TIME)), e.mem.f64(TENTH)));
    e.with_stack(0x0c, |e, update| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(time),
                1u8,
                0u8
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
        );
    });
}

// Typed from 0080feb0
pub fn fn_0080feb0(e: &mut Engine, this: Ptr) {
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
    let node = node(e, this);
    let current = typed_call!(FAMILY, 0x0081_0660, fn_00810660(e, Ptr::new(controller)));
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
            let object = typed_call!(FAMILY, 0x0081_0660, fn_00810660(e, Ptr::new(controller)));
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
        e.mem.set_u32(position.addr(), x);
        e.mem.set_u32(position.addr().wrapping_add(4), y);
        e.mem.set_u32(position.addr().wrapping_add(8), z);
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

/// [`fn_0080feb0`]'s controller construction on the local construction info.
fn build_controller(e: &mut Engine, this: Ptr, info: Ptr, world: u32) -> u32 {
    let base = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_da50,
        crate::havok::character_controller::fn_00c6da50(e, crate::word_as(info), 1u8)
    );
    typed_call!(FAMILY, 0x0081_0550, fn_00810550(e, info, 1.0));
    let node_object = node(e, this);
    typed_call!(
        crate::ai::FAMILY,
        0x008a_c890,
        crate::ai::actor_life_state::set_word_80(
            e,
            crate::word_as(info),
            crate::word_as(node_object)
        )
    );
    let position = e.vcall(base, 0x1f4, &[]).ptr();
    typed_call!(FAMILY, 0x0081_0510, fn_00810510(e, info, position));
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
    typed_call!(FAMILY, 0x0081_05c0, fn_008105c0(e, info, shape));
    typed_call!(FAMILY, 0x0081_0530, fn_00810530(e, info, 0));
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(manager))
    ) {
        typed_call!(FAMILY, 0x0081_0590, fn_00810590(e, info, 7, 0));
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
            let own_node = node(e, this);
            node_layer(e, own_node)
        };
        typed_call!(FAMILY, 0x0081_0590, fn_00810590(e, info, 7, layer));
    }
    typed_call!(FAMILY, 0x0081_0570, fn_00810570(e, info, 6));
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
    typed_call!(FAMILY, 0x0081_06b0, fn_008106b0(e, Ptr::new(made), 1.0));
    let flag = typed_call!(
        crate::forms::FAMILY,
        0x0052_5420,
        crate::forms::fields::tesobjectweap_read_global_u8(e)
    );
    typed_call!(FAMILY, 0x0081_0610, fn_00810610(e, Ptr::new(made), flag));
    typed_call!(FAMILY, 0x0081_05e0, fn_008105e0(e, Ptr::new(made), 1));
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
    typed_call!(FAMILY, 0x0081_0640, fn_00810640(e, Ptr::new(made), base));
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_de10,
        crate::havok::character_controller::fn_00c6de10(e, crate::word_as(info))
    );
    made
}

// Typed from 00810510
pub fn fn_00810510(e: &mut Engine, this: Ptr, source: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 00810530
pub fn fn_00810530(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr().wrapping_add(0x94), value);
}

// Typed from 00810550
pub fn fn_00810550(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x8c),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00810570
pub fn fn_00810570(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(0x9c), value);
}

// Typed from 00810590
pub fn fn_00810590(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_22c0,
        crate::havok::cell_mopp::pack3_body(
            e,
            crate::word_as(this.addr().wrapping_add(0x84)),
            crate::word_as(first),
            crate::word_as(second),
            0u32
        )
    );
}

// Typed from 008105c0
pub fn fn_008105c0(e: &mut Engine, this: Ptr, object: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.addr().wrapping_add(0xa0)),
            crate::word_as(object)
        )
    );
}

// Typed from 008105e0
pub fn fn_008105e0(e: &mut Engine, this: Ptr, flag: u8) {
    typed_call!(
        crate::env::FAMILY,
        0x0062_9670,
        crate::env::loadedareabound::fn_00629670(
            e,
            crate::word_as(this.addr().wrapping_add(0x410)),
            0x0008_0000u32,
            crate::word_as(flag)
        )
    );
}

// Typed from 00810610
pub fn fn_00810610(e: &mut Engine, this: Ptr, flag: u8) {
    typed_call!(
        crate::env::FAMILY,
        0x0062_9670,
        crate::env::loadedareabound::fn_00629670(
            e,
            crate::word_as(this.addr().wrapping_add(0x410)),
            0x0010_0000u32,
            crate::word_as(flag)
        )
    );
}

// Typed from 00810640
pub fn fn_00810640(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_e050,
        crate::havok::character_controller::fn_00c6e050(
            e,
            crate::word_as(this),
            1000u32,
            crate::word_as(value)
        )
    );
}

// Typed from 00810660
/// Unnamed in the engine map. A fastcall: the object at `*(this + 0x594)` (read through
/// `00559450`), or null when that is null; otherwise what `bhkWorldObject::GetAVObject`
/// (`00c85c80`) answers for it with a zero argument. The decompiler hangs the zero on the wrong
/// call; the disassembly pushes it for `GetAVObject`.
pub fn fn_00810660(e: &mut Engine, this: Ptr) -> u32 {
    let slot = this.addr().wrapping_add(0x594);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) == 0 {
        return 0;
    }
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_5c80,
        crate::havok::world_object::get_av_object(e, crate::word_as(object), 0u32)
    )
}

// Typed from 008106b0
pub fn fn_008106b0(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x548),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 008106d0
pub fn fn_008106d0(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let time_value = x87_load32(time.to_bits());
    // FCOMP / TEST AH,1 / JNZ: the slot runs when not below and ordered.
    let sixty = e.mem.f64(SIXTY);
    if time_value >= sixty {
        e.vcall(base, 0xc4, &args![1u32]);
    }
    let zero = e.mem.f64(ZERO);
    if !matches!(
        time_value.partial_cmp(&zero),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) {
        return;
    }
    let mut state = e.mem.u32(base.wrapping_add(0xac));
    if state == 0 {
        e.mem.set_u32(base.wrapping_add(0xac), 1);
        state = 1;
    }
    match state {
        1 => ball_fly(e, this, time),
        2 => {
            let node = node(e, this);
            let manager = controller_manager(e, node);
            if manager != 0 {
                let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
                let finished = if sequence == 0 {
                    true
                } else {
                    let first = f64::from(typed_call!(
                        crate::forms::FAMILY,
                        0x0050_8120,
                        crate::forms::fields::read_f32_at_34(e, crate::word_as(sequence))
                    ));
                    let second = f64::from(typed_call!(
                        crate::forms::FAMILY,
                        0x0050_8100,
                        crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
                    ));
                    // FCOMP / TEST AH,5 / JNP: finished when the second is below.
                    second < first
                        || typed_call!(
                            crate::ai::FAMILY,
                            0x0080_41a0,
                            crate::ai::actor_frame::generic_location(e, crate::word_as(sequence))
                        ) == 0
                };
                if finished {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0048_fef0,
                        crate::animation::anim_object::deactivate_all(
                            e,
                            crate::word_as(manager),
                            0.0f32
                        )
                    );
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0048_4af0,
                        crate::forms::tesform::set_disabled(e, crate::word_as(this), true)
                    );
                    e.vcall(base, 0xc4, &args![1u32]);
                }
            } else {
                e.vcall(base, 0xc4, &args![1u32]);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_4af0,
                    crate::forms::tesform::set_disabled(e, crate::word_as(this), true)
                );
            }
            update_light(e, this, time);
        }
        _ => {}
    }
}

/// [`fn_008106d0`]'s flying state.
fn ball_fly(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
        return;
    }
    let controller = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    ))
    .ptr();
    let height = x87_store32(typed_call!(FAMILY, 0x0081_0a80, fn_00810a80(e, controller)));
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
        let now = step.wrapping_add(0x18);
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
        let start = position_words(e, this);
        let mut offset = 0u32;
        for word in start {
            e.mem.set_u32(before.wrapping_add(offset), word);
            offset += 4;
        }
        e.vcall(
            base,
            0x250,
            &args![x87_quiet_bits(time.to_bits()), step, 0xfu32],
        );
        if !e.vcall(base, 0x30c, &[]).bool() {
            return;
        }
        let current = position_words(e, this);
        let mut offset = 0u32;
        for word in current {
            e.mem.set_u32(now.wrapping_add(offset), word);
            offset += 4;
        }
        if node(e, this) != 0 {
            let node = node(e, this);
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(now))
            );
        }
        let out = e
            .call(POINT_DIFFERENCE, &args![now, difference, before])
            .u32();
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(out))
        ));
        let travelled = base.wrapping_add(0x8c);
        let sum = x87_add(length, x87_m32(e.mem.u32(travelled)));
        e.mem.set_u32(travelled, x87_store32(sum));
        let limit = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DISTANCE_SETTING))
        );
        let distance = x87_load32(e.mem.u32(travelled));
        let limit = x87_load32(e.mem.u32(limit));
        // FCOMPP (the limit against the distance) / TEST AH,5 / JP: on when the limit is
        // below.
        if limit < distance {
            e.vcall(base, 0xc4, &args![1u32]);
        }
        update_light(e, this, time);
    });
}

// Typed from 00810a80
pub fn fn_00810a80(e: &mut Engine, this: Ptr) -> f64 {
    x87_load32(e.mem.u32(this.addr().wrapping_add(0x53c)))
}

// Typed from 00810aa0
#[allow(clippy::too_many_arguments)]
pub fn fn_00810aa0(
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
    let scale = x87_store32(x87_mul(x87_load32(e.mem.u32(scale_value)), f64::from(area)));
    let scale_field = base.wrapping_add(0xb0);
    e.mem.set_u32(scale_field, scale);
    let max = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(AREA_SCALE_MAX))
    );
    let current = x87_load32(e.mem.u32(scale_field));
    // FCOMPP (the maximum against the scale) / TEST AH,5 / JP: lowered when the maximum is
    // below.
    if x87_load32(e.mem.u32(max)) < current {
        let max = setting_bits(e, AREA_SCALE_MAX);
        e.mem.set_u32(scale_field, max);
    } else {
        let min = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(AREA_SCALE_MIN))
        );
        let current = x87_load32(e.mem.u32(scale_field));
        // FCOMPP / TEST AH,0x41 / JNZ: raised when the minimum is above.
        if x87_load32(e.mem.u32(min)) > current {
            let min = setting_bits(e, AREA_SCALE_MIN);
            e.mem.set_u32(scale_field, min);
        }
    }
    let flag = flag != 0;
    // The point argument lives in the caller's stack; `SetLocationOnReference` gets its
    // address.
    e.with_stack(0x0c, |e, point| {
        let point = point.addr();
        e.mem.set_u32(point, x);
        e.mem.set_u32(point.wrapping_add(4), y);
        e.mem.set_u32(point.wrapping_add(8), z);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(point)
            )
        );
        let node = node(e, this);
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
                [
                    e.mem.u32(moved),
                    e.mem.u32(moved.wrapping_add(4)),
                    e.mem.u32(moved.wrapping_add(8)),
                ]
            });
            let at = [
                e.mem.u32(point),
                e.mem.u32(point.wrapping_add(4)),
                e.mem.u32(point.wrapping_add(8)),
            ];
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
        if node != 0 && !flag {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(point)
                )
            );
            let child = e.with_stack(4, |e, name| {
                let name_pointer = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(
                        e,
                        crate::word_as(name),
                        crate::word_as(TEXT_AREA_EFFECT)
                    )
                )
                .addr();
                let child = e.vcall(node, 0x9c, &args![name_pointer]).u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
                );
                child
            });
            if child != 0 {
                let scale = x87_quiet_bits(e.mem.u32(scale_field));
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0490,
                    crate::animation::bone::set_scale(
                        e,
                        crate::word_as(child),
                        crate::word_as(scale)
                    )
                );
            }
        }
    });
    let handle = base.wrapping_add(0xb4);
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
    }
    if typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    ) != 0
        && !flag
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
        e.with_stack(4, |e, filter| {
            let controller = typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            );
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            typed_call!(FAMILY, 0x0081_0f90, fn_00810f90(e, filter, 1));
            let word = e.mem.u32(filter.addr());
            let controller = engine_core::abi::RetVal::into_ret(typed_call!(
                crate::ai::FAMILY,
                0x0093_06d0,
                crate::ai::mobile_object::char_controller(e, crate::word_as(this))
            ))
            .ptr();
            typed_call!(
                FAMILY,
                0x0081_0ff0,
                bhk_character_controller_set_collision_filter(e, controller, word)
            );
        });
    }
    e.mem.set_u32(base.wrapping_add(0xac), 2);
    if !flag {
        let [px, py, pz] = position_words(e, this);
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
        );
        let kind = typed_call!(FAMILY, 0x0081_0fd0, fn_00810fd0(e, this));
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
    let node = node(e, this);
    let manager = controller_manager(e, node);
    if manager != 0 {
        let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
        if sequence != 0 {
            start_sequence(e, manager, sequence, FLOAT_MAX);
            let light = e.mem.u32(base.wrapping_add(0xc0));
            if light != 0 {
                let length = f64::from(typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8100,
                    crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
                ));
                let fade = x87_store32(x87_mul(length, e.mem.f64(THREE_QUARTERS)));
                typed_call!(crate::magic::FAMILY, 0x0081_c470, crate::magic::methods::magic_light_fade(e, crate::word_as(light), 0u8, crate::word_as(fade)); words light, 0u32, fade);
            }
        }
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
        && !flag
    {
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
            let [px, py, pz] = position_words(e, this);
            e.call(
                SOUND_HANDLE_SET_POSITION,
                &args![
                    handle,
                    x87_quiet_bits(px),
                    x87_quiet_bits(py),
                    x87_quiet_bits(pz)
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
}

// Typed from 00810f90
pub fn fn_00810f90(e: &mut Engine, this: Ptr, set: u8) {
    let word = e.mem.u32(this.addr());
    if set != 0 {
        e.mem.set_u32(this.addr(), word | 0x4000);
    } else {
        e.mem.set_u32(this.addr(), word & 0xffff_bfff);
    }
}

// Typed from 00810fd0
/// Unnamed in the engine map (a fastcall): the word at `+0x98` of `this`.
pub fn fn_00810fd0(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(0x98))
}

// Typed from 00810ff0
pub fn bhk_character_controller_set_collision_filter(e: &mut Engine, this: Ptr, filter: u32) {
    let slot = this.addr().wrapping_add(0x594);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6cb0,
            crate::havok::melee_casters::apply_filter(
                e,
                crate::word_as(object),
                crate::word_as(filter)
            )
        );
    }
}

// Typed from 00811030
pub fn fn_00811030(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr().wrapping_add(0xac)) != 2
        && !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
}

// Typed from 00811070
pub fn fn_00811070(e: &mut Engine, this: Ptr, buffer: u32) -> u16 {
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
    ) < 100
    {
        size = size.wrapping_add(4);
    }
    size = size.wrapping_add(4);
    size = size.wrapping_add(4);
    if e.mem.u32(this.addr().wrapping_add(0xac)) == 2 {
        size = size.wrapping_add(4);
    }
    size
}

// Typed from 00811110
pub fn fn_00811110(e: &mut Engine, this: Ptr, buffer: u32) {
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
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0xa8)),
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
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) < 100
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(0x8c)),
                4u32
            )
        );
    }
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
            crate::word_as(base.wrapping_add(0xb0)),
            4u32
        )
    );
    if e.mem.u32(base.wrapping_add(0xac)) == 2 {
        e.with_stack(4, |e, value| {
            e.mem.set_u32(value.addr(), 0.0f32.to_bits());
            let light = e.mem.u32(base.wrapping_add(0xc0));
            if light != 0 {
                let saved = f64::from(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1b00,
                    crate::havok::decal_caster::float_at_10(e, crate::word_as(light))
                ));
                e.mem.set_u32(value.addr(), x87_store32(saved));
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
        });
    }
}

// Typed from 008111e0
pub fn fn_008111e0(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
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
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0xa8)),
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
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) < 100
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(0x8c)),
                4u32
            )
        );
    }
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
            crate::word_as(base.wrapping_add(0xb0)),
            4u32
        )
    );
    if e.mem.u32(base.wrapping_add(0xac)) == 2 {
        e.with_stack(4, |e, value| {
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(value),
                    4u32
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_1460,
                crate::crt::mem::memcpy_wrapper(
                    e,
                    crate::word_as(base.wrapping_add(0xc0)),
                    crate::word_as(value),
                    4u32
                )
            );
        });
    }
}

// Typed from 008112c0
pub fn magic_ball_projectile_init_load_game(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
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
    typed_call!(FAMILY, 0x0080_fcf0, magic_ball_projectile_init_3d(e, this));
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
    if e.mem.u32(base.wrapping_add(0xac)) != 2 {
        restart_flight_sound(e, this);
    }
    if node(e, this) != 0 {
        let scale = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xb0)));
        let node = node(e, this);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
        );
    }
    e.with_stack(4, |e, saved| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(saved),
                crate::word_as(base.wrapping_add(0xc0)),
                4u32
            )
        );
        e.mem.set_u32(base.wrapping_add(0xc0), 0);
        if node(e, this) == 0 {
            return;
        }
        let form = typed_call!(
            crate::forms::FAMILY,
            0x004f_d400,
            crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004f_d380,
            crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                e,
                crate::word_as(form)
            )
        )
        .addr()
            == 0
        {
            return;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x1cu32)
        )
        .addr();
        let light = if block != 0 {
            let node = node(e, this);
            let form = typed_call!(
                crate::forms::FAMILY,
                0x004f_d400,
                crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
            );
            let light_form = typed_call!(
                crate::cell_refs::FAMILY,
                0x004f_d380,
                crate::cell_refs::records::tes_world_space_get_parent_world_simple(
                    e,
                    crate::word_as(form)
                )
            )
            .addr();
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, light_form));
            typed_call!(crate::magic::FAMILY, 0x0081_bf80, crate::magic::operations::magic_light_magic_light(e, crate::word_as(block), crate::word_as(id), crate::word_as(node))).addr()
        } else {
            0
        };
        e.mem.set_u32(base.wrapping_add(0xc0), light);
        if e.mem.u32(base.wrapping_add(0xac)) != 2 || e.mem.u32(base.wrapping_add(0xc0)) == 0 {
            return;
        }
        let node = node(e, this);
        let manager = controller_manager(e, node);
        if manager == 0 {
            return;
        }
        let sequence = find_sequence(e, manager, TEXT_SPECIAL_IDLE_AREA_EFFECT);
        if sequence == 0 {
            return;
        }
        let length = f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
        ));
        let fade = x87_store32(x87_mul(length, e.mem.f64(THREE_QUARTERS)));
        let light = e.mem.u32(base.wrapping_add(0xc0));
        typed_call!(crate::magic::FAMILY, 0x0081_c470, crate::magic::methods::magic_light_fade(e, crate::word_as(light), 0u8, crate::word_as(fade)); words light, 0u32, fade);
        let value = x87_quiet_bits(e.mem.u32(saved.addr()));
        let light = e.mem.u32(base.wrapping_add(0xc0));
        engine_core::typed_call!(crate::havok::FAMILY,0x0062_1b20,crate::havok::decal_caster::set_float_at_10(e,crate::word_as(light), crate::word_as(value)));
    });
}

// Typed from 008115c0
pub fn magic_ball_projectile_finish_init_load_game(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    version: u32,
) {
    typed_call!(
        crate::ai::FAMILY,
        0x0093_2520,
        crate::ai::mobile_object::finish_init_load_game(
            e,
            crate::word_as(this),
            crate::word_as(buffer),
            crate::word_as(version)
        )
    );
    let controller = typed_call!(
        crate::ai::FAMILY,
        0x0093_06d0,
        crate::ai::mobile_object::char_controller(e, crate::word_as(this))
    );
    if controller != 0 {
        let has_reference = typed_call!(
            crate::ai::FAMILY,
            0x0091_85e0,
            crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
        ) != 0
            && {
                let caster = typed_call!(
                    crate::ai::FAMILY,
                    0x0091_85e0,
                    crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
                );
                e.vcall(caster, 0x2c, &[]).u32() != 0
            };
        let group = if has_reference {
            let caster = typed_call!(
                crate::ai::FAMILY,
                0x0091_85e0,
                crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(this))
            );
            let reference = e.vcall(caster, 0x2c, &[]).u32();
            let actor = if e.vcall(reference, 0x100, &[]).bool() {
                reference
            } else {
                0
            };
            if actor != 0 {
                actor_layer(e, actor)
            } else {
                let reference_node = e.vcall(reference, 0x1d0, &[]).u32();
                node_layer(e, reference_node)
            }
        } else {
            let own_node = node(e, this);
            node_layer(e, own_node)
        };
        e.with_stack(4, |e, filter| {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(filter),
                    7u32
                )
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x0059_ce80,
                crate::scripts::conditions::fn_0059ce80(
                    e,
                    crate::word_as(filter),
                    crate::word_as(group)
                )
            );
            let word = e.mem.u32(filter.addr());
            typed_call!(
                FAMILY,
                0x0081_0ff0,
                bhk_character_controller_set_collision_filter(e, Ptr::new(controller), word)
            );
        });
    }
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        typed_call!(FAMILY, 0x0080_fae0, fn_0080fae0(e, f32::from_bits(value)));
    }
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0080_f810,
            magic_ball_projectile_constructor(
                Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
            ) -> Ptr
        ),
        entry!(0x0080_fae0, fn_0080fae0(f32)),
        entry!(0x0080_fb00, fn_0080fb00(Ptr, Ptr)),
        entry!(0x0080_fb30, fn_0080fb30(Ptr)),
        entry!(0x0080_fc90, fn_0080fc90(f32)),
        entry!(0x0080_fcc0, fn_0080fcc0(Ptr, u32) -> Ptr),
        entry!(0x0080_fcf0, magic_ball_projectile_init_3d(Ptr)),
        entry!(0x0080_feb0, fn_0080feb0(Ptr)),
        entry!(0x0081_0510, fn_00810510(Ptr, Ptr)),
        entry!(0x0081_0530, fn_00810530(Ptr, u8)),
        entry!(0x0081_0550, fn_00810550(Ptr, f32)),
        entry!(0x0081_0570, fn_00810570(Ptr, u32)),
        entry!(0x0081_0590, fn_00810590(Ptr, u32, u32)),
        entry!(0x0081_05c0, fn_008105c0(Ptr, u32)),
        entry!(0x0081_05e0, fn_008105e0(Ptr, u8)),
        entry!(0x0081_0610, fn_00810610(Ptr, u8)),
        entry!(0x0081_0640, fn_00810640(Ptr, u32)),
        entry!(0x0081_0660, fn_00810660(Ptr) -> u32),
        entry!(0x0081_06b0, fn_008106b0(Ptr, f32)),
        entry!(0x0081_06d0, fn_008106d0(Ptr, f32)),
        entry!(0x0081_0a80, fn_00810a80(Ptr) -> f64),
        entry!(0x0081_0aa0, fn_00810aa0(Ptr, u32, u32, u32, u32, u32, u8)),
        entry!(0x0081_0f90, fn_00810f90(Ptr, u8)),
        entry!(0x0081_0fd0, fn_00810fd0(Ptr) -> u32),
        entry!(
            0x0081_0ff0,
            bhk_character_controller_set_collision_filter(Ptr, u32)
        ),
        entry!(0x0081_1030, fn_00811030(Ptr) -> bool),
        entry!(0x0081_1070, fn_00811070(Ptr, u32) -> u16),
        entry!(0x0081_1110, fn_00811110(Ptr, u32)),
        entry!(0x0081_11e0, fn_008111e0(Ptr, u32, u32)),
        entry!(
            0x0081_12c0,
            magic_ball_projectile_init_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0081_15c0,
            magic_ball_projectile_finish_init_load_game(Ptr, u32, u32)
        ),
    ]
}
