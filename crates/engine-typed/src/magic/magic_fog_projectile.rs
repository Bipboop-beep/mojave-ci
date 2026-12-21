//! `MagicFogProjectile` (the Xbox PDB unit `fallout/magic/magicfogprojectile`, translated in
//! `magicfogprojectile.rs`), native: the fog projectile's constructor and destructor, its
//! particle scaling, 3D setup, controller, per-frame update, its save and load, and the small
//! float setters around them.
//!
//! **Native.** Calls into this family go through `typed_call!`; the `MagicProjectile` base
//! methods, the node, particle, Havok, light and audio calls and the settings stay by address.
//!
//! **Floats.** Every x87 step is computed at the running thread's precision (engine-core's x87
//! helpers), each stored as a float where the exe stores one.

use super::magic_ball_projectile::actor_layer;
use super::magic_ball_projectile::caster_reference;
use super::magic_ball_projectile::controller_manager;
use super::magic_ball_projectile::find_sequence;
use super::magic_ball_projectile::node as projectile_node;
use super::magic_ball_projectile::node_layer;
use super::magic_ball_projectile::setting_bits;
use super::magic_ball_projectile::start_sequence;
use super::magic_bolt_projectile::write_point;
use super::magic_caster_explosion::setting_load;
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `MagicFogProjectile`'s two vtables (`0107ad84` at +0, `0107ad78` at +0x18).
const MAGIC_FOG_PROJECTILE_VTABLE: u32 = 0x0107_ad84;
const MAGIC_FOG_PROJECTILE_SECOND_VTABLE: u32 = 0x0107_ad78;
/// `MagicProjectile::MagicProjectile` (`0081dd00`, `RET 0x28`), `~MagicProjectile`
/// (`0081de70`), `CheckShotBehindWall` (`0081eba0`), `SaveGame` (`0081e8c0`), the load body
/// (`0081e980`), `InitLoadGame` (`0081ea40`); `MobileObject::FinishInitLoadGame`
/// (`00932520`).
const MAGIC_PROJECTILE_CONSTRUCTOR: u32 = 0x0081_dd00;
const CHECK_SHOT_BEHIND_WALL: u32 = 0x0081_eba0;
/// `0081e570` / `00570f70`: the constructor's two alternatives for its eleventh word.
const PROJECTILE_WITHOUT_LOCATION: u32 = 0x0081_e570;
const SOUND_HANDLE_SET_VOLUME: u32 = 0x00ad_89e0;
const MAKE_SOUND_HANDLE: u32 = 0x0093_3150;
const EFFECT_ITEM_GET_DURATION: u32 = 0x0040_44d0;
const EFFECT_ITEM_GET_AREA: u32 = 0x0040_4420;
/// Settings: the duration factor (`011d1b74`), the area factor (`011d15c8`), the speed
/// scale (`011d16f8`), the running-total part (`011d15f8`), the damping (`011d1ad8`), the
/// distance limit (`011d1d00`), the pulse period (`011d17f4`), and the three particle
/// scales (`011d1890`, `011d1bd4`, `011d19f0`).
const DURATION_SETTING: u32 = 0x011d_1b74;
const AREA_SETTING: u32 = 0x011d_15c8;
const SPEED_SETTING: u32 = 0x011d_16f8;
const COUNT_SETTING: u32 = 0x011d_15f8;
const DAMPING_SETTING: u32 = 0x011d_1ad8;
const DISTANCE_SETTING: u32 = 0x011d_1d00;
const PULSE_SETTING: u32 = 0x011d_17f4;
const PARTICLE_SCALE_SETTING: u32 = 0x011d_1890;
const PARTICLE_SIZE_SETTING: u32 = 0x011d_1bd4;
const PARTICLE_SPREAD_SETTING: u32 = 0x011d_19f0;
/// The player (`011dea3c`) and the projectile's caster (`009185e0`).
const PLAYER: u32 = 0x011d_ea3c;
/// `0080fae0` / `0080fc90` (the running total), `0080fb00` (the controller's proxy
/// velocity), `0080fcc0` (the `MagicLight` deleting destructor), `00810a80`, `008106b0`,
/// `00810fd0`, `00810ff0`, `00810550`, `00810510`, `008105c0`, `00810530`, `00810590`,
/// `00810570`, `00810610`, `008105e0`, `00810640`, `00810660`.
const RUNNING_TOTAL_ADD: u32 = 0x0080_fae0;
const RUNNING_TOTAL_TAKE: u32 = 0x0080_fc90;
const CONTROLLER_SET_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
/// `"SpecialIdle_Projectile"` and `"AreaEffect"`.
const TEXT_SPECIAL_IDLE_PROJECTILE: u32 = 0x0107_a874;
const TEXT_AREA_EFFECT: u32 = 0x0107_a88c;
const PARTICLE_SYSTEM_KIND: u32 = 0x0120_24e0;
const EMITTER_KIND: u32 = 0x0120_2550;
const SPAWNER_KIND: u32 = 0x0120_2540;
/// Point helpers (`00416870`, `00439ef0`, `00457990`, `005532a0`), `004587d0` and the
/// reference flag `00440d80`.
const POINT_DIFFERENCE: u32 = 0x0043_9ef0;
const MAGIC_LIGHT_UPDATE: u32 = 0x0081_c320;
const SAVE_LOAD_MANAGER: u32 = 0x011d_e45c;
const EFFECT_ITEM_INDEX: u32 = 0x0040_6e70;
const EFFECT_ITEM_AT: u32 = 0x0040_6ee0;
/// `__RTDynamicCast` and the type descriptors `.?AVTESForm@@`, `.?AVTESObjectREFR@@` and
/// `.?AVActor@@`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
const TYPE_ACTOR: u32 = 0x0118_46d4;
/// Constants: `3.4028235e38` (`float`, `0107ad40`), the frame time (`011c3c08`), `0.1`
/// (`0101ffa0`), `60.0` (`01012638`), `0.0` (`01012060`), `5.0` (`01020998`), `2.0`
/// (`01011590`), `8.0` (`010240b0`) (`double`s), `-3.4028235e38` (`float`, `01015f5c`) and
/// the default point (`011f426c`).
const FLOAT_MAX: u32 = 0x0107_ad40;
const FRAME_TIME: u32 = 0x011c_3c08;
const TENTH: u32 = 0x0101_ffa0;
const SIXTY: u32 = 0x0101_2638;
const ZERO: u32 = 0x0101_2060;
const FIVE: u32 = 0x0102_0998;
const TWO: u32 = 0x0101_1590;
const EIGHT: u32 = 0x0102_40b0;
const LOWEST_FLOAT: u32 = 0x0101_5f5c;
const DEFAULT_POINT: u32 = 0x011f_426c;
fn read_point(e: &mut Engine, point: u32) -> [u32; 3] {
    [
        e.mem.u32(point),
        e.mem.u32(point.wrapping_add(4)),
        e.mem.u32(point.wrapping_add(8)),
    ]
}

/// The three words of the point the reference's slot +0x1F4 answers.
fn position_words(e: &mut Engine, this: Ptr) -> [u32; 3] {
    let point = e.vcall(this.addr(), 0x1f4, &[]).u32();
    read_point(e, point)
}

/// The running total: `0080fae0` (`add`) or `0080fc90` with the setting at `011d15f8`, for
/// casters other than the player.
fn count_projectile(e: &mut Engine, this: Ptr, add: bool) {
    if caster_reference(e, this) != e.mem.u32(PLAYER) {
        let value = setting_bits(e, COUNT_SETTING);
        let target = if add {
            RUNNING_TOTAL_ADD
        } else {
            RUNNING_TOTAL_TAKE
        };
        e.call(target, &args![value]);
    }
}

/// `00404010(value, the setting)` of an effect item word, as the constructor computes the
/// lifetime (+0xAC) and the size (+0xB0).
fn scaled_field(e: &mut Engine, this: Ptr, setting: u32, getter: u32) -> u32 {
    let factor = setting_bits(e, setting);
    let item = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(this))
    )
    .addr();
    let value = e.call(getter, &args![item]).i32();
    let value = x87_store32(f64::from(value));
    x87_store32(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(value), crate::word_as(factor))
    )))
}

/// Remakes the flight sound handle (+0xBC) from the projectile form's flight sound.
fn remake_flight_sound(e: &mut Engine, this: Ptr) {
    let handle = this.addr().wrapping_add(0xbc);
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

fn has_flight_sound(e: &mut Engine, this: Ptr) -> bool {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_d3c0,
        crate::forms::fields::read_u32_at_84(e, crate::word_as(form))
    ) != 0
}

// Typed from 00819a50
pub fn fn_00819a50(e: &mut Engine, this: Ptr, value: f32) {
    e.mem
        .set_u32(this.addr() + 0x18, x87_quiet_bits(value.to_bits()));
}

// Typed from 00819360
#[allow(clippy::too_many_arguments)]
pub fn magic_fog_projectile_constructor(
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
    let base = this.addr();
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
    e.mem.set_u32(base, MAGIC_FOG_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_FOG_PROJECTILE_SECOND_VTABLE);
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base.wrapping_add(0xbc)))
    );
    let lifetime = scaled_field(e, this, DURATION_SETTING, EFFECT_ITEM_GET_DURATION);
    e.mem.set_u32(base.wrapping_add(0xac), lifetime);
    let size = scaled_field(e, this, AREA_SETTING, EFFECT_ITEM_GET_AREA);
    e.mem.set_u32(base.wrapping_add(0xb0), size);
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
    let speed = x87_store32(x87_mul(setting_load(e, SPEED_SETTING), speed));
    e.mem.set_u32(base.wrapping_add(0x88), speed);
    e.mem.set_u32(base.wrapping_add(0xb4), 0);
    e.mem.set_u32(base.wrapping_add(0xa8), 0.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xb8), 1.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0xcc), 0);
    e.mem.set_u32(base.wrapping_add(0xc8), 0);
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
    typed_call!(FAMILY, 0x0081_9a90, magic_fog_projectile_init_3d(e, this));
    typed_call!(FAMILY, 0x0081_9ca0, fn_00819ca0(e, this));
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
    if has_flight_sound(e, this) {
        remake_flight_sound(e, this);
        e.call(
            SOUND_HANDLE_SET_VOLUME,
            &args![base.wrapping_add(0xbc), 1.0f32],
        );
    }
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
        e.mem.set_u32(base.wrapping_add(0xcc), light);
        let lifetime = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xac)));
        let light = e.mem.u32(base.wrapping_add(0xcc));
        typed_call!(crate::magic::FAMILY, 0x0081_c470, crate::magic::methods::magic_light_fade(e, crate::word_as(light), 0u8, crate::word_as(lifetime)); words light, 0u32, lifetime);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_eba0,
        crate::magic::magicprojectile::magic_projectile_check_shot_behind_wall(
            e,
            crate::word_as(this)
        )
    );
    count_projectile(e, this, true);
    this
}

// Typed from 008196e0
pub fn fn_008196e0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MAGIC_FOG_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_FOG_PROJECTILE_SECOND_VTABLE);
    count_projectile(e, this, false);
    typed_call!(FAMILY, 0x0081_9830, fn_00819830(e, this));
    let handle = base.wrapping_add(0xbc);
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
    let light = e.mem.u32(base.wrapping_add(0xcc));
    // The exe tests the word, then its copy.
    let object = light;
    if light != 0 && object != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0080_fcc0,
            crate::magic::magic_ball_projectile::fn_0080fcc0(e, crate::word_as(object), 1u32)
        );
    }
    e.mem.set_u32(base.wrapping_add(0xcc), 0);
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

// Typed from 00819830
pub fn fn_00819830(e: &mut Engine, this: Ptr) {
    let head = this.addr().wrapping_add(0xc8);
    while e.mem.u32(head) != 0 {
        let record = e.mem.u32(head);
        let next = e.mem.u32(record.wrapping_add(8));
        e.mem.set_u32(head, next);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(record))
        );
    }
    e.mem.set_u32(head, 0);
}

// Typed from 00819890
pub fn fn_00819890(e: &mut Engine, this: Ptr, node: u32) {
    let base = this.addr();
    let rate = scaled_by_setting(e, base.wrapping_add(0xac), PARTICLE_SCALE_SETTING);
    let spread = scaled_by_setting(e, base.wrapping_add(0xb0), PARTICLE_SIZE_SETTING);
    let size = scaled_by_setting(e, base.wrapping_add(0xb0), PARTICLE_SPREAD_SETTING);
    if typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(PARTICLE_SYSTEM_KIND),
            crate::word_as(node)
        )
    ) {
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::forms::FAMILY,
                0x004d_7d50,
                crate::forms::methods::get_offset_3(e, crate::word_as(node))
            )
        {
            let controller = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004d_7d70,
                crate::forms::inventory_updates::update_list_next(
                    e,
                    crate::word_as(node),
                    crate::word_as(index)
                )
            );
            let emitter = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(EMITTER_KIND),
                    crate::word_as(controller)
                )
            );
            if emitter != 0 {
                let value = f64::from(typed_call!(
                    crate::interface::FAMILY,
                    0x0075_9450,
                    crate::interface::fields::computersmenu_read_f32_at_2c(
                        e,
                        crate::word_as(emitter)
                    )
                ));
                let value = x87_store32(x87_mul(value, x87_m32(rate)));
                typed_call!(
                    FAMILY,
                    0x0081_9a70,
                    fn_00819a70(e, Ptr::new(emitter), f32::from_bits(value))
                );
            }
            let spawner = typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3270,
                crate::dispatch::scene::cast_if(
                    e,
                    crate::word_as(SPAWNER_KIND),
                    crate::word_as(controller)
                )
            );
            if spawner != 0 {
                let value = f64::from(typed_call!(
                    crate::sky::FAMILY,
                    0x0063_9aa0,
                    crate::sky::precipitation::float_at_48(e, crate::word_as(spawner))
                ));
                let value = x87_store32(x87_mul(value, x87_m32(rate)));
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_adb0,
                    crate::ai::fields::combatgroup_write_f32_at_48(
                        e,
                        crate::word_as(spawner),
                        crate::word_as(value)
                    )
                );
                let value = f64::from(typed_call!(
                    crate::ai::FAMILY,
                    0x004a_7bd0,
                    crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
                        e,
                        crate::word_as(spawner)
                    )
                ));
                let value = x87_store32(x87_mul(value, x87_m32(size)));
                typed_call!(
                    FAMILY,
                    0x0081_9a50,
                    fn_00819a50(e, Ptr::new(spawner), f32::from_bits(value))
                );
                let value = typed_call!(
                    crate::interface::FAMILY,
                    0x0079_2760,
                    crate::interface::control::lovetestermenu_run(e, crate::word_as(spawner))
                );
                let value = x87_store32(x87_mul(value, x87_m32(spread)));
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_4020,
                    crate::cell_refs::methods::modelloader_set_mf_overridden_visual_distance(
                        e,
                        crate::word_as(spawner),
                        crate::word_as(value)
                    )
                );
            }
            index = index.wrapping_add(1);
        }
    } else if node != 0 && e.vcall(node, 0xc, &[]).u32() != 0 {
        let mut index = 0u32;
        while index
            < u32::from(typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b480,
                crate::dispatch::scene::child_count(e, crate::word_as(node))
            ))
        {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))
            )
            .addr();
            typed_call!(FAMILY, 0x0081_9890, fn_00819890(e, this, child));
            index = index.wrapping_add(1);
        }
    }
}

// Typed from 00819a70
pub fn fn_00819a70(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_u32(
        this.addr().wrapping_add(0x2c),
        x87_quiet_bits(value.to_bits()),
    );
}

// Typed from 00819a90
pub fn magic_fog_projectile_init_3d(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let node = projectile_node(e, this);
    if node == 0 {
        return;
    }
    let scale = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xb8)));
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(scale))
    );
    let position = e.vcall(base, 0x1f4, &[]).u32();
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
    let [x, y, z] = read_point(e, angles);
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
    let child = e.with_stack(4, |e, name| {
        let name_pointer = e
            .call(FIXED_STRING_CONSTRUCT, &args![name, TEXT_AREA_EFFECT])
            .u32();
        let child = e.vcall(node, 0x9c, &args![name_pointer]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        child
    });
    if child != 0 {
        typed_call!(FAMILY, 0x0081_9890, fn_00819890(e, this, child));
    }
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

/// The `float` at `field` times a setting's value (`FLD field`, `FMUL [value]`).
fn scaled_by_setting(e: &mut Engine, field: u32, setting: u32) -> u32 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(setting))
    );
    x87_store32(x87_mul(
        x87_load32(e.mem.u32(field)),
        x87_m32(e.mem.u32(value)),
    ))
}

// Typed from 00819ca0
pub fn fn_00819ca0(e: &mut Engine, this: Ptr) {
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
        controller = e.with_stack(0xc8, |e, info| build_fog_controller(e, this, info, world));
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
            e.vcall(base, 0x310, &[]);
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

/// [`fn_00819ca0`]'s controller construction on the local construction info.
fn build_fog_controller(e: &mut Engine, this: Ptr, info: Ptr, world: u32) -> u32 {
    let base = this.addr();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_da50,
        crate::havok::character_controller::fn_00c6da50(e, crate::word_as(info), 1u8)
    );
    let value = x87_store32(e.vcall(base, 0x2e4, &[]).f64());
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0550,
        crate::magic::magic_ball_projectile::fn_00810550(
            e,
            crate::word_as(info),
            crate::word_as(value)
        )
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
    let reference = caster_reference(e, this);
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
    typed_call!(
        crate::magic::FAMILY,
        0x0081_05e0,
        crate::magic::magic_ball_projectile::fn_008105e0(e, crate::word_as(made), 1u8)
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

// Typed from 0081a320
pub fn magic_fog_projectile_update(e: &mut Engine, this: Ptr, time: f32) {
    let base = this.addr();
    let time_value = x87_load32(time.to_bits());
    if time_value >= e.mem.f64(SIXTY) {
        e.vcall(base, 0xc4, &args![1u32]);
    }
    if !matches!(
        time_value.partial_cmp(&e.mem.f64(ZERO)),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) {
        return;
    }
    if e.mem.u32(base.wrapping_add(0xb4)) == 0 {
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
            return;
        }
        fog_move(e, this, time);
    }
    let old_age = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xa8)));
    let age = x87_store32(x87_add(
        x87_load32(e.mem.u32(base.wrapping_add(0xa8))),
        x87_m32(time.to_bits()),
    ));
    e.mem.set_u32(base.wrapping_add(0xa8), age);
    let lifetime = x87_load32(e.mem.u32(base.wrapping_add(0xac)));
    // FCOMPP (the lifetime against the age) / TEST AH,5 / JP: over when the lifetime is
    // below.
    if lifetime < x87_load32(e.mem.u32(base.wrapping_add(0xa8))) {
        e.vcall(base, 0xc4, &args![1u32]);
        return;
    }
    let light = e.mem.u32(base.wrapping_add(0xcc));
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
    let handle = base.wrapping_add(0xbc);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8ce0,
        crate::bs_audio::handle::is_valid(e, crate::word_as(handle))
    ))
    .bool()
    {
        let half = x87_store32(x87_div(
            x87_load32(e.mem.u32(base.wrapping_add(0xac))),
            e.mem.f64(TWO),
        ));
        let age = x87_load32(e.mem.u32(base.wrapping_add(0xa8)));
        // FCOMPP (the half against the age) / TEST AH,5 / JP: on when the half is below.
        if x87_load32(half) < age {
            let past = x87_div(
                x87_sub(
                    x87_load32(e.mem.u32(base.wrapping_add(0xa8))),
                    x87_m32(half),
                ),
                x87_m32(half),
            );
            let volume = x87_store32(x87_mul(x87_sub(1.0, past), 1.0));
            e.call(SOUND_HANDLE_SET_VOLUME, &args![handle, volume]);
        }
    }
    let period = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(PULSE_SETTING))
    );
    let before = x87_store32(x87_div(x87_load32(old_age), x87_m32(e.mem.u32(period))));
    let before = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(before))
    ));
    let before = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, before)
    ))
    .u32();
    let period = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(PULSE_SETTING))
    );
    let now = x87_store32(x87_div(
        x87_load32(e.mem.u32(base.wrapping_add(0xa8))),
        x87_m32(e.mem.u32(period)),
    ));
    let now = f64::from(typed_call!(
        crate::crt::FAMILY,
        0x0040_6cc0,
        crate::crt::game_wrappers::floor_float_copy(e, crate::word_as(now))
    ));
    let now = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, now)
    ))
    .u32();
    if before == now {
        return;
    }
    let share = x87_store32(x87_div(
        x87_sub(
            x87_load32(e.mem.u32(base.wrapping_add(0xac))),
            x87_m32(e.mem.u32(base.wrapping_add(0xa8))),
        ),
        x87_m32(e.mem.u32(base.wrapping_add(0xac))),
    ));
    // FCOMP / TEST AH,0x41 / JNZ: on when above.
    if x87_load32(share).partial_cmp(&e.mem.f64(ZERO)) != Some(std::cmp::Ordering::Greater) {
        return;
    }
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
            0u32,
            0u32,
            crate::word_as(share),
            1.0f32
        )
    );
}

/// [`magic_fog_projectile_update`]'s moving part.
fn fog_move(e: &mut Engine, this: Ptr, time: f32) {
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
        let damping = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DAMPING_SETTING))
        );
        let damping = x87_store32(x87_sub(
            1.0,
            x87_mul(x87_load32(time.to_bits()), x87_m32(e.mem.u32(damping))),
        ));
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(this))
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_06b0,
            crate::magic::magic_ball_projectile::fn_008106b0(
                e,
                crate::word_as(controller),
                crate::word_as(x87_quiet_bits(damping))
            )
        );
        let start = position_words(e, this);
        write_point(e, before, start);
        e.vcall(
            base,
            0x250,
            &args![x87_quiet_bits(time.to_bits()), step, 0xfu32],
        );
        if !e.vcall(base, 0x30c, &[]).bool() {
            return;
        }
        let current = position_words(e, this);
        write_point(e, now, current);
        let node = projectile_node(e, this);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(now))
        );
        let out = e
            .call(POINT_DIFFERENCE, &args![now, difference, before])
            .u32();
        let length = x87_store32(f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(out))
        )));
        let travelled = base.wrapping_add(0x8c);
        let sum = x87_add(x87_load32(e.mem.u32(travelled)), x87_m32(length));
        e.mem.set_u32(travelled, x87_store32(sum));
        let limit = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DISTANCE_SETTING))
        );
        let distance = x87_load32(e.mem.u32(travelled));
        // FCOMPP (the limit against the distance) / TEST AH,5 / JP: on when below.
        if x87_load32(e.mem.u32(limit)) < distance {
            e.vcall(base, 0xc4, &args![1u32]);
        }
        let pace = x87_div(x87_load32(length), x87_m32(time.to_bits()));
        // FCOMP / TEST AH,5 / JP: stopped when strictly below 5.0.
        if pace < e.mem.f64(FIVE) {
            let [x, y, z] = read_point(e, DEFAULT_POINT);
            e.vcall(base, 0x304, &args![x, y, z, 0u32, 0u32, 0u32]);
        }
    });
}

// Typed from 0081ade0
pub fn magic_fog_projectile_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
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
    for offset in [0xa8u32, 0x88, 0xac] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4ce0,
            crate::forms::tesform::save_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(offset)),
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
            crate::word_as(base.wrapping_add(0xb4)),
            4u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ce0,
        crate::forms::tesform::save_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0xb8)),
            4u32
        )
    );
    e.with_stack(0x10, |e, locals| {
        let value = locals.addr();
        let count = value.wrapping_add(4);
        let id = value.wrapping_add(8);
        let index = value.wrapping_add(0xc);
        if e.mem.u32(base.wrapping_add(0xb4)) == 1 {
            e.mem.set_u32(value, 0.0f32.to_bits());
            let light = e.mem.u32(base.wrapping_add(0xcc));
            if light != 0 {
                let saved = x87_store32(f64::from(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1b00,
                    crate::havok::decal_caster::float_at_10(e, crate::word_as(light))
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
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) < 0x71
        {
            return;
        }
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
        let mut record = e.mem.u32(base.wrapping_add(0xc8));
        while record != 0 {
            e.mem.set_u32(id, 0);
            let target = e.mem.u32(record);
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
            e.mem.set_u8(index, 0);
            if typed_call!(
                crate::magic::FAMILY,
                0x0081_0fd0,
                crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
            ) != 0
                && e.mem.u32(record.wrapping_add(4)) != 0
            {
                let item = e.mem.u32(record.wrapping_add(4));
                let spell = typed_call!(
                    crate::magic::FAMILY,
                    0x0081_0fd0,
                    crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
                );
                let found = e
                    .call(EFFECT_ITEM_INDEX, &args![spell.wrapping_add(0xc), item])
                    .u8();
                e.mem.set_u8(index, found);
            }
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4ce0,
                crate::forms::tesform::save_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    1u32
                )
            );
            let counted = e.mem.u16(count).wrapping_add(1);
            e.mem.set_u16(count, counted);
            record = e.mem.u32(record.wrapping_add(8));
        }
        let counted = e.mem.u16(count);
        e.mem.set_u16(slot, counted);
    });
}

// Typed from 0081afa0
pub fn fn_0081afa0(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
    let base = this.addr();
    typed_call!(FAMILY, 0x0081_9830, fn_00819830(e, this));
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
    for offset in [0xa8u32, 0x88, 0xac] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_4d00,
            crate::forms::tesform::load_game_data_old(
                e,
                crate::word_as(this),
                crate::word_as(base.wrapping_add(offset)),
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
            crate::word_as(base.wrapping_add(0xb4)),
            4u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4d00,
        crate::forms::tesform::load_game_data_old(
            e,
            crate::word_as(this),
            crate::word_as(base.wrapping_add(0xb8)),
            4u32
        )
    );
    e.with_stack(0x10, |e, locals| {
        let value = locals.addr();
        let count = value.wrapping_add(4);
        let id = value.wrapping_add(8);
        let index = value.wrapping_add(0xc);
        if e.mem.u32(base.wrapping_add(0xb4)) == 1 {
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
                    crate::word_as(base.wrapping_add(0xcc)),
                    crate::word_as(value),
                    4u32
                )
            );
        }
        let manager = e.mem.u32(SAVE_LOAD_MANAGER);
        if typed_call!(
            crate::ai::FAMILY,
            0x008d_f040,
            crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
        ) < 0x71
        {
            return;
        }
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
        let mut i = 0u32;
        while i < u32::from(e.mem.u16(count)) {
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
            typed_call!(
                crate::forms::FAMILY,
                0x0048_4d00,
                crate::forms::tesform::load_game_data_old(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    1u32
                )
            );
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0xcu32)
            )
            .addr();
            let record = if block != 0 {
                let next = e.mem.u32(base.wrapping_add(0xc8));
                let target = e.mem.u32(id);
                let item = u32::from(e.mem.u8(index));
                typed_call!(
                    crate::magic::FAMILY,
                    0x0081_aa80,
                    crate::magic::fog_projectile::target_list_node_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(target),
                        crate::word_as(item),
                        crate::word_as(next)
                    )
                )
                .addr()
            } else {
                0
            };
            e.mem.set_u32(base.wrapping_add(0xc8), record);
            i = i.wrapping_add(1);
        }
    });
}

// Typed from 0081b180
pub fn magic_fog_projectile_init_load_game(e: &mut Engine, this: Ptr, buffer: u32, version: u32) {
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
    typed_call!(FAMILY, 0x0081_9a90, magic_fog_projectile_init_3d(e, this));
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
    if e.mem.u32(base.wrapping_add(0xb4)) != 1 && has_flight_sound(e, this) {
        remake_flight_sound(e, this);
    }
    e.with_stack(4, |e, saved| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(saved),
                crate::word_as(base.wrapping_add(0xcc)),
                4u32
            )
        );
        e.mem.set_u32(base.wrapping_add(0xcc), 0);
        if projectile_node(e, this) == 0 {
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
            let node = projectile_node(e, this);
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
        e.mem.set_u32(base.wrapping_add(0xcc), light);
        if e.mem.u32(base.wrapping_add(0xcc)) == 0 {
            return;
        }
        let lifetime = x87_quiet_bits(e.mem.u32(base.wrapping_add(0xac)));
        let light = e.mem.u32(base.wrapping_add(0xcc));
        typed_call!(crate::magic::FAMILY, 0x0081_c470, crate::magic::methods::magic_light_fade(e, crate::word_as(light), 0u8, crate::word_as(lifetime)); words light, 0u32, lifetime);
        let value = x87_quiet_bits(e.mem.u32(saved.addr()));
        let light = e.mem.u32(base.wrapping_add(0xcc));
        engine_core::typed_call!(crate::havok::FAMILY,0x0062_1b20,crate::havok::decal_caster::set_float_at_10(e,crate::word_as(light), crate::word_as(value)));
    });
    let manager = e.mem.u32(SAVE_LOAD_MANAGER);
    if typed_call!(
        crate::ai::FAMILY,
        0x008d_f040,
        crate::ai::fields::highprocess_read_u8_at_80(e, crate::word_as(manager))
    ) < 0x71
    {
        return;
    }
    let mut record = e.mem.u32(base.wrapping_add(0xc8));
    while record != 0 {
        let id = e.mem.u32(record);
        let index = e.mem.u8(record.wrapping_add(4));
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
            e.mem.set_u32(record, reference);
        }
        if typed_call!(
            crate::magic::FAMILY,
            0x0081_0fd0,
            crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
        ) != 0
        {
            let spell = typed_call!(
                crate::magic::FAMILY,
                0x0081_0fd0,
                crate::magic::magic_ball_projectile::fn_00810fd0(e, crate::word_as(this))
            );
            let item = e
                .call(
                    EFFECT_ITEM_AT,
                    &args![spell.wrapping_add(0xc), u32::from(index)],
                )
                .u32();
            e.mem.set_u32(record.wrapping_add(4), item);
        }
        record = e.mem.u32(record.wrapping_add(8));
    }
}

// Typed from 0081b430
pub fn magic_fog_projectile_finish_init_load_game(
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
            let actor = e
                .call(
                    RT_DYNAMIC_CAST,
                    &args![reference, 0u32, TYPE_TES_OBJECT_REFR, TYPE_ACTOR, 0u32],
                )
                .u32();
            if actor != 0 {
                e.with_stack(4, |e, out| {
                    let info = typed_call!(
                        crate::ai::FAMILY,
                        0x0093_1ed0,
                        crate::ai::movement::controller_word(
                            e,
                            crate::word_as(actor),
                            crate::word_as(out)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_3a20,
                        crate::cell_refs::methods::bgsdecalmanager_get_shift(
                            e,
                            crate::word_as(info)
                        )
                    )
                })
            } else {
                let reference_node = e.vcall(reference, 0x1d0, &[]).u32();
                node_layer(e, reference_node)
            }
        } else {
            let own_node = projectile_node(e, this);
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
    count_projectile(e, this, true);
}

/// This unit's native functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0081_9360, magic_fog_projectile_constructor(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr),
        entry!(0x0081_96e0, fn_008196e0(Ptr)),
        entry!(0x0081_9830, fn_00819830(Ptr)),
        entry!(0x0081_9890, fn_00819890(Ptr, u32)),
        entry!(0x0081_9a50, fn_00819a50(Ptr, f32)),
        entry!(0x0081_9a70, fn_00819a70(Ptr, f32)),
        entry!(0x0081_9a90, magic_fog_projectile_init_3d(Ptr)),
        entry!(0x0081_9ca0, fn_00819ca0(Ptr)),
        entry!(0x0081_a320, magic_fog_projectile_update(Ptr, f32)),
        entry!(0x0081_ade0, magic_fog_projectile_save_game(Ptr, u32)),
        entry!(0x0081_afa0, fn_0081afa0(Ptr, u32, u32)),
        entry!(
            0x0081_b180,
            magic_fog_projectile_init_load_game(Ptr, u32, u32)
        ),
        entry!(
            0x0081_b430,
            magic_fog_projectile_finish_init_load_game(Ptr, u32, u32)
        ),
    ]
}
