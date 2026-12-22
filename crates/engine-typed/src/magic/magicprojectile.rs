use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `MagicProjectile` (Xbox PDB), 0xA8 bytes on PC (a `MobileObject`; the
    /// fields sit 0x10 lower than the PDB's, as for every `TESForm`, and
    /// `MagicSprayProjectile` allocates 0xA8).
    pub struct MagicProjectile: 0xa8 {
        /// `MobileObject::pCurrentProcess` (Xbox PDB +0x78).
        0x68 pCurrentProcess: u32,
        /// `fSpeed` (Xbox PDB).
        0x88 fSpeed: u32,
        /// `fDistanceMoved` (Xbox PDB).
        0x8C fDistanceMoved: u32,
        /// `fAge` (Xbox PDB).
        0x90 fAge: u32,
        /// `pCaster` (Xbox PDB): `MagicCaster*`.
        0x94 pCaster: u32,
        /// `pSpell` (Xbox PDB): `MagicItem*`.
        0x98 pSpell: u32,
        /// `pDominantEffect` (Xbox PDB): `EffectItem*`.
        0x9C pDominantEffect: u32,
        /// `pAVEffect` (Xbox PDB): `EffectSetting*`.
        0xA0 pAVEffect: u32,
        /// `fLastUpdate` (Xbox PDB).
        0xA4 fLastUpdate: u32,
    }
}

/// `MagicProjectile`'s two vtables (`0107b394` at +0, `0107b388` at +0x18).
const MAGIC_PROJECTILE_VTABLE: u32 = 0x0107_b394;
const MAGIC_PROJECTILE_VTABLE_18: u32 = 0x0107_b388;
/// `ProcessLists` (`011e0e80`): `GetSystemTimeClock` (engine map,
/// `0096d490`, the time in `ST0`), `AddReference` (`0096d450`, five words)
/// and `RemoveReference` (`0096d470`, two words).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const GAME: u32 = 0x011c_3f2c;
const FADER_MANAGER: u32 = 0x011d_8804;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const LONGEST_STEP: u32 = 0x0102_90d0;
/// The four projectile constructors and their sizes:
/// `MagicBallProjectile::MagicBallProjectile` (`0080f810`, 0xC4 bytes, 12
/// words), `MagicBoltProjectile` (`00811980`, 0xD8, 10 words),
/// `MagicSprayProjectile` (`00822920`, 0xA8, 10 words) and
/// `MagicFogProjectile` (`00819360`, 0xD0, 12 words).
const BALL_PROJECTILE_CONSTRUCT: u32 = 0x0080_f810;
const BOLT_PROJECTILE_CONSTRUCT: u32 = 0x0081_1980;
const SPRAY_PROJECTILE_CONSTRUCT: u32 = 0x0082_2920;
const FOG_PROJECTILE_CONSTRUCT: u32 = 0x0081_9360;
/// The dummy reference (`MagicProjectile::pDummyObjectRef`, `011dc774`),
/// `TESAmmo::TESAmmo` (engine map, `005026b0`), the model path
/// `"marker_error.nif"` (`0107b6b4`) and
/// `TESDataHandler::AddFormToDataHandler` (`004603b0`, one word) on the
/// data handler (`011c3f2c`).
const DUMMY_OBJECT_REFERENCE: u32 = 0x011d_c774;
const MARKER_ERROR_NIF: u32 = 0x0107_b6b4;
const PLAYER: u32 = 0x011d_ea3c;

/// Copies three words.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 0081dd00
/// `MagicProjectile::MagicProjectile`.
#[allow(clippy::too_many_arguments)]
pub fn magic_projectile_magic_projectile(
    e: &mut Engine,
    this: Ptr<MagicProjectile>,
    caster: u32,
    spell: u32,
    dominant_effect: u32,
    setting: u32,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    rotation_x: u32,
    rotation_y: u32,
    rotation_z: u32,
) -> Ptr<MagicProjectile> {
    let base = this.addr();
    typed_call!(
        crate::ai::FAMILY,
        0x0092_eb50,
        crate::ai::mobile_object::constructor(e, crate::word_as(base))
    );
    e.mem.set_u32(base, MAGIC_PROJECTILE_VTABLE);
    e.mem
        .set_u32(base.wrapping_add(0x18), MAGIC_PROJECTILE_VTABLE_18);
    e.set(this, MagicProjectile::fAge, 0);
    e.set(this, MagicProjectile::pCaster, caster);
    e.set(this, MagicProjectile::pSpell, spell);
    e.set(this, MagicProjectile::pDominantEffect, dominant_effect);
    e.set(this, MagicProjectile::pAVEffect, setting);
    let now = typed_call!(
        crate::process::FAMILY,
        0x0096_d490,
        crate::process::update::system_time_clock(e, crate::word_as(PROCESS_LISTS))
    )
    .into_ret()
    .st0;
    e.set(this, MagicProjectile::fLastUpdate, x87_store32(now));
    e.set(this, MagicProjectile::fSpeed, 0);
    e.set(this, MagicProjectile::fDistanceMoved, 0);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x46cu32))
    )
    .into_ret()
    .u32();
    let process = if block != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7510,
            crate::ai::high_process::high_process_high_process(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.set(this, MagicProjectile::pCurrentProcess, process);
    e.with_stack(0xc, |e, position| {
        let position = position.addr();
        e.mem.set_u32(position, position_x);
        e.mem.set_u32(position.wrapping_add(4), position_y);
        e.mem.set_u32(position.wrapping_add(8), position_z);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(base),
                crate::word_as(position)
            )
        );
    });
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5700,
        crate::cell_refs::components::tesobjectrefr_angle(
            e,
            crate::word_as(base),
            crate::word_as(rotation_x),
            crate::word_as(rotation_y),
            crate::word_as(rotation_z)
        )
    );
    let reference = e.vcall(caster, 0x2c, &[]).u32();
    if reference != 0 {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(reference))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0093_0700,
            crate::ai::mobile_object::set_parent_cell(
                e,
                crate::word_as(base),
                crate::word_as(cell)
            )
        );
    }
    let dummy = typed_call!(
        crate::magic::FAMILY,
        0x0081_e310,
        crate::magic::magicprojectile::magic_projectile_get_dummy_object_reference(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(base),
            crate::word_as(dummy)
        )
    );
    this
}

// Typed from 0081df60
/// `MagicProjectile::Process`.
pub fn magic_projectile_process(e: &mut Engine, this: Ptr<MagicProjectile>, _unused_0: u32) {
    let base = this.addr();
    let now = x87_store32(
        typed_call!(
            crate::process::FAMILY,
            0x0096_d490,
            crate::process::update::system_time_clock(e, crate::word_as(PROCESS_LISTS))
        )
        .into_ret()
        .st0,
    );
    let last = e.get(this, MagicProjectile::fLastUpdate);
    let mut step = x87_store32(x87_sub(x87_load32(now), x87_m32(last)));
    let zero = e.global::<f64>(ZERO_DOUBLE);
    // FCOMPP / FCOMP with TEST AH,5: the reset when now < last, or else
    // when last < 0.0 (both ordered).
    let backwards = x87_load32(now) < x87_load32(last);
    let reset = backwards || x87_load32(e.get(this, MagicProjectile::fLastUpdate)) < zero;
    if reset {
        step = 0;
        if x87_load32(now) > zero && x87_load32(now) < e.global::<f64>(LONGEST_STEP) {
            step = x87_quiet_bits(now);
        }
    }
    e.set(this, MagicProjectile::fLastUpdate, x87_quiet_bits(now));
    let fader = e.mem.u32(FADER_MANAGER);
    let alpha = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_14e0,
        crate::interface::faders::alpha(e, crate::word_as(fader), crate::word_as(1u32))
    ))
    .st0;
    // FCOMP with 0.0; TEST AH,0x41; JNZ: on unless alpha > 0.0.
    if alpha > zero {
        return;
    }
    let age = x87_store32(x87_add(
        x87_load32(e.get(this, MagicProjectile::fAge)),
        x87_m32(step),
    ));
    e.set(this, MagicProjectile::fAge, age);
    e.vcall(base, 0x2f8, &args![x87_quiet_bits(step)]);
}

// Typed from 0081e040
/// `MagicProjectile::Launch`.
#[allow(clippy::too_many_arguments)]
pub fn magic_projectile_launch(
    e: &mut Engine,
    caster: u32,
    first: u32,
    second: u32,
    spell: u32,
    effect: u32,
    setting: u32,
    position_x: u32,
    position_y: u32,
    position_z: u32,
    rotation_x: u32,
    rotation_y: u32,
    rotation_z: u32,
) {
    let chosen = if setting != 0 {
        setting
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(effect))
        )
        .into_ret()
        .u32()
    };
    let kind = typed_call!(
        crate::magic::FAMILY,
        0x0040_86a0,
        crate::magic::effect_setting::flag_pair(e, crate::word_as(setting))
    )
    .into_ret()
    .u32();
    let common = [
        caster, spell, effect, chosen, position_x, position_y, position_z, rotation_x, rotation_y,
        rotation_z,
    ];
    let make = |e: &mut Engine, size: u32, constructor: u32, extra: &[u32]| {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .into_ret()
        .u32();
        if block == 0 {
            return 0;
        }
        let mut words = vec![block];
        words.extend_from_slice(&common);
        words.extend_from_slice(extra);
        e.call(constructor, &words).u32()
    };
    let projectile = match kind {
        0 => make(e, 0xc4, BALL_PROJECTILE_CONSTRUCT, &[first, second]),
        1 => make(e, 0xd8, BOLT_PROJECTILE_CONSTRUCT, &[]),
        2 => make(e, 0xa8, SPRAY_PROJECTILE_CONSTRUCT, &[]),
        3 => make(e, 0xd0, FOG_PROJECTILE_CONSTRUCT, &[first, second]),
        _ => 0,
    };
    if projectile != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0096_d450,
            crate::ai::process_lists::add_reference(
                e,
                crate::word_as(PROCESS_LISTS),
                crate::word_as(projectile),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 0081e310
/// `MagicProjectile::GetDummyObjectReference`.
pub fn magic_projectile_get_dummy_object_reference(e: &mut Engine) -> u32 {
    if e.mem.u32(DUMMY_OBJECT_REFERENCE) == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0xdcu32))
        )
        .into_ret()
        .u32();
        let ammo = if block != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0050_26b0,
                crate::forms::lifecycle::tesammo_tesammo(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.vcall(ammo.wrapping_add(0x3c), 0x18, &args![MARKER_ERROR_NIF]);
        e.mem.set_u32(DUMMY_OBJECT_REFERENCE, ammo);
        let handler = e.mem.u32(GAME);
        let dummy = e.mem.u32(DUMMY_OBJECT_REFERENCE);
        typed_call!(
            crate::forms::FAMILY,
            0x0046_03b0,
            crate::forms::plugin_loading::add_form_to_data_handler(
                e,
                crate::word_as(handler),
                crate::word_as(dummy)
            )
        );
    }
    e.mem.u32(DUMMY_OBJECT_REFERENCE)
}

// Typed from 0081e570
/// Unnamed: the projectile's 3D.
pub fn fn_0081e570(e: &mut Engine, this: Ptr<MagicProjectile>, _unused_0: u32) -> u32 {
    let base = this.addr();
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, base))
        || typed_call!(leaf::FAMILY, 0x0044_0da0, leaf::form_flag_800(e, base))
    {
        return 0;
    }
    if e.vcall(base, 0x1d0, &[]).u32() != 0 {
        return 0;
    }
    let setting = typed_call!(
        crate::forms::FAMILY,
        0x004f_d400,
        crate::forms::fields::read_u32_at_a0(e, crate::word_as(base))
    )
    .into_ret()
    .u32();
    let clone = e.inline_helper().call(0x0081_e440, &args![setting]).u32();
    if clone == 0 {
        return 0;
    }
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, base));
    if typed_call!(
        crate::game_update::FAMILY,
        0x0050_d4a0,
        crate::game_update::readers::flag_10(e, crate::word_as(form))
    )
    .into_ret()
    .bool()
    {
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_3ef0,
            crate::pathing::navmesh_loadsave::info_flag_10(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
    }
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_0f70,
        crate::refr_3d::set_3d::fn_00570f70(e, crate::word_as(base), crate::word_as(clone))
    );
    let position = e.vcall(base, 0x1f4, &[]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(clone), crate::word_as(position))
    );
    e.with_stack(0x24, |e, rows| {
        let rotation = typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fa00,
            crate::refr_3d::collision::tes_object_refr_get_orientation(
                e,
                crate::word_as(base),
                crate::word_as(rows)
            )
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(clone),
                crate::word_as(rotation)
            )
        );
    });
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_bd00,
        crate::havok::shape_resources::bhk_ni_collision_object_reset_sim(
            e,
            crate::word_as(clone),
            crate::word_as(1u32)
        )
    );
    let name = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8a80,
        crate::cell_refs::fields::modelloader_read_addon_node_name(e)
    );
    let extra = typed_call!(
        crate::scene::FAMILY,
        0x00a5_bdd0,
        crate::scene::extra::get_extra_data(e, crate::word_as(clone), crate::word_as(name))
    )
    .addr();
    if extra != 0
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a40,
            crate::cell_refs::operations::modelloader_test_argument(e, crate::word_as(extra))
        )
        .into_ret()
        .bool()
        && !typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8a20,
            crate::cell_refs::fields::modelloader_test_bit_7_at_8(e, crate::word_as(base))
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7e20,
            crate::cell_refs::scene_effects::tes_object_refr_add_addon_nodes(
                e,
                crate::word_as(clone)
            )
        );
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_c7d0,
        crate::cell_refs::refr_members::set_fade_node_reference(
            e,
            crate::word_as(clone),
            crate::word_as(base)
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_59f0,
        crate::cell_refs::refr_animation::init_animation(e, crate::word_as(base))
    );
    let scale = x87_store32(
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(base))
        )
        .into_ret()
        .st0,
    );
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(clone), crate::word_as(scale))
    );
    clone
}

// Typed from 0081eba0
/// `MagicProjectile::CheckShotBehindWall`.
pub fn magic_projectile_check_shot_behind_wall(e: &mut Engine, this: Ptr<MagicProjectile>) {
    let base = this.addr();
    let node = e.vcall(base, 0x1d0, &[]).u32();
    if typed_call!(
        crate::ai::FAMILY,
        0x0091_85e0,
        crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(base))
    )
    .into_ret()
    .u32()
        != 0
    {
        let caster = typed_call!(
            crate::ai::FAMILY,
            0x0091_85e0,
            crate::ai::operations::middlehighprocess_get_u32(e, crate::word_as(base))
        )
        .into_ret()
        .u32();
        let reference = e.vcall(caster, 0x2c, &[]).u32();
        if reference != e.mem.u32(PLAYER) {
            return;
        }
    }
    if node == 0 {
        return;
    }
    e.with_stack(0x4f0, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x4f0);
        let local = |offset: u32| ebp.wrapping_sub(offset);
        let query = local(0xd0);
        let eye = local(0xdc);
        let start = local(0xe8);
        let ray = local(0xf4);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3c20,
            crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(query))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, eye));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, start));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, ray));
        let position = e.vcall(base, 0x1f4, &[]).u32();
        copy_point(e, start, position);
        let player = e.mem.u32(PLAYER);
        let position = e.vcall(player, 0x1f4, &[]).u32();
        copy_point(e, eye, position);
        let player = e.mem.u32(PLAYER);
        let height = typed_call!(
            crate::main_unit::FAMILY,
            0x0070_c3b0,
            crate::main_unit::records::get_player_character_f_eye_height(e, crate::word_as(player))
        )
        .into_ret()
        .st0;
        let player = e.mem.u32(PLAYER);
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(player))
        )
        .into_ret()
        .st0;
        let z = x87_add(x87_mul(scale, height), x87_m32(e.mem.u32(local(0xd4))));
        e.mem.set_u32(local(0xd4), x87_store32(z));
        let difference = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(start),
                crate::word_as(local(0x10c)),
                crate::word_as(eye)
            )
        )
        .addr();
        copy_point(e, ray, difference);
        let controller = typed_call!(
            crate::ai::FAMILY,
            0x0093_06d0,
            crate::ai::mobile_object::char_controller(e, crate::word_as(base))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(local(0x110), controller);
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(
                e,
                crate::word_as(local(0x114)),
                crate::word_as(0u32)
            )
        );
        let filter = if e.mem.u32(local(0x110)) != 0 {
            let controller = e.mem.u32(local(0x110));
            typed_call!(
                crate::main_unit::FAMILY,
                0x0070_c440,
                crate::main_unit::activate_pick::fn_0070c440(
                    e,
                    crate::word_as(controller),
                    crate::word_as(local(0x118))
                )
            )
            .into_ret()
            .u32()
        } else {
            let player = e.mem.u32(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_1ed0,
                crate::ai::movement::controller_word(
                    e,
                    crate::word_as(player),
                    crate::word_as(local(0x11c))
                )
            )
            .into_ret()
            .u32()
        };
        let word = e.mem.u32(filter);
        e.mem.set_u32(local(0x114), word);
        let word = e.mem.u32(local(0x114));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f70,
            crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
                e,
                crate::word_as(query),
                crate::word_as(word)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3da0,
            crate::cell_refs::decal_picks::fn_004a3da0(
                e,
                crate::word_as(query),
                crate::word_as(eye)
            )
        );
        let to = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(eye),
                crate::word_as(local(0x128)),
                crate::word_as(ray)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3eb0,
            crate::cell_refs::decal_picks::fn_004a3eb0(
                e,
                crate::word_as(query),
                crate::word_as(to)
            )
        );
        let collector = local(0x450);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a70,
            crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3fb0,
            crate::cell_refs::lifecycle::clear_p_all_collector(
                e,
                crate::word_as(query),
                crate::word_as(collector)
            )
        );
        e.mem.set_u8(local(0x451), 0);
        let player = e.mem.u32(PLAYER);
        if typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
        )
        .into_ret()
        .u32()
            != 0
        {
            let player = e.mem.u32(PLAYER);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(player))
            )
            .into_ret()
            .u32();
            let world = typed_call!(
                crate::game_update::FAMILY,
                0x0045_43c0,
                crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
            )
            .into_ret()
            .u32();
            if e.vcall(world, 0xc8, &args![query]).bool() {
                let mut searching = true;
                let mut index: i32 = 0;
                while searching {
                    let hits = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, crate::word_as(collector))
                    )
                    .addr();
                    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits))
                        .into_ret()
                        .i32();
                    if index >= count || e.mem.u8(local(0x451)) != 0 {
                        break;
                    }
                    let hits = typed_call!(
                        crate::dispatch::FAMILY,
                        0x0046_0140,
                        crate::dispatch::refs::at_10(e, crate::word_as(collector))
                    )
                    .addr();
                    let hit = typed_call!(
                        crate::forms::FAMILY,
                        0x004a_46b0,
                        crate::forms::methods::get_stride(
                            e,
                            crate::word_as(hits),
                            crate::word_as(index as u32)
                        )
                    )
                    .into_ret()
                    .u32();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0069_6c30,
                        crate::pathing::navmesh_misc::copy_assign_54(
                            e,
                            crate::word_as(local(0x4c0)),
                            crate::word_as(hit)
                        )
                    );
                    let collidable = e.mem.u32(local(0x470));
                    let object = typed_call!(
                        crate::forms::FAMILY,
                        0x004b_5820,
                        crate::forms::file_records::get_av_object_for_collidable(
                            e,
                            crate::word_as(collidable)
                        )
                    )
                    .into_ret()
                    .u32();
                    if object != 0 {
                        let collidable = e.mem.u32(local(0x470));
                        let found = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_59f0,
                            crate::forms::operations::globalfunc_query_in_order(
                                e,
                                crate::word_as(collidable)
                            )
                        )
                        .into_ret()
                        .u32();
                        let source = typed_call!(
                            crate::forms::FAMILY,
                            0x004b_5a80,
                            crate::forms::operations::globalfunc_query_3(e, crate::word_as(found))
                        )
                        .into_ret()
                        .u32();
                        let reference = typed_call!(
                            crate::scene::FAMILY,
                            0x0056_f930,
                            crate::scene::helpers::reference_for_3d(e, crate::word_as(object))
                        )
                        .into_ret()
                        .u32();
                        if reference != e.mem.u32(PLAYER)
                            && reference != base
                            && !e.vcall(reference, 0x100, &[]).bool()
                            && source != 0
                        {
                            let fraction = x87_quiet_bits(e.mem.u32(local(0x4b0)));
                            let scaled = typed_call!(
                                crate::dispatch::FAMILY,
                                0x0045_bb20,
                                crate::dispatch::math::times(
                                    e,
                                    crate::word_as(ray),
                                    crate::word_as(local(0x4d8)),
                                    crate::word_as(fraction)
                                )
                            )
                            .addr();
                            typed_call!(
                                crate::pathing::FAMILY,
                                0x0043_9e90,
                                crate::pathing::point::add(
                                    e,
                                    crate::word_as(eye),
                                    crate::word_as(local(0x4e4)),
                                    crate::word_as(scaled)
                                )
                            );
                            let x = e.mem.u32(local(0x4e4));
                            let y = e.mem.u32(local(0x4e0));
                            let z = e.mem.u32(local(0x4dc));
                            e.vcall(base, 0x304, &args![x, y, z, source, reference, 0u32]);
                            searching = false;
                        }
                    }
                    index = index.wrapping_add(1);
                }
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3bc0,
            crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
        );
    });
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0081_dd00,
            magic_projectile_magic_projectile(
                Ptr<MagicProjectile>,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
                u32,
            ) -> Ptr<MagicProjectile>
        ),
        entry!(
            0x0081_df60,
            magic_projectile_process(Ptr<MagicProjectile>, u32)
        ),
        entry!(
            0x0081_e040,
            magic_projectile_launch(u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0081_e310, magic_projectile_get_dummy_object_reference() -> u32),
        entry!(0x0081_e570, fn_0081e570(Ptr<MagicProjectile>, u32) -> u32),
        entry!(
            0x0081_eba0,
            magic_projectile_check_shot_behind_wall(Ptr<MagicProjectile>)
        ),
    ]
}
