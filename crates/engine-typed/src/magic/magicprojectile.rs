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
/// `MobileObject::MobileObject` (engine map, `0092eb50`) and
/// `MobileObject::~MobileObject` (`0092ec40`), `thiscall`.
const MOBILE_OBJECT_CONSTRUCT: u32 = 0x0092_eb50;
/// `ProcessLists` (`011e0e80`): `GetSystemTimeClock` (engine map,
/// `0096d490`, the time in `ST0`), `AddReference` (`0096d450`, five words)
/// and `RemoveReference` (`0096d470`, two words).
const PROCESS_LISTS: u32 = 0x011e_0e80;
const GET_SYSTEM_TIME_CLOCK: u32 = 0x0096_d490;
const ADD_REFERENCE: u32 = 0x0096_d450;
/// `operator new` (`00401000`) and `HighProcess::HighProcess` (engine map,
/// `008d7510`).
const OPERATOR_NEW: u32 = 0x0040_1000;
const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;
/// `TESObjectREFR::SetLocationOnReference` (engine map, `00575830`, one
/// word: the position's address), `00575700` (`thiscall`, three words: the
/// rotation), `TESObjectREFR::SetObjectReference` (`00575690`, one word),
/// `00930700` (`thiscall`, one word: the cell) and `008d6f30` (`thiscall`:
/// a reference's cell).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
const SET_ROTATION_00575700: u32 = 0x0057_5700;
const SET_OBJECT_REFERENCE: u32 = 0x0057_5690;
const SET_CELL_00930700: u32 = 0x0093_0700;
const REFERENCE_CELL_008D6F30: u32 = 0x008d_6f30;
const GAME_011C3F2C: u32 = 0x011c_3f2c;
/// `FaderManager::GetFaderAlpha` (engine map, `007014e0`, one word, `ST0`)
/// on `011d8804`, and the `double`s 0.0 (`01012060`) and 0.3 (`010290d0`).
const GET_FADER_ALPHA: u32 = 0x0070_14e0;
const FADER_MANAGER: u32 = 0x011d_8804;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const LONGEST_STEP: u32 = 0x0102_90d0;
/// `00825c00` (`thiscall`: the effect item's effect setting) and `004086a0`
/// (`thiscall` on the effect setting: its projectile kind).
const EFFECT_SETTING_00825C00: u32 = 0x0082_5c00;
const PROJECTILE_KIND_004086A0: u32 = 0x0040_86a0;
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
const AMMO_CONSTRUCT: u32 = 0x0050_26b0;
const MARKER_ERROR_NIF: u32 = 0x0107_b6b4;
const ADD_FORM_TO_DATA_HANDLER: u32 = 0x0046_03b0;
const SET_SCALE_00440490: u32 = 0x0044_0490;
const SET_ROTATE_0043FA80: u32 = 0x0043_fa80;
const SET_TRANSLATE_00440460: u32 = 0x0044_0460;
const EFFECT_SETTING_004FD400: u32 = 0x004f_d400;
const FORM_TEST_0050D4A0: u32 = 0x0050_d4a0;
const SET_00693EF0: u32 = 0x0069_3ef0;
const SET_3D_00570F70: u32 = 0x0057_0f70;
const GET_ORIENTATION: u32 = 0x0056_fa00;
const RESET_SIM: u32 = 0x00c6_bd00;
const EXTRA_DATA_NAME_00448A80: u32 = 0x0044_8a80;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const EXTRA_TEST_00448A40: u32 = 0x0044_8a40;
const REFERENCE_TEST_00448A20: u32 = 0x0044_8a20;
const ADD_ADDON_NODES: u32 = 0x0057_7e20;
const SET_0056C7D0: u32 = 0x0056_c7d0;
const INIT_ANIMATION: u32 = 0x0056_59f0;
const GET_SCALE: u32 = 0x0056_7400;
/// `MobileObject::GetCharController` (engine map, `009306d0`),
/// `00810660` (`thiscall`: the controller's display geometry),
/// `BSShaderUtil::RecursiveSetPropertyWireframe` (`00b6b910`, `cdecl`, two
/// words) and `bhkCharacterController::KillDisplayGeometry` (`00c6ffc0`).
const GET_CHAR_CONTROLLER: u32 = 0x0093_06d0;
/// `CheckShotBehindWall` (`0081eba0`): `009185e0` (the caster's word +0x94),
/// the player (`011dea3c`), `0070c3b0` (a height, `ST0`), `00439ef0`
/// (`thiscall`, two words: a difference), `00439e90` (`thiscall`, two
/// words: a sum), `0045bb20` (`thiscall`, two words: a scaled point),
/// `0070c440` / `00931ed0` (`thiscall`, one word: a collision filter),
/// `008c71b0` (`thiscall`, one word), the ray query's constructor
/// `004a3c20`, `004a3f70` (filter), `004a3da0` (from), `004a3eb0` (to),
/// `004a3fb0` (collector), `hkpAllRayHitCollector` (`004a3a70`,
/// `004a3bc0`), `00460140` (its hits), `00726070` (their count),
/// `004a46b0` (one hit), `00696c30` (copy a hit), the cell's world
/// (`004543c0`), `GetAVObjectForCollidable` (`004b5820`, `cdecl`),
/// `004b59f0` / `004b5a80` (`cdecl`) and
/// `TESObjectREFR::FindReferenceFor3D` (`0056f930`, `cdecl`).
const CASTER_KEY_009185E0: u32 = 0x0091_85e0;
const PLAYER: u32 = 0x011d_ea3c;
const HEIGHT_0070C3B0: u32 = 0x0070_c3b0;
const POINT_SUBTRACT_00439EF0: u32 = 0x0043_9ef0;
const POINT_ADD_00439E90: u32 = 0x0043_9e90;
const POINT_SCALE_0045BB20: u32 = 0x0045_bb20;
const CONTROLLER_FILTER_0070C440: u32 = 0x0070_c440;
const PLAYER_FILTER_00931ED0: u32 = 0x0093_1ed0;
const WORD_CONSTRUCT_008C71B0: u32 = 0x008c_71b0;
const RAY_QUERY_CONSTRUCT: u32 = 0x004a_3c20;
const RAY_SET_FILTER: u32 = 0x004a_3f70;
const RAY_SET_FROM: u32 = 0x004a_3da0;
const RAY_SET_TO: u32 = 0x004a_3eb0;
const RAY_SET_COLLECTOR: u32 = 0x004a_3fb0;
const ALL_HIT_COLLECTOR_CONSTRUCT: u32 = 0x004a_3a70;
const ALL_HIT_COLLECTOR_DESTRUCT: u32 = 0x004a_3bc0;
const COLLECTOR_HITS_00460140: u32 = 0x0046_0140;
const HIT_AT_004A46B0: u32 = 0x004a_46b0;
const COPY_HIT_00696C30: u32 = 0x0069_6c30;
const CELL_WORLD_004543C0: u32 = 0x0045_43c0;
const GET_AV_OBJECT_FOR_COLLIDABLE: u32 = 0x004b_5820;
const CONTACT_OBJECT_004B59F0: u32 = 0x004b_59f0;
const CONTACT_OBJECT_004B5A80: u32 = 0x004b_5a80;
const FIND_REFERENCE_FOR_3D: u32 = 0x0056_f930;

/// Copies three words.
fn copy_point(e: &mut Engine, to: u32, from: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

// Typed from 0081dd00
/// `MagicProjectile::MagicProjectile` (engine map; `thiscall`, `RET 0x28`:
/// caster, magic item, dominant effect, effect setting, the position and
/// the rotation as three words each): the `MobileObject` base, both
/// vtables, `fAge` 0.0, the four pointers, `fLastUpdate` from
/// `ProcessLists::GetSystemTimeClock`, speed and distance 0.0, a new
/// `HighProcess` (0x46C bytes, 0 when the allocation fails) as the process,
/// the location (`SetLocationOnReference`, given the address of the
/// position words; here a stack block holding them), the rotation
/// (`00575700`), the caster's reference's cell (`00930700`) when the
/// caster's slot +0x2C answers one, and the dummy object
/// (`GetDummyObjectReference`, `SetObjectReference`). Returns `this`.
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
/// `MagicProjectile::Process` (engine map; `thiscall`, `RET 4`; the word is
/// not read): the step since `fLastUpdate` by the system clock; a clock
/// gone backwards or a negative last update gives a step of 0, or the
/// clock itself when it is above 0 and below 0.3; `fLastUpdate` takes the
/// clock. While the fader's alpha (`GetFaderAlpha(1)`) is at most 0 (or
/// NaN), `fAge` grows by the step and this projectile's slot +0x2F8 runs
/// with it.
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
/// `MagicProjectile::Launch` (engine map; `cdecl`, twelve words: caster,
/// two words for the ball and fog projectiles, magic item, effect item,
/// effect setting (0: the effect item's), the position and the rotation):
/// by the kind `004086a0` gives for the effect-setting word (read even when
/// it is 0) a ball (0), bolt (1), spray (2) or fog (3) projectile is made;
/// the new projectile joins the process lists (`AddReference(p, 0, 0, 0,
/// 0)`). Another kind makes nothing.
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
/// `MagicProjectile::GetDummyObjectReference` (engine map; no arguments):
/// the first call makes the dummy object, a new 0xDC-byte `TESAmmo` whose
/// model (+0x3C, slot +0x18) is `"marker_error.nif"`, keeps it at
/// `011dc774` and adds it to the data handler. Returns the dummy object.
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
        let handler = e.mem.u32(GAME_011C3F2C);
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
/// Unnamed (`thiscall`, `RET 4`; the word is not read): the projectile's
/// 3D. Nothing (0) when `00440d80` or `00440da0` answers true; the present
/// 3D's answer is 0 when there is one. Otherwise the effect setting's
/// model is cloned (`Clone3D`) and, when it is, set up: `00693ef0(1)` when
/// the base form passes `0050d4a0`, set as the 3D (`00570f70`), placed at
/// slot +0x1F4's position and the orientation (into a stack block), its
/// simulation reset (`ResetSim(clone, 1)`), add-on nodes added when its
/// extra data (named by `00448a80`) passes `00448a40` and the projectile
/// fails `00448a20`, `0056c7d0`, the animation initialised and the scale
/// set. Returns the clone.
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
/// `MagicProjectile::CheckShotBehindWall` (engine map; `thiscall`). Only
/// for a projectile with 3D whose caster is the player (or which has no
/// caster word +0x94): a ray from the projectile's position (slot +0x1F4)
/// to the player's eye (the player's position raised by `0070c3b0` times
/// the scale) with the player's collision filter (the character
/// controller's `0070c440`, or the player's `00931ed0`) is cast in the
/// player's cell's world (its slot +0xC8 with the query); the first hit
/// whose reference is neither the player, the projectile nor an actor, and
/// whose collidable gives an object (`004b59f0`, `004b5a80`), reports the
/// hit point (start plus the hit fraction times the ray) through the
/// projectile's slot +0x304 with that object, the reference and 0.
///
/// The stack frame is modelled as a block of the frame's size, the locals
/// at their `EBP` offsets.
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
            e.call(CONTROLLER_FILTER_0070C440, &args![controller, local(0x118)])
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
